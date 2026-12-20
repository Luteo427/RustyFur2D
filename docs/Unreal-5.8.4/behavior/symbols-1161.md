# Записи 1160001–1161000

[По модулям](README.md) · [Предыдущий том](symbols-1160.md) · [Следующий том](symbols-1162.md)

<a id="sym-1160001"></a>

## UEnvQueryItemType_Point::SetContextHelper

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_Point.cpp, строка 53 · function

```
void UEnvQueryItemType_Point::SetContextHelper(FEnvQueryContextData & ContextData,const TArray<FVector> & MultiplePoints)
```

AST · строки 53–67

```
55 Записывает в ContextData.ValueType значение UEnvQueryItemType_Point::StaticClass()
56 Записывает в ContextData.NumValues значение MultiplePoints.Num()
57 Вызывает ContextData.RawData.SetNumUninitialized(sizeof(FNavLocation)* MultiplePoints.Num())
59 Вызывает checkf(ContextData.RawData.Num() == sizeof(FNavLocation) * MultiplePoints.Num(), TEXT("Failed to allocate the appropriate amount of memory"))
61 Объявляет — uint8* RawData = (uint8*)ContextData.RawData.GetData();
62 Цикл — for (int32 PointIndex = 0; PointIndex < MultiplePoints.Num(); PointIndex++)
64   Вызывает UEnvQueryItemType_Point::SetValue(RawData, FNavLocation(MultiplePoints[PointIndex]))
65   Обновляет RawData операцией += с sizeof(FNavLocation)
```

<a id="sym-1160002"></a>

## UEnvQueryItemType_VectorBase::AddBlackboardFilters

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.cpp, строка 9 · function

```
void UEnvQueryItemType_VectorBase::AddBlackboardFilters(FBlackboardKeySelector & KeySelector,UObject * FilterOwner) const
```

AST · строки 9–12

```
11 Вызывает KeySelector.AddVectorFilter(FilterOwner, GetClass()->GetFName())
```

<a id="sym-1160003"></a>

## UEnvQueryItemType_VectorBase::StoreInBlackboard

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.cpp, строка 14 · function

```
bool UEnvQueryItemType_VectorBase::StoreInBlackboard(FBlackboardKeySelector & KeySelector,UBlackboardComponent * Blackboard,const uint8 * RawData) const
```

AST · строки 14–26

```
16 Объявляет — bool bStored = false;
17 Если (KeySelector.SelectedKeyType == UBlackboardKeyType_Vector::StaticClass())
19   Объявляет — const FVector MyLocation = GetItemLocation(RawData);
20   Вызывает Blackboard->SetValue<UBlackboardKeyType_Vector>(KeySelector.GetSelectedKeyID(), MyLocation)
22   Записывает в bStored значение true
25 Возвращает bStored
```

<a id="sym-1160004"></a>

## UEnvQueryItemType_VectorBase::GetDescription

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.cpp, строка 28 · function

```
FString UEnvQueryItemType_VectorBase::GetDescription(const uint8 * RawData) const
```

AST · строки 28–32

```
30 Объявляет — FVector PointLocation = GetItemLocation(RawData);
31 Возвращает FString::Printf(TEXT("(X=%.0f,Y=%.0f,Z=%.0f)"), PointLocation.X, PointLocation.Y, PointLocation.Z)
```

<a id="sym-1160005"></a>

## UEnvQueryItemType_VectorBase::GetItemLocation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.cpp, строка 34 · function

```
FVector UEnvQueryItemType_VectorBase::GetItemLocation(const uint8 * RawData) const
```

AST · строки 34–37

```
36 Возвращает FVector::ZeroVector
```

<a id="sym-1160006"></a>

## UEnvQueryItemType_VectorBase::GetItemRotation

Source/Runtime/AIModule/Private/EnvironmentQuery/Items/EnvQueryItemType_VectorBase.cpp, строка 39 · function

```
FRotator UEnvQueryItemType_VectorBase::GetItemRotation(const uint8 * RawData) const
```

AST · строки 39–42

```
41 Возвращает FRotator::ZeroRotator
```

<a id="sym-1160007"></a>

## __anonad46d6f70111::CalcDistance3D

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 13 · function

```
float __anonad46d6f70111::CalcDistance3D(const FVector & PosA,const FVector & PosB)
```

AST · строки 13–17

```
16 Возвращает static_cast<float>(FVector::Distance(PosA, PosB))
```

<a id="sym-1160008"></a>

## __anonad46d6f70111::CalcDistance2D

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 19 · function

```
float __anonad46d6f70111::CalcDistance2D(const FVector & PosA,const FVector & PosB)
```

AST · строки 19–23

```
22 Возвращает static_cast<float>(FVector::Dist2D(PosA, PosB))
```

<a id="sym-1160009"></a>

## __anonad46d6f70111::CalcDistanceZ

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 25 · function

```
float __anonad46d6f70111::CalcDistanceZ(const FVector & PosA,const FVector & PosB)
```

AST · строки 25–29

```
28 Возвращает static_cast<float>(PosB.Z - PosA.Z)
```

<a id="sym-1160010"></a>

## __anonad46d6f70111::CalcDistanceAbsoluteZ

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 31 · function

```
float __anonad46d6f70111::CalcDistanceAbsoluteZ(const FVector & PosA,const FVector & PosB)
```

AST · строки 31–35

```
34 Возвращает static_cast<float>(FMath::Abs(PosB.Z - PosA.Z))
```

<a id="sym-1160011"></a>

## __anonad46d6f70111::CheckItemLocationForNaN

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 37 · function

```
void __anonad46d6f70111::CheckItemLocationForNaN(const FVector & ItemLocation,UObject * QueryOwner,int32 Index,uint8 TestMode)
```

AST · строки 37–42

```
39 Ветка препроцессора — #if ENVQUERYTEST_DISTANCE_NAN_DETECTION
40   Вызывает ensureMsgf(!ItemLocation.ContainsNaN(), TEXT("EnvQueryTest_Distance NaN in ItemLocation with owner %s. X=%f,Y=%f,Z=%f. Index:%d, TesMode:%d"), *GetPathNameSafe(QueryOwner), ItemLocation.X, ItemLocation.Y, ItemLocation.Z, Index, TestMode)
```

<a id="sym-1160012"></a>

## __anonad46d6f70111::CheckContextLocationForNaN

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 44 · function

```
void __anonad46d6f70111::CheckContextLocationForNaN(const FVector & ContextLocation,UObject * QueryOwner,int32 Index,uint8 TestMode)
```

AST · строки 44–49

```
46 Ветка препроцессора — #if ENVQUERYTEST_DISTANCE_NAN_DETECTION
47   Вызывает ensureMsgf(!ContextLocation.ContainsNaN(), TEXT("EnvQueryTest_Distance NaN in ContextLocations with owner %s. X=%f,Y=%f,Z=%f. Index:%d, TesMode:%d"), *GetPathNameSafe(QueryOwner), ContextLocation.X, ContextLocation.Y, ContextLocation.Z, Index, TestMode)
```

<a id="sym-1160013"></a>

## UEnvQueryTest_Distance::UEnvQueryTest_Distance

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 52 · function

```
UEnvQueryTest_Distance::UEnvQueryTest_Distance(const FObjectInitializer & ObjectInitializer)
```

AST · строки 52–57

```
52 Инициализирует — : Super(ObjectInitializer)
54 Записывает в DistanceTo значение UEnvQueryContext_Querier::StaticClass()
55 Записывает в Cost значение EEnvTestCost::Low
56 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
```

<a id="sym-1160014"></a>

## UEnvQueryTest_Distance::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 59 · function

```
void UEnvQueryTest_Distance::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 59–142

```
61 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
62 Если (QueryOwner == nullptr)
64   Завершает вызов без значения
67 Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
68 Объявляет — float MinThresholdValue = FloatValueMin.GetValue();
70 Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
71 Объявляет — float MaxThresholdValue = FloatValueMax.GetValue();
74 Объявляет — TArray<FVector> ContextLocations;
75 Если (!QueryInstance.PrepareContext(DistanceTo, ContextLocations))
77   Завершает вызов без значения
80 Выбор ветви — switch (TestMode)
82   Ветка EEnvTestDistance::Distance3D
83     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
85       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
86       Вызывает CheckItemLocationForNaN(ItemLocation, QueryOwner, It.GetIndex(), TestMode.GetIntValue())
87       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
89         Вызывает CheckContextLocationForNaN(ContextLocations[ContextIndex], QueryOwner, ContextIndex, TestMode.GetIntValue())
90         Объявляет — const float Distance = CalcDistance3D(ItemLocation, ContextLocations[ContextIndex]);
91         Вызывает It.SetScore(TestPurpose, FilterType, Distance, MinThresholdValue, MaxThresholdValue)
94     Выходит из ближайшего цикла или switch — break;
96   Ветка EEnvTestDistance::Distance2D
97     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
99       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
100       Вызывает CheckItemLocationForNaN(ItemLocation, QueryOwner, It.GetIndex(), TestMode.GetIntValue())
101       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
103         Вызывает CheckContextLocationForNaN(ContextLocations[ContextIndex], QueryOwner, ContextIndex, TestMode.GetIntValue())
104         Объявляет — const float Distance = CalcDistance2D(ItemLocation, ContextLocations[ContextIndex]);
105         Вызывает It.SetScore(TestPurpose, FilterType, Distance, MinThresholdValue, MaxThresholdValue)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка EEnvTestDistance::DistanceZ
111     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
113       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
114       Вызывает CheckItemLocationForNaN(ItemLocation, QueryOwner, It.GetIndex(), TestMode.GetIntValue())
115       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
117         Вызывает CheckContextLocationForNaN(ContextLocations[ContextIndex], QueryOwner, ContextIndex, TestMode.GetIntValue())
118         Объявляет — const float Distance = CalcDistanceZ(ItemLocation, ContextLocations[ContextIndex]);
119         Вызывает It.SetScore(TestPurpose, FilterType, Distance, MinThresholdValue, MaxThresholdValue)
122     Выходит из ближайшего цикла или switch — break;
124   Ветка EEnvTestDistance::DistanceAbsoluteZ
125     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
127       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
128       Вызывает CheckItemLocationForNaN(ItemLocation, QueryOwner, It.GetIndex(), TestMode.GetIntValue())
129       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
131         Вызывает CheckContextLocationForNaN(ContextLocations[ContextIndex], QueryOwner, ContextIndex, TestMode.GetIntValue())
132         Объявляет — const float Distance = CalcDistanceAbsoluteZ(ItemLocation, ContextLocations[ContextIndex]);
133         Вызывает It.SetScore(TestPurpose, FilterType, Distance, MinThresholdValue, MaxThresholdValue)
136     Выходит из ближайшего цикла или switch — break;
138   Ветка default
139     Вызывает checkNoEntry()
140     Завершает вызов без значения
```

<a id="sym-1160015"></a>

## UEnvQueryTest_Distance::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 144 · function

```
FText UEnvQueryTest_Distance::GetDescriptionTitle() const
```

AST · строки 144–168

```
146 Объявляет — FString ModeDesc;
147 Выбор ветви — switch (TestMode)
149   Ветка EEnvTestDistance::Distance3D
150     Записывает в ModeDesc значение TEXT("")
151     Выходит из ближайшего цикла или switch — break;
153   Ветка EEnvTestDistance::Distance2D
154     Записывает в ModeDesc значение TEXT(" 2D")
155     Выходит из ближайшего цикла или switch — break;
157   Ветка EEnvTestDistance::DistanceZ
158     Записывает в ModeDesc значение TEXT(" Z")
159     Выходит из ближайшего цикла или switch — break;
161   Ветка default
162     Выходит из ближайшего цикла или switch — break;
165 Возвращает FText::FromString(FString::Printf(TEXT("%s%s: to %s"), *Super::GetDescriptionTitle().ToString(), *ModeDesc, *UEnvQueryTypes::DescribeContext(DistanceTo).ToString()))
```

<a id="sym-1160016"></a>

## UEnvQueryTest_Distance::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Distance.cpp, строка 170 · function

```
FText UEnvQueryTest_Distance::GetDescriptionDetails() const
```

Возвращает результат DescribeFloatTestParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает DescribeFloatTestParams()
```

<a id="sym-1160017"></a>

## UEnvQueryTest_Dot::UEnvQueryTest_Dot

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 11 · function

```
UEnvQueryTest_Dot::UEnvQueryTest_Dot(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–23

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в Cost значение EEnvTestCost::Low
14 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
15 Записывает в LineA.DirMode значение EEnvDirection::Rotation
16 Записывает в LineA.Rotation значение UEnvQueryContext_Querier::StaticClass()
17 Записывает в LineB.DirMode значение EEnvDirection::TwoPoints
18 Записывает в LineB.LineFrom значение UEnvQueryContext_Querier::StaticClass()
19 Записывает в LineB.LineTo значение UEnvQueryContext_Item::StaticClass()
21 Записывает в TestMode значение EEnvTestDot::Dot3D
22 Записывает в bAbsoluteValue значение false
```

<a id="sym-1160018"></a>

## UEnvQueryTest_Dot::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 25 · function

```
void UEnvQueryTest_Dot::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 25–119

```
27 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
28 Если (QueryOwner == nullptr)
30   Завершает вызов без значения
33 Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
34 Объявляет — float MinThresholdValue = FloatValueMin.GetValue();
36 Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
37 Объявляет — float MaxThresholdValue = FloatValueMax.GetValue();
40 Объявляет — TArray<FVector> LineADirs;
41 Объявляет — const bool bUpdateLineAPerItem = RequiresPerItemUpdates(LineA.LineFrom, LineA.LineTo, LineA.Rotation, LineA.DirMode == EEnvDirection::Rotation);
42 Если (!bUpdateLineAPerItem)
44   Вызывает GatherLineDirections(LineADirs, QueryInstance, LineA.LineFrom, LineA.LineTo, LineA.Rotation, LineA.DirMode == EEnvDirection::Rotation)
45   Если (LineADirs.Num() == 0)
47     Завершает вызов без значения
51 Объявляет — TArray<FVector> LineBDirs;
52 Объявляет — const bool bUpdateLineBPerItem = RequiresPerItemUpdates(LineB.LineFrom, LineB.LineTo, LineB.Rotation, LineB.DirMode == EEnvDirection::Rotation);
53 Если (!bUpdateLineBPerItem)
55   Вызывает GatherLineDirections(LineBDirs, QueryInstance, LineB.LineFrom, LineB.LineTo, LineB.Rotation, LineB.DirMode == EEnvDirection::Rotation)
56   Если (LineBDirs.Num() == 0)
58     Завершает вызов без значения
63 Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
66   Если (bUpdateLineAPerItem || bUpdateLineBPerItem)
68     Объявляет — const FVector ItemLocation = (LineA.DirMode == EEnvDirection::Rotation && LineB.DirMode == EEnvDirection::Rotation) ? FVector::ZeroVector : GetItemLocation(QueryInstance, It.GetIndex());
69     Объявляет — const FRotator ItemRotation = (LineA.DirMode == EEnvDirection::Rotation || LineB.DirMode == EEnvDirection::Rotation) ? GetItemRotation(QueryInstance, It.GetIndex()) : FRotator::ZeroRotator;
71     Если (bUpdateLineAPerItem)
73       Вызывает LineADirs.Reset()
74       Вызывает GatherLineDirections(LineADirs, QueryInstance, LineA.LineFrom, LineA.LineTo, LineA.Rotation, LineA.DirMode == EEnvDirection::Rotation, ItemLocation, ItemRotation)
77     Если (bUpdateLineBPerItem)
79       Вызывает LineBDirs.Reset()
80       Вызывает GatherLineDirections(LineBDirs, QueryInstance, LineB.LineFrom, LineB.LineTo, LineB.Rotation, LineB.DirMode == EEnvDirection::Rotation, ItemLocation, ItemRotation)
85   Цикл — for (int32 LineAIndex = 0; LineAIndex < LineADirs.Num(); LineAIndex++)
87     Цикл — for (int32 LineBIndex = 0; LineBIndex < LineBDirs.Num(); LineBIndex++)
89       Объявляет — float DotValue = 0.f;
90       Выбор ветви — switch (TestMode)
92         Ветка EEnvTestDot::Dot3D
93           Записывает в DotValue значение static_cast<float>(FVector::DotProduct(LineADirs[LineAIndex], LineBDirs[LineBIndex]))
94           Выходит из ближайшего цикла или switch — break;
96         Ветка EEnvTestDot::Dot2D
97           Записывает в DotValue значение static_cast<float>(LineADirs[LineAIndex].CosineAngle2D(LineBDirs[LineBIndex]))
98           Выходит из ближайшего цикла или switch — break;
100         Ветка default
101           Вызывает UE_LOGF(LogEQS, Error, "Invalid TestMode in EnvQueryTest_Dot in query %ls!", *QueryInstance.QueryName)
102           Выходит из ближайшего цикла или switch — break;
106       Если (FMath::IsNaN(DotValue))
108         Записывает в DotValue значение 0.f
110       Иначе
110         Если (bAbsoluteValue)
112           Записывает в DotValue значение FMath::Abs(DotValue)
115       Вызывает It.SetScore(TestPurpose, FilterType, DotValue, MinThresholdValue, MaxThresholdValue)
```

<a id="sym-1160019"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 121 · function

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,const FVector & ItemLocation,TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo) const
```

AST · строки 121–160

```
124 Объявляет — TArray<FVector> ContextLocationFrom;
125 Если (IsContextPerItem(LineFrom))
127   Вызывает ContextLocationFrom.Add(ItemLocation)
129 Иначе
131   Вызывает QueryInstance.PrepareContext(LineFrom, ContextLocationFrom)
134 Цикл — for (int32 FromIndex = 0; FromIndex < ContextLocationFrom.Num(); FromIndex++)
136   Если (!FAISystem::IsValidLocation(ContextLocationFrom[FromIndex]))
138     Переходит к следующей итерации — continue;
141   Объявляет — TArray<FVector> ContextLocationTo;
142   Если (IsContextPerItem(LineTo))
144     Вызывает ContextLocationTo.Add(ItemLocation)
146   Иначе
148     Вызывает QueryInstance.PrepareContext(LineTo, ContextLocationTo)
151   Цикл — for (int32 ToIndex = 0; ToIndex < ContextLocationTo.Num(); ToIndex++)
153     Если (FAISystem::IsValidLocation(ContextLocationTo[ToIndex]))
155       Объявляет — const FVector Dir = (ContextLocationTo[ToIndex] - ContextLocationFrom[FromIndex]).GetSafeNormal();
156       Вызывает Directions.Add(Dir)
```

<a id="sym-1160020"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 162 · function

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,const FRotator & ItemRotation,TSubclassOf<UEnvQueryContext> LineDirection) const
```

AST · строки 162–179

```
164 Объявляет — TArray<FRotator> ContextRotations;
165 Если (IsContextPerItem(LineDirection))
167   Вызывает ContextRotations.Add(ItemRotation)
169 Иначе
171   Вызывает QueryInstance.PrepareContext(LineDirection, ContextRotations)
174 Цикл — for (int32 RotationIndex = 0; RotationIndex < ContextRotations.Num(); RotationIndex++)
176   Объявляет — const FVector Dir = ContextRotations[RotationIndex].Vector();
177   Вызывает Directions.Add(Dir)
```

<a id="sym-1160021"></a>

## UEnvQueryTest_Dot::GatherLineDirections

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 181 · function

```
void UEnvQueryTest_Dot::GatherLineDirections(TArray<FVector> & Directions,FEnvQueryInstance & QueryInstance,TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo,TSubclassOf<UEnvQueryContext> LineDirection,bool bUseDirectionContext,const FVector & ItemLocation,const FRotator & ItemRotation) const
```

AST · строки 181–193

```
185 Если (bUseDirectionContext)
187   Вызывает GatherLineDirections(Directions, QueryInstance, ItemRotation, LineDirection)
189 Иначе
191   Вызывает GatherLineDirections(Directions, QueryInstance, ItemLocation, LineFrom, LineTo)
```

<a id="sym-1160022"></a>

## UEnvQueryTest_Dot::RequiresPerItemUpdates

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 195 · function

```
bool UEnvQueryTest_Dot::RequiresPerItemUpdates(TSubclassOf<UEnvQueryContext> LineFrom,TSubclassOf<UEnvQueryContext> LineTo,TSubclassOf<UEnvQueryContext> LineDirection,bool bUseDirectionContext) const
```

AST · строки 195–208

```
197 Объявляет — bool bRequirePerItemUpdate = false;
198 Если (bUseDirectionContext)
200   Записывает в bRequirePerItemUpdate значение IsContextPerItem(LineDirection)
202 Иначе
204   Записывает в bRequirePerItemUpdate значение IsContextPerItem(LineFrom) || IsContextPerItem(LineTo)
207 Возвращает bRequirePerItemUpdate
```

<a id="sym-1160023"></a>

## UEnvQueryTest_Dot::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 210 · function

```
FText UEnvQueryTest_Dot::GetDescriptionTitle() const
```

AST · строки 210–229

```
212 Объявляет — FString ModeDesc;
213 Выбор ветви — switch (TestMode)
215   Ветка EEnvTestDot::Dot3D
216     Записывает в ModeDesc значение TEXT("")
217     Выходит из ближайшего цикла или switch — break;
219   Ветка EEnvTestDot::Dot2D
220     Записывает в ModeDesc значение TEXT(" 2D")
221     Выходит из ближайшего цикла или switch — break;
223   Ветка default
224     Выходит из ближайшего цикла или switch — break;
227 Возвращает FText::FromString(FString::Printf(TEXT("%s%s%s: %s and %s"), bAbsoluteValue ? TEXT("Absolute ") : TEXT(""), *Super::GetDescriptionTitle().ToString(), *ModeDesc, *LineA.ToText().ToString(), *LineB.ToText().ToString()))
```

<a id="sym-1160024"></a>

## UEnvQueryTest_Dot::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Dot.cpp, строка 231 · function

```
FText UEnvQueryTest_Dot::GetDescriptionDetails() const
```

Возвращает результат DescribeFloatTestParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 231–234

```
233 Возвращает DescribeFloatTestParams()
```

<a id="sym-1160025"></a>

## UEnvQueryTest_GameplayTags::UEnvQueryTest_GameplayTags

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 13 · function

```
UEnvQueryTest_GameplayTags::UEnvQueryTest_GameplayTags(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–25

```
13 Инициализирует — : Super(ObjectInitializer)
16 Записывает в Cost значение EEnvTestCost::Low
17 Вызывает SetWorkOnFloatValues(false)
18 Записывает в bUpdatedToUseQuery значение false
22 Записывает в ValidItemType значение UEnvQueryItemType_ActorBase::StaticClass()
24 Записывает в bRejectIncompatibleItems значение false
```

<a id="sym-1160026"></a>

## UEnvQueryTest_GameplayTags::PreSave

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 27 · function

```
void UEnvQueryTest_GameplayTags::PreSave(FObjectPreSaveContext ObjectSaveContext)
```

AST · строки 27–35

```
32 Записывает в bUpdatedToUseQuery значение true
34 Вызывает Super::PreSave(ObjectSaveContext)
```

<a id="sym-1160027"></a>

## UEnvQueryTest_GameplayTags::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 37 · function

```
void UEnvQueryTest_GameplayTags::PostLoad()
```

AST · строки 37–72

```
39 Если (!bUpdatedToUseQuery)
41   Записывает в bUpdatedToUseQuery значение true
45   Если (TagQueryToMatch.IsEmpty())
47     Объявляет — FGameplayTagQueryExpression TagExpression;
48     Выбор ветви — switch (TagsToMatch)
50       Ветка EGameplayContainerMatchType::All
51         Вызывает TagExpression.AllTagsMatch()
52         Выходит из ближайшего цикла или switch — break;
54       Ветка EGameplayContainerMatchType::Any
55         Вызывает TagExpression.AnyTagsMatch()
56         Выходит из ближайшего цикла или switch — break;
58       Ветка default
59         Вызывает check(false)
60         Выходит из ближайшего цикла или switch — break;
63     Вызывает TagExpression.AddTags(GameplayTags)
64     Записывает в TagQueryToMatch значение FGameplayTagQuery::BuildQuery(TagExpression)
67     Вызывает GameplayTags.Reset()
71 Вызывает Super::PostLoad()
```

<a id="sym-1160028"></a>

## UEnvQueryTest_GameplayTags::SatisfiesTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 74 · function

```
bool UEnvQueryTest_GameplayTags::SatisfiesTest(const IGameplayTagAssetInterface * ItemGameplayTagAssetInterface) const
```

AST · строки 74–86

```
80 Вызывает check(ItemGameplayTagAssetInterface != nullptr)
82 Объявляет — FGameplayTagContainer OwnedGameplayTags;
83 Вызывает ItemGameplayTagAssetInterface->GetOwnedGameplayTags(OwnedGameplayTags)
85 Возвращает OwnedGameplayTags.MatchesQuery(TagQueryToMatch)
```

<a id="sym-1160029"></a>

## UEnvQueryTest_GameplayTags::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 88 · function

```
void UEnvQueryTest_GameplayTags::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 88–125

```
90 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
91 Если (QueryOwner == nullptr)
93   Завершает вызов без значения
96 Вызывает BoolValue.BindData(QueryOwner, QueryInstance.QueryID)
97 Объявляет — bool bWantsValid = BoolValue.GetValue();
100 Объявляет — const EEnvItemStatus::Type IncompatibleStatus = bRejectIncompatibleItems ? EEnvItemStatus::Failed : EEnvItemStatus::Passed;
103 Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
105   Объявляет — const AActor* ItemActor = GetItemActor(QueryInstance, It.GetIndex());
106   Объявляет — const IGameplayTagAssetInterface* GameplayTagAssetInterface = Cast<const IGameplayTagAssetInterface>(ItemActor);
107   Если (bSearchComponentsForTags && GameplayTagAssetInterface == nullptr)
109     Записывает в GameplayTagAssetInterface значение ItemActor->FindComponentByInterface<const IGameplayTagAssetInterface>()
112   Если (GameplayTagAssetInterface)
114     Объявляет — bool bSatisfiesTest = SatisfiesTest(GameplayTagAssetInterface);
118     Вызывает It.SetScore(TestPurpose, FilterType, bSatisfiesTest, bWantsValid)
120   Иначе
122     Вызывает It.ForceItemState(IncompatibleStatus)
```

<a id="sym-1160030"></a>

## UEnvQueryTest_GameplayTags::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 127 · function

```
FText UEnvQueryTest_GameplayTags::GetDescriptionDetails() const
```

AST · строки 127–130

```
129 Возвращает FText::FromString(TagQueryToMatch.GetDescription())
```

<a id="sym-1160031"></a>

## UEnvQueryTest_GameplayTags::SetTagQueryToMatch

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_GameplayTags.cpp, строка 132 · function

```
void UEnvQueryTest_GameplayTags::SetTagQueryToMatch(FGameplayTagQuery & GameplayTagQuery)
```

Выполняет присваивание TagQueryToMatch из GameplayTagQuery. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в TagQueryToMatch значение GameplayTagQuery
```

<a id="sym-1160032"></a>

## UEnvQueryTest_Overlap::UEnvQueryTest_Overlap

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 15 · function

```
UEnvQueryTest_Overlap::UEnvQueryTest_Overlap(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–20

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в Cost значение EEnvTestCost::High
18 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
19 Вызывает SetWorkOnFloatValues(false)
```

<a id="sym-1160033"></a>

## UEnvQueryTest_Overlap::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 22 · function

```
void UEnvQueryTest_Overlap::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST с фрагментами · строки 22–73

```
24 Объявляет — UObject* DataOwner = QueryInstance.Owner.Get();
25 Вызывает BoolValue.BindData(DataOwner, QueryInstance.QueryID)
27 Объявляет — bool bWantsHit = BoolValue.GetValue();
29 Объявляет — FCollisionQueryParams OverlapParams(SCENE_QUERY_STAT(EnvQueryOverlap), OverlapData.bOverlapComplex);
31 Объявляет — const ECollisionChannel OverlapCollisionChannel = OverlapData.OverlapChannel;
32 Объявляет — const FVector TraceExtent(OverlapData.ExtentX, OverlapData.ExtentY, OverlapData.ExtentZ);
34 Объявляет — FCollisionShape CollisionShape;
35 Выбор ветви — switch (OverlapData.OverlapShape)
37   Ветка EEnvOverlapShape::Box
38     Записывает в CollisionShape значение FCollisionShape::MakeBox(TraceExtent)
39     Выходит из ближайшего цикла или switch — break;
41   Ветка EEnvOverlapShape::Sphere
42     Записывает в CollisionShape значение FCollisionShape::MakeSphere(FloatCastChecked<float>(TraceExtent.X, UE::LWC::DefaultFloatPrecision))
43     Выходит из ближайшего цикла или switch — break;
45   Ветка EEnvOverlapShape::Capsule
46     Записывает в CollisionShape значение FCollisionShape::MakeCapsule(FloatCastChecked<float>(TraceExtent.X, UE::LWC::DefaultFloatPrecision), FloatCastChecked<float>(TraceExtent.Z, UE::LWC::DefaultFloatPrecision))
47     Выходит из ближайшего цикла или switch — break;
49   Ветка default
50     Завершает вызов без значения
53 Операция — typedef bool(UEnvQueryTest_Overlap::*FRunOverlapSignature)(const FVector&, const FCollisionShape&, const TArray<AActor*>&, UWorld*, enum ECollisionChannel, const FCollisionQueryParams&) const;
54 Объявляет — FRunOverlapSignature OverlapFunc = (OverlapData.bOnlyBlockingHits ? (FRunOverlapSignature)&UEnvQueryTest_Overlap::RunOverlapBlocking : (FRunOverlapSignature)&UEnvQueryTest_Overlap::RunOverlap);
56 Объявляет — TArray<AActor*> IgnoredActors;
57 Если (OverlapData.bSkipOverlapQuerier)
59   Вызывает QueryInstance.PrepareContext(UEnvQueryContext_Querier::StaticClass(), IgnoredActors)
62 Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
64   Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
65   Объявляет — AActor* ItemActor = GetItemActor(QueryInstance, It.GetIndex());
66   Вызывает IgnoredActors.Push(ItemActor)
68   Объявляет — const bool bHit = (this->*OverlapFunc)(ItemLocation + OverlapData.ShapeOffset, CollisionShape, IgnoredActors, QueryInstance.World, OverlapCollisionChannel, OverlapParams);
69   Вызывает It.SetScore(TestPurpose, FilterType, bHit, bWantsHit)
71   Вызывает IgnoredActors.Pop(EAllowShrinking::No)
```

<a id="sym-1160034"></a>

## UEnvQueryTest_Overlap::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 76 · function

```
FText UEnvQueryTest_Overlap::GetDescriptionTitle() const
```

AST · строки 76–83

```
78 Объявляет — UEnum* ShapeEnum = StaticEnum<EEnvOverlapShape::Type>();
79 Объявляет — FString ShapeDesc = ShapeEnum->GetDisplayNameTextByValue(OverlapData.OverlapShape).ToString();
81 Возвращает FText::FromString(FString::Printf(TEXT("%s: %s"), *Super::GetDescriptionTitle().ToString(), *ShapeDesc))
```

<a id="sym-1160035"></a>

## UEnvQueryTest_Overlap::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 85 · function

```
FText UEnvQueryTest_Overlap::GetDescriptionDetails() const
```

AST · строки 85–114

```
87 Объявляет — UEnum* ShapeEnum = StaticEnum<EEnvOverlapShape::Type>();
88 Объявляет — FString ShapeDesc = ShapeEnum->GetDisplayNameTextByValue(OverlapData.OverlapShape).ToString();
90 Объявляет — UEnum* ChannelEnum = StaticEnum<ECollisionChannel>();
91 Объявляет — FString ChannelDesc = ChannelEnum->GetDisplayNameTextByValue(OverlapData.OverlapChannel).ToString();
93 Объявляет — FString SizeDesc;
94 Выбор ветви — switch (OverlapData.OverlapShape)
96   Ветка EEnvOverlapShape::Box
97     Записывает в SizeDesc значение FString::Printf(TEXT("X = %f, Y = %f, Z = %f"), OverlapData.ExtentX, OverlapData.ExtentY, OverlapData.ExtentZ)
98     Выходит из ближайшего цикла или switch — break;
100   Ветка EEnvOverlapShape::Sphere
101     Записывает в SizeDesc значение FString::Printf(TEXT("Radius = %f"), OverlapData.ExtentX)
102     Выходит из ближайшего цикла или switch — break;
104   Ветка EEnvOverlapShape::Capsule
105     Записывает в SizeDesc значение FString::Printf(TEXT("Width = %f, Height = %f"), OverlapData.ExtentX, OverlapData.ExtentZ)
106     Выходит из ближайшего цикла или switch — break;
108   Ветка default
109     Записывает в SizeDesc значение FString("Invalid.")
110     Выходит из ближайшего цикла или switch — break;
113 Возвращает FText::FromString(FString::Printf(TEXT("Using a %s where %s in channel: %s"), *ShapeDesc, *SizeDesc, *ChannelDesc))
```

<a id="sym-1160036"></a>

## UEnvQueryTest_Overlap::RunOverlap

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 116 · function

```
bool UEnvQueryTest_Overlap::RunOverlap(const FVector & ItemPos,const FCollisionShape & CollisionShape,const TArray<AActor * > & IgnoredActors,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params) const
```

AST · строки 116–123

```
118 Объявляет — FCollisionQueryParams OverlapParams(Params);
119 Вызывает OverlapParams.AddIgnoredActors(IgnoredActors)
121 Объявляет — const bool bHit = World->OverlapAnyTestByChannel(ItemPos, FQuat::Identity, Channel, CollisionShape, OverlapParams);
122 Возвращает bHit
```

<a id="sym-1160037"></a>

## UEnvQueryTest_Overlap::RunOverlapBlocking

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Overlap.cpp, строка 125 · function

```
bool UEnvQueryTest_Overlap::RunOverlapBlocking(const FVector & ItemPos,const FCollisionShape & CollisionShape,const TArray<AActor * > & IgnoredActors,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params) const
```

AST · строки 125–132

```
127 Объявляет — FCollisionQueryParams OverlapParams(Params);
128 Вызывает OverlapParams.AddIgnoredActors(IgnoredActors)
130 Объявляет — const bool bHit = World->OverlapBlockingTestByChannel(ItemPos, FQuat::Identity, Channel, CollisionShape, OverlapParams);
131 Возвращает bHit
```

<a id="sym-1160038"></a>

## UEnvQueryTest_Pathfinding::UEnvQueryTest_Pathfinding

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 16 · function

```
UEnvQueryTest_Pathfinding::UEnvQueryTest_Pathfinding(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–28

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в Context значение UEnvQueryContext_Querier::StaticClass()
19 Записывает в Cost значение EEnvTestCost::High
20 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
21 Записывает в TestMode значение EEnvTestPathfinding::PathExist
22 Записывает в PathFromContext.DefaultValue значение true
23 Записывает в SkipUnreachable.DefaultValue значение true
24 Записывает в FloatValueMin.DefaultValue значение 1000.0f
25 Записывает в FloatValueMax.DefaultValue значение 1000.0f
27 Вызывает SetWorkOnFloatValues(TestMode != EEnvTestPathfinding::PathExist)
```

<a id="sym-1160039"></a>

## UEnvQueryTest_Pathfinding::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 30 · function

```
void UEnvQueryTest_Pathfinding::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 30–119

```
32 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
33 Вызывает BoolValue.BindData(QueryOwner, QueryInstance.QueryID)
34 Вызывает PathFromContext.BindData(QueryOwner, QueryInstance.QueryID)
35 Вызывает SkipUnreachable.BindData(QueryOwner, QueryInstance.QueryID)
36 Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
37 Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
39 Объявляет — bool bWantsPath = BoolValue.GetValue();
40 Объявляет — bool bPathToItem = PathFromContext.GetValue();
41 Объявляет — bool bDiscardFailed = SkipUnreachable.GetValue();
42 Объявляет — float MinThresholdValue = FloatValueMin.GetValue();
43 Объявляет — float MaxThresholdValue = FloatValueMax.GetValue();
45 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(QueryInstance.World);
46 Если (NavSys == nullptr || QueryOwner == nullptr)
48   Завершает вызов без значения
51 Объявляет — const ANavigationData* NavData = FEQSHelpers::FindNavigationDataForQuery(QueryInstance, NavDataOverrideContext);
52 Если (NavData == nullptr)
54   Завершает вызов без значения
57 Объявляет — TArray<FVector> ContextLocations;
58 Если (!QueryInstance.PrepareContext(Context, ContextLocations))
60   Завершает вызов без значения
63 Объявляет — EPathFindingMode::Type PFMode(EPathFindingMode::Regular);
64 Объявляет — FSharedConstNavQueryFilter NavFilter = UNavigationQueryFilter::GetQueryFilter(*NavData, QueryOwner, GetNavFilterClass(QueryInstance));
66 Если (GetWorkOnFloatValues())
68   Объявляет — FFindPathSignature FindPathFunc;
69   Вызывает FindPathFunc.BindUObject(this, TestMode == EEnvTestPathfinding::PathLength ? (bPathToItem ? &UEnvQueryTest_Pathfinding::FindPathLengthTo : &UEnvQueryTest_Pathfinding::FindPathLengthFrom) : (bPathToItem ? &UEnvQueryTest_Pathfinding::FindPathCostTo : &UEnvQueryTest_Pathfinding::FindPathCostFrom) )
73   Вызывает NavData->BeginBatchQuery()
74   Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
76     Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
77     Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
79       Объявляет — const float PathValue = FindPathFunc.Execute(ItemLocation, ContextLocations[ContextIndex], PFMode, *NavData, *NavSys, NavFilter, QueryOwner);
80       Вызывает It.SetScore(TestPurpose, FilterType, PathValue, MinThresholdValue, MaxThresholdValue)
82       Если (bDiscardFailed && PathValue >= BIG_NUMBER)
84         Вызывает It.ForceItemState(EEnvItemStatus::Failed)
88   Вызывает NavData->FinishBatchQuery()
90 Иначе
92   Вызывает NavData->BeginBatchQuery()
93   Если (bPathToItem)
95     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
97       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
98       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
100         Объявляет — const bool bFoundPath = TestPathTo(ItemLocation, ContextLocations[ContextIndex], PFMode, *NavData, *NavSys, NavFilter, QueryOwner);
101         Вызывает It.SetScore(TestPurpose, FilterType, bFoundPath, bWantsPath)
105   Иначе
107     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
109       Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
110       Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
112         Объявляет — const bool bFoundPath = TestPathFrom(ItemLocation, ContextLocations[ContextIndex], PFMode, *NavData, *NavSys, NavFilter, QueryOwner);
113         Вызывает It.SetScore(TestPurpose, FilterType, bFoundPath, bWantsPath)
117   Вызывает NavData->FinishBatchQuery()
```

<a id="sym-1160040"></a>

## UEnvQueryTest_Pathfinding::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 121 · function

```
FText UEnvQueryTest_Pathfinding::GetDescriptionTitle() const
```

AST · строки 121–130

```
123 Объявляет — FString ModeDesc[] = { TEXT("PathExist"), TEXT("PathCost"), TEXT("PathLength") };
125 Объявляет — FString DirectionDesc = PathFromContext.IsDynamic() ? FString::Printf(TEXT("%s, direction: %s"), *UEnvQueryTypes::DescribeContext(Context).ToString(), *PathFromContext.ToString()) : FString::Printf(TEXT("%s %s"), PathFromContext.DefaultValue ? TEXT("from") : TEXT("to"), *UEnvQueryTypes::DescribeContext(Context).ToString());
129 Возвращает FText::FromString(FString::Printf(TEXT("%s: %s"), *ModeDesc[TestMode], *DirectionDesc))
```

<a id="sym-1160041"></a>

## UEnvQueryTest_Pathfinding::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 132 · function

```
FText UEnvQueryTest_Pathfinding::GetDescriptionDetails() const
```

AST · строки 132–156

```
135 Объявляет — FText DiscardOrScoreDesc = (TestPurpose == EEnvTestPurpose::Score) ? LOCTEXT("ScoreUnreachable", "score unreachable as 0") : LOCTEXT("DiscardUnreachable", "discard unreachable");
139 Объявляет — FText Desc2;
140 Если (SkipUnreachable.IsDynamic())
142   Записывает в Desc2 значение FText::Format(FText::FromString("{0}: {1}"), DiscardOrScoreDesc, FText::FromString(SkipUnreachable.ToString()))
144 Иначе
144   Если (SkipUnreachable.DefaultValue)
146     Записывает в Desc2 значение MoveTemp(DiscardOrScoreDesc)
149 Объявляет — FText TestParamDesc = GetWorkOnFloatValues() ? DescribeFloatTestParams() : DescribeBoolTestParams("existing path");
150 Если (!Desc2.IsEmpty())
152   Возвращает FText::Format(FText::FromString("{0}\n{1}"), Desc2, TestParamDesc)
155 Возвращает TestParamDesc
```

<a id="sym-1160042"></a>

## UEnvQueryTest_Pathfinding::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 159 · function

```
void UEnvQueryTest_Pathfinding::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 159–166

```
161 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
162 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UEnvQueryTest_Pathfinding,TestMode))
164   Вызывает SetWorkOnFloatValues(TestMode != EEnvTestPathfinding::PathExist)
```

<a id="sym-1160043"></a>

## UEnvQueryTest_Pathfinding::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 169 · function

```
void UEnvQueryTest_Pathfinding::PostLoad()
```

AST · строки 169–174

```
171 Вызывает Super::PostLoad()
173 Вызывает SetWorkOnFloatValues(TestMode != EEnvTestPathfinding::PathExist)
```

<a id="sym-1160044"></a>

## UEnvQueryTest_Pathfinding::TestPathFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 176 · function

```
bool UEnvQueryTest_Pathfinding::TestPathFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 176–183

```
178 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ItemPos, ContextPos, NavFilter);
179 Вызывает Query.SetAllowPartialPaths(false)
181 Объявляет — const bool bPathExists = NavSys.TestPathSync(Query, Mode);
182 Возвращает bPathExists
```

<a id="sym-1160045"></a>

## UEnvQueryTest_Pathfinding::TestPathTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 185 · function

```
bool UEnvQueryTest_Pathfinding::TestPathTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 185–192

```
187 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ContextPos, ItemPos, NavFilter);
188 Вызывает Query.SetAllowPartialPaths(false)
190 Объявляет — const bool bPathExists = NavSys.TestPathSync(Query, Mode);
191 Возвращает bPathExists
```

<a id="sym-1160046"></a>

## UEnvQueryTest_Pathfinding::FindPathCostFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 194 · function

```
float UEnvQueryTest_Pathfinding::FindPathCostFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 194–202

```
196 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ItemPos, ContextPos, NavFilter);
197 Вызывает Query.SetAllowPartialPaths(false)
199 Объявляет — FPathFindingResult Result = NavSys.FindPathSync(Query, Mode);
201 Возвращает (Result.IsSuccessful()) ? static_cast<float>(Result.Path->GetCost()) : BIG_NUMBER
```

<a id="sym-1160047"></a>

## UEnvQueryTest_Pathfinding::FindPathCostTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 204 · function

```
float UEnvQueryTest_Pathfinding::FindPathCostTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 204–212

```
206 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ContextPos, ItemPos, NavFilter);
207 Вызывает Query.SetAllowPartialPaths(false)
209 Объявляет — FPathFindingResult Result = NavSys.FindPathSync(Query, Mode);
211 Возвращает (Result.IsSuccessful()) ? static_cast<float>(Result.Path->GetCost()) : BIG_NUMBER
```

<a id="sym-1160048"></a>

## UEnvQueryTest_Pathfinding::FindPathLengthFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 214 · function

```
float UEnvQueryTest_Pathfinding::FindPathLengthFrom(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 214–222

```
216 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ItemPos, ContextPos, NavFilter);
217 Вызывает Query.SetAllowPartialPaths(false)
219 Объявляет — FPathFindingResult Result = NavSys.FindPathSync(Query, Mode);
221 Возвращает (Result.IsSuccessful()) ? static_cast<float>(Result.Path->GetLength()) : BIG_NUMBER
```

<a id="sym-1160049"></a>

## UEnvQueryTest_Pathfinding::FindPathLengthTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 224 · function

```
float UEnvQueryTest_Pathfinding::FindPathLengthTo(const FVector & ItemPos,const FVector & ContextPos,EPathFindingMode::Type Mode,const ANavigationData & NavData,UNavigationSystemV1 & NavSys,FSharedConstNavQueryFilter NavFilter,const UObject * PathOwner) const
```

AST · строки 224–232

```
226 Объявляет — FPathFindingQuery Query(PathOwner, NavData, ContextPos, ItemPos, NavFilter);
227 Вызывает Query.SetAllowPartialPaths(false)
229 Объявляет — FPathFindingResult Result = NavSys.FindPathSync(Query, Mode);
231 Возвращает (Result.IsSuccessful()) ? static_cast<float>(Result.Path->GetLength()) : BIG_NUMBER
```

<a id="sym-1160050"></a>

## UEnvQueryTest_Pathfinding::FindNavigationData

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 235 · function

```
ANavigationData * UEnvQueryTest_Pathfinding::FindNavigationData(UNavigationSystemV1 & NavSys,UObject * Owner) const
```

AST · строки 235–244

```
237 Объявляет — INavAgentInterface* NavAgent = Cast<INavAgentInterface>(Owner);
238 Если (NavAgent)
240   Возвращает NavSys.GetNavDataForProps(NavAgent->GetNavAgentPropertiesRef(), NavAgent->GetNavAgentLocation())
243 Возвращает NavSys.GetDefaultNavDataInstance(FNavigationSystem::DontCreate)
```

<a id="sym-1160051"></a>

## UEnvQueryTest_Pathfinding::GetNavFilterClass

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Pathfinding.cpp, строка 246 · function

```
TSubclassOf<UNavigationQueryFilter> UEnvQueryTest_Pathfinding::GetNavFilterClass(FEnvQueryInstance & QueryInstance) const
```

AST · строки 246–249

```
248 Возвращает FilterClass
```

<a id="sym-1160052"></a>

## UEnvQueryTest_PathfindingBatch::UEnvQueryTest_PathfindingBatch

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 14 · function

```
UEnvQueryTest_PathfindingBatch::UEnvQueryTest_PathfindingBatch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в ScanRangeMultiplier.DefaultValue значение 1.5f
```

<a id="sym-1160053"></a>

## NodePoolHelpers::HasPath

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 22 · function

```
bool NodePoolHelpers::HasPath(const FRecastDebugPathfindingData & NodePool,const FNavigationProjectionWork & TestPt)
```

AST · строки 22–27

```
24 Объявляет — FRecastDebugPathfindingNode SearchKey(TestPt.OutLocation.NodeRef);
25 Объявляет — const FRecastDebugPathfindingNode* MyNode = NodePool.Nodes.Find(SearchKey);
26 Возвращает MyNode != nullptr
```

<a id="sym-1160054"></a>

## NodePoolHelpers::GetPathLength

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 29 · function

```
float NodePoolHelpers::GetPathLength(const FRecastDebugPathfindingData & NodePool,const FNavigationProjectionWork & TestPt,const dtQueryFilter * Filter)
```

AST · строки 29–41

```
31 Объявляет — FRecastDebugPathfindingNode SearchKey(TestPt.OutLocation.NodeRef);
32 Объявляет — const FRecastDebugPathfindingNode* MyNode = NodePool.Nodes.Find(SearchKey);
33 Если (MyNode)
35   Объявляет — const FVector::FReal LastSegmentLength = FVector::Dist(MyNode->NodePos, TestPt.OutLocation.Location);
37   Возвращает static_cast<float>(MyNode->Length + LastSegmentLength)
40 Возвращает BIG_NUMBER
```

<a id="sym-1160055"></a>

## NodePoolHelpers::GetPathCost

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 43 · function

```
float NodePoolHelpers::GetPathCost(const FRecastDebugPathfindingData & NodePool,const FNavigationProjectionWork & TestPt,const dtQueryFilter * Filter)
```

AST · строки 43–54

```
45 Объявляет — FRecastDebugPathfindingNode SearchKey(TestPt.OutLocation.NodeRef);
46 Объявляет — const FRecastDebugPathfindingNode* MyNode = NodePool.Nodes.Find(SearchKey);
47 Если (MyNode)
50   Возвращает static_cast<float>(MyNode->TotalCost)
53 Возвращает BIG_NUMBER
```

<a id="sym-1160056"></a>

## UEnvQueryTest_PathfindingBatch::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 59 · function

```
void UEnvQueryTest_PathfindingBatch::RunTest(FEnvQueryInstance & QueryInstance) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_RECAST
```

AST · строки 59–179

```
61 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
62 Вызывает BoolValue.BindData(QueryOwner, QueryInstance.QueryID)
63 Вызывает PathFromContext.BindData(QueryOwner, QueryInstance.QueryID)
64 Вызывает SkipUnreachable.BindData(QueryOwner, QueryInstance.QueryID)
65 Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
66 Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
67 Вызывает ScanRangeMultiplier.BindData(QueryOwner, QueryInstance.QueryID)
69 Объявляет — bool bWantsPath = BoolValue.GetValue();
70 Объявляет — bool bPathToItem = PathFromContext.GetValue();
71 Объявляет — bool bDiscardFailed = SkipUnreachable.GetValue();
72 Объявляет — float MinThresholdValue = FloatValueMin.GetValue();
73 Объявляет — float MaxThresholdValue = FloatValueMax.GetValue();
74 Объявляет — float RangeMultiplierValue = ScanRangeMultiplier.GetValue();
76 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(QueryInstance.World);
77 Если (NavSys == nullptr || QueryOwner == nullptr)
79   Завершает вызов без значения
82 Объявляет — const ANavigationData* NavData = FEQSHelpers::FindNavigationDataForQuery(QueryInstance, NavDataOverrideContext);
83 Объявляет — const ARecastNavMesh* NavMeshData = Cast<ARecastNavMesh>(NavData);
84 Если (NavMeshData == nullptr)
86   Завершает вызов без значения
89 Объявляет — TArray<FVector> ContextLocations;
90 Если (!QueryInstance.PrepareContext(Context, ContextLocations))
92   Завершает вызов без значения
95 Объявляет — TArray<FNavigationProjectionWork> TestPoints;
96 Объявляет — TArray<FVector::FReal> CollectDistanceSq;
97 Вызывает CollectDistanceSq.Init(0.0f, ContextLocations.Num())
99 Объявляет — TSubclassOf<UNavigationQueryFilter> NavFilterToUse = GetNavFilterClass(QueryInstance);
101 Объявляет — FSharedNavQueryFilter NavigationFilterCopy = NavFilterToUse ? UNavigationQueryFilter::GetQueryFilter(*NavMeshData, QueryOwner, NavFilterToUse)->GetCopy() : NavMeshData->GetDefaultQueryFilter()->GetCopy();
105 Вызывает NavigationFilterCopy->SetBacktrackingEnabled(!bPathToItem)
106 Объявляет — const dtQueryFilter* NavQueryFilter = ((const FRecastQueryFilter*)NavigationFilterCopy->GetImplementation())->GetAsDetourQueryFilter();
112 Цикл — for (int32 ItemIdx = 0; ItemIdx < QueryInstance.Items.Num(); ItemIdx++)
114   Если (QueryInstance.Items[ItemIdx].IsValid())
116     Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, ItemIdx);
117     Вызывает TestPoints.Add(FNavigationProjectionWork(ItemLocation))
119     Цикл — for (int32 ContextIdx = 0; ContextIdx < ContextLocations.Num(); ContextIdx++)
121       Объявляет — const FVector::FReal TestDistanceSq = FVector::DistSquared(ItemLocation, ContextLocations[ContextIdx]);
122       Записывает в CollectDistanceSq[ContextIdx] значение FMath::Max(CollectDistanceSq[ContextIdx], TestDistanceSq)
127 Вызывает NavMeshData->BatchProjectPoints(TestPoints, NavMeshData->GetDefaultQueryExtent(), NavigationFilterCopy)
130 Объявляет — TArray<FRecastDebugPathfindingData> NodePoolData;
131 Вызывает NodePoolData.SetNum(ContextLocations.Num())
136 Объявляет — TArray<NavNodeRef> Polys;
137 Цикл — for (int32 ContextIdx = 0; ContextIdx < ContextLocations.Num(); ContextIdx++)
139   Объявляет — const FVector::FReal MaxPathDistance = FMath::Sqrt(CollectDistanceSq[ContextIdx]) * RangeMultiplierValue;
141   Вызывает Polys.Reset()
142   Записывает в NodePoolData[ContextIdx].Flags значение ERecastDebugPathfindingFlags::PathLength
144   Вызывает NavMeshData->GetPolysWithinPathingDistance(ContextLocations[ContextIdx], MaxPathDistance, Polys, NavigationFilterCopy, nullptr, &NodePoolData[ContextIdx])
148 Объявляет — int32 ProjectedItemIdx = 0;
149 Если (GetWorkOnFloatValues())
151   Объявляет — NodePoolHelpers::PathParamFunc Func[] = { nullptr, NodePoolHelpers::GetPathCost, NodePoolHelpers::GetPathLength };
152   Объявляет — FEnvQueryInstance::ItemIterator It(this, QueryInstance);
153   Цикл — for (It.IgnoreTimeLimit(); It; ++It, ProjectedItemIdx++)
155     Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
157       Объявляет — const float PathValue = Func[TestMode](NodePoolData[ContextIndex], TestPoints[ProjectedItemIdx], NavQueryFilter);
158       Вызывает It.SetScore(TestPurpose, FilterType, PathValue, MinThresholdValue, MaxThresholdValue)
160       Если (bDiscardFailed && PathValue >= BIG_NUMBER)
162         Вызывает It.ForceItemState(EEnvItemStatus::Failed)
167 Иначе
169   Объявляет — FEnvQueryInstance::ItemIterator It(this, QueryInstance);
170   Цикл — for (It.IgnoreTimeLimit(); It; ++It, ProjectedItemIdx++)
172     Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
174       Объявляет — const bool bFoundPath = NodePoolHelpers::HasPath(NodePoolData[ContextIndex], TestPoints[ProjectedItemIdx]);
175       Вызывает It.SetScore(TestPurpose, FilterType, bFoundPath, bWantsPath)
```

<a id="sym-1160057"></a>

## UEnvQueryTest_PathfindingBatch::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 183 · function

```
void UEnvQueryTest_PathfindingBatch::RunTest(FEnvQueryInstance & QueryInstance) const
```

Внешние ветви препроцессора по исходному тексту

```
#if WITH_RECAST → #else
```

AST · строки 183–186

```
184 Пустое тело функции.
```

<a id="sym-1160058"></a>

## UEnvQueryTest_PathfindingBatch::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_PathfindingBatch.cpp, строка 190 · function

```
FText UEnvQueryTest_PathfindingBatch::GetDescriptionTitle() const
```

AST · строки 190–193

```
192 Возвращает FText::Format(LOCTEXT("PathfindingBatch","{0} [batch]"), Super::GetDescriptionTitle())
```

<a id="sym-1160059"></a>

## UEnvQueryTest_Project::UEnvQueryTest_Project

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Project.cpp, строка 13 · function

```
UEnvQueryTest_Project::UEnvQueryTest_Project(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–23

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в Cost значение EEnvTestCost::Medium
16 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
17 Вызывает SetWorkOnFloatValues(false)
19 Записывает в ProjectionData.TraceMode значение EEnvQueryTrace::Navigation
20 Записывает в ProjectionData.bCanProjectDown значение true
21 Записывает в ProjectionData.bCanDisableTrace значение false
22 Записывает в ProjectionData.ExtentX значение 0.0f
```

<a id="sym-1160060"></a>

## UEnvQueryTest_Project::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Project.cpp, строка 25 · function

```
void UEnvQueryTest_Project::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 25–123

```
27 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
28 Если (QueryOwner == nullptr)
30   Завершает вызов без значения
33 Вызывает BoolValue.BindData(QueryOwner, QueryInstance.QueryID)
34 Объявляет — bool bWantsProjected = BoolValue.GetValue();
39 Объявляет — UEnvQueryItemType_Point* ItemTypeCDO = QueryInstance.ItemType && QueryInstance.ItemType->IsChildOf(UEnvQueryItemType_Point::StaticClass()) ? QueryInstance.ItemType->GetDefaultObject<UEnvQueryItemType_Point>() : nullptr;
42 Если (ProjectionData.TraceMode == EEnvQueryTrace::Navigation)
44   Объявляет — const ANavigationData* NavData = FEQSHelpers::FindNavigationDataForQuery(QueryInstance);
45   Если (NavData)
47     Объявляет — FSharedConstNavQueryFilter NavigationFilter = UNavigationQueryFilter::GetQueryFilter(*NavData, QueryOwner, ProjectionData.NavigationFilter);
48     Объявляет — TArray<FNavigationProjectionWork> Workload;
49     Вызывает Workload.Reserve(QueryInstance.Items.Num())
51     Объявляет — const FVector VerticalOffset = (ProjectionData.ProjectDown == ProjectionData.ProjectUp) ? FVector::ZeroVector : FVector(0, 0, (ProjectionData.ProjectUp - ProjectionData.ProjectDown) / 2);
54     Цикл — for (int32 Idx = 0; Idx < QueryInstance.Items.Num(); Idx++)
56       Если (QueryInstance.Items[Idx].IsValid())
58         Объявляет — const FVector& ItemLocation = GetItemLocation(QueryInstance, Idx);
59         Вызывает Workload.Add(FNavigationProjectionWork(ItemLocation + VerticalOffset))
63     Объявляет — const FVector ProjectionExtent(ProjectionData.ExtentX, ProjectionData.ExtentX, (ProjectionData.ProjectDown + ProjectionData.ProjectUp) / 2);
64     Вызывает NavData->BatchProjectPoints(Workload, ProjectionExtent, NavigationFilter)
66     Объявляет — int32 Idx = 0;
67     Если (ProjectionData.PostProjectionVerticalOffset == 0.f)
69       Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It, Idx++)
71         Объявляет — const bool bProjected = Workload[Idx].bResult;
72         Если (bProjected && ItemTypeCDO)
74           Вызывает ItemTypeCDO->SetItemNavLocation(It.GetItemData(), Workload[Idx].OutLocation)
76         Вызывает It.SetScore(TestPurpose, FilterType, bProjected, bWantsProjected)
79     Иначе
81       Объявляет — const FVector PostProjectionVerticalOffset(0.f, 0.f, ProjectionData.PostProjectionVerticalOffset);
82       Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It, Idx++)
84         Объявляет — const bool bProjected = Workload[Idx].bResult;
85         Если (bProjected && ItemTypeCDO)
87           Вызывает ItemTypeCDO->SetItemNavLocation(It.GetItemData(), FNavLocation(Workload[Idx].OutLocation.Location + PostProjectionVerticalOffset, Workload[Idx].OutLocation.NodeRef))
89         Вызывает It.SetScore(TestPurpose, FilterType, bProjected, bWantsProjected)
94 Иначе
94   Если (ProjectionData.TraceMode == EEnvQueryTrace::GeometryByChannel || ProjectionData.TraceMode == EEnvQueryTrace::GeometryByProfile)
96     Объявляет — TArray<FNavLocation> Workload;
97     Объявляет — TArray<uint8> TraceHits;
99     Вызывает Workload.Reserve(QueryInstance.Items.Num())
100     Цикл — for (int32 Idx = 0; Idx < QueryInstance.Items.Num(); Idx++)
102       Если (QueryInstance.Items[Idx].IsValid())
104         Объявляет — const FVector& ItemLocation = GetItemLocation(QueryInstance, Idx);
105         Вызывает Workload.Add(FNavLocation(ItemLocation))
109     Вызывает FEQSHelpers::RunPhysProjection(QueryInstance.World, ProjectionData, Workload, TraceHits)
111     Объявляет — int32 Idx = 0;
112     Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It, Idx++)
114       Объявляет — const bool bProjected = TraceHits.IsValidIndex(Idx) && TraceHits[Idx];
115       Если (bProjected && ItemTypeCDO)
117         Вызывает ItemTypeCDO->SetItemNavLocation(It.GetItemData(), Workload[Idx])
120       Вызывает It.SetScore(TestPurpose, FilterType, bProjected, bWantsProjected)
```

<a id="sym-1160061"></a>

## UEnvQueryTest_Project::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Project.cpp, строка 125 · function

```
FText UEnvQueryTest_Project::GetDescriptionDetails() const
```

AST · строки 125–128

```
127 Возвращает DescribeBoolTestParams(TEXT("projected"))
```

<a id="sym-1160062"></a>

## UEnvQueryTest_Random::UEnvQueryTest_Random

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Random.cpp, строка 8 · function

```
UEnvQueryTest_Random::UEnvQueryTest_Random(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в Cost значение EEnvTestCost::Low
13 Записывает в ValidItemType значение UEnvQueryItemType::StaticClass()
```

<a id="sym-1160063"></a>

## UEnvQueryTest_Random::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Random.cpp, строка 16 · function

```
void UEnvQueryTest_Random::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 16–35

```
18 Объявляет — UObject* QueryOwner = QueryInstance.Owner.Get();
19 Если (QueryOwner == nullptr)
21   Завершает вызов без значения
24 Вызывает FloatValueMin.BindData(QueryOwner, QueryInstance.QueryID)
25 Объявляет — float MinThresholdValue = FloatValueMin.GetValue();
27 Вызывает FloatValueMax.BindData(QueryOwner, QueryInstance.QueryID)
28 Объявляет — float MaxThresholdValue = FloatValueMax.GetValue();
31 Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
33   Вызывает It.SetScore(TestPurpose, FilterType, UAISystem::GetRandomStream().FRand(), MinThresholdValue, MaxThresholdValue)
```

<a id="sym-1160064"></a>

## UEnvQueryTest_Random::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Random.cpp, строка 37 · function

```
FText UEnvQueryTest_Random::GetDescriptionDetails() const
```

Возвращает результат DescribeFloatTestParams без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает DescribeFloatTestParams()
```

<a id="sym-1160065"></a>

## EnvQueryTest_Trace_Helpers::TraceShape

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 19 · function

```
bool EnvQueryTest_Trace_Helpers::TraceShape(const FVector & Start,const FVector & End,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & TraceParams,const FVector3f & Extent,const FCollisionResponseParams & ResponseParams)
```

AST · строки 19–42

```
21 Если (Shape == EEnvTraceShape::Line)
23   Возвращает World->LineTraceTestByChannel(Start, End, Channel, TraceParams, ResponseParams)
25 Иначе
25   Если (Shape == EEnvTraceShape::Box)
27     Возвращает World->SweepTestByChannel(Start, End, FQuat((End - Start).Rotation()), Channel, FCollisionShape::MakeBox(Extent), TraceParams, ResponseParams)
29   Иначе
29     Если (Shape == EEnvTraceShape::Sphere)
31       Возвращает World->SweepTestByChannel(Start, End, FQuat::Identity, Channel, FCollisionShape::MakeSphere(Extent.X), TraceParams, ResponseParams)
33     Иначе
33       Если (Shape == EEnvTraceShape::Capsule)
35         Возвращает World->SweepTestByChannel(Start, End, FQuat::Identity, Channel, FCollisionShape::MakeCapsule(Extent.X, Extent.Z), TraceParams, ResponseParams)
37       Иначе
39         Вызывает [] <bool cond = false>() { static_assert(cond, "Unsupported value of EEnvTraceShape received in TraceShape"); }()
40         Возвращает false
```

<a id="sym-1160066"></a>

## EnvQueryTest_Trace_Helpers::TraceShapeWithDir

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 45 · function

```
bool EnvQueryTest_Trace_Helpers::TraceShapeWithDir(const FVector & ItemPos,const FVector & ContextPos,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & TraceParams,const FVector3f & Extent,const FCollisionResponseParams & ResponseParams)
```

AST · строки 45–55

```
47 Если (bTraceToItem)
49   Возвращает TraceShape<Shape>(ContextPos, ItemPos, World, Channel, TraceParams, Extent, ResponseParams)
51 Иначе
53   Возвращает TraceShape<Shape>(ItemPos, ContextPos, World, Channel, TraceParams, Extent, ResponseParams)
```

<a id="sym-1160067"></a>

## EnvQueryTest_Trace_Helpers::RunTraces

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 59 · function

```
void EnvQueryTest_Trace_Helpers::RunTraces(const UEnvQueryTest_Trace & Query,const TArrayView<FVector> & ContextLocations,FEnvQueryInstance & QueryInstance,float ContextZ,float ItemZ,const FEnvTraceData & TraceData,EEnvTestPurpose::Type TestPurpose,EEnvTestFilterType::Type FilterType,bool bWantsHit,const FCollisionQueryParams & TraceParams)
```

AST · строки 59–107

```
61 Объявляет — ECollisionChannel TraceCollisionChannel = ECC_WorldStatic;
62 Объявляет — FCollisionResponseParams ResponseParams = FCollisionResponseParams::DefaultResponseParam;
63 Если (TraceData.TraceMode == EEnvQueryTrace::Type::GeometryByProfile)
65   Если (!UCollisionProfile::GetChannelAndResponseParams(TraceData.TraceProfileName, TraceCollisionChannel, ResponseParams))
67     Вызывает UE_VLOG_UELOG(QueryInstance.Owner.Get(), LogEQS, Error, TEXT("Unable to fetch collision channel and response from TraceProfileName %s, test %s for query %s will automatically fail"), *TraceData.TraceProfileName.ToString(), *Query.GetName(), *QueryInstance.QueryName)
73     Цикл — for (FEnvQueryInstance::ItemIterator It(&Query, QueryInstance); It; ++It)
75       Вызывает It.SetScore(TestPurpose, FilterType, !bWantsHit, bWantsHit)
78     Завершает вызов без значения
81 Иначе
81   Если (TraceData.TraceMode == EEnvQueryTrace::Type::GeometryByChannel)
83     Записывает в TraceCollisionChannel значение UEngineTypes::ConvertToCollisionChannel(TraceData.TraceChannel)
86 Объявляет — FVector3f TraceExtent(TraceData.ExtentX, TraceData.ExtentY, TraceData.ExtentZ);
88 Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
90   Обновляет ContextLocations[ContextIndex].Z операцией += с ContextZ
93 Цикл — for (FEnvQueryInstance::ItemIterator It(&Query, QueryInstance); It; ++It)
95   Объявляет — const FVector ItemLocation = Query.GetItemLocation(QueryInstance, It.GetIndex()) + FVector(0, 0, ItemZ);
96   Объявляет — AActor* ItemActor = Query.GetItemActor(QueryInstance, It.GetIndex());
98   Объявляет — FCollisionQueryParams PerItemTraceParams(TraceParams);
99   Вызывает PerItemTraceParams.AddIgnoredActor(ItemActor)
101   Цикл — for (int32 ContextIndex = 0; ContextIndex < ContextLocations.Num(); ContextIndex++)
103     Объявляет — const bool bHit = TraceShapeWithDir<bTraceToItem, Shape>(ItemLocation, ContextLocations[ContextIndex], QueryInstance.World, TraceCollisionChannel, PerItemTraceParams, TraceExtent, ResponseParams);
104     Вызывает It.SetScore(TestPurpose, FilterType, bHit, bWantsHit)
```

<a id="sym-1160068"></a>

## UEnvQueryTest_Trace::UEnvQueryTest_Trace

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 110 · function

```
UEnvQueryTest_Trace::UEnvQueryTest_Trace(const FObjectInitializer & ObjectInitializer)
```

AST · строки 110–118

```
110 Инициализирует — : Super(ObjectInitializer)
112 Записывает в Cost значение EEnvTestCost::High
113 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
114 Вызывает SetWorkOnFloatValues(false)
116 Записывает в Context значение UEnvQueryContext_Querier::StaticClass()
117 Вызывает TraceData.SetGeometryOnly()
```

<a id="sym-1160069"></a>

## UEnvQueryTest_Trace::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 120 · function

```
void UEnvQueryTest_Trace::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 120–190

```
122 Объявляет — UObject* DataOwner = QueryInstance.Owner.Get();
123 Вызывает BoolValue.BindData(DataOwner, QueryInstance.QueryID)
124 Вызывает TraceFromContext.BindData(DataOwner, QueryInstance.QueryID)
125 Вызывает ItemHeightOffset.BindData(DataOwner, QueryInstance.QueryID)
126 Вызывает ContextHeightOffset.BindData(DataOwner, QueryInstance.QueryID)
128 Объявляет — bool bWantsHit = BoolValue.GetValue();
129 Объявляет — bool bTraceToItem = TraceFromContext.GetValue();
130 Объявляет — float ItemZ = ItemHeightOffset.GetValue();
131 Объявляет — float ContextZ = ContextHeightOffset.GetValue();
133 Объявляет — TArray<FVector> ContextLocations;
134 Если (!QueryInstance.PrepareContext(Context, ContextLocations))
136   Завершает вызов без значения
139 Объявляет — FCollisionQueryParams TraceParams(SCENE_QUERY_STAT(EnvQueryTrace), TraceData.bTraceComplex);
141 Объявляет — TArray<AActor*> IgnoredActors;
142 Если (QueryInstance.PrepareContext(Context, IgnoredActors))
144   Вызывает TraceParams.AddIgnoredActors(IgnoredActors)
147 Выбор ветви — switch (TraceData.TraceShape)
149   Ветка EEnvTraceShape::Line
150     Если (bTraceToItem)
152       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<true, EEnvTraceShape::Line>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
154     Иначе
156       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<false, EEnvTraceShape::Line>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
158     Выходит из ближайшего цикла или switch — break;
159   Ветка EEnvTraceShape::Box
160     Если (bTraceToItem)
162       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<true, EEnvTraceShape::Box>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
164     Иначе
166       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<false, EEnvTraceShape::Box>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
168     Выходит из ближайшего цикла или switch — break;
169   Ветка EEnvTraceShape::Sphere
170     Если (bTraceToItem)
172       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<true, EEnvTraceShape::Sphere>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
174     Иначе
176       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<false, EEnvTraceShape::Sphere>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
178     Выходит из ближайшего цикла или switch — break;
179   Ветка EEnvTraceShape::Capsule
180     Если (bTraceToItem)
182       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<true, EEnvTraceShape::Capsule>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
184     Иначе
186       Вызывает EnvQueryTest_Trace_Helpers::RunTraces<false, EEnvTraceShape::Capsule>(*this, ContextLocations, QueryInstance, ContextZ, ItemZ, TraceData, TestPurpose, FilterType, bWantsHit, TraceParams)
188     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160070"></a>

## UEnvQueryTest_Trace::PostLoad

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 192 · function

```
void UEnvQueryTest_Trace::PostLoad()
```

AST · строки 192–196

```
194 Вызывает Super::PostLoad()
195 Вызывает TraceData.OnPostLoad()
```

<a id="sym-1160071"></a>

## UEnvQueryTest_Trace::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 198 · function

```
FText UEnvQueryTest_Trace::GetDescriptionTitle() const
```

AST · строки 198–209

```
200 Объявляет — UEnum* ChannelEnum = StaticEnum<ETraceTypeQuery>();
201 Объявляет — FString ChannelDesc = ChannelEnum->GetDisplayNameTextByValue(TraceData.TraceChannel).ToString();
203 Объявляет — FString DirectionDesc = TraceFromContext.IsDynamic() ? FString::Printf(TEXT("%s, direction: %s"), *UEnvQueryTypes::DescribeContext(Context).ToString(), *TraceFromContext.ToString()) : FString::Printf(TEXT("%s %s"), TraceFromContext.DefaultValue ? TEXT("from") : TEXT("to"), *UEnvQueryTypes::DescribeContext(Context).ToString());
207 Возвращает FText::FromString(FString::Printf(TEXT("%s: %s on %s"), *Super::GetDescriptionTitle().ToString(), *DirectionDesc, *ChannelDesc))
```

<a id="sym-1160072"></a>

## UEnvQueryTest_Trace::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 211 · function

```
FText UEnvQueryTest_Trace::GetDescriptionDetails() const
```

AST · строки 211–215

```
213 Возвращает FText::Format(FText::FromString("{0}\n{1}"), TraceData.ToText(FEnvTraceData::Detailed), DescribeBoolTestParams("hit"))
```

<a id="sym-1160073"></a>

## UEnvQueryTest_Trace::RunLineTraceTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 219 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UEnvQueryTest_Trace::RunLineTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 219–226

```
221 Объявляет — FCollisionQueryParams TraceParams(Params);
222 Вызывает TraceParams.AddIgnoredActor(ItemActor)
224 Объявляет — const bool bHit = World->LineTraceTestByChannel(ContextPos, ItemPos, Channel, TraceParams);
225 Возвращает bHit
```

<a id="sym-1160074"></a>

## UEnvQueryTest_Trace::RunLineTraceFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 228 · function

```
bool UEnvQueryTest_Trace::RunLineTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 228–235

```
230 Объявляет — FCollisionQueryParams TraceParams(Params);
231 Вызывает TraceParams.AddIgnoredActor(ItemActor)
233 Объявляет — const bool bHit = World->LineTraceTestByChannel(ItemPos, ContextPos, Channel, TraceParams);
234 Возвращает bHit
```

<a id="sym-1160075"></a>

## UEnvQueryTest_Trace::RunBoxTraceTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 237 · function

```
bool UEnvQueryTest_Trace::RunBoxTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 237–244

```
239 Объявляет — FCollisionQueryParams TraceParams(Params);
240 Вызывает TraceParams.AddIgnoredActor(ItemActor)
242 Объявляет — const bool bHit = World->SweepTestByChannel(ContextPos, ItemPos, FQuat((ItemPos - ContextPos).Rotation()), Channel, FCollisionShape::MakeBox(Extent), TraceParams);
243 Возвращает bHit
```

<a id="sym-1160076"></a>

## UEnvQueryTest_Trace::RunBoxTraceFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 246 · function

```
bool UEnvQueryTest_Trace::RunBoxTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 246–253

```
248 Объявляет — FCollisionQueryParams TraceParams(Params);
249 Вызывает TraceParams.AddIgnoredActor(ItemActor)
251 Объявляет — const bool bHit = World->SweepTestByChannel(ItemPos, ContextPos, FQuat((ContextPos - ItemPos).Rotation()), Channel, FCollisionShape::MakeBox(Extent), TraceParams);
252 Возвращает bHit
```

<a id="sym-1160077"></a>

## UEnvQueryTest_Trace::RunSphereTraceTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 255 · function

```
bool UEnvQueryTest_Trace::RunSphereTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 255–262

```
257 Объявляет — FCollisionQueryParams TraceParams(Params);
258 Вызывает TraceParams.AddIgnoredActor(ItemActor)
260 Объявляет — const bool bHit = World->SweepTestByChannel(ContextPos, ItemPos, FQuat::Identity, Channel, FCollisionShape::MakeSphere(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision)), TraceParams);
261 Возвращает bHit
```

<a id="sym-1160078"></a>

## UEnvQueryTest_Trace::RunSphereTraceFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 264 · function

```
bool UEnvQueryTest_Trace::RunSphereTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 264–271

```
266 Объявляет — FCollisionQueryParams TraceParams(Params);
267 Вызывает TraceParams.AddIgnoredActor(ItemActor)
269 Объявляет — const bool bHit = World->SweepTestByChannel(ItemPos, ContextPos, FQuat::Identity, Channel, FCollisionShape::MakeSphere(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision)), TraceParams);
270 Возвращает bHit
```

<a id="sym-1160079"></a>

## UEnvQueryTest_Trace::RunCapsuleTraceTo

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 273 · function

```
bool UEnvQueryTest_Trace::RunCapsuleTraceTo(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 273–280

```
275 Объявляет — FCollisionQueryParams TraceParams(Params);
276 Вызывает TraceParams.AddIgnoredActor(ItemActor)
278 Объявляет — const bool bHit = World->SweepTestByChannel(ContextPos, ItemPos, FQuat::Identity, Channel, FCollisionShape::MakeCapsule(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision), FloatCastChecked<float>(Extent.Z, UE::LWC::DefaultFloatPrecision)), TraceParams);
279 Возвращает bHit
```

<a id="sym-1160080"></a>

## UEnvQueryTest_Trace::RunCapsuleTraceFrom

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Trace.cpp, строка 282 · function

```
bool UEnvQueryTest_Trace::RunCapsuleTraceFrom(const FVector & ItemPos,const FVector & ContextPos,AActor * ItemActor,UWorld * World,enum ECollisionChannel Channel,const FCollisionQueryParams & Params,const FVector & Extent)
```

AST · строки 282–289

```
284 Объявляет — FCollisionQueryParams TraceParams(Params);
285 Вызывает TraceParams.AddIgnoredActor(ItemActor)
287 Объявляет — const bool bHit = World->SweepTestByChannel(ItemPos, ContextPos, FQuat::Identity, Channel, FCollisionShape::MakeCapsule(FloatCastChecked<float>(Extent.X, UE::LWC::DefaultFloatPrecision), FloatCastChecked<float>(Extent.Z, UE::LWC::DefaultFloatPrecision)), TraceParams);
288 Возвращает bHit
```

<a id="sym-1160081"></a>

## UEnvQueryTest_Volume::UEnvQueryTest_Volume

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 12 · function

```
UEnvQueryTest_Volume::UEnvQueryTest_Volume(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–20

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в Cost значение EEnvTestCost::Medium
15 Записывает в ValidItemType значение UEnvQueryItemType_VectorBase::StaticClass()
16 Вызывает SetWorkOnFloatValues(false)
18 Записывает в bDoComplexVolumeTest значение false
19 Записывает в bSkipTestIfNoVolumes значение false
```

<a id="sym-1160082"></a>

## UEnvQueryTest_Volume::PostEditChangeProperty

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 23 · function

```
void UEnvQueryTest_Volume::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 23–27

```
25 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
26 Записывает в Cost значение VolumeContext.Get() ? EEnvTestCost::Medium : EEnvTestCost::High
```

<a id="sym-1160083"></a>

## UEnvQueryTest_Volume::RunTest

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 30 · function

```
void UEnvQueryTest_Volume::RunTest(FEnvQueryInstance & QueryInstance) const
```

AST · строки 30–111

```
32 Объявляет — const UObject* DataOwner = QueryInstance.Owner.Get();
33 Вызывает BoolValue.BindData(DataOwner, QueryInstance.QueryID)
35 Операция — struct FVolumeBoundsCache { public: FVolumeBoundsCache(AVolume& InVolume) : Volume(InVolume) { BoundingBox = Volume.GetBounds().GetBox(); } bool IsPointInsideBoundingBox(const FVector TestPoint) const { return BoundingBox.IsInside(TestPoint); } bool EncompassesPoint(const FVector TestPoint) const { return Volume.EncompassesPoint(TestPoint); } private: AVolume& Volume; FBox BoundingBox; }
57 Объявляет — TArray<AActor*> ContextVolumeActors;
58 Объявляет — TArray<FVolumeBoundsCache> ContextVolumes;
59 Если (VolumeContext)
61   Вызывает QueryInstance.PrepareContext(VolumeContext, ContextVolumeActors)
62   Вызывает ContextVolumes.Reserve(ContextVolumeActors.Num())
63   Перебор — for (AActor* VolumeActor : ContextVolumeActors)
65     Объявляет — AVolume* Volume = Cast<AVolume>(VolumeActor);
66     Если (Volume)
68       Вызывает ContextVolumes.Add(FVolumeBoundsCache(*Volume))
73 Иначе
73   Если (VolumeClass)
75     Цикл — for (TActorIterator<AVolume> It(QueryInstance.World, VolumeClass); It; ++It)
77       Объявляет — AVolume* Volume = *It;
78       Если (Volume)
80         Вызывает ContextVolumes.Add(FVolumeBoundsCache(*Volume))
85 Объявляет — const bool bWantsInside = BoolValue.GetValue();
91 Если (ContextVolumes.Num() > 0 || (bSkipTestIfNoVolumes == false && bWantsInside == true))
93   Цикл — for (FEnvQueryInstance::ItemIterator It(this, QueryInstance); It; ++It)
95     Объявляет — const FVector ItemLocation = GetItemLocation(QueryInstance, It.GetIndex());
96     Объявляет — bool bPointIsInsideAVolume = false;
97     Перебор — for (const FVolumeBoundsCache& VolumeAndBounds : ContextVolumes)
99       Если (VolumeAndBounds.IsPointInsideBoundingBox(ItemLocation))
101         Если (!bDoComplexVolumeTest || VolumeAndBounds.EncompassesPoint(ItemLocation))
103           Записывает в bPointIsInsideAVolume значение true
104           Выходит из ближайшего цикла или switch — break;
108     Вызывает It.SetScore(TestPurpose, FilterType, bPointIsInsideAVolume, bWantsInside)
```

<a id="sym-1160084"></a>

## UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::FVolumeBoundsCache

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 38 · function

```
UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::FVolumeBoundsCache(AVolume & InVolume)
```

AST · строки 38–41

```
38 Инициализирует — : Volume(InVolume)
40 Записывает в BoundingBox значение Volume.GetBounds().GetBox()
```

<a id="sym-1160085"></a>

## UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::IsPointInsideBoundingBox

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 43 · function

```
bool UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::IsPointInsideBoundingBox(const FVector TestPoint) const
```

Возвращает результат BoundingBox.IsInside с аргументами TestPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает BoundingBox.IsInside(TestPoint)
```

<a id="sym-1160086"></a>

## UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::EncompassesPoint

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 47 · function

```
bool UEnvQueryTest_Volume::RunTest::FVolumeBoundsCache::EncompassesPoint(const FVector TestPoint) const
```

Возвращает результат Volume.EncompassesPoint с аргументами TestPoint. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает Volume.EncompassesPoint(TestPoint)
```

<a id="sym-1160087"></a>

## UEnvQueryTest_Volume::GetDescriptionTitle

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 113 · function

```
FText UEnvQueryTest_Volume::GetDescriptionTitle() const
```

AST · строки 113–127

```
115 Объявляет — FString VolumeDesc("No Source Volume Context/Class set");
116 Если (VolumeContext)
118   Записывает в VolumeDesc значение UEnvQueryTypes::DescribeContext(VolumeContext).ToString()
120 Иначе
120   Если (VolumeClass)
122     Записывает в VolumeDesc значение VolumeClass->GetDescription()
125 Возвращает FText::FromString(FString::Printf(TEXT("%s : %s (%s)"), *Super::GetDescriptionTitle().ToString(), *VolumeDesc, bDoComplexVolumeTest ? TEXT("Complex Physic Volume Test") : TEXT("Simple Bounding Box Test")))
```

<a id="sym-1160088"></a>

## UEnvQueryTest_Volume::GetDescriptionDetails

Source/Runtime/AIModule/Private/EnvironmentQuery/Tests/EnvQueryTest_Volume.cpp, строка 129 · function

```
FText UEnvQueryTest_Volume::GetDescriptionDetails() const
```

Возвращает результат GetDescriptionTitle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает GetDescriptionTitle()
```

<a id="sym-1160089"></a>

## FGameplayDebuggerCategory_AI::FGameplayDebuggerCategory_AI

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 44 · function

```
FGameplayDebuggerCategory_AI::FGameplayDebuggerCategory_AI()
```

AST · строки 44–52

```
46 Записывает в bShowOnlyWithDebugActor значение false
47 Записывает в RawLastPath значение nullptr
48 Записывает в LastPathUpdateTime значение 0.
50 Вызывает SetDataPackReplication<FRepData>(&DataPack)
51 Записывает в PathDataPackId значение SetDataPackReplication<FRepDataPath>(&PathDataPack, EGameplayDebuggerDataPack::ResetOnActorChange)
```

<a id="sym-1160090"></a>

## FGameplayDebuggerCategory_AI::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 54 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_AI::MakeInstance()
```

AST · строки 54–57

```
56 Возвращает MakeShareable(new FGameplayDebuggerCategory_AI())
```

<a id="sym-1160091"></a>

## FGameplayDebuggerCategory_AI::FRepData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 59 · function

```
void FGameplayDebuggerCategory_AI::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 59–94

```
61 Операция — Ar << ControllerName
62 Операция — Ar << PawnName
63 Операция — Ar << MovementBaseInfo
64 Операция — Ar << MovementModeInfo
65 Операция — Ar << PathFollowingInfo
66 Операция — Ar << NextPathPointIndex
67 Операция — Ar << PathGoalLocation
68 Операция — Ar << CurrentAITask
69 Операция — Ar << CurrentAIState
70 Операция — Ar << CurrentAIAssets
71 Операция — Ar << NavDataInfo
72 Операция — Ar << MontageInfo
73 Операция — Ar << TaskQueueInfo
74 Операция — Ar << TickingTaskInfo
75 Операция — Ar << NumTasksInQueue
76 Операция — Ar << NumTickingTasks
78 Объявляет — uint32 BitFlags = ((bIsUsingPathFollowing ? 1 : 0) << 0) | ((bIsUsingCharacter ? 1 : 0) << 1) | ((bIsUsingBehaviorTree ? 1 : 0) << 2) | ((bIsUsingGameplayTasks ? 1 : 0) << 3) | ((bPathHasGoalActor ? 1 : 0) << 4) | ((bHasController ? 1 : 0) << 5);
86 Операция — Ar << BitFlags
88 Записывает в bIsUsingPathFollowing значение (BitFlags & (1 << 0)) != 0
89 Записывает в bIsUsingCharacter значение (BitFlags & (1 << 1)) != 0
90 Записывает в bIsUsingBehaviorTree значение (BitFlags & (1 << 2)) != 0
91 Записывает в bIsUsingGameplayTasks значение (BitFlags & (1 << 3)) != 0
92 Записывает в bPathHasGoalActor значение (BitFlags & (1 << 4)) != 0
93 Записывает в bHasController значение (BitFlags & (1 << 5)) != 0
```

<a id="sym-1160092"></a>

## FGameplayDebuggerCategory_AI::FRepDataPath::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 96 · function

```
void FGameplayDebuggerCategory_AI::FRepDataPath::Serialize(FArchive & Ar)
```

Границы Ctags · строки 96–112

```
98 Объявляет — int32 NumCorridor = PathCorridor.Num();
99 Операция — Ar << NumCorridor
100 Если (Ar.IsLoading())
102   Вызывает PathCorridor.SetNum(NumCorridor)
105 Цикл — for (int32 Idx = 0; Idx < NumCorridor; Idx++)
107   Операция — Ar << PathCorridor[Idx].Points
108   Операция — Ar << PathCorridor[Idx].Color
111 Операция — Ar << PathPoints
```

<a id="sym-1160093"></a>

## DescribeTaskHelper

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 114 · function

```
FString DescribeTaskHelper(const UGameplayTask & TaskOb)
```

AST · строки 114–130

```
116 Объявляет — const UObject* OwnerOb = Cast<const UObject>(TaskOb.GetTaskOwner());
117 Ветка препроцессора — #if ENABLE_VISUAL_LOG
118   Объявляет — FString StateName = *TaskOb.GetTaskStateName();
119   Ветка препроцессора — #else
120     Объявляет — const TCHAR* StateName = TEXT("UnknownTaskStateName");
122 Возвращает FString::Printf(TEXT("\n  {white}%s%s {%s}%s:%d {white}Owner:{yellow}%s {white}Res:{yellow}%s"), *TaskOb.GetName(), TaskOb.GetInstanceName() != NAME_None ? *FString::Printf(TEXT(" {yellow}[%s]"), *TaskOb.GetInstanceName().ToString()) : TEXT(""), TaskOb.IsActive() ? TEXT("green") : TEXT("orange"), ToCStr(StateName), TaskOb.GetPriority(), *GetNameSafe(OwnerOb), TaskOb.GetRequiredResources().IsEmpty() ? TEXT("None") : *TaskOb.GetRequiredResources().GetDebugDescription())
```

<a id="sym-1160094"></a>

## FGameplayDebuggerCategory_AI::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 132 · function

```
void FGameplayDebuggerCategory_AI::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 132–217

```
134 Объявляет — APawn* MyPawn = Cast<APawn>(DebugActor);
135 Объявляет — ACharacter* MyChar = Cast<ACharacter>(MyPawn);
136 Записывает в DataPack.PawnName значение MyPawn ? MyPawn->GetHumanReadableName() : FString("{red}No selected pawn.")
137 Записывает в DataPack.bIsUsingCharacter значение (MyChar != nullptr)
139 Объявляет — AAIController* MyController = MyPawn ? Cast<AAIController>(MyPawn->GetController()) : nullptr;
140 Записывает в DataPack.bHasController значение (MyController != nullptr)
141 Если (MyController)
143   Если (IsValid(MyController))
145     Записывает в DataPack.ControllerName значение MyController->GetName()
147   Иначе
149     Записывает в DataPack.ControllerName значение TEXT("Controller PENDING KILL")
152 Иначе
154   Записывает в DataPack.ControllerName значение TEXT("No Controller")
157 Если (MyPawn && IsValidChecked(MyPawn))
159   Объявляет — UCharacterMovementComponent* CharMovementComp = MyChar ? MyChar->GetCharacterMovement() : nullptr;
160   Если (CharMovementComp)
162     Объявляет — const FMovementBaseInterfaceData* MovementBaseData = MyPawn->GetMovementBaseInterfaceData();
163     Объявляет — const UObject* FloorObject = MovementBaseData && MovementBaseData->IsValid() ? MovementBaseData->GetMovementBaseObjectOwner() : nullptr;
164     Записывает в DataPack.MovementBaseInfo значение MovementBaseData && MovementBaseData->GetMovementBaseObject() ? FString::Printf(TEXT("%s.%s"), *GetNameSafe(FloorObject), *MovementBaseData->GetMovementBaseObject()->GetName()) : FString("None")
165     Записывает в DataPack.MovementModeInfo значение CharMovementComp->GetMovementName()
168   Объявляет — UBehaviorTreeComponent* BehaviorComp = MyController ? Cast<UBehaviorTreeComponent>(MyController->BrainComponent) : nullptr;
169   Записывает в DataPack.bIsUsingBehaviorTree значение (BehaviorComp != nullptr)
170   Если (BehaviorComp)
172     Записывает в DataPack.CurrentAITask значение BehaviorComp->DescribeActiveTasks()
173     Записывает в DataPack.CurrentAIState значение BehaviorComp->IsRunning() ? TEXT("Running") : BehaviorComp->IsPaused() ? TEXT("Paused") : TEXT("Inactive")
174     Записывает в DataPack.CurrentAIAssets значение BehaviorComp->DescribeActiveTrees()
177   Объявляет — UGameplayTasksComponent* TasksComponent = MyController ? MyController->GetGameplayTasksComponent() : nullptr;
178   Записывает в DataPack.bIsUsingGameplayTasks значение (TasksComponent != nullptr)
179   Если (TasksComponent)
181     Цикл — for (FConstGameplayTaskIterator It = TasksComponent->GetTickingTaskIterator(); It; ++It)
183       Объявляет — const UGameplayTask* TaskOb = *It;
184       Если (TaskOb)
186         Обновляет DataPack.TickingTaskInfo операцией += с DescribeTaskHelper(*TaskOb)
187         Операция — DataPack.NumTickingTasks++
191     Цикл — for (FConstGameplayTaskIterator It = TasksComponent->GetPriorityQueueIterator(); It; ++It)
193       Объявляет — const UGameplayTask* TaskOb = *It;
194       Если (TaskOb)
196         Обновляет DataPack.TaskQueueInfo операцией += с DescribeTaskHelper(*TaskOb)
197         Операция — DataPack.NumTasksInQueue++
202   Записывает в DataPack.MontageInfo значение MyChar ? GetNameSafe(MyChar->GetCurrentMontage()) : FString()
204   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(MyPawn->GetWorld());
205   Объявляет — const ANavigationData* NavData = MyController && NavSys ? NavSys->GetNavDataForProps(MyController->GetNavAgentPropertiesRef(), MyController->GetNavAgentLocation()) : nullptr;
208   Записывает в DataPack.NavDataInfo значение NavData ? NavData->GetConfig().Name.ToString() : FString()
210   Вызывает CollectPathData(MyController)
212 Иначе
214   Вызывает PathDataPack.PathCorridor.Reset()
215   Вызывает PathDataPack.PathPoints.Reset()
```

<a id="sym-1160095"></a>

## FGameplayDebuggerCategory_AI::CollectPathData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 219 · function

```
void FGameplayDebuggerCategory_AI::CollectPathData(AAIController * DebugAI)
```

AST · строки 219–301

```
221 Объявляет — UPathFollowingComponent* PathComp = DebugAI ? DebugAI->GetPathFollowingComponent() : nullptr;
222 Записывает в DataPack.bIsUsingPathFollowing значение (PathComp != nullptr)
224 Если (PathComp)
226   Объявляет — TArray<FString> Tokens;
227   Объявляет — TArray<EPathFollowingDebugTokens::Type> Flags;
228   Вызывает PathComp->GetDebugStringTokens(Tokens, Flags)
230   Цикл — for (int32 Idx = 0; Idx < Tokens.Num(); Idx++)
232     Выбор ветви — switch (Flags[Idx])
234       Ветка EPathFollowingDebugTokens::Description
235         Обновляет DataPack.PathFollowingInfo операцией += с Tokens[Idx]
236         Выходит из ближайшего цикла или switch — break;
238       Ветка EPathFollowingDebugTokens::ParamName
239         Обновляет DataPack.PathFollowingInfo операцией += с TEXT(", {yellow}")
240         Обновляет DataPack.PathFollowingInfo операцией += с Tokens[Idx]
241         Обновляет DataPack.PathFollowingInfo операцией += с TEXT(":")
242         Выходит из ближайшего цикла или switch — break;
244       Ветка EPathFollowingDebugTokens::PassedValue
245         Обновляет DataPack.PathFollowingInfo операцией += с TEXT("{yellow}")
246         Обновляет DataPack.PathFollowingInfo операцией += с Tokens[Idx]
247         Выходит из ближайшего цикла или switch — break;
249       Ветка EPathFollowingDebugTokens::FailedValue
250         Обновляет DataPack.PathFollowingInfo операцией += с TEXT("{orange}")
251         Обновляет DataPack.PathFollowingInfo операцией += с Tokens[Idx]
252         Выходит из ближайшего цикла или switch — break;
254       Ветка default
255         Выходит из ближайшего цикла или switch — break;
259   Объявляет — FNavigationPath* CurrentPath = PathComp->GetPath().Get();
260   Если (CurrentPath)
262     Записывает в DataPack.bPathHasGoalActor значение (CurrentPath->GetGoalActor() != nullptr)
263     Записывает в DataPack.PathGoalLocation значение CurrentPath->GetGoalLocation()
264     Записывает в DataPack.NextPathPointIndex значение PathComp->GetNextPathIndex()
267   Если ((CurrentPath != RawLastPath) || (CurrentPath && (CurrentPath->GetLastUpdateTime() != LastPathUpdateTime) ))
269     Записывает в RawLastPath значение CurrentPath
270     Записывает в PathDataPack значение FRepDataPath()
272     Если (CurrentPath)
274       Записывает в LastPathUpdateTime значение CurrentPath->GetLastUpdateTime()
276       Ветка препроцессора — #if WITH_RECAST
277         Объявляет — const FNavMeshPath* NavMeshPath = CurrentPath->CastPath<FNavMeshPath>();
278         Объявляет — const ARecastNavMesh* NavData = Cast<const ARecastNavMesh>(CurrentPath->GetNavigationDataUsed());
279         Если (NavMeshPath && NavData)
281           Цикл — for (int32 Idx = 0; Idx < NavMeshPath->PathCorridor.Num(); Idx++)
283             Объявляет — FRepDataPath::FPoly PolyData;
284             Вызывает NavData->GetPolyVerts(NavMeshPath->PathCorridor[Idx], PolyData.Points)
286             Объявляет — const uint32 AreaId = NavData->GetPolyAreaID(NavMeshPath->PathCorridor[Idx]);
287             Записывает в PolyData.Color значение NavData->GetAreaIDColor(IntCastChecked<uint8>(AreaId))
289             Вызывает PathDataPack.PathCorridor.Add(PolyData)
294       Цикл — for (int32 Idx = 0; Idx < CurrentPath->GetPathPoints().Num(); Idx++)
296         Вызывает PathDataPack.PathPoints.Add(CurrentPath->GetPathPoints()[Idx].Location)
```

<a id="sym-1160096"></a>

## FGameplayDebuggerCategory_AI::OnDataPackReplicated

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 303 · function

```
void FGameplayDebuggerCategory_AI::OnDataPackReplicated(int32 DataPackId)
```

AST · строки 303–309

```
305 Если (DataPackId == PathDataPackId)
307   Вызывает MarkRenderStateDirty()
```

<a id="sym-1160097"></a>

## FGameplayDebuggerCategory_AI::DrawData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 311 · function

```
void FGameplayDebuggerCategory_AI::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 311–386

```
313 Объявляет — UWorld* MyWorld = CanvasContext.GetWorld();
314 Объявляет — AActor* SelectedActor = FindLocalDebugActor();
316 Объявляет — const bool bReducedMode = IsSimulateInEditor();
317 Записывает в bShowCategoryName значение !bReducedMode || DataPack.bHasController
319 Если (FGameplayDebuggerCategoryTweakables::bDrawOverheadIcons && OwnerPC)
321   Вызывает DrawPawnIcons(MyWorld, SelectedActor, OwnerPC->GetPawn(), CanvasContext)
324 Если (SelectedActor)
326   Вызывает DrawOverheadInfo(*SelectedActor, CanvasContext)
329 Если (FGameplayDebuggerCategoryTweakables::bDrawPaths && DataPack.bIsUsingPathFollowing)
331   Вызывает DrawPath(MyWorld)
334 Если (DataPack.bHasController)
336   Вызывает CanvasContext.Printf(TEXT("Controller Name: {yellow}%s"), *DataPack.ControllerName)
337   Вызывает CanvasContext.Printf(TEXT("Pawn Name: {yellow}%s"), *DataPack.PawnName)
340 Если (DataPack.bIsUsingCharacter)
342   Объявляет — const bool bIsStandalone = IsCategoryLocal() && IsCategoryAuth();
343   Вызывает CanvasContext.Printf(TEXT("%sMovement Mode: {yellow}%s{white}, Base: {yellow}%s") , bIsStandalone ? TEXT("") : TEXT("(Server) ") , *DataPack.MovementModeInfo, *DataPack.MovementBaseInfo)
347   Если (IsCategoryLocal() && !IsCategoryAuth())
349     Объявляет — const ACharacter* MyChar = Cast<ACharacter>(SelectedActor);
352     Если (const UCharacterMovementComponent* CharMovementComp = MyChar ? MyChar->GetCharacterMovement() : nullptr)
354       Объявляет — const FMovementBaseInterfaceData* MovementBaseData = MyChar->GetMovementBaseInterfaceData();
355       Объявляет — const UObject* FloorObject = MovementBaseData && MovementBaseData->IsValid() ? MovementBaseData->GetMovementBaseObjectOwner() : nullptr;
356       Объявляет — const FString ClientMovementBaseInfo = MovementBaseData && MovementBaseData->GetMovementBaseObject() ? FString::Printf(TEXT("%s.%s"), *GetNameSafe(FloorObject), *MovementBaseData->GetMovementBaseObject()->GetName()) : FString("None");
357       Объявляет — const FString ClientMovementModeInfo = CharMovementComp->GetMovementName();
359       Вызывает CanvasContext.Printf(TEXT("(Client) Movement Mode: {yellow}%s{white}, Base: {yellow}%s"), *ClientMovementModeInfo, *ClientMovementBaseInfo)
363   Вызывает CanvasContext.Printf(TEXT("NavData: {yellow}%s{white}, Path following: {yellow}%s"), *DataPack.NavDataInfo, *DataPack.PathFollowingInfo)
366 Если (DataPack.bIsUsingBehaviorTree)
368   Вызывает CanvasContext.Printf(TEXT("Behavior: {yellow}%s{white}, Tree: {yellow}%s"), *DataPack.CurrentAIState, *DataPack.CurrentAIAssets)
369   Вызывает CanvasContext.Printf(TEXT("Active task: {yellow}%s"), *DataPack.CurrentAITask)
372 Если (DataPack.bIsUsingGameplayTasks)
374   Если (DataPack.NumTickingTasks > 0)
376     Вызывает CanvasContext.Printf(TEXT("Ticking tasks: {yellow}%d%s"), DataPack.NumTickingTasks, *DataPack.TickingTaskInfo)
379   Вызывает CanvasContext.Printf(TEXT("Gameplay tasks: {yellow}%d%s"), DataPack.NumTasksInQueue, *DataPack.TaskQueueInfo)
382 Если (DataPack.bIsUsingCharacter)
384   Вызывает CanvasContext.Printf(TEXT("Montage: {yellow}%s"), *DataPack.MontageInfo)
```

<a id="sym-1160098"></a>

## FGameplayDebuggerCategory_AI::CreateDebugSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 388 · function

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_AI::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

AST · строки 388–468

```
390 Операция — class FPathDebugRenderSceneProxy final : public FDebugRenderSceneProxy { public: SIZE_T GetTypeHash() const override { static size_t UniquePointer; return reinterpret_cast<size_t>(&UniquePointer); } FPathDebugRenderSceneProxy(const UPrimitiveComponent* InPrimitiveCComponent, const FString &InViewFlagName) : FDebugRenderSceneProxy(InPrimitiveCComponent) { DrawType = FDebugRenderSceneProxy::SolidAndWireMeshes; DrawAlpha = 90; ViewFlagName = InViewFlagName; ViewFlagIndex = uint32(FEngineShowFlags::FindIndexByName(*ViewFlagName)); } FPrimitiveViewRelevance GetViewRelevance(const FSceneView* View) const override { const bool bCanShow = View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex); FPrimitiveViewRelevance Result; Result.bDrawRelevance = Result.bSeparateTranslucency = Result.bNormalTranslucency = bCanShow; Result.bDynamicRelevance = true; return Result; } }
419 Если (PathDataPack.PathCorridor.Num())
421   Объявляет — TArray<FDebugRenderSceneProxy::FMesh> Meshes;
422   Объявляет — TArray<FDebugRenderSceneProxy::FDebugLine> Lines;
424   Цикл — for (int32 Idx = 0; Idx < PathDataPack.PathCorridor.Num(); Idx++)
426     Объявляет — const FRepDataPath::FPoly& Poly = PathDataPack.PathCorridor[Idx];
427     Если (Poly.Points.Num() > 2)
429       Объявляет — FDebugRenderSceneProxy::FMesh PolyMesh;
430       Вызывает PolyMesh.Vertices.Add(FDynamicMeshVertex((FVector3f)Poly.Points[0]))
431       Записывает в PolyMesh.Color значение Poly.Color
433       Цикл — for (int32 VertIdx = 2; VertIdx < Poly.Points.Num(); VertIdx++)
435         Вызывает PolyMesh.Vertices.Add(FDynamicMeshVertex((FVector3f)Poly.Points[VertIdx - 1]))
436         Вызывает PolyMesh.Vertices.Add(FDynamicMeshVertex((FVector3f)Poly.Points[VertIdx]))
438         Вызывает PolyMesh.Indices.Add(0)
439         Вызывает PolyMesh.Indices.Add(PolyMesh.Vertices.Num() - 2)
440         Вызывает PolyMesh.Indices.Add(PolyMesh.Vertices.Num() - 1)
443       Вызывает Meshes.Add(PolyMesh)
446     Цикл — for (int32 VertIdx = 0; VertIdx < Poly.Points.Num(); VertIdx++)
448       Вызывает Lines.Add(FDebugRenderSceneProxy::FDebugLine( Poly.Points[VertIdx], Poly.Points[(VertIdx + 1) % Poly.Points.Num()], Poly.Color, 2.0f))
454   Объявляет — const FString ViewFlagName = GetSceneProxyViewFlag();
455   Объявляет — FPathDebugRenderSceneProxy* DebugSceneProxy = new FPathDebugRenderSceneProxy(InComponent, ViewFlagName);
456   Записывает в DebugSceneProxy->Lines значение Lines
457   Записывает в DebugSceneProxy->Meshes значение Meshes
459   Объявляет — auto* OutDelegateHelper2 = new FDebugDrawDelegateHelper();
460   Вызывает OutDelegateHelper2->InitDelegateHelper(DebugSceneProxy)
461   Записывает в OutDelegateHelper значение OutDelegateHelper2
463   Возвращает DebugSceneProxy
466 Записывает в OutDelegateHelper значение nullptr
467 Возвращает nullptr
```

<a id="sym-1160099"></a>

## FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::GetTypeHash

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 393 · function

```
SIZE_T FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::GetTypeHash() const
```

AST · строки 393–397

```
395 Объявляет — static size_t UniquePointer;
396 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1160100"></a>

## FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::FPathDebugRenderSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 399 · function

```
FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::FPathDebugRenderSceneProxy(const UPrimitiveComponent * InPrimitiveCComponent,const FString & InViewFlagName)
```

AST · строки 399–406

```
400 Инициализирует — : FDebugRenderSceneProxy(InPrimitiveCComponent)
402 Записывает в DrawType значение FDebugRenderSceneProxy::SolidAndWireMeshes
403 Записывает в DrawAlpha значение 90
404 Записывает в ViewFlagName значение InViewFlagName
405 Записывает в ViewFlagIndex значение uint32(FEngineShowFlags::FindIndexByName(*ViewFlagName))
```

<a id="sym-1160101"></a>

## FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::GetViewRelevance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 408 · function

```
FPrimitiveViewRelevance FGameplayDebuggerCategory_AI::CreateDebugSceneProxy::FPathDebugRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 408–416

```
410 Объявляет — const bool bCanShow = View->Family->EngineShowFlags.GetSingleFlag(ViewFlagIndex);
412 Объявляет — FPrimitiveViewRelevance Result;
413 Записывает в Result.bDrawRelevance значение Result.bSeparateTranslucency = Result.bNormalTranslucency = bCanShow
414 Записывает в Result.bDynamicRelevance значение true
415 Возвращает Result
```

<a id="sym-1160102"></a>

## FGameplayDebuggerCategory_AI::DrawPath

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 470 · function

```
void FGameplayDebuggerCategory_AI::DrawPath(UWorld * World)
```

AST · строки 470–498

```
472 Объявляет — static const FColor InactiveColor(100, 100, 100);
473 Объявляет — static const FColor PathColor(192, 192, 192);
474 Объявляет — static const FColor PathGoalColor(255, 255, 255);
476 Объявляет — const int32 NumPathVerts = PathDataPack.PathPoints.Num();
477 Цикл — for (int32 Idx = 0; Idx < NumPathVerts; Idx++)
479   Объявляет — const FVector PathPoint = PathDataPack.PathPoints[Idx] + NavigationDebugDrawing::PathOffset;
480   Вызывает DrawDebugSolidBox(World, PathPoint, NavigationDebugDrawing::PathNodeBoxExtent, Idx < DataPack.NextPathPointIndex ? InactiveColor : PathColor)
483 Цикл — for (int32 Idx = 1; Idx < NumPathVerts; Idx++)
485   Объявляет — const FVector P0 = PathDataPack.PathPoints[Idx - 1] + NavigationDebugDrawing::PathOffset;
486   Объявляет — const FVector P1 = PathDataPack.PathPoints[Idx] + NavigationDebugDrawing::PathOffset;
488   Вызывает DrawDebugLine(World, P0, P1, Idx < DataPack.NextPathPointIndex ? InactiveColor : PathColor, false, -1.0f, 0, NavigationDebugDrawing::PathLineThickness)
491 Если (NumPathVerts && DataPack.bPathHasGoalActor)
493   Объявляет — const FVector P0 = PathDataPack.PathPoints.Last() + NavigationDebugDrawing::PathOffset;
494   Объявляет — const FVector P1 = DataPack.PathGoalLocation + NavigationDebugDrawing::PathOffset;
496   Вызывает DrawDebugLine(World, P0, P1, PathGoalColor, false, -1.0f, 0, NavigationDebugDrawing::PathLineThickness)
```

<a id="sym-1160103"></a>

## FGameplayDebuggerCategory_AI::DrawOverheadInfo

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 500 · function

```
void FGameplayDebuggerCategory_AI::DrawOverheadInfo(AActor & DebugActor,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 500–516

```
502 Объявляет — const FVector OverheadLocation = DebugActor.GetActorLocation() + FVector(0, 0, DebugActor.GetSimpleCollisionHalfHeight());
503 Если (CanvasContext.IsLocationVisible(OverheadLocation))
505   Объявляет — FGameplayDebuggerCanvasContext OverheadContext(CanvasContext);
506   Записывает в OverheadContext.Font значение GEngine->GetSmallFont()
507   Записывает в OverheadContext.FontRenderInfo.bEnableShadow значение true
509   Объявляет — const FVector2D ScreenLoc = OverheadContext.ProjectLocation(OverheadLocation);
510   Объявляет — FString ActorDesc = FString::Printf(TEXT("{yellow}%s {white}%s"), *DataPack.ControllerName, *DataPack.PawnName);
512   Объявляет — float SizeX = 0.0f, SizeY = 0.0f;
513   Вызывает OverheadContext.MeasureString(ActorDesc, SizeX, SizeY)
514   Вызывает OverheadContext.PrintAt(static_cast<float>(ScreenLoc.X - (SizeX * 0.5f)), static_cast<float>(ScreenLoc.Y - (SizeY * 1.2f)), ActorDesc)
```

<a id="sym-1160104"></a>

## FGameplayDebuggerCategory_AI::DrawPawnIcons

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_AI.cpp, строка 518 · function

```
void FGameplayDebuggerCategory_AI::DrawPawnIcons(UWorld * World,AActor * DebugActor,APawn * SkipPawn,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 518–543

```
520 Объявляет — FString FailsafeIcon = "/Engine/EngineResources/AICON-Green.AICON-Green";
521 Перебор — for (const APawn* ItPawn : TActorRange<APawn>(World))
523   Если (SkipPawn != ItPawn)
525     Объявляет — const FVector IconLocation = ItPawn->GetActorLocation() + FVector(0, 0, ItPawn->GetSimpleCollisionHalfHeight());
526     Объявляет — const AAIController* ItAI = Cast<const AAIController>(ItPawn->GetController());
528     Объявляет — FString DebugIconPath = IsValid(ItAI) ? ItAI->GetDebugIcon() : FailsafeIcon;
529     Если (CanvasContext.IsLocationVisible(IconLocation) && DebugIconPath.Len())
531       Объявляет — UTexture2D* IconTexture = (UTexture2D*)StaticLoadObject(UTexture2D::StaticClass(), NULL, *DebugIconPath, NULL, LOAD_NoWarn | LOAD_Quiet, NULL);
532       Объявляет — FCanvasIcon CanvasIcon = UCanvas::MakeIcon(IconTexture);
533       Если (CanvasIcon.Texture)
535         Объявляет — const FVector2D ScreenLoc = CanvasContext.ProjectLocation(IconLocation);
536         Объявляет — const float IconSize = (DebugActor == ItPawn) ? 32.0f : 16.0f;
538         Вызывает CanvasContext.DrawIcon(FColor::White, CanvasIcon, static_cast<float>(ScreenLoc.X), static_cast<float>(ScreenLoc.Y - IconSize), IconSize / CanvasIcon.Texture->GetSurfaceWidth())
```

<a id="sym-1160105"></a>

## FGameplayDebuggerCategory_BehaviorTree::FGameplayDebuggerCategory_BehaviorTree

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 14 · function

```
FGameplayDebuggerCategory_BehaviorTree::FGameplayDebuggerCategory_BehaviorTree()
```

AST · строки 14–23

```
16 Вызывает SetDataPackReplication<FRepData>(&DataPack)
18 Объявляет — const FGameplayDebuggerInputHandlerConfig ScrollUpKeyConfig(TEXT("ScrollUp"), EKeys::Subtract.GetFName(), FGameplayDebuggerInputModifier::Shift);
19 Вызывает BindKeyPress(ScrollUpKeyConfig, this, &FGameplayDebuggerCategory_BehaviorTree::ScrollUp)
21 Объявляет — const FGameplayDebuggerInputHandlerConfig ScrollDownKeyConfig(TEXT("ScrollDown"), EKeys::Add.GetFName(), FGameplayDebuggerInputModifier::Shift);
22 Вызывает BindKeyPress(ScrollDownKeyConfig, this, &FGameplayDebuggerCategory_BehaviorTree::ScrollDown)
```

<a id="sym-1160106"></a>

## FGameplayDebuggerCategory_BehaviorTree::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 25 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_BehaviorTree::MakeInstance()
```

AST · строки 25–28

```
27 Возвращает MakeShareable(new FGameplayDebuggerCategory_BehaviorTree())
```

<a id="sym-1160107"></a>

## FGameplayDebuggerCategory_BehaviorTree::FRepData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 30 · function

```
void FGameplayDebuggerCategory_BehaviorTree::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 30–35

```
32 Операция — Ar << CompName
33 Операция — Ar << TreeDesc
34 Операция — Ar << BlackboardDesc
```

<a id="sym-1160108"></a>

## FGameplayDebuggerCategory_BehaviorTree::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 37 · function

```
void FGameplayDebuggerCategory_BehaviorTree::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 37–53

```
39 Объявляет — APawn* MyPawn = Cast<APawn>(DebugActor);
40 Объявляет — AAIController* MyController = MyPawn ? Cast<AAIController>(MyPawn->GetController()) : nullptr;
41 Объявляет — UBrainComponent* BrainComp = GetValid(MyController ? MyController->GetBrainComponent() : nullptr);
43 Если (BrainComp)
45   Записывает в DataPack.CompName значение BrainComp->GetName()
46   Записывает в DataPack.TreeDesc значение BrainComp->GetDebugInfoString()
48   Если (BrainComp->GetBlackboardComponent())
50     Записывает в DataPack.BlackboardDesc значение BrainComp->GetBlackboardComponent()->GetDebugInfoString(EBlackboardDescription::KeyWithValue)
```

<a id="sym-1160109"></a>

## FGameplayDebuggerCategory_BehaviorTree::DrawData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 55 · function

```
void FGameplayDebuggerCategory_BehaviorTree::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 55–92

```
57 Если (!DataPack.CompName.IsEmpty())
60   Вызывает CanvasContext.Printf(TEXT("Display: Use {yellow}[Shift+]{white} and {yellow}[Shift-]{white} to scroll the blackboard.\n"))
62   Вызывает CanvasContext.Printf(TEXT("Brain Component: {yellow}%s"), *DataPack.CompName)
63   Вызывает CanvasContext.Print(DataPack.TreeDesc)
65   Объявляет — TArray<FString> BlackboardLines;
66   Вызывает DataPack.BlackboardDesc.ParseIntoArrayLines(BlackboardLines, true)
68   Объявляет — const float SavedDefX = CanvasContext.DefaultX;
69   Объявляет — const float SavedPosY = CanvasContext.CursorY;
70   Записывает в CanvasContext.DefaultX значение CanvasContext.CursorX = 600.0f
71   Записывает в CanvasContext.CursorY значение CanvasContext.DefaultY
73   Цикл — for (int32 Idx = DisplayStartingIndex; Idx < BlackboardLines.Num(); Idx++)
75     Объявляет — int32 SeparatorIndex = INDEX_NONE;
76     Вызывает BlackboardLines[Idx].FindChar(TEXT(':'), SeparatorIndex)
78     Если (SeparatorIndex != INDEX_NONE && Idx)
80       Объявляет — FString ColoredLine = BlackboardLines[Idx].Left(SeparatorIndex + 1) + FString("{yellow}") + BlackboardLines[Idx].Mid(SeparatorIndex + 1);
81       Вызывает CanvasContext.Print(ColoredLine)
83     Иначе
85       Вызывает CanvasContext.Print(BlackboardLines[Idx])
89   Записывает в CanvasContext.DefaultX значение CanvasContext.CursorX = SavedDefX
90   Записывает в CanvasContext.CursorY значение SavedPosY
```

<a id="sym-1160110"></a>

## FGameplayDebuggerCategory_BehaviorTree::ScrollUp

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 94 · function

```
void FGameplayDebuggerCategory_BehaviorTree::ScrollUp()
```

AST · строки 94–97

```
96 Записывает в DisplayStartingIndex значение FMath::Max(DisplayStartingIndex - PagingOffset, 0)
```

<a id="sym-1160111"></a>

## FGameplayDebuggerCategory_BehaviorTree::ScrollDown

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.cpp, строка 99 · function

```
void FGameplayDebuggerCategory_BehaviorTree::ScrollDown()
```

AST · строки 99–108

```
101 Если (!DataPack.CompName.IsEmpty())
103   Объявляет — TArray<FString> BlackboardLines;
104   Вызывает DataPack.BlackboardDesc.ParseIntoArrayLines(BlackboardLines, /* Empty strings are not added to the array */ true)
106   Записывает в DisplayStartingIndex значение FMath::Min(DisplayStartingIndex + PagingOffset, BlackboardLines.Num())
```

<a id="sym-1160112"></a>

## FGameplayDebuggerCategory_EQS::FGameplayDebuggerCategory_EQS

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 27 · function

```
FGameplayDebuggerCategory_EQS::FGameplayDebuggerCategory_EQS()
```

AST · строки 27–43

```
29 Записывает в MaxQueries значение 5
30 Записывает в MaxItemTableRows значение 10
31 Записывает в ShownQueryIndex значение 0
32 Записывает в CollectDataInterval значение UE::GameplayDebuggerCategory_EQS::Tweakables::RefreshInterval
34 Объявляет — const FGameplayDebuggerInputHandlerConfig CycleConfig(TEXT("CycleQueries"), TEXT("Multiply"));
35 Объявляет — const FGameplayDebuggerInputHandlerConfig DetailsConfig(TEXT("ToggleDetails"), TEXT("Divide"));
37 Вызывает BindKeyPress(CycleConfig, this, &FGameplayDebuggerCategory_EQS::CycleShownQueries)
38 Вызывает BindKeyPress(DetailsConfig, this, &FGameplayDebuggerCategory_EQS::ToggleDetailView)
40 Ветка препроцессора — #if USE_EQS_DEBUGGER
41   Вызывает SetDataPackReplication<FRepData>(&DataPack)
```

<a id="sym-1160113"></a>

## FGameplayDebuggerCategory_EQS::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 45 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_EQS::MakeInstance()
```

AST · строки 45–48

```
47 Возвращает MakeShareable(new FGameplayDebuggerCategory_EQS())
```

<a id="sym-1160114"></a>

## FGameplayDebuggerCategory_EQS::FRepData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 51 · function

```
void FGameplayDebuggerCategory_EQS::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 51–54

```
53 Операция — Ar << QueryDebugData
```

<a id="sym-1160115"></a>

## FGameplayDebuggerCategory_EQS::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 57 · function

```
void FGameplayDebuggerCategory_EQS::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 57–101

```
59 Ветка препроцессора — #if USE_EQS_DEBUGGER
60   Объявляет — UWorld* World = GetDataWorld(OwnerPC, DebugActor);
61   Вызывает check(World)
63   Объявляет — UEnvQueryManager* QueryManager = UEnvQueryManager::GetCurrent(World);
64   Если (QueryManager == nullptr)
66     Завершает вызов без значения
69   Объявляет — TArray<FEQSDebugger::FEnvQueryInfo> AuthQueryData = QueryManager->GetDebugger().GetAllQueriesForOwner(DebugActor);
71   Объявляет — APawn* DebugPawn = Cast<APawn>(DebugActor);
72   Если (DebugPawn && DebugPawn->GetController())
74     Объявляет — const TArray<FEQSDebugger::FEnvQueryInfo>& AuthControllerQueryData = QueryManager->GetDebugger().GetAllQueriesForOwner(DebugPawn->GetController());
75     Вызывает AuthQueryData.Append(AuthControllerQueryData)
78   Операция — struct FEnvQuerySortNewFirst { bool operator()(const FEQSDebugger::FEnvQueryInfo& A, const FEQSDebugger::FEnvQueryInfo& B) const { return (A.Timestamp > B.Timestamp); } }
86   Вызывает AuthQueryData.Sort(FEnvQuerySortNewFirst())
88   Цикл — for (int32 Idx = 0; Idx < AuthQueryData.Num() && DataPack.QueryDebugData.Num() < MaxQueries; Idx++)
90     Объявляет — FEnvQueryInstance* QueryInstance = AuthQueryData[Idx].Instance.Get();
91     Если (QueryInstance)
93       Объявляет — EQSDebug::FQueryData DebugItem;
94       Вызывает UEnvQueryDebugHelpers::QueryToDebugData(*QueryInstance, DebugItem, MAX_int32)
95       Записывает в DebugItem.Timestamp значение AuthQueryData[Idx].Timestamp
97       Вызывает DataPack.QueryDebugData.Add(DebugItem)
```

<a id="sym-1160116"></a>

## FGameplayDebuggerCategory_EQS::CollectData::FEnvQuerySortNewFirst::operator ()

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 80 · function

```
bool FGameplayDebuggerCategory_EQS::CollectData::FEnvQuerySortNewFirst::operator ()(const FEQSDebugger::FEnvQueryInfo & A,const FEQSDebugger::FEnvQueryInfo & B) const
```

AST · строки 80–83

```
82 Возвращает (A.Timestamp > B.Timestamp)
```

<a id="sym-1160117"></a>

## FGameplayDebuggerCategory_EQS::OnDataPackReplicated

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 103 · function

```
void FGameplayDebuggerCategory_EQS::OnDataPackReplicated(int32 DataPackId)
```

AST · строки 103–113

```
105 Вызывает MarkRenderStateDirty()
107 Ветка препроцессора — #if USE_EQS_DEBUGGER
108   Если (!DataPack.QueryDebugData.IsValidIndex(ShownQueryIndex))
110     Записывает в ShownQueryIndex значение 0
```

<a id="sym-1160118"></a>

## FGameplayDebuggerCategory_EQS::CreateDebugSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 115 · function

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_EQS::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

AST · строки 115–135

```
117 Ветка препроцессора — #if USE_EQS_DEBUGGER
118   Если (DataPack.QueryDebugData.IsValidIndex(ShownQueryIndex) && (DataPack.QueryDebugData[ShownQueryIndex].SolidSpheres.Num() > 0 || DataPack.QueryDebugData[ShownQueryIndex].Texts.Num() > 0) && InComponent)
120     Объявляет — const EQSDebug::FQueryData& QueryData = DataPack.QueryDebugData[ShownQueryIndex];
121     Объявляет — const FString ViewFlagName = GetSceneProxyViewFlag();
122     Объявляет — FEQSSceneProxy* EQSSceneProxy = new FEQSSceneProxy(*InComponent, ViewFlagName, QueryData.SolidSpheres, QueryData.Texts);
124     Объявляет — auto* OutDelegateHelper2 = new FEQSRenderingDebugDrawDelegateHelper();
125     Вызывает OutDelegateHelper2->SetupFromProxy(EQSSceneProxy)
126     Вызывает OutDelegateHelper2->InitDelegateHelper(EQSSceneProxy)
127     Записывает в OutDelegateHelper значение OutDelegateHelper2
129     Возвращает EQSSceneProxy
133 Записывает в OutDelegateHelper значение nullptr
134 Возвращает nullptr
```

<a id="sym-1160119"></a>

## FGameplayDebuggerCategory_EQS::DrawData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 137 · function

```
void FGameplayDebuggerCategory_EQS::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 137–187

```
139 Ветка препроцессора — #if USE_EQS_DEBUGGER
140   Объявляет — UWorld* World = CanvasContext.GetWorld();
141   Если (World == nullptr)
143     Завершает вызов без значения
146   Объявляет — const FString HeaderDesc = (DataPack.QueryDebugData.Num() > 1) ? FString::Printf(TEXT("Queries: {yellow}%d{white}, press {yellow}[%s]{white} to cycle through"), DataPack.QueryDebugData.Num(), *GetInputHandlerDescription(0)) : FString::Printf(TEXT("Queries: {yellow}%d"), DataPack.QueryDebugData.Num());
150   Вызывает CanvasContext.Print(HeaderDesc)
151   Если (DataPack.QueryDebugData.Num() == 0)
153     Завершает вызов без значения
156   Цикл — for (int32 Idx = 0; Idx < DataPack.QueryDebugData.Num(); Idx++)
158     Объявляет — const EQSDebug::FQueryData& QueryData = DataPack.QueryDebugData[Idx];
160     Вызывает CanvasContext.Printf(TEXT("{%s}[%d] %s"), (Idx == ShownQueryIndex) ? *FGameplayDebuggerCanvasStrings::ColorNameEnabled : *FGameplayDebuggerCanvasStrings::ColorNameDisabled, QueryData.Id, *QueryData.Name)
165   Если (DataPack.QueryDebugData.IsValidIndex(ShownQueryIndex))
167     Объявляет — const EQSDebug::FQueryData& ShownQueryData = DataPack.QueryDebugData[ShownQueryIndex];
169     Вызывает CanvasContext.MoveToNewLine()
170     Вызывает CanvasContext.Printf(TEXT("Timestamp: {yellow}%.3f (~ %.2fs ago)"), ShownQueryData.Timestamp, World->TimeSince(ShownQueryData.Timestamp))
172     Объявляет — FString OptionsDesc("Options: ");
173     Цикл — for (int32 Idx = 0; Idx < ShownQueryData.Options.Num(); Idx++)
175       Обновляет OptionsDesc операцией += с (Idx == ShownQueryData.UsedOption) ? TEXT("[{green}") : TEXT("[")
176       Обновляет OptionsDesc операцией += с ShownQueryData.Options[Idx]
177       Обновляет OptionsDesc операцией += с (Idx == ShownQueryData.UsedOption) ? TEXT("{white}] ") : TEXT("] ")
179     Вызывает CanvasContext.Print(OptionsDesc)
181     Объявляет — const int32 DebugItemIdx = DrawLookedAtItem(ShownQueryData, OwnerPC, CanvasContext);
182     Вызывает DrawDetailedItemTable(ShownQueryData, DebugItemIdx, CanvasContext)
184   Ветка препроцессора — #else // USE_EQS_DEBUGGER
185     Вызывает CanvasContext.Print(FColor::Red, TEXT("Unable to gather EQS debug data, use build with USE_EQS_DEBUGGER enabled."))
```

<a id="sym-1160120"></a>

## FGameplayDebuggerCategory_EQS::DrawLookedAtItem

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 190 · function

```
int32 FGameplayDebuggerCategory_EQS::DrawLookedAtItem(const EQSDebug::FQueryData & QueryData,APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext) const
```

AST · строки 190–253

```
192 Объявляет — UWorld* World = CanvasContext.GetWorld();
193 Если (CanvasContext.Canvas == nullptr || World == nullptr)
195   Возвращает INDEX_NONE
198 Объявляет — const FVector CameraLocation = CanvasContext.Canvas->SceneView->ViewMatrices.GetViewOrigin();
199 Объявляет — const FVector CameraDirection = CanvasContext.Canvas->SceneView->GetViewDirection();
201 Объявляет — int32 BestItemIndex = INDEX_NONE;
202 Объявляет — FVector::FReal BestScore = TNumericLimits<FVector::FReal>::Min();
204 Цикл — for (int32 Idx = 0; Idx < QueryData.RenderDebugHelpers.Num(); Idx++)
206   Объявляет — const EQSDebug::FDebugHelper& ItemInfo = QueryData.RenderDebugHelpers[Idx];
207   Объявляет — const FVector DirToItem = ItemInfo.Location - CameraLocation;
208   Объявляет — FVector::FReal DistToItem = DirToItem.Size();
209   Если (FMath::IsNearlyZero(DistToItem))
211     Записывает в DistToItem значение 1.
214   Объявляет — const FVector::FReal ItemScore = FVector::DotProduct(DirToItem, CameraDirection) / DistToItem;
215   Если (ItemScore > BestScore)
217     Записывает в BestItemIndex значение Idx
218     Записывает в BestScore значение ItemScore
222 Если (BestItemIndex != INDEX_NONE)
224   Объявляет — const EQSDebug::FDebugHelper& DebugHelper = QueryData.RenderDebugHelpers[BestItemIndex];
225   Вызывает DrawDebugSphere(World, DebugHelper.Location, DebugHelper.Radius, 8, FColor::Red)
226   Вызывает DrawDebugCone(World, DebugHelper.Location, FVector(0, 0, 1), 100.0f, 0.1f, 0.1f, 8, FColor::Red)
228   Объявляет — const int32 FailedTestIndex = DebugHelper.FailedTestIndex;
229   Если (FailedTestIndex != INDEX_NONE)
231     Объявляет — const float BackgroundPadding = 1.0f;
232     Объявляет — FCanvasTileItem DescTileItem(FVector2D(0, 0), GWhiteTexture, FVector2D(CanvasContext.Canvas->SizeX, (CanvasContext.GetLineHeight() * 2) + (BackgroundPadding * 2)), FLinearColor(0, 0, 0, 0.6f));
233     Записывает в DescTileItem.BlendMode значение SE_BLEND_Translucent
234     Вызывает CanvasContext.DrawItem(DescTileItem, 0, CanvasContext.CursorY - BackgroundPadding)
236     Вызывает CanvasContext.Printf(FColor::Red, TEXT("Selected item (#%d, %s) failed test [%d]: {yellow}%s {LightBlue}(%s)"), BestItemIndex, QueryData.Items.IsValidIndex(BestItemIndex) ? *QueryData.Items[BestItemIndex].Desc : TEXT("INVALID"), FailedTestIndex, *QueryData.Tests[FailedTestIndex].ShortName, *QueryData.Tests[FailedTestIndex].Detailed)
243     Вызывает CanvasContext.Printf(TEXT("\t'%s' with score: %3.3f"), *DebugHelper.AdditionalInformation, DebugHelper.FailedScore)
245   Иначе
247     Вызывает CanvasContext.Printf(TEXT("Selected item: {yellow}%d"), BestItemIndex)
248     Вызывает CanvasContext.MoveToNewLine()
252 Возвращает BestItemIndex
```

<a id="sym-1160121"></a>

## FGameplayDebuggerCategory_EQS::DrawDetailedItemTable

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 263 · function

```
void FGameplayDebuggerCategory_EQS::DrawDetailedItemTable(const EQSDebug::FQueryData & QueryData,int32 LookedAtItemIndex,FGameplayDebuggerCanvasContext & CanvasContext) const
```

AST · строки 263–406

```
265 Вызывает CanvasContext.Printf(TEXT("Detailed table view: {%s}%s{white}, press {yellow}[%s]{white} to toggle"), bShowDetails ? *FGameplayDebuggerCanvasStrings::ColorNameEnabled : *FGameplayDebuggerCanvasStrings::ColorNameDisabled, bShowDetails ? TEXT("active") : TEXT("disabled"), *GetInputHandlerDescription(1))
270 Если (!bShowDetails)
272   Завершает вызов без значения
275 Объявляет — const float BackgroundPadding = 5.0f;
276 Объявляет — FCanvasTileItem TileItem(FVector2D(0, 0), GWhiteTexture, FVector2D(CanvasContext.Canvas->SizeX, FEQSDebugTable::RowHeight), FLinearColor::Black);
277 Объявляет — FLinearColor ColorOdd(0, 0, 0, 0.6f);
278 Объявляет — FLinearColor ColorEven(0, 0, 0.4f, 0.4f);
279 Объявляет — FLinearColor ColorHighlighted(0.2f, 0.2f, 0, 0.4f);
280 Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
282 Объявляет — const int32 MaxShownItems = FMath::Min(MaxItemTableRows, QueryData.Items.Num());
283 Если (!MaxShownItems)
285   Обновляет CanvasContext.CursorY операцией += с BackgroundPadding
286   Вызывает TileItem.SetColor(ColorOdd)
287   Вызывает CanvasContext.DrawItem(TileItem, 0, CanvasContext.CursorY)
288   Обновляет CanvasContext.CursorY операцией += с 3.0f
290   Вызывает CanvasContext.Printf(FColor::Yellow, TEXT("Num items: %d"), QueryData.NumValidItems)
291   Завершает вызов без значения
295 Объявляет — TArray<int32> ShownItems;
296 Цикл — for (int32 ItemIdx = 0; ItemIdx < MaxShownItems; ItemIdx++)
298   Вызывает ShownItems.Add(ItemIdx)
301 Если (LookedAtItemIndex != INDEX_NONE)
303   Цикл — for (int32 ItemIdx = 0; ItemIdx < QueryData.Items.Num(); ItemIdx++)
305     Если (QueryData.Items[ItemIdx].ItemIdx == LookedAtItemIndex)
307       Если (ItemIdx >= MaxShownItems)
309         Записывает в ShownItems[MaxShownItems - 1] значение ItemIdx
312       Выходит из ближайшего цикла или switch — break;
318 Объявляет — TArray<uint8> TestRelevancy;
319 Объявляет — int32 NumRelevantTests = 0;
321 Цикл — for (int32 TestIdx = 0; TestIdx < QueryData.Tests.Num(); TestIdx++)
323   Вызывает TestRelevancy.Add(0)
324   Цикл — for (int32 ItemIdx = 0; ItemIdx < MaxShownItems; ItemIdx++)
326     Объявляет — const EQSDebug::FItemData& ItemData = QueryData.Items[ShownItems[ItemIdx]];
327     Объявляет — const float TestScore = ItemData.TestValues.IsValidIndex(TestIdx) ? ItemData.TestScores[TestIdx] : 0.0f;
329     Объявляет — const bool bIsRelevant = (TestScore != 0.0f);
330     Если (bIsRelevant)
332       Операция — NumRelevantTests++
333       Записывает в TestRelevancy[TestIdx] значение 1
334       Выходит из ближайшего цикла или switch — break;
340 Объявляет — float MaxScoreNotNormalized = 0.0f;
341 Цикл — for (int32 TestIdx = 0; TestIdx < QueryData.Tests.Num(); TestIdx++)
343   Объявляет — const EQSDebug::FItemData& ItemData = QueryData.Items[0];
344   Объявляет — const float TestScore = ItemData.TestValues.IsValidIndex(TestIdx) ? ItemData.TestScores[TestIdx] : 0.0f;
345   Обновляет MaxScoreNotNormalized операцией += с TestScore
349 Обновляет CanvasContext.CursorY операцией += с BackgroundPadding
350 Объявляет — const float HeaderY = CanvasContext.CursorY + 3.0f;
351 Вызывает TileItem.SetColor(ColorOdd)
352 Вызывает CanvasContext.DrawItem(TileItem, 0, CanvasContext.CursorY)
354 Объявляет — float HeaderX = CanvasContext.CursorX;
355 Вызывает CanvasContext.PrintfAt(HeaderX, HeaderY, FColor::Yellow, TEXT("Num items: %d"), QueryData.NumValidItems)
356 Обновляет HeaderX операцией += с FEQSDebugTable::ItemDescriptionWidth
358 Вызывает CanvasContext.PrintAt(HeaderX, HeaderY, FColor::White, TEXT("Score"))
359 Обновляет HeaderX операцией += с FEQSDebugTable::ItemScoreWidth
361 Цикл — for (int32 Idx = 0; Idx < QueryData.Tests.Num(); Idx++)
363   Если (TestRelevancy[Idx])
365     Вызывает CanvasContext.PrintfAt(HeaderX, HeaderY, FColor::White, TEXT("Test %d"), Idx)
366     Обновляет HeaderX операцией += с FEQSDebugTable::TestScoreWidth
370 Обновляет CanvasContext.CursorY операцией += с FEQSDebugTable::RowHeight
373 Цикл — for (int32 Idx = 0; Idx < MaxShownItems; Idx++)
375   Объявляет — const int32 ItemIdx = ShownItems[Idx];
376   Объявляет — const bool bIsHighlighted = QueryData.Items[ItemIdx].ItemIdx == LookedAtItemIndex;
378   Вызывает TileItem.SetColor(bIsHighlighted ? ColorHighlighted : ((Idx % 2) ? ColorOdd : ColorEven))
379   Вызывает CanvasContext.DrawItem(TileItem, 0, CanvasContext.CursorY)
381   Вызывает DrawDetailedItemRow(QueryData.Items[ShownItems[Idx]], TestRelevancy, MaxScoreNotNormalized, CanvasContext)
382   Обновляет CanvasContext.CursorY операцией += с FEQSDebugTable::RowHeight
386 Объявляет — FCanvasTileItem DescTileItem(FVector2D(0, 0), GWhiteTexture, FVector2D(CanvasContext.Canvas->SizeX, (CanvasContext.GetLineHeight() * (NumRelevantTests + 1)) + (2 * BackgroundPadding)), FLinearColor(0, 0, 0, 0.2f));
387 Записывает в DescTileItem.BlendMode значение SE_BLEND_Translucent
388 Вызывает CanvasContext.DrawItem(DescTileItem, 0, CanvasContext.CursorY)
389 Обновляет CanvasContext.CursorY операцией += с BackgroundPadding
391 Если (NumRelevantTests)
393   Вызывает CanvasContext.Print(TEXT("Relevant tests from used option:"))
394   Цикл — for (int32 Idx = 0; Idx < QueryData.Tests.Num(); Idx++)
396     Если (TestRelevancy[Idx])
398       Вызывает CanvasContext.Printf(TEXT("Test %d = {yellow}%s {LightBlue}(%s)"), Idx, *QueryData.Tests[Idx].ShortName, *QueryData.Tests[Idx].Detailed)
402 Иначе
404   Вызывает CanvasContext.Print(TEXT("No relevant tests in used option."))
```

<a id="sym-1160122"></a>

## FGameplayDebuggerCategory_EQS::DrawDetailedItemRow

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 408 · function

```
void FGameplayDebuggerCategory_EQS::DrawDetailedItemRow(const EQSDebug::FItemData & ItemData,const TArray<uint8> & TestRelevancy,float MaxScore,FGameplayDebuggerCanvasContext & CanvasContext) const
```

AST · строки 408–474

```
410 Объявляет — const float PosY = CanvasContext.CursorY + 1.0f;
411 Объявляет — float PosX = CanvasContext.CursorX;
413 Объявляет — FString ItemDesc = ItemData.Desc;
414 Объявляет — float DescSizeX = 0.0f;
415 Объявляет — float DescSizeY = 0.0f;
416 Вызывает CanvasContext.MeasureString(ItemData.Desc, DescSizeX, DescSizeY)
418 Цикл — for (int32 DescIdx = ItemData.Desc.Len() - 1; (DescIdx > 0) && (DescSizeX > FEQSDebugTable::ItemDescriptionWidth); DescIdx--)
420   Записывает в ItemDesc значение ItemData.Desc.Left(DescIdx) + TEXT("...")
421   Вызывает CanvasContext.MeasureString(ItemDesc, DescSizeX, DescSizeY)
424 Вызывает CanvasContext.PrintAt(PosX, PosY, FColor::White, ItemDesc)
425 Обновляет PosX операцией += с FEQSDebugTable::ItemDescriptionWidth
427 Объявляет — const int32 NumTests = ItemData.TestScores.Num();
428 Объявляет — float TotalScoreNotNormalized = 0.0f;
429 Цикл — for (int32 Idx = 0; Idx < NumTests; Idx++)
431   Если (TestRelevancy[Idx])
433     Обновляет TotalScoreNotNormalized операцией += с ItemData.TestScores[Idx]
437 Объявляет — FCanvasTileItem ActiveTileItem(FVector2D(0, PosY + 15.0f), GWhiteTexture, FVector2D(0, 2.0f), FLinearColor::Yellow);
438 Объявляет — FCanvasTileItem BackTileItem(FVector2D(0, PosY + 15.0f), GWhiteTexture, FVector2D(0, 2.0f), FLinearColor(0.1f, 0.1f, 0.1f));
439 Объявляет — const float BarWidth = FEQSDebugTable::ItemScoreWidth - 2.0f;
441 Объявляет — const float Pct = (MaxScore > KINDA_SMALL_NUMBER) ? (TotalScoreNotNormalized / MaxScore) : 0.0f;
442 Записывает в ActiveTileItem.Position.X значение PosX
443 Записывает в ActiveTileItem.Size.X значение BarWidth * Pct
444 Записывает в BackTileItem.Position.X значение PosX + ActiveTileItem.Size.X
445 Записывает в BackTileItem.Size.X значение FMath::Max(BarWidth * (1.0f - Pct), 0.0f)
447 Вызывает CanvasContext.DrawItem(ActiveTileItem, (float)ActiveTileItem.Position.X, (float)ActiveTileItem.Position.Y)
448 Вызывает CanvasContext.DrawItem(BackTileItem, (float)BackTileItem.Position.X, (float)BackTileItem.Position.Y)
450 Вызывает CanvasContext.PrintfAt(PosX, PosY, FColor::Yellow, TEXT("%.2f"), TotalScoreNotNormalized)
451 Обновляет PosX операцией += с FEQSDebugTable::ItemScoreWidth
453 Объявляет — const FString RelevantScoreColor = "green";
454 Объявляет — const FString IgnoredScoreColor = FColor(0, 96, 0).ToString();
455 Объявляет — const FString RelevantValueColor = FColor(192, 192, 192).ToString();
456 Объявляет — const FString IgnoredValueColor = FColor(96, 96, 96).ToString();
458 Цикл — for (int32 Idx = 0; Idx < NumTests; Idx++)
460   Если (TestRelevancy[Idx])
462     Объявляет — const float ScoreW = ItemData.TestScores[Idx];
463     Объявляет — const float ScoreN = ItemData.TestValues[Idx];
464     Объявляет — const bool bIsIgnoredValue = FMath::IsNearlyZero(ScoreW);
465     Объявляет — const FString DescScoreN = (ScoreN == UEnvQueryTypes::SkippedItemValue) ? TEXT("SKIP") : FString::Printf(TEXT("%.2f"), ScoreN);
467     Вызывает CanvasContext.PrintfAt(PosX, PosY, TEXT("{%s}%.2f {%s}%s"), bIsIgnoredValue ? *IgnoredScoreColor : *RelevantScoreColor, ScoreW, bIsIgnoredValue ? *IgnoredValueColor : *RelevantValueColor, *DescScoreN)
471     Обновляет PosX операцией += с FEQSDebugTable::TestScoreWidth
```

<a id="sym-1160123"></a>

## FGameplayDebuggerCategory_EQS::CycleShownQueries

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 477 · function

```
void FGameplayDebuggerCategory_EQS::CycleShownQueries()
```

AST · строки 477–483

```
479 Ветка препроцессора — #if USE_EQS_DEBUGGER
480   Записывает в ShownQueryIndex значение (DataPack.QueryDebugData.Num() > 0) ? ((ShownQueryIndex + 1) % DataPack.QueryDebugData.Num()) : 0
482 Вызывает MarkRenderStateDirty()
```

<a id="sym-1160124"></a>

## FGameplayDebuggerCategory_EQS::ToggleDetailView

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_EQS.cpp, строка 485 · function

```
void FGameplayDebuggerCategory_EQS::ToggleDetailView()
```

AST · строки 485–488

```
487 Записывает в bShowDetails значение !bShowDetails
```

<a id="sym-1160125"></a>

## FNavLocalGridSceneProxy::GetTypeHash

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 26 · function

```
SIZE_T FNavLocalGridSceneProxy::GetTypeHash() const
```

AST · строки 26–30

```
28 Объявляет — static size_t UniquePointer;
29 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1160126"></a>

## FNavLocalGridSceneProxy::FNavLocalGridSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 32 · function

```
FNavLocalGridSceneProxy::FNavLocalGridSceneProxy(const UPrimitiveComponent * InComponent,const FGameplayDebuggerCategory_NavLocalGrid::FRepData & RepData,const FGameplayDebuggerCategory_NavLocalGrid::FRepAgentData & AgentData)
```

AST · строки 32–77

```
35 Инициализирует — : FDebugRenderSceneProxy(InComponent)
37 Цикл — for (int32 Idx = 0; Idx < RepData.Grids.Num(); Idx++)
39   Объявляет — const FGameplayDebuggerCategory_NavLocalGrid::FRepData::FGridData& GridData = RepData.Grids[Idx];
40   Вызывает StoreGridBounds(GridData.Bounds, BoundsMeshVerts, BoundsMeshIndices)
42   Цикл — for (int32 IdxX = 0; IdxX < GridData.NumCols; IdxX++)
44     Цикл — for (int32 IdxY = 0; IdxY < GridData.NumRows; IdxY++)
46       Объявляет — const int32 CellIndex = (IdxX * GridData.NumRows) + IdxY;
47       Объявляет — const bool bIsMarked = GridData.Cells[CellIndex] != 0;
48       Объявляет — const bool bIsOnPath = (AgentData.GridIdx == Idx) && AgentData.PathCells.Contains(CellIndex);
50       Если (bIsMarked)
52         Вызывает StoreGridCellFull(GridData.Bounds, FIntPoint(IdxX, IdxY), GridData.CellSize, MarkedCellMeshVerts, MarkedCellMeshIndices)
54       Иначе
54         Если (bIsOnPath)
56           Вызывает StoreGridCellLayer(GridData.Bounds, FIntPoint(IdxX, IdxY), GridData.CellSize, PathMeshVerts, PathMeshIndices)
58         Иначе
60           Вызывает StoreGridCellLayer(GridData.Bounds, FIntPoint(IdxX, IdxY), GridData.CellSize, FreeCellMeshVerts, FreeCellMeshIndices)
66 Если (RepData.Grids.IsValidIndex(AgentData.GridIdx))
68   Объявляет — const FGameplayDebuggerCategory_NavLocalGrid::FRepData::FGridData& GridData = RepData.Grids[AgentData.GridIdx];
69   Цикл — for (int32 Idx = 1; Idx < AgentData.PathCells.Num(); Idx++)
71     Объявляет — const FIntPoint P0(AgentData.PathCells[Idx - 1] / GridData.NumRows, AgentData.PathCells[Idx - 1] % GridData.NumRows);
72     Объявляет — const FIntPoint P1(AgentData.PathCells[Idx] / GridData.NumRows, AgentData.PathCells[Idx] % GridData.NumRows);
74     Вызывает StoreGridConnector(GridData.Bounds, P0, P1, GridData.CellSize, PathMeshVerts, PathMeshIndices)
```

<a id="sym-1160127"></a>

## FNavLocalGridSceneProxy::GetDynamicMeshElements

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 79 · function

```
void FNavLocalGridSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 79–129

```
81 Объявляет — static FColor BoundsColor(255, 255, 0, 128);
82 Объявляет — static FColor FreeCellColor(255, 255, 255, 16);
83 Объявляет — static FColor MarkedCellColor(255, 0, 0, 16);
84 Объявляет — static FColor PathColor(0, 255, 255, 128);
86 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
88   Если (VisibilityMap & (1 << ViewIndex))
90     Объявляет — const FSceneView* View = Views[ViewIndex];
92     Если (FreeCellMeshVerts.Num() > 0)
94       Объявляет — const FColoredMaterialRenderProxy* MeshColorInstance = &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>(GEngine->DebugMeshMaterial->GetRenderProxy(), FLinearColor(FreeCellColor));
95       Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
96       Вызывает MeshBuilder.AddVertices(FreeCellMeshVerts)
97       Вызывает MeshBuilder.AddTriangles(FreeCellMeshIndices)
98       Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MeshColorInstance, IntCastChecked<uint8>((int32)GetDepthPriorityGroup(View)), false, false, ViewIndex, Collector)
101     Если (MarkedCellMeshVerts.Num() > 0)
103       Объявляет — const FColoredMaterialRenderProxy* MeshColorInstance = &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>(GEngine->DebugMeshMaterial->GetRenderProxy(), FLinearColor(MarkedCellColor));
104       Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
105       Вызывает MeshBuilder.AddVertices(MarkedCellMeshVerts)
106       Вызывает MeshBuilder.AddTriangles(MarkedCellMeshIndices)
107       Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MeshColorInstance, IntCastChecked<uint8>((int32)GetDepthPriorityGroup(View)), false, false, ViewIndex, Collector)
110     Если (BoundsMeshVerts.Num() > 0)
112       Объявляет — const FColoredMaterialRenderProxy* MeshColorInstance = &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>(GEngine->DebugMeshMaterial->GetRenderProxy(), FLinearColor(BoundsColor));
113       Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
114       Вызывает MeshBuilder.AddVertices(BoundsMeshVerts)
115       Вызывает MeshBuilder.AddTriangles(BoundsMeshIndices)
116       Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MeshColorInstance, IntCastChecked<uint8>((int32)GetDepthPriorityGroup(View)), false, false, ViewIndex, Collector)
119     Если (PathMeshVerts.Num() > 0)
121       Объявляет — const FColoredMaterialRenderProxy* MeshColorInstance = &Collector.AllocateOneFrameResource<FColoredMaterialRenderProxy>(GEngine->DebugMeshMaterial->GetRenderProxy(), FLinearColor(PathColor));
122       Объявляет — FDynamicMeshBuilder MeshBuilder(View->GetFeatureLevel());
123       Вызывает MeshBuilder.AddVertices(PathMeshVerts)
124       Вызывает MeshBuilder.AddTriangles(PathMeshIndices)
125       Вызывает MeshBuilder.GetMesh(FMatrix::Identity, MeshColorInstance, IntCastChecked<uint8>((int32)GetDepthPriorityGroup(View)), false, false, ViewIndex, Collector)
```

<a id="sym-1160128"></a>

## FNavLocalGridSceneProxy::StoreTriIndices

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 133 · function

```
void FNavLocalGridSceneProxy::StoreTriIndices(int32 V0,int32 V1,int32 V2,int32 FirstVertIndex,TArray<uint32> & Indices)
```

AST · строки 133–138

```
135 Вызывает Indices.Add(FirstVertIndex + V0)
136 Вызывает Indices.Add(FirstVertIndex + V1)
137 Вызывает Indices.Add(FirstVertIndex + V2)
```

<a id="sym-1160129"></a>

## FNavLocalGridSceneProxy::StoreQuadIndices

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 140 · function

```
void FNavLocalGridSceneProxy::StoreQuadIndices(int32 V0,int32 V1,int32 V2,int32 V3,int32 FirstVertIndex,TArray<uint32> & Indices)
```

AST · строки 140–144

```
142 Вызывает StoreTriIndices(V0, V1, V2, FirstVertIndex, Indices)
143 Вызывает StoreTriIndices(V0, V2, V3, FirstVertIndex, Indices)
```

<a id="sym-1160130"></a>

## FNavLocalGridSceneProxy::StoreGridConnector

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 146 · function

```
void FNavLocalGridSceneProxy::StoreGridConnector(const FBox & GridBounds,const FIntPoint & P0,const FIntPoint & P1,const float CellSize,TArray<FDynamicMeshVertex> & Verts,TArray<uint32> & Indices)
```

AST · строки 146–163

```
148 Объявляет — const float Width = 5.0f;
150 Объявляет — const FVector Location0 = FVector(GridBounds.Min.X, GridBounds.Min.Y, GridBounds.Max.Z) + FVector(CellSize * (P0.X + 0.5f), CellSize * (P0.Y + 0.5f), 0);
151 Объявляет — const FVector Location1 = FVector(GridBounds.Min.X, GridBounds.Min.Y, GridBounds.Max.Z) + FVector(CellSize * (P1.X + 0.5f), CellSize * (P1.Y + 0.5f), 0);
152 Объявляет — const FVector DirFwd = (Location1 - Location0).GetSafeNormal();
153 Объявляет — const FVector DirRight = FVector::CrossProduct(DirFwd, FVector::UpVector);
155 Объявляет — const int32 FirstVertIdx = Verts.Num();
157 Вызывает Verts.Add(FDynamicMeshVertex((FVector3f)(Location0 - (DirRight * Width))))
158 Вызывает Verts.Add(FDynamicMeshVertex((FVector3f)(Location0 + (DirRight * Width))))
159 Вызывает Verts.Add(FDynamicMeshVertex((FVector3f)(Location1 - (DirRight * Width))))
160 Вызывает Verts.Add(FDynamicMeshVertex((FVector3f)(Location1 + (DirRight * Width))))
162 Вызывает StoreQuadIndices(0, 1, 3, 2, FirstVertIdx, Indices)
```

<a id="sym-1160131"></a>

## FNavLocalGridSceneProxy::StoreGridCellLayer

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 165 · function

```
void FNavLocalGridSceneProxy::StoreGridCellLayer(const FBox & GridBounds,const FIntPoint & CellIdx,const float CellSize,TArray<FDynamicMeshVertex> & Verts,TArray<uint32> & Indices)
```

AST · строки 165–182

```
167 Объявляет — const float CellGapSize = 5.0f;
169 Объявляет — const FVector CellMin = FVector(GridBounds.Min.X, GridBounds.Min.Y, GridBounds.Max.Z) + FVector(CellSize * CellIdx.X, CellSize * CellIdx.Y, 0);
170 Объявляет — const FBox CellBox(CellMin, CellMin + FVector(CellSize, CellSize, 0.0f));
171 Объявляет — const FVector Center = CellBox.GetCenter();
172 Объявляет — const FVector Extent = CellBox.GetExtent() - FVector(CellGapSize, CellGapSize, 0.);
174 Объявляет — const int32 FirstVertIdx = Verts.Num();
176 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
177 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
178 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
179 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
181 Вызывает StoreQuadIndices(0, 1, 3, 2, FirstVertIdx, Indices)
```

<a id="sym-1160132"></a>

## FNavLocalGridSceneProxy::StoreGridCellFull

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 184 · function

```
void FNavLocalGridSceneProxy::StoreGridCellFull(const FBox & GridBounds,const FIntPoint & CellIdx,const float CellSize,TArray<FDynamicMeshVertex> & Verts,TArray<uint32> & Indices)
```

AST · строки 184–211

```
186 Объявляет — const float CellGapSize = 5.0f;
188 Объявляет — const FVector CellMin = FVector(GridBounds.Min.X, GridBounds.Min.Y, GridBounds.Min.Z) + FVector(CellSize * CellIdx.X, CellSize * CellIdx.Y, 0);
189 Объявляет — const FBox CellBox(CellMin, CellMin + FVector(CellSize, CellSize, GridBounds.Max.Z - GridBounds.Min.Z));
190 Объявляет — const FVector Center = CellBox.GetCenter();
191 Объявляет — const FVector Extent = CellBox.GetExtent() - FVector(CellGapSize, CellGapSize, 0.f);
193 Объявляет — const int32 FirstVertIdx = Verts.Num();
195 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
196 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
197 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
198 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
199 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y, Center.Z + Extent.Z))))
200 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y, Center.Z + Extent.Z))))
201 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y, Center.Z + Extent.Z))))
202 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y, Center.Z + Extent.Z))))
204 Вызывает StoreQuadIndices(4, 5, 7, 6, FirstVertIdx, Indices)
205 Вызывает StoreQuadIndices(1, 3, 7, 5, FirstVertIdx, Indices)
206 Вызывает StoreQuadIndices(0, 1, 5, 4, FirstVertIdx, Indices)
208 Вызывает StoreQuadIndices(1, 0, 2, 3, FirstVertIdx, Indices)
209 Вызывает StoreQuadIndices(0, 4, 6, 2, FirstVertIdx, Indices)
210 Вызывает StoreQuadIndices(2, 6, 7, 3, FirstVertIdx, Indices)
```

<a id="sym-1160133"></a>

## FNavLocalGridSceneProxy::StoreGridBounds

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 213 · function

```
void FNavLocalGridSceneProxy::StoreGridBounds(const FBox & GridBounds,TArray<FDynamicMeshVertex> & Verts,TArray<uint32> & Indices)
```

AST · строки 213–289

```
215 Объявляет — const float FaceWidth = 5.0f;
217 Объявляет — const int32 FirstVertIdx = Verts.Num();
218 Объявляет — const FVector Center = GridBounds.GetCenter();
219 Объявляет — const FVector Extent = GridBounds.GetExtent();
221 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
222 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y, Center.Z - Extent.Z))))
223 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
224 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y, Center.Z - Extent.Z))))
225 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y, Center.Z + Extent.Z))))
226 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y, Center.Z + Extent.Z))))
227 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y, Center.Z + Extent.Z))))
228 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y, Center.Z + Extent.Z))))
230 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y - Extent.Y, Center.Z - Extent.Z + FaceWidth))))
231 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y - Extent.Y, Center.Z - Extent.Z + FaceWidth))))
232 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y - Extent.Y, Center.Z + Extent.Z - FaceWidth))))
233 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y - Extent.Y, Center.Z + Extent.Z - FaceWidth))))
235 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y + FaceWidth, Center.Z - Extent.Z + FaceWidth))))
236 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y - FaceWidth, Center.Z - Extent.Z + FaceWidth))))
237 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y - Extent.Y + FaceWidth, Center.Z + Extent.Z - FaceWidth))))
238 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X, Center.Y + Extent.Y - FaceWidth, Center.Z + Extent.Z - FaceWidth))))
240 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y - Extent.Y + FaceWidth, Center.Z + Extent.Z))))
241 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y - Extent.Y + FaceWidth, Center.Z + Extent.Z))))
242 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y + Extent.Y - FaceWidth, Center.Z + Extent.Z))))
243 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y + Extent.Y - FaceWidth, Center.Z + Extent.Z))))
245 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y + Extent.Y, Center.Z - Extent.Z + FaceWidth))))
246 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y + Extent.Y, Center.Z - Extent.Z + FaceWidth))))
247 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y + Extent.Y, Center.Z + Extent.Z - FaceWidth))))
248 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y + Extent.Y, Center.Z + Extent.Z - FaceWidth))))
250 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y + FaceWidth, Center.Z - Extent.Z + FaceWidth))))
251 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y - FaceWidth, Center.Z - Extent.Z + FaceWidth))))
252 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y - Extent.Y + FaceWidth, Center.Z + Extent.Z - FaceWidth))))
253 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X, Center.Y + Extent.Y - FaceWidth, Center.Z + Extent.Z - FaceWidth))))
255 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y - Extent.Y + FaceWidth, Center.Z - Extent.Z))))
256 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y - Extent.Y + FaceWidth, Center.Z - Extent.Z))))
257 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X - Extent.X + FaceWidth, Center.Y + Extent.Y - FaceWidth, Center.Z - Extent.Z))))
258 Вызывает Verts.Add(FDynamicMeshVertex(UE::LWC::NarrowWorldPositionChecked(FVector(Center.X + Extent.X - FaceWidth, Center.Y + Extent.Y - FaceWidth, Center.Z - Extent.Z))))
260 Вызывает StoreQuadIndices(0, 1, 9, 8, FirstVertIdx, Indices)
261 Вызывает StoreQuadIndices(1, 5, 11, 9, FirstVertIdx, Indices)
262 Вызывает StoreQuadIndices(5, 4, 10, 11, FirstVertIdx, Indices)
263 Вызывает StoreQuadIndices(4, 0, 8, 10, FirstVertIdx, Indices)
265 Вызывает StoreQuadIndices(1, 3, 13, 12, FirstVertIdx, Indices)
266 Вызывает StoreQuadIndices(3, 7, 15, 13, FirstVertIdx, Indices)
267 Вызывает StoreQuadIndices(7, 5, 14, 15, FirstVertIdx, Indices)
268 Вызывает StoreQuadIndices(5, 1, 12, 14, FirstVertIdx, Indices)
270 Вызывает StoreQuadIndices(4, 5, 17, 16, FirstVertIdx, Indices)
271 Вызывает StoreQuadIndices(5, 7, 19, 17, FirstVertIdx, Indices)
272 Вызывает StoreQuadIndices(7, 6, 18, 19, FirstVertIdx, Indices)
273 Вызывает StoreQuadIndices(6, 4, 16, 18, FirstVertIdx, Indices)
275 Вызывает StoreQuadIndices(3, 2, 20, 21, FirstVertIdx, Indices)
276 Вызывает StoreQuadIndices(7, 3, 21, 23, FirstVertIdx, Indices)
277 Вызывает StoreQuadIndices(6, 7, 23, 22, FirstVertIdx, Indices)
278 Вызывает StoreQuadIndices(2, 6, 22, 20, FirstVertIdx, Indices)
280 Вызывает StoreQuadIndices(2, 0, 24, 25, FirstVertIdx, Indices)
281 Вызывает StoreQuadIndices(6, 2, 25, 27, FirstVertIdx, Indices)
282 Вызывает StoreQuadIndices(4, 6, 27, 26, FirstVertIdx, Indices)
283 Вызывает StoreQuadIndices(0, 4, 26, 24, FirstVertIdx, Indices)
285 Вызывает StoreQuadIndices(1, 0, 28, 29, FirstVertIdx, Indices)
286 Вызывает StoreQuadIndices(3, 1, 29, 31, FirstVertIdx, Indices)
287 Вызывает StoreQuadIndices(2, 3, 31, 30, FirstVertIdx, Indices)
288 Вызывает StoreQuadIndices(0, 2, 30, 28, FirstVertIdx, Indices)
```

<a id="sym-1160134"></a>

## FNavLocalGridSceneProxy::GetViewRelevance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 291 · function

```
FPrimitiveViewRelevance FNavLocalGridSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 291–298

```
293 Объявляет — FPrimitiveViewRelevance Result;
294 Записывает в Result.bDrawRelevance значение IsShown(View)
295 Записывает в Result.bDynamicRelevance значение true
296 Записывает в Result.bNormalTranslucency значение Result.bSeparateTranslucency = IsShown(View)
297 Возвращает Result
```

<a id="sym-1160135"></a>

## FNavLocalGridSceneProxy::GetMemoryFootprint

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 300 · function

```
uint32 FNavLocalGridSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 300–303

```
302 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-1160136"></a>

## FNavLocalGridSceneProxy::GetAllocatedSize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 305 · function

```
uint32 FNavLocalGridSceneProxy::GetAllocatedSize(void) const
```

AST · строки 305–314

```
307 Объявляет — const SIZE_T AllocatedSize = FDebugRenderSceneProxy::GetAllocatedSize() + FreeCellMeshVerts.GetAllocatedSize() + FreeCellMeshIndices.GetAllocatedSize() + MarkedCellMeshVerts.GetAllocatedSize() + MarkedCellMeshIndices.GetAllocatedSize() + BoundsMeshVerts.GetAllocatedSize() + BoundsMeshIndices.GetAllocatedSize() + PathMeshVerts.GetAllocatedSize() + PathMeshIndices.GetAllocatedSize();
313 Возвращает IntCastChecked<uint32>(AllocatedSize)
```

<a id="sym-1160137"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FGameplayDebuggerCategory_NavLocalGrid

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 331 · function

```
FGameplayDebuggerCategory_NavLocalGrid::FGameplayDebuggerCategory_NavLocalGrid()
```

AST · строки 331–339

```
333 Вызывает SetDataPackReplication<FRepData>(&DataPack, EGameplayDebuggerDataPack::Persistent)
334 Вызывает SetDataPackReplication<FRepAgentData>(&AgentDataPack)
336 Записывает в bShowUpdateTimer значение false
337 Записывает в bShowDataPackReplication значение true
338 Записывает в bShowOnlyWithDebugActor значение false
```

<a id="sym-1160138"></a>

## FGameplayDebuggerCategory_NavLocalGrid::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 341 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_NavLocalGrid::MakeInstance()
```

AST · строки 341–344

```
343 Возвращает MakeShareable(new FGameplayDebuggerCategory_NavLocalGrid())
```

<a id="sym-1160139"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FRepData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 346 · function

```
void FGameplayDebuggerCategory_NavLocalGrid::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 346–367

```
348 Операция — Ar << NumSources
350 Объявляет — int32 NumGrids = Grids.Num();
351 Операция — Ar << NumGrids
352 Если (Ar.IsLoading())
354   Вызывает Grids.SetNum(NumGrids)
357 Цикл — for (int32 Idx = 0; Idx < NumGrids; Idx++)
359   Объявляет — FGridData& Data = Grids[Idx];
360   Операция — Ar << Data.Bounds
361   Операция — Ar << Data.CellSize
362   Операция — Ar << Data.NumRows
363   Операция — Ar << Data.NumCols
365   Вызывает Data.Cells.BulkSerialize(Ar)
```

<a id="sym-1160140"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FRepAgentData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 369 · function

```
void FGameplayDebuggerCategory_NavLocalGrid::FRepAgentData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 369–373

```
371 Операция — Ar << PathCells
372 Операция — Ar << GridIdx
```

<a id="sym-1160141"></a>

## FGameplayDebuggerCategory_NavLocalGrid::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 375 · function

```
void FGameplayDebuggerCategory_NavLocalGrid::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 375–423

```
377 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(OwnerPC);
378 Если (GridManager && GridManager->GetVersion() != DataPack.VersionNum)
380   Записывает в DataPack.VersionNum значение GridManager->GetVersion()
381   Записывает в DataPack.NumSources значение GridManager->GetNumSources()
382   Вызывает DataPack.Grids.SetNum(GridManager->GetNumGrids())
384   Цикл — for (int32 Idx = 0; Idx < GridManager->GetNumGrids(); Idx++)
386     Объявляет — const FNavLocalGridData& GridData = GridManager->GetGridData(Idx);
387     Объявляет — FRepData::FGridData& DebugGrid = DataPack.Grids[Idx];
389     Записывает в DebugGrid.Bounds значение GridData.WorldBounds
390     Записывает в DebugGrid.CellSize значение GridData.GridCellSize
391     Записывает в DebugGrid.NumCols значение (int32)GridData.GridSize.Width
392     Записывает в DebugGrid.NumRows значение (int32)GridData.GridSize.Height
394     Объявляет — const uint32 NumGridCells = GridData.GetCellsCount();
395     Вызывает DebugGrid.Cells.SetNum(NumGridCells)
396     Цикл — for (uint32 CellIdx = 0; CellIdx < NumGridCells; CellIdx++)
398       Записывает в DebugGrid.Cells[CellIdx] значение GridData.GetCellAtIndexUnsafe(CellIdx)
403 Объявляет — const APawn* DebugPawn = Cast<APawn>(DebugActor);
404 Объявляет — const AAIController* DebugAI = DebugPawn ? Cast<AAIController>(DebugPawn->GetController()) : nullptr;
405 Объявляет — const UGridPathFollowingComponent* GridPathComp = DebugAI ? Cast<UGridPathFollowingComponent>(DebugAI->GetPathFollowingComponent()) : nullptr;
406 Если (GridPathComp && GridPathComp->HasActiveGrid() && GridManager)
408   Объявляет — const int32 CurrentGridIdx = GridPathComp->GetActiveGridIdx();
409   Если (CurrentGridIdx >= 0 && CurrentGridIdx < GridManager->GetNumGrids())
411     Записывает в AgentDataPack.GridIdx значение CurrentGridIdx
413     Объявляет — TArray<FVector> PathPoints = GridPathComp->GetGridPathPoints();
414     Объявляет — const FNavLocalGridData& GridData = GridManager->GetGridData(AgentDataPack.GridIdx);
416     Вызывает AgentDataPack.PathCells.SetNum(PathPoints.Num())
417     Цикл — for (int32 Idx = 0; Idx < PathPoints.Num(); Idx++)
419       Записывает в AgentDataPack.PathCells[Idx] значение GridData.GetCellIndex(PathPoints[Idx])
```

<a id="sym-1160142"></a>

## FGameplayDebuggerCategory_NavLocalGrid::DrawData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 425 · function

```
void FGameplayDebuggerCategory_NavLocalGrid::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 425–428

```
427 Вызывает CanvasContext.Printf(TEXT("Num sources: {%s}%d"), DataPack.NumSources ? TEXT("yellow") : TEXT("red"), DataPack.NumSources)
```

<a id="sym-1160143"></a>

## FGameplayDebuggerCategory_NavLocalGrid::CreateDebugSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 430 · function

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_NavLocalGrid::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

AST · строки 430–434

```
432 Записывает в OutDelegateHelper значение nullptr
433 Возвращает new FNavLocalGridSceneProxy(InComponent, DataPack, AgentDataPack)
```

<a id="sym-1160144"></a>

## FGameplayDebuggerCategory_NavLocalGrid::OnDataPackReplicated

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.cpp, строка 436 · function

```
void FGameplayDebuggerCategory_NavLocalGrid::OnDataPackReplicated(int32 DataPackId)
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 436–439

```
438 Вызывает MarkRenderStateDirty()
```

<a id="sym-1160145"></a>

## FGameplayDebuggerCategory_Navmesh::FGameplayDebuggerCategory_Navmesh

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 38 · function

```
FGameplayDebuggerCategory_Navmesh::FGameplayDebuggerCategory_Navmesh()
```

AST · строки 38–53

```
40 Записывает в bShowOnlyWithDebugActor значение false
41 Записывает в bShowDataPackReplication значение true
42 Записывает в CollectDataInterval значение FGameplayDebuggerCategoryNavmeshTweakables::RefreshInterval
43 Вызывает SetDataPackReplication<FNavMeshSceneProxyData>(&NavmeshRenderData)
44 Вызывает SetDataPackReplication<FRepData>(&DataPack)
46 Объявляет — const FGameplayDebuggerInputHandlerConfig CycleActorReference(TEXT("Cycle Actor Reference"), TEXT("Subtract"), FGameplayDebuggerInputModifier::Shift);
47 Объявляет — const FGameplayDebuggerInputHandlerConfig CycleNavigationData(TEXT("Cycle NavData"), TEXT("Add"), FGameplayDebuggerInputModifier::Shift);
48 Объявляет — const FGameplayDebuggerInputHandlerConfig LockReferenceLocation(TEXT("Lock Reference Location"), TEXT("Multiply"), FGameplayDebuggerInputModifier::Shift);
50 Вызывает BindKeyPress(CycleActorReference, this, &FGameplayDebuggerCategory_Navmesh::CycleActorReference, EGameplayDebuggerInputMode::Replicated)
51 Вызывает BindKeyPress(CycleNavigationData, this, &FGameplayDebuggerCategory_Navmesh::CycleNavData, EGameplayDebuggerInputMode::Replicated)
52 Вызывает BindKeyPress(LockReferenceLocation, this, &FGameplayDebuggerCategory_Navmesh::ToggleLockedReferenceLocation, EGameplayDebuggerInputMode::Replicated)
```

<a id="sym-1160146"></a>

## FGameplayDebuggerCategory_Navmesh::CycleNavData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 55 · function

```
void FGameplayDebuggerCategory_Navmesh::CycleNavData()
```

AST · строки 55–59

```
57 Записывает в bSwitchToNextNavigationData значение true
58 Вызывает ForceImmediateCollect()
```

<a id="sym-1160147"></a>

## FGameplayDebuggerCategory_Navmesh::CycleActorReference

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 61 · function

```
void FGameplayDebuggerCategory_Navmesh::CycleActorReference()
```

AST · строки 61–79

```
63 Выбор ветви — switch (ActorReferenceMode)
65   Ветка EActorReferenceMode::PlayerActorOnly
67     Выходит из ближайшего цикла или switch — break;
69   Ветка EActorReferenceMode::DebugActor
70     Записывает в ActorReferenceMode значение EActorReferenceMode::PlayerActor
71     Вызывает ForceImmediateCollect()
72     Выходит из ближайшего цикла или switch — break;
74   Ветка EActorReferenceMode::PlayerActor
75     Записывает в ActorReferenceMode значение EActorReferenceMode::DebugActor
76     Вызывает ForceImmediateCollect()
77     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160148"></a>

## FGameplayDebuggerCategory_Navmesh::ToggleLockedReferenceLocation

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 81 · function

```
void FGameplayDebuggerCategory_Navmesh::ToggleLockedReferenceLocation()
```

Выполняет присваивание bToggleLockedReferenceLocation из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 81–84

```
83 Записывает в bToggleLockedReferenceLocation значение true
```

<a id="sym-1160149"></a>

## FGameplayDebuggerCategory_Navmesh::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 86 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Navmesh::MakeInstance()
```

AST · строки 86–89

```
88 Возвращает MakeShareable(new FGameplayDebuggerCategory_Navmesh())
```

<a id="sym-1160150"></a>

## FGameplayDebuggerCategory_Navmesh::FRepData::Serialize

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 91 · function

```
void FGameplayDebuggerCategory_Navmesh::FRepData::Serialize(FArchive & Ar)
```

Границы Ctags · строки 91–119

```
93 Операция — Ar << NumDirtyAreas
94 Операция — Ar << NumRunningTasks
95 Операция — Ar << NumRemainingTasks
96 Операция — Ar << NavDataName
98 Операция — Ar << LockedReferenceLocation
100 Операция — Ar << NavBuildLockStatusDesc
101 Операция — Ar << SupportedAgents
102 Операция — Ar << NumSuspendedDirtyAreas
103 Операция — Ar << bIsNavBuildLocked
104 Операция — Ar << bIsNavOctreeLocked
105 Операция — Ar << bIsNavDataRebuildingSuspended
107 Объявляет — uint8 Flags = ((bCanChangeReference ? 1 : 0) << 0) | ((bCanCycleNavigationData ? 1 : 0) << 1) | ((bIsUsingPlayerActor ? 1 : 0) << 2) | ((bReferenceTooFarFromNavData ? 1 : 0) << 3);
113 Операция — Ar << Flags
115 Записывает в bCanChangeReference значение (Flags & (1 << 0)) != 0
116 Записывает в bCanCycleNavigationData значение (Flags & (1 << 1)) != 0
117 Записывает в bIsUsingPlayerActor значение (Flags & (1 << 2)) != 0
118 Записывает в bReferenceTooFarFromNavData значение (Flags & (1 << 3)) != 0
```

<a id="sym-1160151"></a>

## FGameplayDebuggerCategory_Navmesh::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 121 · function

```
void FGameplayDebuggerCategory_Navmesh::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 121–237

```
123 Объявляет — UNavigationSystemV1* NavSys = nullptr;
124 Объявляет — ANavigationData* NavData = nullptr;
125 Объявляет — const APawn* RefPawn = nullptr;
126 Объявляет — int32 NumNavData = 0;
128 Если (OwnerPC != nullptr)
130   Записывает в NavSys значение FNavigationSystem::GetCurrent<UNavigationSystemV1>(OwnerPC->GetWorld())
131   Если (NavSys)
133     Записывает в DataPack.NumDirtyAreas значение NavSys->GetNumDirtyAreas()
134     Записывает в DataPack.NumRunningTasks значение NavSys->GetNumRunningBuildTasks()
135     Записывает в DataPack.NumRemainingTasks значение NavSys->GetNumRemainingBuildTasks()
136     Записывает в DataPack.bIsNavOctreeLocked значение NavSys->IsNavigationOctreeLocked()
137     Записывает в DataPack.bIsNavBuildLocked значение NavSys->IsNavigationBuildingLocked()
138     Записывает в DataPack.NavBuildLockStatusDesc значение FString("Unknown")
139     Если (NavSys->IsNavigationBuildingLocked(ENavigationBuildLock::InitialLock))
141       Записывает в DataPack.NavBuildLockStatusDesc значение FString("Initial Lock")
143     Иначе
143       Если (NavSys->IsNavigationBuildingLocked(ENavigationBuildLock::Custom))
145         Записывает в DataPack.NavBuildLockStatusDesc значение FString("Custom Lock")
147       Иначе
147         Если (NavSys->IsNavigationBuildingLocked(ENavigationBuildLock::NoUpdateInEditor))
149           Записывает в DataPack.NavBuildLockStatusDesc значение FString("NoUpdateInEditor Lock")
151         Иначе
151           Если (NavSys->IsNavigationBuildingLocked(ENavigationBuildLock::NoUpdateInPIE))
153             Записывает в DataPack.NavBuildLockStatusDesc значение FString("NoUpdateInPIE Lock")
155     Перебор — for (const FNavDataConfig& NavigationData : NavSys->GetSupportedAgents())
157       Если (NavigationData.IsValid())
159         Записывает в DataPack.SupportedAgents значение FString::Printf(TEXT("%s%s%s"), *DataPack.SupportedAgents, DataPack.SupportedAgents.IsEmpty() ? TEXT("") : TEXT(" | "), *NavigationData.Name.ToString())
163     Записывает в NumNavData значение NavSys->NavDataSet.Num()
165     Объявляет — APawn* DebugActorAsPawn = Cast<APawn>(DebugActor);
170     Если (ActorReferenceMode == EActorReferenceMode::PlayerActorOnly && DebugActorAsPawn != nullptr)
172       Записывает в ActorReferenceMode значение EActorReferenceMode::DebugActor
174     Иначе
174       Если (ActorReferenceMode != EActorReferenceMode::PlayerActorOnly && DebugActorAsPawn == nullptr)
176         Записывает в ActorReferenceMode значение EActorReferenceMode::PlayerActorOnly
179     Если (bSwitchToNextNavigationData || NavDataIndexToDisplay == INDEX_NONE)
181       Записывает в NavDataIndexToDisplay значение (NumNavData > 0) ? FMath::Max(0, ++NavDataIndexToDisplay % NumNavData) : INDEX_NONE
182       Записывает в bSwitchToNextNavigationData значение false
185     Если (NavSys->NavDataSet.IsValidIndex(NavDataIndexToDisplay))
187       Записывает в NavData значение NavSys->NavDataSet[NavDataIndexToDisplay]
188       Записывает в DataPack.bIsNavDataRebuildingSuspended значение NavData->IsRebuildingSuspended()
189       Записывает в DataPack.NumSuspendedDirtyAreas значение NavData->GetNumSuspendedDirtyAreas()
192     Если (ActorReferenceMode == EActorReferenceMode::DebugActor)
194       Записывает в RefPawn значение DebugActorAsPawn
197       Если (PrevDebugActorReference != RefPawn)
199         Объявляет — const FNavAgentProperties& NavAgentProperties = RefPawn->GetNavAgentPropertiesRef();
200         Записывает в NavData значение NavSys->GetNavDataForProps(NavAgentProperties, RefPawn->GetNavAgentLocation())
201         Записывает в NavDataIndexToDisplay значение NavSys->NavDataSet.Find(NavData)
203         Записывает в PrevDebugActorReference значение RefPawn
206     Иначе
208       Записывает в RefPawn значение OwnerPC ? OwnerPC->GetPawnOrSpectator() : nullptr
213 Если (bToggleLockedReferenceLocation)
215   Записывает в LockedReferenceLocation значение (!LockedReferenceLocation.IsSet() && RefPawn) ? RefPawn->GetActorLocation() : TOptional<FVector>()
216   Записывает в bToggleLockedReferenceLocation значение false
218 Записывает в DataPack.LockedReferenceLocation значение LockedReferenceLocation.Get(FNavigationSystem::InvalidLocation)
220 Если (NavData)
222   Записывает в DataPack.bIsUsingPlayerActor значение (ActorReferenceMode != EActorReferenceMode::DebugActor)
223   Записывает в DataPack.bCanChangeReference значение (ActorReferenceMode != EActorReferenceMode::PlayerActorOnly)
224   Записывает в DataPack.bCanCycleNavigationData значение (NumNavData > 1)
226   Если (NumNavData > 1)
228     Записывает в DataPack.NavDataName значение FString::Printf(TEXT("[%d/%d] %s"), NavDataIndexToDisplay + 1, NumNavData, *NavData->GetFName().ToString())
230   Иначе
232     Записывает в DataPack.NavDataName значение NavData->GetFName().ToString()
236 Вызывает CollectNavigationData(NavSys, NavData, RefPawn)
```

<a id="sym-1160152"></a>

## FGameplayDebuggerCategory_Navmesh::CollectNavigationData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 239 · function

```
void FGameplayDebuggerCategory_Navmesh::CollectNavigationData(const UNavigationSystemV1 * NavSys,const ANavigationData * NavData,const APawn * RefPawn)
```

AST · строки 239–243

```
241 Объявляет — const FVector RefLocation = LockedReferenceLocation.Get(RefPawn ? RefPawn->GetActorLocation() : FNavigationSystem::InvalidLocation);
242 Вызывает CollectNavigationData(NavSys, NavData, RefLocation)
```

<a id="sym-1160153"></a>

## FGameplayDebuggerCategory_Navmesh::CollectNavigationData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 245 · function

```
void FGameplayDebuggerCategory_Navmesh::CollectNavigationData(const UNavigationSystemV1 * NavSys,const ANavigationData * NavData,const FVector & RefLocation)
```

AST · строки 245–287

```
247 Ветка препроцессора — #if WITH_RECAST
248   Объявляет — const ARecastNavMesh* RecastNavMesh = Cast<const ARecastNavMesh>(NavData);
249   Если (RecastNavMesh && RefLocation != FNavigationSystem::InvalidLocation)
254     Объявляет — TArray<FIntPoint> TileDeltas;
255     Вызывает RetrieveRelativeTilesToDisplay(TileDeltas)
257     Объявляет — int32 TargetTileX = 0;
258     Объявляет — int32 TargetTileY = 0;
259     Вызывает RecastNavMesh->GetNavMeshTileXY(RefLocation, TargetTileX, TargetTileY)
261     Объявляет — TArray<FNavTileRef> TileSet;
262     Перебор — for (const FIntPoint& TileDelta : TileDeltas)
264       Объявляет — const int32 NeiX = TargetTileX + TileDelta.X;
265       Объявляет — const int32 NeiY = TargetTileY + TileDelta.Y;
266       Вызывает RecastNavMesh->GetNavMeshTilesAt(NeiX, NeiY, TileSet)
269     Объявляет — const int32 DetailFlags = (1 << static_cast<int32>(ENavMeshDetailFlags::PolyEdges)) | (1 << static_cast<int32>(ENavMeshDetailFlags::FilledPolys)) | (1 << static_cast<int32>(ENavMeshDetailFlags::NavLinks)) | (FGameplayDebuggerCategoryNavmeshTweakables::bDrawExcludedFlags ? (1 << static_cast<int32>(ENavMeshDetailFlags::MarkForbiddenPolys)) : 0);
276     Записывает в DataPack.bReferenceTooFarFromNavData значение (TileSet.Num() == 0)
277     Если (DataPack.bReferenceTooFarFromNavData)
279       Вызывает NavmeshRenderData.Reset()
281     Иначе
283       Вызывает NavmeshRenderData.GatherData(RecastNavMesh, DetailFlags, TileSet)
```

<a id="sym-1160154"></a>

## FGameplayDebuggerCategory_Navmesh::RetrieveRelativeTilesToDisplay

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 289 · function

```
void FGameplayDebuggerCategory_Navmesh::RetrieveRelativeTilesToDisplay(TArray<FIntPoint> & OutTileDelta)
```

AST · строки 289–303

```
291 Объявляет — int32 NumTilesPerSide = FMath::Max(FGameplayDebuggerCategoryNavmeshTweakables::DisplaySize, 1);
292 Обновляет NumTilesPerSide операцией += с (NumTilesPerSide % 2 == 0) ? 1 : 0
294 Объявляет — const int32 NumTilesToDisplay = NumTilesPerSide * NumTilesPerSide;
296 Вызывает OutTileDelta.AddUninitialized(NumTilesToDisplay)
298 Объявляет — const int32 MinIdx = -(NumTilesPerSide >> 1);
299 Цикл — for (int32 i=0; i < NumTilesToDisplay; ++i)
301   Записывает в OutTileDelta[i] значение FIntPoint(MinIdx + (i % NumTilesPerSide), MinIdx + (i / NumTilesPerSide))
```

<a id="sym-1160155"></a>

## FGameplayDebuggerCategory_Navmesh::DrawData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 305 · function

```
void FGameplayDebuggerCategory_Navmesh::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

AST · строки 305–349

```
307 Вызывает CanvasContext.Printf(TEXT("Num dirty areas: {%s}%d"), DataPack.NumDirtyAreas > 0 ? TEXT("red") : TEXT("green"), DataPack.NumDirtyAreas)
308 Вызывает CanvasContext.Printf(TEXT("Tile jobs running/remaining: %d / %d"), DataPack.NumRunningTasks, DataPack.NumRemainingTasks)
310 Если (DataPack.bIsNavBuildLocked)
312   Вызывает CanvasContext.Printf(TEXT("Navigation Update is locked! Reason = '%s'. Navigation changes to the map are discarded."), *DataPack.NavBuildLockStatusDesc)
315 Если (DataPack.bIsNavOctreeLocked)
317   Вызывает CanvasContext.Printf(TEXT("Navigation Octree is locked! Changes to the map are not getting stored."))
320 Если (DataPack.bIsNavDataRebuildingSuspended)
322   Вызывает CanvasContext.Printf(TEXT("Navigation Data Generation is suspended! New dirty areas are queued (NumSuspendedDirtyAreas=%d)"), DataPack.NumSuspendedDirtyAreas)
325 Если (!DataPack.SupportedAgents.IsEmpty())
327   Вызывает CanvasContext.Printf(TEXT("Supported Agents: %s"), *DataPack.SupportedAgents)
330 Если (!DataPack.NavDataName.IsEmpty())
332   Вызывает CanvasContext.Printf(TEXT("Navigation Data: {silver}%s%s"), *DataPack.NavDataName, DataPack.bReferenceTooFarFromNavData ? TEXT(" (too far from navmesh)") : TEXT(""))
335 Если (DataPack.bCanCycleNavigationData)
337   Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}]: Cycle NavData"), *GetInputHandlerDescription(1))
340 Если (DataPack.bCanChangeReference)
342   Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}]: Display around %s actor"), *GetInputHandlerDescription(0), DataPack.bIsUsingPlayerActor ? TEXT("Debug") : TEXT("Player"))
345 Вызывает CanvasContext.Printf(TEXT("[{yellow}%s{white}]: %s"), *GetInputHandlerDescription(2), DataPack.LockedReferenceLocation != FNavigationSystem::InvalidLocation ? *FString::Printf(TEXT("Locked at %s"), *DataPack.LockedReferenceLocation.ToString()) : TEXT("Not Locked") )
```

<a id="sym-1160156"></a>

## FGameplayDebuggerCategory_Navmesh::OnDataPackReplicated

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 351 · function

```
void FGameplayDebuggerCategory_Navmesh::OnDataPackReplicated(int32 DataPackId)
```

Передаёт управление MarkRenderStateDirty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 351–354

```
353 Вызывает MarkRenderStateDirty()
```

<a id="sym-1160157"></a>

## FGameplayDebuggerCategory_Navmesh::CreateDebugSceneProxy

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Navmesh.cpp, строка 356 · function

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_Navmesh::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

AST · строки 356–367

```
358 Объявляет — FNavMeshSceneProxy* NavMeshSceneProxy = new FNavMeshSceneProxy(InComponent, &NavmeshRenderData, true);
360 Ветка препроцессора — #if WITH_RECAST && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
361   Объявляет — auto* OutDelegateHelper2 = new FNavMeshDebugDrawDelegateHelper();
362   Вызывает OutDelegateHelper2->InitDelegateHelper(NavMeshSceneProxy)
363   Записывает в OutDelegateHelper значение OutDelegateHelper2
366 Возвращает NavMeshSceneProxy
```

<a id="sym-1160158"></a>

## FGameplayDebuggerCategory_Perception::FGameplayDebuggerCategory_Perception

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Perception.cpp, строка 11 · function

```
FGameplayDebuggerCategory_Perception::FGameplayDebuggerCategory_Perception()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1160159"></a>

## FGameplayDebuggerCategory_Perception::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Perception.cpp, строка 15 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Perception::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FGameplayDebuggerCategory_Perception())
```

<a id="sym-1160160"></a>

## FGameplayDebuggerCategory_Perception::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_Perception.cpp, строка 20 · function

```
void FGameplayDebuggerCategory_Perception::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 20–51

```
22 Объявляет — UAIPerceptionComponent* PerceptionComponent = nullptr;
23 Объявляет — APawn* MyPawn = Cast<APawn>(DebugActor);
24 Если (MyPawn)
26   Объявляет — AController* Controller = MyPawn->GetController();
27   Если (AAIController* AIC = Cast<AAIController>(Controller))
29     Записывает в PerceptionComponent значение AIC->GetPerceptionComponent()
31   Иначе
33     Записывает в PerceptionComponent значение MyPawn->FindComponentByClass<UAIPerceptionComponent>()
35     Если (PerceptionComponent == nullptr && Controller)
37       Записывает в PerceptionComponent значение Controller->FindComponentByClass<UAIPerceptionComponent>()
42 Если (PerceptionComponent == nullptr && DebugActor != nullptr)
44   Записывает в PerceptionComponent значение DebugActor->FindComponentByClass<UAIPerceptionComponent>()
47 Если (PerceptionComponent)
49   Вызывает PerceptionComponent->DescribeSelfToGameplayDebugger(this)
```

<a id="sym-1160161"></a>

## FGameplayDebuggerCategory_PerceptionSystem::FGameplayDebuggerCategory_PerceptionSystem

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.cpp, строка 10 · function

```
FGameplayDebuggerCategory_PerceptionSystem::FGameplayDebuggerCategory_PerceptionSystem()
```

Выполняет присваивание bShowOnlyWithDebugActor из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в bShowOnlyWithDebugActor значение false
```

<a id="sym-1160162"></a>

## FGameplayDebuggerCategory_PerceptionSystem::MakeInstance

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.cpp, строка 15 · function

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_PerceptionSystem::MakeInstance()
```

AST · строки 15–18

```
17 Возвращает MakeShareable(new FGameplayDebuggerCategory_PerceptionSystem())
```

<a id="sym-1160163"></a>

## FGameplayDebuggerCategory_PerceptionSystem::CollectData

Source/Runtime/AIModule/Private/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.cpp, строка 20 · function

```
void FGameplayDebuggerCategory_PerceptionSystem::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

AST · строки 20–30

```
22 Объявляет — UWorld* World = GetDataWorld(OwnerPC, DebugActor);
23 Вызывает check(World)
25 Объявляет — const UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(*World);
26 Если (PerceptionSystem != nullptr)
28   Вызывает PerceptionSystem->DescribeSelfToGameplayDebugger(*this)
```

<a id="sym-1160164"></a>

## UE::AI::IntersectSegmentPoly2D

Source/Runtime/AIModule/Private/GeomUtils.cpp, строка 8 · function

```
bool UE::AI::IntersectSegmentPoly2D(const FVector & Start,const FVector & End,TConstArrayView<FVector> Poly,FVector2D::FReal & OutTMin,FVector2D::FReal & OutTMax,int32 & OutSegMin,int32 & OutSegMax)
```

AST · строки 8–78

```
11 Операция — using FReal = FVector::FReal;
13 Записывает в OutTMin значение 0.0
14 Записывает в OutTMax значение 1.0
15 Записывает в OutSegMin значение INDEX_NONE
16 Записывает в OutSegMax значение INDEX_NONE
18 Объявляет — const FVector Dir = End - Start;
19 Объявляет — const int32 NumVerts = Poly.Num();
21 Цикл — for (int NextIndex = 0, Index = NumVerts - 1; NextIndex < NumVerts; Index = NextIndex++)
23   Объявляет — const FVector Edge = Poly[NextIndex] - Poly[Index];
24   Объявляет — const FVector Diff = Start - Poly[Index];
27   Если (Edge.SizeSquared2D() < UE_KINDA_SMALL_NUMBER)
29     Переходит к следующей итерации — continue;
32   Объявляет — const FReal N = Cross2D(Edge, Diff);
33   Объявляет — const FReal D = Cross2D(Dir, Edge);
35   Если (FMath::Abs(D) < UE_KINDA_SMALL_NUMBER)
38     Если (N > 0.0)
40       Возвращает false
42     Переходит к следующей итерации — continue;
45   Объявляет — const FReal T = N / D;
47   Если (D > 0.0)
50     Если (T > OutTMin)
52       Записывает в OutTMin значение T
53       Записывает в OutSegMin значение Index
55       Если (OutTMin > OutTMax)
57         Возвращает false
61   Иначе
64     Если (T < OutTMax)
66       Записывает в OutTMax значение T
67       Записывает в OutSegMax значение Index
69       Если (OutTMax < OutTMin)
71         Возвращает false
77 Возвращает true
```

<a id="sym-1160165"></a>

## UE::AI::InvBilinear2D

Source/Runtime/AIModule/Private/GeomUtils.cpp, строка 80 · function

```
FVector2D UE::AI::InvBilinear2D(const FVector Point,const FVector VertexA,const FVector VertexB,const FVector VertexC,const FVector VertexD)
```

AST · строки 80–135

```
86 Операция — using FReal = FVector::FReal;
88 Объявляет — const FVector E = VertexB - VertexA;
89 Объявляет — const FVector F = VertexD - VertexA;
90 Объявляет — const FVector G = VertexA - VertexB + VertexC - VertexD;
91 Объявляет — const FVector H = Point - VertexA;
95 Объявляет — const FReal K = 1.0 / FMath::Max3(1.0, E.SquaredLength(), F.SquaredLength());
98 Объявляет — const FReal A = Cross2D(G, F) * K;
99 Объявляет — const FReal B = (Cross2D(E, F) + Cross2D(H, G)) * K;
100 Объявляет — const FReal C = Cross2D(H, E) * K;
102 Объявляет — FReal U = 0.0;
103 Объявляет — FReal V = 0.0;
106 Если (FMath::Abs(A) > UE_KINDA_SMALL_NUMBER)
109   Объявляет — const FReal W = B * B - 4.0 * A * C;
110   Если (W < 0)
112     Возвращает FVector2D(-1, -1)
114   Записывает в V значение (-B - FMath::Sqrt(W)) / (2.0 * A)
116 Иначе
116   Если (FMath::Abs(B) > UE_KINDA_SMALL_NUMBER)
119     Записывает в V значение -C / B
123 Объявляет — const FReal DenomX = E.X + G.X * V;
124 Объявляет — const FReal DenomY = E.Y + G.Y * V;
125 Если (FMath::Abs(DenomX) > FMath::Abs(DenomY))
127   Записывает в U значение (H.X - F.X * V) / DenomX
129 Иначе
131   Записывает в U значение (H.Y - F.Y * V) / DenomY
134 Возвращает FVector2D(U, V)
```

<a id="sym-1160166"></a>

## AGridPathAIController::AGridPathAIController

Source/Runtime/AIModule/Private/GridPathAIController.cpp, строка 8 · function

```
AGridPathAIController::AGridPathAIController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer.SetDefaultSubobjectClass<UGridPathFollowingComponent>(TEXT("PathFollowingComponent")))
10 Пустое тело функции.
```

<a id="sym-1160167"></a>

## UAIHotSpotManager::UAIHotSpotManager

Source/Runtime/AIModule/Private/HotSpots/AIHotSpotManager.cpp, строка 8 · function

```
UAIHotSpotManager::UAIHotSpotManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1160168"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogCrowdFollowing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1160169"></a>

## UCrowdFollowingComponent::UCrowdFollowingComponent

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 22 · function

```
UCrowdFollowingComponent::UCrowdFollowingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 22–48

```
22 Инициализирует — : Super(ObjectInitializer)
24 Записывает в SimulationState значение ECrowdSimulationState::Enabled
26 Записывает в bAffectFallingVelocity значение false
27 Записывает в bRotateToVelocity значение true
28 Записывает в bSuspendCrowdSimulation значение false
29 Записывает в bEnableSimulationReplanOnResume значение true
30 Записывает в bIsTraversingLink значение false
31 Записывает в bRegisteredWithCrowdSimulation значение false
32 Записывает в bCanCheckMovingTooFar значение true
33 Записывает в bCanUpdatePathPartInTick значение true
35 Записывает в bEnableAnticipateTurns значение false
36 Записывает в bEnableObstacleAvoidance значение true
37 Записывает в bEnableSeparation значение false
38 Записывает в bEnableOptimizeVisibility значение true
39 Записывает в bEnableOptimizeTopology значение true
40 Записывает в bEnablePathOffset значение false
41 Записывает в bEnableSlowdownAtGoal значение true
43 Записывает в SeparationWeight значение 2.0f
44 Записывает в CollisionQueryRange значение 400.0f
45 Записывает в PathOptimizationRange значение 1000.0f
46 Записывает в AvoidanceQuality значение ECrowdAvoidanceQuality::Low
47 Записывает в AvoidanceRangeMultiplier значение 1.0f
```

<a id="sym-1160170"></a>

## UCrowdFollowingComponent::GetCrowdAgentLocation

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 50 · function

```
FVector UCrowdFollowingComponent::GetCrowdAgentLocation() const
```

AST · строки 50–53

```
52 Возвращает NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector
```

<a id="sym-1160171"></a>

## UCrowdFollowingComponent::GetCrowdAgentVelocity

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 55 · function

```
FVector UCrowdFollowingComponent::GetCrowdAgentVelocity() const
```

AST · строки 55–60

```
57 Объявляет — FVector Velocity(NavMovementInterface.IsValid() ? NavMovementInterface->GetVelocityForNavMovement() : FVector::ZeroVector);
58 Обновляет Velocity операцией *= с (GetStatus() == EPathFollowingStatus::Moving) ? 1.0f : 0.25f
59 Возвращает Velocity
```

<a id="sym-1160172"></a>

## UCrowdFollowingComponent::GetCrowdAgentCollisions

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 62 · function

```
void UCrowdFollowingComponent::GetCrowdAgentCollisions(float & CylinderRadius,float & CylinderHalfHeight) const
```

AST · строки 62–71

```
64 Если (NavMovementInterface.IsValid() && NavMovementInterface->GetUpdatedObject())
66   Если (const USceneComponent* UpdatedComponent = Cast<USceneComponent>(NavMovementInterface->GetUpdatedObject()))
68     Вызывает UpdatedComponent->CalcBoundingCylinder(CylinderRadius, CylinderHalfHeight)
```

<a id="sym-1160173"></a>

## UCrowdFollowingComponent::GetCrowdAgentMaxSpeed

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 73 · function

```
float UCrowdFollowingComponent::GetCrowdAgentMaxSpeed() const
```

AST · строки 73–76

```
75 Возвращает NavMovementInterface.IsValid() ? NavMovementInterface->GetMaxSpeedForNavMovement() : 0.0f
```

<a id="sym-1160174"></a>

## UCrowdFollowingComponent::GetCrowdAgentAvoidanceGroup

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 78 · function

```
int32 UCrowdFollowingComponent::GetCrowdAgentAvoidanceGroup() const
```

Возвращает результат GetAvoidanceGroup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает GetAvoidanceGroup()
```

<a id="sym-1160175"></a>

## UCrowdFollowingComponent::GetCrowdAgentGroupsToAvoid

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 83 · function

```
int32 UCrowdFollowingComponent::GetCrowdAgentGroupsToAvoid() const
```

Возвращает результат GetGroupsToAvoid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает GetGroupsToAvoid()
```

<a id="sym-1160176"></a>

## UCrowdFollowingComponent::GetCrowdAgentGroupsToIgnore

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 88 · function

```
int32 UCrowdFollowingComponent::GetCrowdAgentGroupsToIgnore() const
```

Возвращает результат GetGroupsToIgnore без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает GetGroupsToIgnore()
```

<a id="sym-1160177"></a>

## UCrowdFollowingComponent::SetCrowdAnticipateTurns

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 93 · function

```
void UCrowdFollowingComponent::SetCrowdAnticipateTurns(bool bEnable,bool bUpdateAgent)
```

AST · строки 93–104

```
95 Если (bEnableAnticipateTurns != bEnable)
97   Записывает в bEnableAnticipateTurns значение bEnable
99   Если (bUpdateAgent)
101     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160178"></a>

## UCrowdFollowingComponent::SetCrowdObstacleAvoidance

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 106 · function

```
void UCrowdFollowingComponent::SetCrowdObstacleAvoidance(bool bEnable,bool bUpdateAgent)
```

AST · строки 106–117

```
108 Если (bEnableObstacleAvoidance != bEnable)
110   Записывает в bEnableObstacleAvoidance значение bEnable
112   Если (bUpdateAgent)
114     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160179"></a>

## UCrowdFollowingComponent::SetCrowdSeparation

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 119 · function

```
void UCrowdFollowingComponent::SetCrowdSeparation(bool bEnable,bool bUpdateAgent)
```

AST · строки 119–130

```
121 Если (bEnableSeparation != bEnable)
123   Записывает в bEnableSeparation значение bEnable
125   Если (bUpdateAgent)
127     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160180"></a>

## UCrowdFollowingComponent::SetCrowdOptimizeVisibility

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 132 · function

```
void UCrowdFollowingComponent::SetCrowdOptimizeVisibility(bool bEnable,bool bUpdateAgent)
```

AST · строки 132–143

```
134 Если (bEnableOptimizeVisibility != bEnable)
136   Записывает в bEnableOptimizeVisibility значение bEnable
138   Если (bUpdateAgent)
140     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160181"></a>

## UCrowdFollowingComponent::SetCrowdOptimizeTopology

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 145 · function

```
void UCrowdFollowingComponent::SetCrowdOptimizeTopology(bool bEnable,bool bUpdateAgent)
```

AST · строки 145–156

```
147 Если (bEnableOptimizeTopology != bEnable)
149   Записывает в bEnableOptimizeTopology значение bEnable
151   Если (bUpdateAgent)
153     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160182"></a>

## UCrowdFollowingComponent::SetCrowdSlowdownAtGoal

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 158 · function

```
void UCrowdFollowingComponent::SetCrowdSlowdownAtGoal(bool bEnable,bool bUpdateAgent)
```

AST · строки 158–169

```
160 Если (bEnableSlowdownAtGoal != bEnable)
162   Записывает в bEnableSlowdownAtGoal значение bEnable
164   Если (bUpdateAgent)
166     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160183"></a>

## UCrowdFollowingComponent::SetCrowdSeparationWeight

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 171 · function

```
void UCrowdFollowingComponent::SetCrowdSeparationWeight(float Weight,bool bUpdateAgent)
```

AST · строки 171–182

```
173 Если (SeparationWeight != Weight)
175   Записывает в SeparationWeight значение Weight
177   Если (bUpdateAgent)
179     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160184"></a>

## UCrowdFollowingComponent::SetCrowdCollisionQueryRange

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 184 · function

```
void UCrowdFollowingComponent::SetCrowdCollisionQueryRange(float Range,bool bUpdateAgent)
```

AST · строки 184–195

```
186 Если (CollisionQueryRange != Range)
188   Записывает в CollisionQueryRange значение Range
190   Если (bUpdateAgent)
192     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160185"></a>

## UCrowdFollowingComponent::SetCrowdPathOptimizationRange

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 197 · function

```
void UCrowdFollowingComponent::SetCrowdPathOptimizationRange(float Range,bool bUpdateAgent)
```

AST · строки 197–208

```
199 Если (PathOptimizationRange != Range)
201   Записывает в PathOptimizationRange значение Range
203   Если (bUpdateAgent)
205     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160186"></a>

## UCrowdFollowingComponent::SetCrowdAvoidanceQuality

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 210 · function

```
void UCrowdFollowingComponent::SetCrowdAvoidanceQuality(ECrowdAvoidanceQuality::Type Quality,bool bUpdateAgent)
```

AST · строки 210–221

```
212 Если (AvoidanceQuality != Quality)
214   Записывает в AvoidanceQuality значение Quality
216   Если (bUpdateAgent)
218     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160187"></a>

## UCrowdFollowingComponent::SetCrowdAvoidanceRangeMultiplier

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 223 · function

```
void UCrowdFollowingComponent::SetCrowdAvoidanceRangeMultiplier(float Multiplier,bool bUpdateAgent)
```

AST · строки 223–234

```
225 Если (AvoidanceRangeMultiplier != Multiplier)
227   Записывает в AvoidanceRangeMultiplier значение Multiplier
229   Если (bUpdateAgent)
231     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160188"></a>

## UCrowdFollowingComponent::SetCrowdPathOffset

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 236 · function

```
void UCrowdFollowingComponent::SetCrowdPathOffset(bool bEnable,bool bUpdateAgent)
```

AST · строки 236–247

```
238 Если (bEnablePathOffset != bEnable)
240   Записывает в bEnablePathOffset значение bEnable
242   Если (bUpdateAgent)
244     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160189"></a>

## UCrowdFollowingComponent::SetCrowdAffectFallingVelocity

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 249 · function

```
void UCrowdFollowingComponent::SetCrowdAffectFallingVelocity(bool bEnable)
```

Выполняет присваивание bAffectFallingVelocity из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 249–252

```
251 Записывает в bAffectFallingVelocity значение bEnable
```

<a id="sym-1160190"></a>

## UCrowdFollowingComponent::SetCrowdRotateToVelocity

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 254 · function

```
void UCrowdFollowingComponent::SetCrowdRotateToVelocity(bool bEnable)
```

Выполняет присваивание bRotateToVelocity из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 254–257

```
256 Записывает в bRotateToVelocity значение bEnable
```

<a id="sym-1160191"></a>

## UCrowdFollowingComponent::SetAvoidanceGroup

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 259 · function

```
void UCrowdFollowingComponent::SetAvoidanceGroup(int32 GroupFlags,bool bUpdateAgent)
```

AST · строки 259–270

```
261 Если (AvoidanceInterface.IsValid() && AvoidanceInterface->GetAvoidanceGroupMask() != GroupFlags)
263   Вызывает AvoidanceInterface->SetAvoidanceGroupMask(GroupFlags)
265   Если (bUpdateAgent)
267     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160192"></a>

## UCrowdFollowingComponent::SetGroupsToAvoid

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 272 · function

```
void UCrowdFollowingComponent::SetGroupsToAvoid(int32 GroupFlags,bool bUpdateAgent)
```

AST · строки 272–283

```
274 Если (AvoidanceInterface.IsValid() && AvoidanceInterface->GetGroupsToAvoidMask() != GroupFlags)
276   Вызывает AvoidanceInterface->SetGroupsToAvoidMask(GroupFlags)
278   Если (bUpdateAgent)
280     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160193"></a>

## UCrowdFollowingComponent::SetGroupsToIgnore

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 285 · function

```
void UCrowdFollowingComponent::SetGroupsToIgnore(int32 GroupFlags,bool bUpdateAgent)
```

AST · строки 285–296

```
287 Если (AvoidanceInterface.IsValid() && AvoidanceInterface->GetGroupsToIgnoreMask() != GroupFlags)
289   Вызывает AvoidanceInterface->SetGroupsToIgnoreMask(GroupFlags)
291   Если (bUpdateAgent)
293     Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160194"></a>

## UCrowdFollowingComponent::GetAvoidanceGroup

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 298 · function

```
int32 UCrowdFollowingComponent::GetAvoidanceGroup() const
```

AST · строки 298–301

```
300 Возвращает AvoidanceInterface.IsValid() ? AvoidanceInterface->GetAvoidanceGroupMask() : 0
```

<a id="sym-1160195"></a>

## UCrowdFollowingComponent::GetGroupsToAvoid

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 303 · function

```
int32 UCrowdFollowingComponent::GetGroupsToAvoid() const
```

AST · строки 303–306

```
305 Возвращает AvoidanceInterface.IsValid() ? AvoidanceInterface->GetGroupsToAvoidMask() : 0
```

<a id="sym-1160196"></a>

## UCrowdFollowingComponent::GetGroupsToIgnore

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 308 · function

```
int32 UCrowdFollowingComponent::GetGroupsToIgnore() const
```

AST · строки 308–311

```
310 Возвращает AvoidanceInterface.IsValid() ? AvoidanceInterface->GetGroupsToIgnoreMask() : 0
```

<a id="sym-1160197"></a>

## UCrowdFollowingComponent::SuspendCrowdSteering

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 313 · function

```
void UCrowdFollowingComponent::SuspendCrowdSteering(bool bSuspend)
```

AST · строки 313–320

```
315 Если (bSuspendCrowdSimulation != bSuspend)
317   Записывает в bSuspendCrowdSimulation значение bSuspend
318   Вызывает UpdateCrowdAgentParams()
```

<a id="sym-1160198"></a>

## UCrowdFollowingComponent::UpdateCrowdAgentParams

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 322 · function

```
void UCrowdFollowingComponent::UpdateCrowdAgentParams() const
```

AST · строки 322–330

```
324 Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
325 Если (CrowdManager)
327   Объявляет — const ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
328   Вызывает CrowdManager->UpdateAgentParams(IAgent)
```

<a id="sym-1160199"></a>

## UCrowdFollowingComponent::UpdateCachedDirections

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 332 · function

```
void UCrowdFollowingComponent::UpdateCachedDirections(const FVector & NewVelocity,const FVector & NextPathCorner,bool bTraversingLink)
```

AST · строки 332–359

```
335 Объявляет — const FVector AgentLoc = GetCrowdAgentLocation();
336 Объявляет — const FVector ToCorner = NextPathCorner - AgentLoc;
337 Если (ToCorner.SizeSquared() > FMath::Square(10.0f))
339   Записывает в MoveSegmentDirection значение ToCorner.GetSafeNormal()
343 Записывает в bIsTraversingLink значение bTraversingLink
346 Объявляет — const bool bIsNotFalling = (NavMovementInterface == nullptr || !NavMovementInterface->IsFalling());
347 Если (bIsNotFalling)
349   Если (bUpdateDirectMoveVelocity)
351     Объявляет — const FVector CurrentTargetPt = DestinationActor.IsValid() ? DestinationActor->GetActorLocation() : GetCurrentTargetLocation();
352     Записывает в CrowdAgentMoveDirection значение (CurrentTargetPt - AgentLoc).GetSafeNormal()
354   Иначе
356     Записывает в CrowdAgentMoveDirection значение (bRotateToVelocity || bTraversingLink) && (NewVelocity.SizeSquared() > KINDA_SMALL_NUMBER) ? NewVelocity.GetSafeNormal() : MoveSegmentDirection
```

<a id="sym-1160200"></a>

## UCrowdFollowingComponent::ShouldTrackMovingGoal

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 361 · function

```
bool UCrowdFollowingComponent::ShouldTrackMovingGoal(FVector & OutGoalLocation) const
```

AST · строки 361–380

```
363 Если (bIsUsingMetaPath)
365   Объявляет — FMetaNavMeshPath* MetaPath = Path.IsValid() ? Path->CastPath<FMetaNavMeshPath>() : nullptr;
366   Если (MetaPath && !MetaPath->IsLastSection())
368     Возвращает false
372 Если (bFinalPathPart && !bUpdateDirectMoveVelocity && Path.IsValid() && !Path->IsPartial() && Path->GetGoalActor())
375   Записывает в OutGoalLocation значение Path->GetGoalLocation()
376   Возвращает true
379 Возвращает false
```

<a id="sym-1160201"></a>

## UCrowdFollowingComponent::UpdateDestinationForMovingGoal

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 382 · function

```
void UCrowdFollowingComponent::UpdateDestinationForMovingGoal(const FVector & NewDestination)
```

AST · строки 382–385

```
384 Вызывает CurrentDestination.Set(Path->GetBaseActor(), NewDestination)
```

<a id="sym-1160202"></a>

## UCrowdFollowingComponent::ApplyCrowdAgentVelocity

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 387 · function

```
void UCrowdFollowingComponent::ApplyCrowdAgentVelocity(const FVector & NewVelocity,const FVector & DestPathCorner,bool bTraversingLink,bool bIsNearEndOfPath)
```

AST · строки 387–416

```
389 Записывает в bCanCheckMovingTooFar значение !bTraversingLink && bIsNearEndOfPath
390 Если (IsCrowdSimulationEnabled() && GetStatus() == EPathFollowingStatus::Moving && NavMovementInterface.IsValid())
392   Объявляет — const bool bIsNotFalling = (NavMovementInterface == nullptr || !NavMovementInterface->IsFalling());
393   Если (bAffectFallingVelocity || bIsNotFalling)
395     Вызывает UpdateCachedDirections(NewVelocity, DestPathCorner, bTraversingLink)
397     Объявляет — const bool bAccelerationBased = NavMovementInterface->UseAccelerationForPathFollowing();
398     Если (bAccelerationBased)
400       Объявляет — const FVector::FReal MaxSpeed = GetCrowdAgentMaxSpeed();
401       Объявляет — const FVector::FReal NewSpeed = NewVelocity.Size();
402       Объявляет — const FVector::FReal SpeedPct = FMath::Clamp(NewSpeed / MaxSpeed, 0., 1.);
403       Объявляет — const FVector MoveInput = FMath::IsNearlyZero(NewSpeed) ? FVector::ZeroVector : ((NewVelocity / NewSpeed) * SpeedPct);
405       Вызывает NavMovementInterface->RequestPathMove(MoveInput)
407     Иначе
409       Вызывает NavMovementInterface->RequestDirectMove(NewVelocity, false)
415 Вызывает ApplyCrowdAgentVelocity(NewVelocity, DestPathCorner, bTraversingLink)
```

<a id="sym-1160203"></a>

## UCrowdFollowingComponent::ApplyCrowdAgentPosition

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 418 · function

```
void UCrowdFollowingComponent::ApplyCrowdAgentPosition(const FVector & NewPosition)
```

AST · строки 418–421

```
419 Пустое тело функции.
```

<a id="sym-1160204"></a>

## UCrowdFollowingComponent::SetCrowdSimulationState

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 423 · function

```
void UCrowdFollowingComponent::SetCrowdSimulationState(ECrowdSimulationState NewState)
```

AST · строки 423–466

```
425 Объявляет — static FString CrowdSimulationDesc[] = { TEXT("Enabled"), TEXT("ObstacleOnly"), TEXT("Disabled") };
427 Если (NewState == SimulationState)
429   Завершает вызов без значения
432 Если (GetStatus() != EPathFollowingStatus::Idle)
434   Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Warning, TEXT("SetCrowdSimulation failed, agent is not in Idle state!"))
435   Завершает вызов без значения
438 Объявляет — UCrowdManager* Manager = UCrowdManager::GetCurrent(GetWorld());
439 Если (Manager == NULL)
441   Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("SetCrowdSimulation: NewState %s: Crowd manager can't be found, disabling simulation."), *CrowdSimulationDesc[static_cast<uint8>(NewState)])
442   Записывает в SimulationState значение ECrowdSimulationState::Disabled
443   Завершает вызов без значения
446 Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("SetCrowdSimulation: %s"), *CrowdSimulationDesc[static_cast<uint8>(NewState)])
448 Объявляет — const bool bNeedRegistration = (NewState != ECrowdSimulationState::Disabled);
449 Записывает в SimulationState значение NewState
451 Если (bNeedRegistration != bRegisteredWithCrowdSimulation)
453   Объявляет — ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
454   Если (bNeedRegistration)
456     Вызывает check(IAgent != nullptr)
457     Вызывает Manager->RegisterAgent(IAgent)
459   Иначе
461     Вызывает Manager->UnregisterAgent(IAgent)
464   Записывает в bRegisteredWithCrowdSimulation значение bNeedRegistration
```

<a id="sym-1160205"></a>

## UCrowdFollowingComponent::Initialize

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 468 · function

```
void UCrowdFollowingComponent::Initialize()
```

AST · строки 468–491

```
470 Вызывает Super::Initialize()
472 Если (SimulationState != ECrowdSimulationState::Disabled)
474   Вызывает RegisterCrowdAgent()
476   Если (!bRegisteredWithCrowdSimulation)
479     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
480     Если (NavSys && !NavSys->IsInitialized())
482       Вызывает NavSys->OnNavigationInitDone.AddUObject(this, &UCrowdFollowingComponent::OnNavigationInitDone)
484     Иначе
486       Записывает в SimulationState значение ECrowdSimulationState::Disabled
```

<a id="sym-1160206"></a>

## UCrowdFollowingComponent::Cleanup

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 493 · function

```
void UCrowdFollowingComponent::Cleanup()
```

AST · строки 493–509

```
495 Вызывает Super::Cleanup()
497 Если (bRegisteredWithCrowdSimulation)
499   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
500   Если (CrowdManager)
502     Объявляет — const ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
503     Вызывает CrowdManager->UnregisterAgent(IAgent)
505     Записывает в SimulationState значение ECrowdSimulationState::Disabled
506     Записывает в bRegisteredWithCrowdSimulation значение false
```

<a id="sym-1160207"></a>

## UCrowdFollowingComponent::BeginDestroy

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 511 · function

```
void UCrowdFollowingComponent::BeginDestroy()
```

AST · строки 511–517

```
513 Вызывает Super::BeginDestroy()
516 Вызывает Cleanup()
```

<a id="sym-1160208"></a>

## UCrowdFollowingComponent::AbortMove

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 519 · function

```
void UCrowdFollowingComponent::AbortMove(const UObject & Instigator,FPathFollowingResultFlags::Type AbortFlags,FAIRequestID RequestID,EPathFollowingVelocityMode VelocityMode)
```

AST · строки 519–531

```
521 Если (IsCrowdSimulationEnabled() && (GetStatus() != EPathFollowingStatus::Idle) && RequestID.IsEquivalent(GetCurrentRequestId()))
523   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
524   Если (CrowdManager)
526     Вызывает CrowdManager->ClearAgentMoveTarget(this)
530 Вызывает Super::AbortMove(Instigator, AbortFlags, RequestID, VelocityMode)
```

<a id="sym-1160209"></a>

## UCrowdFollowingComponent::PauseMove

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 533 · function

```
void UCrowdFollowingComponent::PauseMove(FAIRequestID RequestID,EPathFollowingVelocityMode VelocityMode)
```

AST · строки 533–545

```
535 Если (IsCrowdSimulationEnabled() && (GetStatus() != EPathFollowingStatus::Paused) && RequestID.IsEquivalent(GetCurrentRequestId()))
537   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
538   Если (CrowdManager)
540     Вызывает CrowdManager->PauseAgent(this)
544 Вызывает Super::PauseMove(RequestID, VelocityMode)
```

<a id="sym-1160210"></a>

## UCrowdFollowingComponent::ResumeMove

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 547 · function

```
void UCrowdFollowingComponent::ResumeMove(FAIRequestID RequestID)
```

AST · строки 547–564

```
549 Если (IsCrowdSimulationEnabled() && (GetStatus() == EPathFollowingStatus::Paused) && RequestID.IsEquivalent(GetCurrentRequestId()))
551   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
552   Если (CrowdManager)
554     Объявляет — const bool bReplanPath = bEnableSimulationReplanOnResume && HasMovedDuringPause();
555     Вызывает CrowdManager->ResumeAgent(this, bReplanPath)
560   Записывает в CrowdAgentMoveDirection значение FVector::ZeroVector
563 Вызывает Super::ResumeMove(RequestID)
```

<a id="sym-1160211"></a>

## UCrowdFollowingComponent::Reset

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 566 · function

```
void UCrowdFollowingComponent::Reset()
```

AST · строки 566–577

```
568 Вызывает Super::Reset()
569 Записывает в PathStartIndex значение 0
570 Записывает в LastPathPolyIndex значение 0
572 Записывает в bFinalPathPart значение false
573 Записывает в bCanCheckMovingTooFar значение true
574 Записывает в bCheckMovementAngle значение false
575 Записывает в bUpdateDirectMoveVelocity значение false
576 Записывает в bIsTraversingLink значение false
```

<a id="sym-1160212"></a>

## UCrowdFollowingComponent::IsFollowingNavLink

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 579 · function

```
bool UCrowdFollowingComponent::IsFollowingNavLink() const
```

AST · строки 579–589

```
581 Если (IsCrowdSimulationEnabled())
583   Возвращает bIsTraversingLink
585 Иначе
587   Возвращает Super::IsFollowingNavLink()
```

<a id="sym-1160213"></a>

## UCrowdFollowingComponent::UpdateMovementComponent

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 591 · function

```
bool UCrowdFollowingComponent::UpdateMovementComponent(bool bForce)
```

AST · строки 591–598

```
593 Объявляет — bool bRet = Super::UpdateMovementComponent(bForce);
595 Записывает в AvoidanceInterface значение TWeakInterfacePtr<IRVOAvoidanceInterface>(NavMovementInterface.GetObject())
597 Возвращает bRet
```

<a id="sym-1160214"></a>

## UCrowdFollowingComponent::OnLanded

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 600 · function

```
void UCrowdFollowingComponent::OnLanded()
```

AST · строки 600–614

```
603 Записывает в bCanCheckMovingTooFar значение false
605 Если (IsCrowdSimulationEnabled())
607   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
608   Если (CrowdManager)
610     Объявляет — const ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
611     Вызывает CrowdManager->UpdateAgentState(IAgent)
```

<a id="sym-1160215"></a>

## UCrowdFollowingComponent::FinishUsingCustomLink

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 616 · function

```
void UCrowdFollowingComponent::FinishUsingCustomLink(INavLinkCustomInterface * CustomNavLink)
```

AST · строки 616–631

```
618 Объявляет — const bool bPrevCustomLink = CurrentCustomLinkOb.IsValid();
619 Вызывает Super::FinishUsingCustomLink(CustomNavLink)
621 Если (IsCrowdSimulationEnabled())
623   Объявляет — const bool bCurrentCustomLink = CurrentCustomLinkOb.IsValid();
624   Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
625   Если (bPrevCustomLink && !bCurrentCustomLink && CrowdManager)
627     Объявляет — const ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
628     Вызывает CrowdManager->OnAgentFinishedCustomLink(IAgent)
```

<a id="sym-1160216"></a>

## UCrowdFollowingComponent::OnPathFinished

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 633 · function

```
void UCrowdFollowingComponent::OnPathFinished(const FPathFollowingResult & Result)
```

AST · строки 633–642

```
635 Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
636 Если (IsCrowdSimulationEnabled() && CrowdManager)
638   Вызывает CrowdManager->ClearAgentMoveTarget(this)
641 Вызывает Super::OnPathFinished(Result)
```

<a id="sym-1160217"></a>

## UCrowdFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 644 · function

```
void UCrowdFollowingComponent::OnPathUpdated()
```

AST · строки 644–648

```
646 Записывает в PathStartIndex значение 0
647 Записывает в LastPathPolyIndex значение 0
```

<a id="sym-1160218"></a>

## UCrowdFollowingComponent::OnPathfindingQuery

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 650 · function

```
void UCrowdFollowingComponent::OnPathfindingQuery(FPathFindingQuery & Query)
```

AST · строки 650–659

```
655 Если (IsCrowdSimulationEnabled())
657   Обновляет Query.NavDataFlags операцией |= с ERecastPathFlags::SkipStringPulling
```

<a id="sym-1160219"></a>

## UCrowdFollowingComponent::ShouldCheckPathOnResume

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 661 · function

```
bool UCrowdFollowingComponent::ShouldCheckPathOnResume() const
```

AST · строки 661–670

```
663 Если (IsCrowdSimulationEnabled())
666   Возвращает false
669 Возвращает HasMovedDuringPause()
```

<a id="sym-1160220"></a>

## UCrowdFollowingComponent::HasMovedDuringPause

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 672 · function

```
bool UCrowdFollowingComponent::HasMovedDuringPause() const
```

Возвращает результат Super::ShouldCheckPathOnResume без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–675

```
674 Возвращает Super::ShouldCheckPathOnResume()
```

<a id="sym-1160221"></a>

## UCrowdFollowingComponent::IsOnPath

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 677 · function

```
bool UCrowdFollowingComponent::IsOnPath() const
```

AST · строки 677–687

```
679 Если (IsCrowdSimulationEnabled())
683   Возвращает true
686 Возвращает Super::IsOnPath()
```

<a id="sym-1160222"></a>

## UCrowdFollowingComponent::DetermineStartingPathPoint

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 689 · function

```
int32 UCrowdFollowingComponent::DetermineStartingPathPoint(const FNavigationPath * ConsideredPath) const
```

AST · строки 689–709

```
691 Объявляет — int32 StartIdx = 0;
693 Если (IsCrowdSimulationEnabled())
695   Записывает в StartIdx значение PathStartIndex
698   Если (ConsideredPath == NULL && Path.IsValid())
700     Записывает в StartIdx значение LastPathPolyIndex
703 Иначе
705   Записывает в StartIdx значение Super::DetermineStartingPathPoint(ConsideredPath)
708 Возвращает StartIdx
```

<a id="sym-1160223"></a>

## LogPathPartHelper

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 711 · function

```
void LogPathPartHelper(AActor * LogOwner,FNavMeshPath * NavMeshPath,int32 StartIdx,int32 EndIdx)
```

AST · строки 711–781

```
713 Ветка препроцессора — #if ENABLE_VISUAL_LOG && WITH_RECAST
714   Объявляет — ARecastNavMesh* NavMesh = Cast<ARecastNavMesh>(NavMeshPath->GetNavigationDataUsed());
715   Объявляет — FVisualLogger& VisualLogger = FVisualLogger::Get();
717   Если (NavMesh == NULL || !VisualLogger.IsCategoryLogged(LogNavigation) || !NavMeshPath->PathCorridor.IsValidIndex(StartIdx) || !NavMeshPath->PathCorridor.IsValidIndex(EndIdx))
722     Завершает вызов без значения
725   Объявляет — FVisualLogShapeElement CorridorPoly(EVisualLoggerShapeElement::Polygon);
726   Вызывает CorridorPoly.SetColor(FColorList::Cyan.WithAlpha(100))
727   Записывает в CorridorPoly.Category значение LogNavigation.GetCategoryName()
728   Вызывает CorridorPoly.Points.Reserve((EndIdx - StartIdx) * 6)
730   Объявляет — const FVector CorridorOffset = NavigationDebugDrawing::PathOffset * 1.25f;
731   Объявляет — int32 NumAreaMark = 1;
733   Если (FVisualLogEntry* Snapshot = FVisualLogger::GetEntryToWrite(LogOwner, LogCrowdFollowing))
735     Вызывает NavMesh->BeginBatchQuery()
737     Объявляет — TArray<FVector> Verts;
738     Цикл — for (int32 Idx = StartIdx; Idx <= EndIdx; Idx++)
740       Объявляет — const uint8 AreaID = IntCastChecked<uint8>(NavMesh->GetPolyAreaID(NavMeshPath->PathCorridor[Idx]));
741       Объявляет — const UClass* AreaClass = NavMesh->GetAreaClass(AreaID);
743       Вызывает Verts.Reset()
744       Вызывает NavMesh->GetPolyVerts(NavMeshPath->PathCorridor[Idx], Verts)
746       Объявляет — FVector CenterPt = FVector::ZeroVector;
747       Цикл — for (int32 VIdx = 0; VIdx < Verts.Num(); VIdx++)
749         Обновляет Verts[VIdx].Z операцией += с 5.0f
750         Обновляет CenterPt операцией += с Verts[VIdx]
752       Обновляет CenterPt операцией /= с Verts.Num()
754       Объявляет — const UNavArea* DefArea = AreaClass ? ((UClass*)AreaClass)->GetDefaultObject<UNavArea>() : NULL;
755       Объявляет — const FColor PolygonColor = AreaClass != FNavigationSystem::GetDefaultWalkableArea() ? (DefArea ? DefArea->DrawColor : NavMesh->GetConfig().Color) : FColorList::LightSteelBlue;
757       Вызывает CorridorPoly.SetColor(PolygonColor.WithAlpha(100))
758       Вызывает CorridorPoly.Points.Reset()
759       Вызывает CorridorPoly.Points.Append(Verts)
760       Вызывает Snapshot->ElementsToDraw.Add(CorridorPoly)
762       Если (AreaClass && AreaClass != FNavigationSystem::GetDefaultWalkableArea())
764         Объявляет — FVisualLogShapeElement AreaMarkElem(EVisualLoggerShapeElement::Segment);
765         Вызывает AreaMarkElem.SetColor(FColorList::Orange.WithAlpha(100))
766         Записывает в AreaMarkElem.Category значение LogNavigation.GetCategoryName()
767         Записывает в AreaMarkElem.Thickness значение 2
768         Записывает в AreaMarkElem.Description значение AreaClass->GetName()
770         Вызывает AreaMarkElem.Points.Add(CenterPt + CorridorOffset)
771         Вызывает AreaMarkElem.Points.Add(CenterPt + CorridorOffset + FVector(0, 0, 100.0f + NumAreaMark * 50.0f))
772         Вызывает Snapshot->ElementsToDraw.Add(AreaMarkElem)
774         Записывает в NumAreaMark значение (NumAreaMark + 1) % 5
778     Вызывает NavMesh->FinishBatchQuery()
```

<a id="sym-1160224"></a>

## UCrowdFollowingComponent::SetMoveSegment

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 783 · function

```
void UCrowdFollowingComponent::SetMoveSegment(int32 SegmentStartIndex)
```

AST · строки 783–921

```
785 Если (!IsCrowdSimulationEnabled())
787   Вызывает Super::SetMoveSegment(SegmentStartIndex)
788   Завершает вызов без значения
791 Записывает в PathStartIndex значение SegmentStartIndex
792 Записывает в LastPathPolyIndex значение PathStartIndex
793 Если (Path.IsValid() == false || Path->IsValid() == false || GetOwner() == NULL)
795   Завершает вызов без значения
798 Объявляет — FVector CurrentTargetPt = Path->GetPathPoints().Last().Location;
800 Объявляет — FNavMeshPath* NavMeshPath = Path->CastPath<FNavMeshPath>();
801 Объявляет — FAbstractNavigationPath* DirectPath = Path->CastPath<FAbstractNavigationPath>();
802 Если (NavMeshPath)
804   Ветка препроцессора — #if WITH_RECAST
805     Если (NavMeshPath->PathCorridor.Num() == 0)
807       Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("Can't switch path segments: empty path corridor!"))
808       Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
809       Завершает вызов без значения
811     Иначе
811       Если (NavMeshPath->PathCorridor.IsValidIndex(PathStartIndex) == false)
814         Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("SegmentStartIndex in call to UCrowdFollowingComponent::SetMoveSegment is out of path corridor array's bounds (index: %d, array size %d)") , PathStartIndex, NavMeshPath->PathCorridor.Num())
816         Записывает в PathStartIndex значение FMath::Clamp<int32>(PathStartIndex, 0, NavMeshPath->PathCorridor.Num() - 1)
826     Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
827     Если (CrowdManager == nullptr)
829       Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("Can't switch path segments: missing crowd manager!"))
830       Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
831       Завершает вызов без значения
834     Объявляет — ARecastNavMesh* RecastNavData = Cast<ARecastNavMesh>(NavMeshPath->GetNavigationDataUsed());
835     Если (RecastNavData == nullptr)
837       Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("Invalid navigation data in UCrowdFollowingComponent::SetMoveSegment, expected ARecastNavMesh class, got: %s"), *GetNameSafe(NavMeshPath->GetNavigationDataUsed()))
838       Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
839       Завершает вызов без значения
841     Иначе
841       Если (CrowdManager->GetNavData() != RecastNavData)
843         Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("Invalid navigation data in UCrowdFollowingComponent::SetMoveSegment, expected 0x%X, got: 0x%X"), CrowdManager->GetNavData(), RecastNavData)
844         Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
845         Завершает вызов без значения
848     Объявляет — const int32 PathPartSize = 15;
849     Объявляет — const int32 LastPolyIdx = NavMeshPath->PathCorridor.Num() - 1;
850     Объявляет — int32 PathPartEndIdx = FMath::Min(PathStartIndex + PathPartSize, LastPolyIdx);
851     Записывает в bFinalPathPart значение (PathPartEndIdx == LastPolyIdx)
853     Объявляет — FVector PtA, PtB;
854     Объявляет — const bool bStartIsNavLink = RecastNavData->GetLinkEndPoints(NavMeshPath->PathCorridor[PathStartIndex], PtA, PtB);
855     Если (bStartIsNavLink)
857       Записывает в PathStartIndex значение FMath::Max(0, PathStartIndex - 1)
860     Если (!bFinalPathPart)
862       Объявляет — const bool bEndIsNavLink = RecastNavData->GetLinkEndPoints(NavMeshPath->PathCorridor[PathPartEndIdx], PtA, PtB);
863       Объявляет — const bool bSwitchIsNavLink = (PathPartEndIdx > 0) ? RecastNavData->GetLinkEndPoints(NavMeshPath->PathCorridor[PathPartEndIdx - 1], PtA, PtB) : false;
864       Если (bEndIsNavLink)
866         Записывает в PathPartEndIdx значение FMath::Max(0, PathPartEndIdx - 1)
868       Если (bSwitchIsNavLink)
870         Записывает в PathPartEndIdx значение FMath::Max(0, PathPartEndIdx - 2)
873       Вызывает RecastNavData->GetPolyCenter(NavMeshPath->PathCorridor[PathPartEndIdx], CurrentTargetPt)
875     Иначе
875       Если (NavMeshPath->IsPartial())
877         Вызывает RecastNavData->GetClosestPointOnPoly(NavMeshPath->PathCorridor[PathPartEndIdx], Path->GetPathPoints().Last().Location, CurrentTargetPt)
881     Записывает в CrowdAgentMoveDirection значение FVector::ZeroVector
882     Записывает в MoveSegmentDirection значение FVector::ZeroVector
884     Вызывает CurrentDestination.Set(Path->GetBaseActor(), CurrentTargetPt)
886     Вызывает LogPathPartHelper(GetOwner(), NavMeshPath, PathStartIndex, PathPartEndIdx)
887     Вызывает UE_VLOG_SEGMENT(GetOwner(), LogCrowdFollowing, Log, NavMovementInterface->GetFeetLocation(), CurrentTargetPt, FColor::Red, TEXT("path part"))
888     Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("SetMoveSegment, from:%d segments:%d%s"), PathStartIndex, (PathPartEndIdx - PathStartIndex)+1, bFinalPathPart ? TEXT(" (final)") : TEXT(""))
891     Вызывает CrowdManager->SetAgentMovePath(this, NavMeshPath, PathStartIndex, PathPartEndIdx, CurrentTargetPt)
894 Иначе
894   Если (DirectPath)
899     Объявляет — const FVector AgentLoc = NavMovementInterface->GetFeetLocation();
901     Записывает в bFinalPathPart значение true
902     Записывает в bCheckMovementAngle значение true
903     Записывает в bUpdateDirectMoveVelocity значение true
904     Вызывает CurrentDestination.Set(Path->GetBaseActor(), CurrentTargetPt)
905     Записывает в CrowdAgentMoveDirection значение (CurrentTargetPt - AgentLoc).GetSafeNormal()
906     Записывает в MoveSegmentDirection значение CrowdAgentMoveDirection
908     Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("SetMoveSegment, direct move"))
909     Вызывает UE_VLOG_SEGMENT(GetOwner(), LogCrowdFollowing, Log, AgentLoc, CurrentTargetPt, FColor::Red, TEXT("path"))
911     Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
912     Если (CrowdManager)
914       Вызывает CrowdManager->SetAgentMoveDirection(this, CrowdAgentMoveDirection)
917   Иначе
919     Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Error, TEXT("SetMoveSegment, unknown path type!"))
```

<a id="sym-1160225"></a>

## UCrowdFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 923 · function

```
void UCrowdFollowingComponent::UpdatePathSegment()
```

AST · строки 923–1024

```
925 Если (!IsCrowdSimulationEnabled())
927   Вызывает Super::UpdatePathSegment()
928   Завершает вызов без значения
931 Если (!Path.IsValid() || NavMovementInterface == NULL)
933   Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
934   Завершает вызов без значения
937 Если (!Path->IsValid())
939   Если (!Path->IsWaitingForRepath())
941     Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Aborting move due to path being invalid and not waiting for repath"))
942     Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath))
943     Завершает вызов без значения
945   Иначе
949     Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Updating path points in invalid & pending path!"))
954 Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
955 Объявляет — const bool bCanReachTarget = NavMovementInterface->CanStopPathFollowing();
956 Если (bCanReachTarget && GetStatus() == EPathFollowingStatus::Moving)
958   Объявляет — const FVector GoalLocation = GetCurrentTargetLocation();
960   Если (bCollidedWithGoal)
963     Вызывает OnSegmentFinished()
964     Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Success, FPathFollowingResultFlags::None))
966   Иначе
966     Если (bFinalPathPart)
968       Объявляет — const FVector ToTarget = (GoalLocation - NavMovementInterface->GetFeetLocation());
969       Объявляет — const bool bMovedTooFar = (bCheckMovementAngle || bCanCheckMovingTooFar) && !CrowdAgentMoveDirection.IsNearlyZero() && FVector::DotProduct(ToTarget, CrowdAgentMoveDirection) < 0.0;
971       Ветка препроцессора — #if ENABLE_VISUAL_LOG
972         Если (bMovedTooFar)
974           Объявляет — const FVector AgentLoc = NavMovementInterface->GetFeetLocation();
975           Вызывает UE_VLOG_SEGMENT(GetOwner(), LogCrowdFollowing, Log, AgentLoc, AgentLoc + CrowdAgentMoveDirection * 100.0f, FColor::Cyan, TEXT("moveDir"))
976           Вызывает UE_VLOG_SEGMENT(GetOwner(), LogCrowdFollowing, Log, AgentLoc, AgentLoc + ToTarget.GetSafeNormal() * 100.0f, FColor::Cyan, TEXT("toTarget"))
977           Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("Moved too far, dotValue: %.2f (normalized dot: %.2f) velocity:%s (speed:%.0f)"), FVector::DotProduct(ToTarget, CrowdAgentMoveDirection), FVector::DotProduct(ToTarget.GetSafeNormal(), CrowdAgentMoveDirection), *NavMovementInterface->GetVelocityForNavMovement().ToString(), NavMovementInterface->GetVelocityForNavMovement().Size() )
988       Объявляет — const float UseAcceptanceRadius = GetFinalAcceptanceRadius(*Path, OriginalMoveRequestGoalLocation, &GoalLocation);
989       Если (bMovedTooFar || HasReachedInternal(GoalLocation, 0.0f, 0.0f, CurrentLocation, UseAcceptanceRadius, bReachTestIncludesAgentRadius ? MinAgentRadiusPct : 0.0f))
991         Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("Last path segment finished due to \'%s\'"), bMovedTooFar ? TEXT("Missing Last Point") : TEXT("Reaching Destination"))
992         Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Success, FPathFollowingResultFlags::None))
995     Иначе
995       Если (bCanUpdatePathPartInTick)
998         Объявляет — const float NextPartMultiplier = 4.0f;
999         Объявляет — const bool bHasReached = HasReachedInternal(GoalLocation, 0.0f, 0.0f, CurrentLocation, 0.0f, NextPartMultiplier);
1001         Если (bHasReached)
1003           Вызывает SwitchToNextPathPart()
1008 Если (bCanReachTarget && GetStatus() == EPathFollowingStatus::Moving)
1011   Объявляет — FMetaNavMeshPath* MetaNavPath = bIsUsingMetaPath ? Path->CastPath<FMetaNavMeshPath>() : nullptr;
1012   Если (MetaNavPath && GetStatus() == EPathFollowingStatus::Moving)
1014     Вызывает MetaNavPath->ConditionalMoveToNextSection(CurrentLocation, EMetaPathUpdateReason::MoveTick)
1018   Объявляет — const bool bHasNewSample = UpdateBlockDetection();
1019   Если (bHasNewSample && IsBlocked())
1021     Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Blocked, FPathFollowingResultFlags::None))
```

<a id="sym-1160226"></a>

## UCrowdFollowingComponent::FollowPathSegment

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1026 · function

```
void UCrowdFollowingComponent::FollowPathSegment(float DeltaTime)
```

AST · строки 1026–1053

```
1028 Если (!IsCrowdSimulationEnabled())
1030   Вызывает Super::FollowPathSegment(DeltaTime)
1032 Иначе
1032   Если (bUpdateDirectMoveVelocity)
1034     Объявляет — const FVector CurrentTargetPt = DestinationActor.IsValid() ? DestinationActor->GetActorLocation() : GetCurrentTargetLocation();
1035     Объявляет — const FVector AgentLoc = GetCrowdAgentLocation();
1036     Объявляет — const FVector NewDirection = (CurrentTargetPt - AgentLoc).GetSafeNormal();
1038     Объявляет — const bool bDirectionChanged = !NewDirection.Equals(CrowdAgentMoveDirection);
1039     Если (bDirectionChanged)
1041       Вызывает CurrentDestination.Set(Path->GetBaseActor(), CurrentTargetPt)
1042       Записывает в CrowdAgentMoveDirection значение NewDirection
1043       Записывает в MoveSegmentDirection значение NewDirection
1045       Объявляет — UCrowdManager* Manager = UCrowdManager::GetCurrent(GetWorld());
1046       Вызывает Manager->SetAgentMoveDirection(this, NewDirection)
1048       Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Log, TEXT("Updated direct move direction for crowd agent."))
1052 Вызывает UpdateMoveFocus()
```

<a id="sym-1160227"></a>

## UCrowdFollowingComponent::GetMoveFocus

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1055 · function

```
FVector UCrowdFollowingComponent::GetMoveFocus(bool bAllowStrafe) const
```

AST · строки 1055–1074

```
1060 Если (!bAllowStrafe && NavMovementInterface.IsValid() && IsCrowdSimulationEnabled())
1062   Объявляет — const FVector AgentLoc = NavMovementInterface->GetLocation();
1066   Объявляет — const FVector ForwardDir = NavMovementInterface->GetOwnerAsObject() && ((GetStatus() != EPathFollowingStatus::Moving) || (NavMovementInterface->IsFalling()) || CrowdAgentMoveDirection.IsNearlyZero()) ? NavMovementInterface->GetForwardVector() : CrowdAgentMoveDirection.GetSafeNormal2D();
1070   Возвращает AgentLoc + (ForwardDir * FAIConfig::Navigation::FocalPointDistance)
1073 Возвращает Super::GetMoveFocus(bAllowStrafe)
```

<a id="sym-1160228"></a>

## UCrowdFollowingComponent::OnNavNodeChanged

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1076 · function

```
void UCrowdFollowingComponent::OnNavNodeChanged(NavNodeRef NewPolyRef,NavNodeRef PrevPolyRef,int32 CorridorSize)
```

AST · строки 1076–1102

```
1078 Если (IsCrowdSimulationEnabled() && GetStatus() != EPathFollowingStatus::Idle)
1081   Объявляет — FNavMeshPath* NavPath = Path.IsValid() ? Path->CastPath<FNavMeshPath>() : NULL;
1082   Если (NavPath)
1084     Цикл — for (int32 Idx = LastPathPolyIndex; Idx < NavPath->PathCorridor.Num(); Idx++)
1086       Если (NavPath->PathCorridor[Idx] == NewPolyRef)
1088         Записывает в LastPathPolyIndex значение Idx
1089         Выходит из ближайшего цикла или switch — break;
1094   Вызывает UE_VLOG(GetOwner(), LogCrowdFollowing, Verbose, TEXT("OnNavNodeChanged, CorridorSize:%d, LastVisitedIndex:%d"), CorridorSize, LastPathPolyIndex)
1096   Объявляет — const bool bSwitchPart = ShouldSwitchPathPart(CorridorSize);
1097   Если (bSwitchPart && !bFinalPathPart)
1099     Вызывает SwitchToNextPathPart()
```

<a id="sym-1160229"></a>

## UCrowdFollowingComponent::ShouldSwitchPathPart

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1104 · function

```
bool UCrowdFollowingComponent::ShouldSwitchPathPart(int32 CorridorSize) const
```

Результат определяет оператор <= для левого операнда CorridorSize и правого операнда 2.

AST · строки 1104–1107

```
1106 Возвращает CorridorSize <= 2
```

<a id="sym-1160230"></a>

## UCrowdFollowingComponent::SwitchToNextPathPart

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1109 · function

```
void UCrowdFollowingComponent::SwitchToNextPathPart()
```

AST · строки 1109–1113

```
1111 Объявляет — const int32 NewPartStart = DetermineStartingPathPoint(NULL);
1112 Вызывает SetMoveSegment(NewPartStart)
```

<a id="sym-1160231"></a>

## UCrowdFollowingComponent::RegisterCrowdAgent

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1115 · function

```
void UCrowdFollowingComponent::RegisterCrowdAgent()
```

AST · строки 1115–1129

```
1117 Объявляет — UCrowdManager* CrowdManager = UCrowdManager::GetCurrent(GetWorld());
1118 Если (CrowdManager)
1120   Объявляет — ICrowdAgentInterface* IAgent = Cast<ICrowdAgentInterface>(this);
1121   Вызывает check(IAgent != nullptr)
1122   Вызывает CrowdManager->RegisterAgent(IAgent)
1123   Записывает в bRegisteredWithCrowdSimulation значение true
1125 Иначе
1127   Записывает в bRegisteredWithCrowdSimulation значение false
```

<a id="sym-1160232"></a>

## UCrowdFollowingComponent::OnNavigationInitDone

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1131 · function

```
void UCrowdFollowingComponent::OnNavigationInitDone()
```

AST · строки 1131–1144

```
1133 Вызывает Super::OnNavigationInitDone()
1135 Вызывает RegisterCrowdAgent()
1137 Если (!bRegisteredWithCrowdSimulation)
1139   Записывает в SimulationState значение ECrowdSimulationState::Disabled
1143 Вызывает SetNavMovementInterface(NavMovementInterface.Get())
```

<a id="sym-1160233"></a>

## UCrowdFollowingComponent::GetDebugStringTokens

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1146 · function

```
void UCrowdFollowingComponent::GetDebugStringTokens(TArray<FString> & Tokens,TArray<EPathFollowingDebugTokens::Type> & Flags) const
```

AST · строки 1146–1223

```
1148 Если (!IsCrowdSimulationEnabled())
1150   Вызывает Super::GetDebugStringTokens(Tokens, Flags)
1151   Завершает вызов без значения
1154 Вызывает Tokens.Add(GetStatusDesc())
1155 Вызывает Flags.Add(EPathFollowingDebugTokens::Description)
1157 Объявляет — UCrowdManager* Manager = UCrowdManager::GetCurrent(GetWorld());
1158 Если (Manager && !Manager->IsAgentValid(this))
1160   Вызывает Tokens.Add(TEXT("simulation"))
1161   Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1162   Вызывает Tokens.Add(TEXT("NOT ACTIVE"))
1163   Вызывает Flags.Add(EPathFollowingDebugTokens::FailedValue)
1166 Если (GetStatus() != EPathFollowingStatus::Moving)
1168   Завершает вызов без значения
1171 Объявляет — FString& StatusDesc = Tokens[0];
1172 Если (Path.IsValid())
1174   Объявляет — FNavMeshPath* NavMeshPath = Path->CastPath<FNavMeshPath>();
1175   Если (NavMeshPath)
1177     Обновляет StatusDesc операцией += с FString::Printf(TEXT(" (path:%d, visited:%d)"), PathStartIndex, LastPathPolyIndex)
1179   Иначе
1179     Если (Path->CastPath<FAbstractNavigationPath>())
1181       Обновляет StatusDesc операцией += с TEXT(" (direct)")
1183     Иначе
1185       Обновляет StatusDesc операцией += с TEXT(" (unknown path)")
1190 Объявляет — float AgentRadius = 0.0f;
1191 Объявляет — float AgentHalfHeight = 0.0f;
1192 Вызывает NavMovementInterface->GetSimpleCollisionCylinder(AgentRadius, AgentHalfHeight)
1194 Если (bFinalPathPart)
1196   Объявляет — float CurrentDot = 0.0f, CurrentDistance = 0.0f, CurrentHeight = 0.0f;
1197   Объявляет — uint8 bFailedDot = 0, bFailedDistance = 0, bFailedHeight = 0;
1198   Вызывает DebugReachTest(CurrentDot, CurrentDistance, CurrentHeight, bFailedHeight, bFailedDistance, bFailedHeight)
1200   Вызывает Tokens.Add(TEXT("dist2D"))
1201   Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1202   Вызывает Tokens.Add(FString::Printf(TEXT("%.0f"), CurrentDistance))
1203   Вызывает Flags.Add(bFailedDistance ? EPathFollowingDebugTokens::FailedValue : EPathFollowingDebugTokens::PassedValue)
1205   Вызывает Tokens.Add(TEXT("distZ"))
1206   Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1207   Вызывает Tokens.Add(FString::Printf(TEXT("%.0f"), CurrentHeight))
1208   Вызывает Flags.Add(bFailedHeight ? EPathFollowingDebugTokens::FailedValue : EPathFollowingDebugTokens::PassedValue)
1210 Иначе
1212   Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
1215   Объявляет — const FVector::FReal DistSq = (GetCurrentTargetLocation() - CurrentLocation).SizeSquared();
1216   Объявляет — const float PathSwitchThresSq = FMath::Square(AgentRadius * 5.0f);
1218   Вызывает Tokens.Add(TEXT("distance"))
1219   Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1220   Вызывает Tokens.Add(FString::Printf(TEXT("%.0f"), FMath::Sqrt(DistSq)))
1221   Вызывает Flags.Add((DistSq < PathSwitchThresSq) ? EPathFollowingDebugTokens::PassedValue : EPathFollowingDebugTokens::FailedValue)
```

<a id="sym-1160234"></a>

## UCrowdFollowingComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/Navigation/CrowdFollowingComponent.cpp, строка 1227 · function

```
void UCrowdFollowingComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 1227–1269

```
1229 Если (!IsCrowdSimulationEnabled())
1231   Вызывает Super::DescribeSelfToVisLog(Snapshot)
1232   Завершает вызов без значения
1235 Объявляет — FVisualLogStatusCategory Category;
1236 Записывает в Category.Category значение TEXT("Path following")
1238 Если (DestinationActor.IsValid())
1240   Вызывает Category.Add(TEXT("Goal"), GetNameSafe(DestinationActor.Get()))
1243 Объявляет — FString StatusDesc = GetStatusDesc();
1245 Объявляет — FNavMeshPath* NavMeshPath = Path.IsValid() ? Path->CastPath<FNavMeshPath>() : NULL;
1246 Объявляет — FAbstractNavigationPath* DirectPath = Path.IsValid() ? Path->CastPath<FAbstractNavigationPath>() : NULL;
1248 Если (GetStatus() == EPathFollowingStatus::Moving)
1250   Обновляет StatusDesc операцией += с FString::Printf(TEXT(" [path:%d, visited:%d]"), PathStartIndex, LastPathPolyIndex)
1253 Вызывает Category.Add(TEXT("Status"), StatusDesc)
1254 Вызывает Category.Add(TEXT("Path"), !Path.IsValid() ? TEXT("none") : NavMeshPath ? TEXT("navmesh") : DirectPath ? TEXT("direct") : TEXT("unknown"))
1256 Объявляет — UObject* CustomLinkOb = GetCurrentCustomLinkOb();
1257 Если (CustomLinkOb)
1259   Вызывает Category.Add(TEXT("SmartLink"), CustomLinkOb->GetName())
1262 Объявляет — UCrowdManager* Manager = UCrowdManager::GetCurrent(GetWorld());
1263 Если (Manager && !Manager->IsAgentValid(this))
1265   Вызывает Category.Add(TEXT("Simulation"), TEXT("unable to register!"))
1268 Вызывает Snapshot->Status.Add(Category)
```

<a id="sym-1160235"></a>

## FCrowdTickHelper::Tick

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 103 · function

```
void FCrowdTickHelper::Tick(float DeltaTime)
```

AST · строки 103–111

```
105 Ветка препроцессора — #if WITH_EDITOR
106   Если (Owner.IsValid())
108     Вызывает Owner->DebugTick()
```

<a id="sym-1160236"></a>

## FCrowdTickHelper::GetStatId

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 113 · function

```
TStatId FCrowdTickHelper::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCrowdTickHelper, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCrowdTickHelper, STATGROUP_Tickables)
```

<a id="sym-1160237"></a>

## FCrowdAgentData::ClearFilter

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 118 · function

```
void FCrowdAgentData::ClearFilter()
```

AST · строки 118–123

```
120 Ветка препроцессора — #if WITH_RECAST
121   Вызывает LinkFilter.Reset()
```

<a id="sym-1160238"></a>

## FCrowdAvoidanceSamplingPattern::AddSample

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 125 · function

```
void FCrowdAvoidanceSamplingPattern::AddSample(float AngleInDegrees,float NormalizedRadius)
```

AST · строки 125–129

```
127 Вызывает Angles.Add(FMath::DegreesToRadians(AngleInDegrees))
128 Вызывает Radii.Add(NormalizedRadius)
```

<a id="sym-1160239"></a>

## FCrowdAvoidanceSamplingPattern::AddSampleWithMirror

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 131 · function

```
void FCrowdAvoidanceSamplingPattern::AddSampleWithMirror(float AngleInDegrees,float NormalizedRadius)
```

AST · строки 131–135

```
133 Вызывает AddSample(AngleInDegrees, NormalizedRadius)
134 Вызывает AddSample(-AngleInDegrees, NormalizedRadius)
```

<a id="sym-1160240"></a>

## UCrowdManager::UCrowdManager

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 137 · function

```
UCrowdManager::UCrowdManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 137–209

```
137 Инициализирует — : Super(ObjectInitializer)
139 Записывает в MyNavData значение NULL
140 Ветка препроцессора — #if WITH_RECAST
141   Записывает в DetourCrowd значение NULL
143   Если (!HasAnyFlags(RF_ClassDefaultObject))
145     Записывает в DetourAvoidanceDebug значение dtAllocObstacleAvoidanceDebugData()
146     Вызывает DetourAvoidanceDebug->init(2048)
148     Записывает в DetourAgentDebug значение new dtCrowdAgentDebugInfo()
149     Вызывает FMemory::Memzero(DetourAgentDebug, sizeof(dtCrowdAgentDebugInfo))
150     Записывает в DetourAgentDebug->idx значение -1
151     Записывает в DetourAgentDebug->vod значение DetourAvoidanceDebug
153   Иначе
155     Записывает в DetourAgentDebug значение NULL
156     Записывает в DetourAvoidanceDebug значение NULL
159 Ветка препроцессора — #if WITH_EDITOR
160   Записывает в TickHelper значение NULL
161   Если (!HasAnyFlags(RF_ClassDefaultObject) && GIsEditor)
163     Записывает в TickHelper значение new FCrowdTickHelper()
164     Записывает в TickHelper->Owner значение this
168 Записывает в MaxAgents значение 50
169 Записывает в MaxAgentRadius значение 100.0f
170 Записывает в MaxAvoidedAgents значение 6
171 Записывает в MaxAvoidedWalls значение 8
172 Записывает в NavmeshCheckInterval значение 1.0f
173 Записывает в PathOptimizationInterval значение 0.5f
174 Записывает в SeparationDirClamp значение -1.0f
175 Записывает в PathOffsetRadiusMultiplier значение 1.0f
176 Записывает в bSingleAreaVisibilityOptimization значение true
177 Записывает в bPruneStartedOffmeshConnections значение false
178 Записывает в bEarlyReachTestOptimization значение false
179 Записывает в bAllowPathReplan значение true
180 Записывает в bResolveCollisions значение false
182 Объявляет — FCrowdAvoidanceConfig AvoidanceConfig11;
183 Записывает в AvoidanceConfig11.VelocityBias значение 0.5f
184 Записывает в AvoidanceConfig11.AdaptiveDivisions значение 5
185 Записывает в AvoidanceConfig11.AdaptiveRings значение 2
186 Записывает в AvoidanceConfig11.AdaptiveDepth значение 1
187 Вызывает AvoidanceConfig.Add(AvoidanceConfig11)
189 Объявляет — FCrowdAvoidanceConfig AvoidanceConfig22;
190 Записывает в AvoidanceConfig22.VelocityBias значение 0.5f
191 Записывает в AvoidanceConfig22.AdaptiveDivisions значение 5
192 Записывает в AvoidanceConfig22.AdaptiveRings значение 2
193 Записывает в AvoidanceConfig22.AdaptiveDepth значение 2
194 Вызывает AvoidanceConfig.Add(AvoidanceConfig22)
196 Объявляет — FCrowdAvoidanceConfig AvoidanceConfig45;
197 Записывает в AvoidanceConfig45.VelocityBias значение 0.5f
198 Записывает в AvoidanceConfig45.AdaptiveDivisions значение 7
199 Записывает в AvoidanceConfig45.AdaptiveRings значение 2
200 Записывает в AvoidanceConfig45.AdaptiveDepth значение 3
201 Вызывает AvoidanceConfig.Add(AvoidanceConfig45)
203 Объявляет — FCrowdAvoidanceConfig AvoidanceConfig66;
204 Записывает в AvoidanceConfig66.VelocityBias значение 0.5f
205 Записывает в AvoidanceConfig66.AdaptiveDivisions значение 7
206 Записывает в AvoidanceConfig66.AdaptiveRings значение 3
207 Записывает в AvoidanceConfig66.AdaptiveDepth значение 3
208 Вызывает AvoidanceConfig.Add(AvoidanceConfig66)
```

<a id="sym-1160241"></a>

## UCrowdManager::BeginDestroy

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 211 · function

```
void UCrowdManager::BeginDestroy()
```

AST · строки 211–229

```
213 Ветка препроцессора — #if WITH_RECAST
215   Вызывает ActiveAgents.Empty()
217   Вызывает dtFreeObstacleAvoidanceDebugData(DetourAvoidanceDebug)
218   Операция — delete DetourAgentDebug
221 Ветка препроцессора — #if WITH_EDITOR
222   Операция — delete TickHelper
225 Ветка препроцессора — #if WITH_RECAST
226   Вызывает DestroyCrowdManager()
228 Вызывает Super::BeginDestroy()
```

<a id="sym-1160242"></a>

## UCrowdManager::Tick

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 231 · function

```
void UCrowdManager::Tick(float DeltaTime)
```

AST · строки 231–324

```
233 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_Tick)
234 Вызывает INC_DWORD_STAT_BY(STAT_AI_Crowd_NumAgents, ActiveAgents.Num())
236 Ветка препроцессора — #if WITH_RECAST
237   Если (DetourCrowd)
239     Объявляет — int32 NumActive = DetourCrowd->cacheActiveAgents();
240     Если (NumActive)
242       Вызывает MyNavData->BeginBatchQuery()
244       Цикл — for (auto It = ActiveAgents.CreateIterator(); It; ++It)
247         Объявляет — FCrowdAgentData& AgentData = It.Value();
248         Если (AgentData.IsValid())
250           Вызывает PrepareAgentStep(It.Key(), AgentData, DeltaTime)
256       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepCorridorTime)
257       Вызывает DetourCrowd->updateStepCorridor(DeltaTime, DetourAgentDebug)
261       Если (bAllowPathReplan)
263         Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepPathsTime)
264         Вызывает DetourCrowd->updateStepPaths(DeltaTime, DetourAgentDebug)
267       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepProximityTime)
268       Вызывает DetourCrowd->updateStepProximityData(DeltaTime, DetourAgentDebug)
269       Вызывает PostProximityUpdate()
272       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepNextPointTime)
273       Вызывает DetourCrowd->updateStepNextMovePoint(DeltaTime, DetourAgentDebug)
274       Вызывает PostMovePointUpdate()
277       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepSteeringTime)
278       Вызывает DetourCrowd->updateStepSteering(DeltaTime, DetourAgentDebug)
281       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepAvoidanceTime)
282       Вызывает DetourCrowd->updateStepAvoidance(DeltaTime, DetourAgentDebug)
284       Если (bResolveCollisions)
286         Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepCollisionsTime)
287         Вызывает DetourCrowd->updateStepMove(DeltaTime, DetourAgentDebug)
290       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepComponentsTime)
291       Вызывает UpdateAgentPaths()
294       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepNavLinkTime)
295       Вызывает DetourCrowd->updateStepOffMeshVelocity(DeltaTime, DetourAgentDebug)
300       Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_StepMovementTime)
301       Цикл — for (auto It = ActiveAgents.CreateIterator(); It; ++It)
303         Объявляет — const FCrowdAgentData& AgentData = It.Value();
304         Если (AgentData.bIsSimulated && AgentData.IsValid())
306           Объявляет — UCrowdFollowingComponent* CrowdComponent = Cast<UCrowdFollowingComponent>(It.Key());
307           Если (CrowdComponent && CrowdComponent->IsCrowdSimulationEnabled())
309             Вызывает ApplyVelocity(CrowdComponent, AgentData.AgentIndex)
315       Вызывает MyNavData->FinishBatchQuery()
317       Ветка препроцессора — #if WITH_EDITOR
319         Вызывает DetourAvoidanceDebug->normalizeSamples()
```

<a id="sym-1160243"></a>

## UCrowdManager::PostEditChangeProperty

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 327 · function

```
void UCrowdManager::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 327–336

```
329 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
331 Ветка препроцессора — #if WITH_RECAST
333   Вызывает DestroyCrowdManager()
334   Вызывает CreateCrowdManager()
```

<a id="sym-1160244"></a>

## UCrowdManager::RegisterAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 339 · function

```
void UCrowdManager::RegisterAgent(ICrowdAgentInterface * Agent)
```

AST · строки 339–359

```
341 Если (Agent == nullptr)
343   Вызывает UE_LOGF(LogCrowdFollowing, Warning, "%s, Trying to add an invalid agent interface pointer.", __FUNCTION__)
344   Завершает вызов без значения
347 Вызывает UpdateNavData()
349 Объявляет — FCrowdAgentData AgentData;
351 Ветка препроцессора — #if WITH_RECAST
352   Если (DetourCrowd)
354     Вызывает AddAgent(Agent, AgentData)
358 Вызывает ActiveAgents.Add(Agent, AgentData)
```

<a id="sym-1160245"></a>

## UCrowdManager::UnregisterAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 361 · function

```
void UCrowdManager::UnregisterAgent(const ICrowdAgentInterface * Agent)
```

AST · строки 361–372

```
363 Ветка препроцессора — #if WITH_RECAST
364   Объявляет — FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
365   Если (DetourCrowd && AgentData)
367     Вызывает RemoveAgent(Agent, AgentData)
371 Вызывает ActiveAgents.Remove(Agent)
```

<a id="sym-1160246"></a>

## UCrowdManager::IsAgentValid

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 374 · function

```
bool UCrowdManager::IsAgentValid(const UCrowdFollowingComponent * AgentComponent) const
```

AST · строки 374–378

```
376 Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
377 Возвращает AgentData && AgentData->IsValid()
```

<a id="sym-1160247"></a>

## UCrowdManager::IsAgentValid

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 380 · function

```
bool UCrowdManager::IsAgentValid(const ICrowdAgentInterface * Agent) const
```

AST · строки 380–384

```
382 Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
383 Возвращает AgentData && AgentData->IsValid()
```

<a id="sym-1160248"></a>

## UCrowdManager::UpdateAgentParams

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 386 · function

```
void UCrowdManager::UpdateAgentParams(const ICrowdAgentInterface * Agent) const
```

AST · строки 386–404

```
388 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
390 Ветка препроцессора — #if WITH_RECAST
391   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
392   Если (DetourCrowd && AgentData && AgentData->IsValid())
394     Объявляет — dtCrowdAgentParams Params;
395     Вызывает GetAgentParams(Agent, Params)
396     Записывает в Params.linkFilter значение AgentData->LinkFilter
399     Записывает в ((FCrowdAgentData*)AgentData)->bWantsPathOptimization значение (Params.updateFlags & DT_CROWD_OPTIMIZE_VIS) != 0
401     Вызывает DetourCrowd->updateAgentParameters(AgentData->AgentIndex, Params)
```

<a id="sym-1160249"></a>

## UCrowdManager::UpdateAgentState

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 406 · function

```
void UCrowdManager::UpdateAgentState(const ICrowdAgentInterface * Agent) const
```

AST · строки 406–417

```
408 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
410 Ветка препроцессора — #if WITH_RECAST
411   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
412   Если (DetourCrowd && AgentData && AgentData->IsValid())
414     Вызывает DetourCrowd->updateAgentState(AgentData->AgentIndex, false)
```

<a id="sym-1160250"></a>

## UCrowdManager::OnAgentFinishedCustomLink

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 419 · function

```
void UCrowdManager::OnAgentFinishedCustomLink(const ICrowdAgentInterface * Agent) const
```

AST · строки 419–428

```
421 Ветка препроцессора — #if WITH_RECAST
422   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
423   Если (DetourCrowd && AgentData && AgentData->IsValid())
425     Вызывает DetourCrowd->setAgentBackOnLink(AgentData->AgentIndex)
```

<a id="sym-1160251"></a>

## UCrowdManager::SetAgentMoveTarget

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 430 · function

```
bool UCrowdManager::SetAgentMoveTarget(const UCrowdFollowingComponent * AgentComponent,const FVector & MoveTarget,FSharedConstNavQueryFilter Filter) const
```

AST · строки 430–454

```
432 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
434 Объявляет — bool bSuccess = false;
436 Ветка препроцессора — #if WITH_RECAST
437   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
438   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
440     Объявляет — FNavLocation ProjectedLoc;
441     Вызывает MyNavData->ProjectPoint(MoveTarget, ProjectedLoc, MyNavData->GetDefaultQueryExtent(), Filter)
443     Объявляет — const INavigationQueryFilterInterface* NavFilter = Filter.IsValid() ? Filter->GetImplementation() : MyNavData->GetDefaultQueryFilterImpl();
444     Объявляет — const dtQueryFilter* DetourFilter = ((const FRecastQueryFilter*)NavFilter)->GetAsDetourQueryFilter();
445     Вызывает DetourCrowd->updateAgentFilter(AgentData->AgentIndex, DetourFilter)
446     Вызывает DetourCrowd->updateAgentState(AgentData->AgentIndex, false)
448     Объявляет — const FVector RcTargetPos = Unreal2RecastPoint(MoveTarget);
449     Записывает в bSuccess значение DetourCrowd->requestMoveTarget(AgentData->AgentIndex, ProjectedLoc.NodeRef, &RcTargetPos.X)
453 Возвращает bSuccess
```

<a id="sym-1160252"></a>

## UCrowdManager::SetAgentMoveDirection

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 456 · function

```
bool UCrowdManager::SetAgentMoveDirection(const UCrowdFollowingComponent * AgentComponent,const FVector & MoveDirection) const
```

AST · строки 456–474

```
458 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
460 Объявляет — bool bSuccess = false;
462 Ветка препроцессора — #if WITH_RECAST
463   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
464   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
466     Вызывает DetourCrowd->updateAgentState(AgentData->AgentIndex, false)
468     Объявляет — const FVector RcTargetVelocity = Unreal2RecastPoint(MoveDirection * AgentComponent->GetCrowdAgentMaxSpeed());
469     Записывает в bSuccess значение DetourCrowd->requestMoveVelocity(AgentData->AgentIndex, &RcTargetVelocity.X)
473 Возвращает bSuccess
```

<a id="sym-1160253"></a>

## UCrowdManager::SetAgentMovePath

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 476 · function

```
bool UCrowdManager::SetAgentMovePath(const UCrowdFollowingComponent * AgentComponent,const FNavMeshPath * Path,int32 PathSectionStart,int32 PathSectionEnd,const FVector & PathSectionEndLocation) const
```

AST · строки 476–518

```
479 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
481 Объявляет — bool bSuccess = false;
483 Ветка препроцессора — #if WITH_RECAST
484   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
485   Объявляет — ARecastNavMesh* RecastNavData = Cast<ARecastNavMesh>(MyNavData);
486   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd && RecastNavData && Path && (Path->GetPathPoints().Num() > 1) && Path->PathCorridor.IsValidIndex(PathSectionStart) && Path->PathCorridor.IsValidIndex(PathSectionEnd))
491     Объявляет — FVector TargetPos = PathSectionEndLocation;
492     Если (PathSectionEnd < (Path->PathCorridor.Num() - 1))
494       Вызывает RecastNavData->GetPolyCenter(Path->PathCorridor[PathSectionEnd], TargetPos)
497     Объявляет — TArray<dtPolyRef> PathRefs;
498     Цикл — for (int32 Idx = PathSectionStart; Idx <= PathSectionEnd; Idx++)
500       Вызывает PathRefs.Add(Path->PathCorridor[Idx])
503     Объявляет — const INavigationQueryFilterInterface* NavFilter = Path->GetFilter().IsValid() ? Path->GetFilter()->GetImplementation() : MyNavData->GetDefaultQueryFilterImpl();
504     Объявляет — const dtQueryFilter* DetourFilter = ((const FRecastQueryFilter*)NavFilter)->GetAsDetourQueryFilter();
505     Вызывает DetourCrowd->updateAgentFilter(AgentData->AgentIndex, DetourFilter)
506     Вызывает DetourCrowd->updateAgentState(AgentData->AgentIndex, false)
508     Объявляет — const FVector RcTargetPos = Unreal2RecastPoint(TargetPos);
509     Записывает в bSuccess значение DetourCrowd->requestMoveTarget(AgentData->AgentIndex, PathRefs.Last(), &RcTargetPos.X)
510     Если (bSuccess)
512       Записывает в bSuccess значение DetourCrowd->setAgentCorridor(AgentData->AgentIndex, PathRefs.GetData(), PathRefs.Num())
517 Возвращает bSuccess
```

<a id="sym-1160254"></a>

## UCrowdManager::ClearAgentMoveTarget

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 520 · function

```
void UCrowdManager::ClearAgentMoveTarget(const UCrowdFollowingComponent * AgentComponent) const
```

AST · строки 520–532

```
522 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
524 Ветка препроцессора — #if WITH_RECAST
525   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
526   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
528     Вызывает DetourCrowd->resetMoveTarget(AgentData->AgentIndex)
529     Вызывает DetourCrowd->resetAgentVelocity(AgentData->AgentIndex)
```

<a id="sym-1160255"></a>

## UCrowdManager::PauseAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 534 · function

```
void UCrowdManager::PauseAgent(const UCrowdFollowingComponent * AgentComponent) const
```

AST · строки 534–547

```
536 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
538 Ветка препроцессора — #if WITH_RECAST
539   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
540   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
542     Вызывает DetourCrowd->setAgentWaiting(AgentData->AgentIndex)
543     Вызывает DetourCrowd->resetAgentVelocity(AgentData->AgentIndex)
```

<a id="sym-1160256"></a>

## UCrowdManager::ResumeAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 549 · function

```
void UCrowdManager::ResumeAgent(const UCrowdFollowingComponent * AgentComponent,bool bForceReplanPath) const
```

AST · строки 549–560

```
551 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
553 Ветка препроцессора — #if WITH_RECAST
554   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
555   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
557     Вызывает DetourCrowd->updateAgentState(AgentData->AgentIndex, bForceReplanPath)
```

<a id="sym-1160257"></a>

## UCrowdManager::GetNumNearbyAgents

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 562 · function

```
int32 UCrowdManager::GetNumNearbyAgents(const ICrowdAgentInterface * Agent) const
```

AST · строки 562–576

```
564 Объявляет — int32 NumNearby = 0;
566 Ветка препроцессора — #if WITH_RECAST
567   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
568   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
570     Объявляет — const dtCrowdAgent* ag = DetourCrowd->getAgent(AgentData->AgentIndex);
571     Записывает в NumNearby значение ag ? ag->nneis : 0
575 Возвращает NumNearby
```

<a id="sym-1160258"></a>

## UCrowdManager::GetNearbyAgentLocations

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 578 · function

```
int32 UCrowdManager::GetNearbyAgentLocations(const ICrowdAgentInterface * Agent,TArray<FVector> & OutLocations) const
```

AST · строки 578–605

```
580 Объявляет — const int32 InitialSize = OutLocations.Num();
581 Ветка препроцессора — #if WITH_RECAST
582   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(Agent);
584   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd)
586     Объявляет — const dtCrowdAgent* CrowdAgent = DetourCrowd->getAgent(AgentData->AgentIndex);
588     Если (CrowdAgent)
590       Вызывает OutLocations.Reserve(InitialSize + CrowdAgent->nneis)
592       Цикл — for (int32 NeighbourIndex = 0; NeighbourIndex < CrowdAgent->nneis; NeighbourIndex++)
594         Объявляет — const dtCrowdAgent* NeighbourAgent = DetourCrowd->getAgent(CrowdAgent->neis[NeighbourIndex].idx);
595         Если (NeighbourAgent)
597           Вызывает OutLocations.Add(Recast2UnrealPoint(NeighbourAgent->npos))
604 Возвращает OutLocations.Num() - InitialSize
```

<a id="sym-1160259"></a>

## UCrowdManager::GetAvoidanceConfig

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 607 · function

```
bool UCrowdManager::GetAvoidanceConfig(int32 Idx,FCrowdAvoidanceConfig & Data) const
```

AST · строки 607–616

```
609 Если (AvoidanceConfig.IsValidIndex(Idx))
611   Записывает в Data значение AvoidanceConfig[Idx]
612   Возвращает true
615 Возвращает false
```

<a id="sym-1160260"></a>

## UCrowdManager::SetAvoidanceConfig

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 618 · function

```
bool UCrowdManager::SetAvoidanceConfig(int32 Idx,const FCrowdAvoidanceConfig & Data)
```

AST с фрагментами · строки 618–638

```
620 Если (AvoidanceConfig.IsValidIndex(Idx))
622   Записывает в AvoidanceConfig[Idx] значение Data
624 Ветка препроцессора — #if WITH_RECAST
625   Объявляет — else if (Idx < DT_CROWD_MAX_OBSTAVOIDANCE_PARAMS)
627   Вызывает AvoidanceConfig.SetNum(Idx + 1)
628   Записывает в AvoidanceConfig[Idx] значение Data
631 Операция — else { return false; }
636 Вызывает UpdateAvoidanceConfig()
637 Возвращает true
```

<a id="sym-1160261"></a>

## UCrowdManager::AdjustAgentPathStart

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 640 · function

```
void UCrowdManager::AdjustAgentPathStart(const UCrowdFollowingComponent * AgentComponent,const FNavMeshPath * Path,int32 & PathStartIdx) const
```

AST · строки 640–665

```
642 Ветка препроцессора — #if WITH_RECAST
643   Объявляет — const FCrowdAgentData* AgentData = ActiveAgents.Find(AgentComponent);
644   Если (AgentData && AgentData->bIsSimulated && AgentData->IsValid() && DetourCrowd && Path && Path->PathCorridor.Num() > PathStartIdx)
647     Объявляет — const dtCrowdAgent* ag = DetourCrowd->getAgent(AgentData->AgentIndex);
648     Объявляет — const dtPolyRef* agPath = ag->corridor.getPath();
650     Цикл — for (int32 Idx = 0; Idx < ag->corridor.getPathCount(); Idx++)
652       Объявляет — const dtPolyRef TestRef = ag->corridor.getFirstPoly();
654       Цикл — for (int32 TestIdx = PathStartIdx; TestIdx < Path->PathCorridor.Num(); TestIdx++)
656         Если (Path->PathCorridor[TestIdx] == TestRef)
658           Записывает в PathStartIdx значение TestIdx
659           Завершает вызов без значения
```

<a id="sym-1160262"></a>

## UCrowdManager::SetOffmeshConnectionPruning

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 667 · function

```
void UCrowdManager::SetOffmeshConnectionPruning(bool bRemoveFromCorridor)
```

AST · строки 667–676

```
669 Записывает в bPruneStartedOffmeshConnections значение bRemoveFromCorridor
670 Ветка препроцессора — #if WITH_RECAST
671   Если (DetourCrowd)
673     Вызывает DetourCrowd->setPruneStartedOffmeshConnections(bRemoveFromCorridor)
```

<a id="sym-1160263"></a>

## UCrowdManager::SetSingleAreaVisibilityOptimization

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 678 · function

```
void UCrowdManager::SetSingleAreaVisibilityOptimization(bool bEnable)
```

AST · строки 678–687

```
680 Записывает в bSingleAreaVisibilityOptimization значение bEnable
681 Ветка препроцессора — #if WITH_RECAST
682   Если (DetourCrowd)
684     Вызывает DetourCrowd->setSingleAreaVisibilityOptimization(bEnable)
```

<a id="sym-1160264"></a>

## UCrowdManager::AddAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 691 · function

```
void UCrowdManager::AddAgent(const ICrowdAgentInterface * Agent,FCrowdAgentData & AgentData) const
```

AST · строки 691–719

```
693 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
695 Объявляет — dtCrowdAgentParams Params;
696 Вызывает GetAgentParams(Agent, Params)
699 Записывает в AgentData.bWantsPathOptimization значение (Params.updateFlags & DT_CROWD_OPTIMIZE_VIS) != 0
703 Объявляет — TSharedPtr<dtQuerySpecialLinkFilter> MyLinkFilter;
704 Объявляет — const UCrowdFollowingComponent* CrowdComponent = Cast<const UCrowdFollowingComponent>(Agent);
705 Если (CrowdComponent)
707   Объявляет — UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(GetOuter());
708   Записывает в MyLinkFilter значение MakeShareable(new FRecastSpeciaLinkFilter(NavSys, CrowdComponent->GetOuter()))
711 Записывает в Params.linkFilter значение MyLinkFilter
713 Объявляет — const FVector RcAgentPos = Unreal2RecastPoint(Agent->GetCrowdAgentLocation());
714 Объявляет — const dtQueryFilter* DefaultFilter = ((const FRecastQueryFilter*)MyNavData->GetDefaultQueryFilterImpl())->GetAsDetourQueryFilter();
716 Записывает в AgentData.AgentIndex значение DetourCrowd->addAgent(&RcAgentPos.X, Params, DefaultFilter)
717 Записывает в AgentData.bIsSimulated значение (Params.collisionQueryRange > 0.0f) && (CrowdComponent == NULL || CrowdComponent->IsCrowdSimulationEnabled())
718 Записывает в AgentData.LinkFilter значение MyLinkFilter
```

<a id="sym-1160265"></a>

## UCrowdManager::RemoveAgent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 721 · function

```
void UCrowdManager::RemoveAgent(const ICrowdAgentInterface * Agent,FCrowdAgentData * AgentData) const
```

AST · строки 721–727

```
723 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Crowd_AgentUpdateTime)
725 Вызывает DetourCrowd->removeAgent(AgentData->AgentIndex)
726 Вызывает AgentData->ClearFilter()
```

<a id="sym-1160266"></a>

## UCrowdManager::GetAgentParams

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 729 · function

```
void UCrowdManager::GetAgentParams(const ICrowdAgentInterface * Agent,dtCrowdAgentParams & AgentParams) const
```

AST · строки 729–770

```
731 Объявляет — float CylRadius = 0.0f, CylHalfHeight = 0.0f;
732 Вызывает Agent->GetCrowdAgentCollisions(CylRadius, CylHalfHeight)
735 Записывает в AgentParams.linkFilter значение nullptr
737 Вызывает FMemory::Memzero(&AgentParams, sizeof(dtCrowdAgentParams))
739 Записывает в AgentParams.radius значение CylRadius
740 Записывает в AgentParams.height значение CylHalfHeight * 2.0f
741 Записывает в AgentParams.avoidanceQueryMultiplier значение 1.0f
742 Записывает в AgentParams.avoidanceGroup значение Agent->GetCrowdAgentAvoidanceGroup()
743 Записывает в AgentParams.groupsToAvoid значение Agent->GetCrowdAgentGroupsToAvoid()
744 Записывает в AgentParams.groupsToIgnore значение Agent->GetCrowdAgentGroupsToIgnore()
749 Объявляет — const UCrowdFollowingComponent* CrowdComponent = Cast<const UCrowdFollowingComponent>(Agent);
750 Если (CrowdComponent)
752   Записывает в AgentParams.collisionQueryRange значение CrowdComponent->GetCrowdCollisionQueryRange()
753   Записывает в AgentParams.pathOptimizationRange значение CrowdComponent->GetCrowdPathOptimizationRange()
754   Записывает в AgentParams.separationWeight значение CrowdComponent->GetCrowdSeparationWeight()
755   Записывает в AgentParams.obstacleAvoidanceType значение IntCastChecked<unsigned char>((int32)CrowdComponent->GetCrowdAvoidanceQuality())
756   Записывает в AgentParams.avoidanceQueryMultiplier значение CrowdComponent->GetCrowdAvoidanceRangeMultiplier()
758   Если (CrowdComponent->IsCrowdSimulationEnabled())
760     Записывает в AgentParams.updateFlags значение (CrowdComponent->IsCrowdAnticipateTurnsActive() ? DT_CROWD_ANTICIPATE_TURNS : 0) | (CrowdComponent->IsCrowdObstacleAvoidanceActive() ? DT_CROWD_OBSTACLE_AVOIDANCE : 0) | (CrowdComponent->IsCrowdSeparationActive() ? DT_CROWD_SEPARATION : 0) | (CrowdComponent->IsCrowdOptimizeVisibilityEnabled() ? (DT_CROWD_OPTIMIZE_VIS | DT_CROWD_OPTIMIZE_VIS_MULTI) : 0) | (CrowdComponent->IsCrowdOptimizeTopologyActive() ? DT_CROWD_OPTIMIZE_TOPO : 0) | (CrowdComponent->IsCrowdPathOffsetEnabled() ? DT_CROWD_OFFSET_PATH : 0) | (CrowdComponent->IsCrowdSlowdownAtGoalEnabled() ? DT_CROWD_SLOWDOWN_AT_GOAL : 0)
```

<a id="sym-1160267"></a>

## UCrowdManager::PrepareAgentStep

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 772 · function

```
void UCrowdManager::PrepareAgentStep(const ICrowdAgentInterface * Agent,FCrowdAgentData & AgentData,float DeltaTime) const
```

AST · строки 772–796

```
774 Объявляет — dtCrowdAgent* ag = (dtCrowdAgent*)DetourCrowd->getAgent(AgentData.AgentIndex);
775 Записывает в ag->params.maxSpeed значение Agent->GetCrowdAgentMaxSpeed()
777 Объявляет — FVector RcLocation = Unreal2RecastPoint(Agent->GetCrowdAgentLocation());
778 Объявляет — FVector RcVelocity = Unreal2RecastPoint(Agent->GetCrowdAgentVelocity());
780 Вызывает dtVcopy(ag->npos, &RcLocation.X)
781 Вызывает dtVcopy(ag->vel, &RcVelocity.X)
783 Если (AgentData.bWantsPathOptimization)
785   Обновляет AgentData.PathOptRemainingTime операцией -= с DeltaTime
786   Если (AgentData.PathOptRemainingTime > 0)
788     Обновляет ag->params.updateFlags операцией &= с ~DT_CROWD_OPTIMIZE_VIS
790   Иначе
792     Обновляет ag->params.updateFlags операцией |= с DT_CROWD_OPTIMIZE_VIS
793     Записывает в AgentData.PathOptRemainingTime значение PathOptimizationInterval
```

<a id="sym-1160268"></a>

## UCrowdManager::ApplyVelocity

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 798 · function

```
void UCrowdManager::ApplyVelocity(UCrowdFollowingComponent * AgentComponent,int32 AgentIndex) const
```

AST · строки 798–817

```
800 Объявляет — const dtCrowdAgent* ag = DetourCrowd->getAgent(AgentIndex);
801 Объявляет — const dtCrowdAgentAnimation* anims = DetourCrowd->getAgentAnims();
803 Объявляет — const FVector NewVelocity = Recast2UnrealPoint(ag->nvel);
804 Объявляет — const FVector::FReal* RcDestCorner = anims[AgentIndex].active ? anims[AgentIndex].endPos : ag->ncorners ? &ag->cornerVerts[0] : &ag->npos[0];
807 Объявляет — const bool bIsNearEndOfPath = (ag->ncorners == 1) && ((ag->cornerFlags[0] & DT_STRAIGHTPATH_OFFMESH_CONNECTION) == 0);
809 Объявляет — const FVector DestPathCorner = Recast2UnrealPoint(RcDestCorner);
810 Вызывает AgentComponent->ApplyCrowdAgentVelocity(NewVelocity, DestPathCorner, anims[AgentIndex].active != 0, bIsNearEndOfPath)
812 Если (bResolveCollisions)
814   Объявляет — const FVector NewPosition = Recast2UnrealPoint(ag->npos);
815   Вызывает AgentComponent->ApplyCrowdAgentPosition(NewPosition)
```

<a id="sym-1160269"></a>

## UCrowdManager::UpdateAgentPaths

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 819 · function

```
void UCrowdManager::UpdateAgentPaths()
```

AST · строки 819–880

```
821 Объявляет — UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(GetOuter());
822 Объявляет — ARecastNavMesh* RecastNavData = Cast<ARecastNavMesh>(MyNavData);
823 Если (RecastNavData == NULL)
825   Завершает вызов без значения
828 Объявляет — const dtCrowdAgentAnimation* AgentAnims = DetourCrowd->getAgentAnims();
829 Цикл — for (auto It = ActiveAgents.CreateIterator(); It; ++It)
831   Объявляет — FCrowdAgentData& AgentData = It.Value();
832   Если (AgentData.bIsSimulated && AgentData.IsValid())
834     Объявляет — UCrowdFollowingComponent* CrowdComponent = nullptr;
836     Объявляет — const dtCrowdAgent* Agent = DetourCrowd->getAgent(AgentData.AgentIndex);
837     Объявляет — dtPolyRef AgentPolyRef = Agent->corridor.getFirstPoly();
840     Объявляет — const dtCrowdAgentAnimation& AnimInfo = AgentAnims[AgentData.AgentIndex];
841     Если (AnimInfo.active)
843       Записывает в AgentPolyRef значение AnimInfo.polyRef
845       Если (AnimInfo.t == 0)
847         Объявляет — const FNavLinkId NavLinkId = RecastNavData->GetNavLinkUserId(AnimInfo.polyRef);
848         Объявляет — INavLinkCustomInterface* CustomLink = NavSys->GetCustomLink(NavLinkId);
850         Если (CustomLink)
852           Объявляет — FVector EndPt = Recast2UnrealPoint(AnimInfo.endPos);
855           Вызывает DetourCrowd->setAgentWaiting(AgentData.AgentIndex)
856           Вызывает DetourCrowd->resetAgentVelocity(AgentData.AgentIndex)
859           Записывает в CrowdComponent значение (CrowdComponent ? CrowdComponent : (UCrowdFollowingComponent*)Cast<const UCrowdFollowingComponent>(It.Key()))
860           Если (CrowdComponent)
862             Вызывает CrowdComponent->StartUsingCustomLink(CustomLink, EndPt)
869     Если (AgentPolyRef != AgentData.PrevPoly)
871       Записывает в CrowdComponent значение (CrowdComponent ? CrowdComponent : (UCrowdFollowingComponent*)Cast<const UCrowdFollowingComponent>(It.Key()))
872       Если (CrowdComponent)
874         Вызывает CrowdComponent->OnNavNodeChanged(AgentPolyRef, AgentData.PrevPoly, Agent->corridor.getPathCount())
875         Записывает в AgentData.PrevPoly значение AgentPolyRef
```

<a id="sym-1160270"></a>

## UCrowdManager::UpdateSelectedDebug

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 882 · function

```
void UCrowdManager::UpdateSelectedDebug(const ICrowdAgentInterface * Agent,int32 AgentIndex) const
```

AST · строки 882–895

```
884 Ветка препроцессора — #if WITH_EDITOR
885   Объявляет — const UObject* Obj = Cast<const UObject>(Agent);
886   Если (GIsEditor && Obj)
888     Объявляет — const AController* TestController = Cast<const AController>(Obj->GetOuter());
889     Если (TestController && TestController->GetPawn() && TestController->GetPawn()->IsSelected())
891       Записывает в DetourAgentDebug->idx значение AgentIndex
```

<a id="sym-1160271"></a>

## UCrowdManager::CreateCrowdManager

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 897 · function

```
void UCrowdManager::CreateCrowdManager()
```

AST · строки 897–951

```
899 Если (MyNavData == nullptr)
903   Вызывает UpdateNavData()
905   Вызывает UE_CLOGF(MyNavData == nullptr, LogCrowdFollowing, Warning, "Unable to find RecastNavMesh instance while trying to create UCrowdManager instance")
906   Завершает вызов без значения
909 Объявляет — ARecastNavMesh* RecastNavData = Cast<ARecastNavMesh>(MyNavData);
910 Объявляет — dtNavMesh* NavMeshPtr = RecastNavData->GetRecastMesh();
912 Если (NavMeshPtr)
914   Записывает в DetourCrowd значение dtAllocCrowd()
917 Если (DetourCrowd)
919   Вызывает DetourCrowd->init(MaxAgents, MaxAgentRadius, NavMeshPtr)
920   Вызывает DetourCrowd->setAgentCheckInterval(NavmeshCheckInterval)
921   Вызывает DetourCrowd->setSeparationFilter(SeparationDirClamp)
922   Вызывает DetourCrowd->setSingleAreaVisibilityOptimization(bSingleAreaVisibilityOptimization)
923   Вызывает DetourCrowd->setPruneStartedOffmeshConnections(bPruneStartedOffmeshConnections)
924   Вызывает DetourCrowd->setEarlyReachTestOptimization(bEarlyReachTestOptimization)
925   Вызывает DetourCrowd->setPathOffsetRadiusMultiplier(PathOffsetRadiusMultiplier)
927   Вызывает DetourCrowd->initAvoidance(MaxAvoidedAgents, MaxAvoidedWalls, FMath::Max(SamplingPatterns.Num(), 1))
929   Цикл — for (int32 Idx = 0; Idx < SamplingPatterns.Num(); Idx++)
931     Объявляет — const FCrowdAvoidanceSamplingPattern& Info = SamplingPatterns[Idx];
932     Если (Info.Angles.Num() > 0 && Info.Angles.Num() == Info.Radii.Num())
934       Объявляет — const TArray<FVector::FReal> Angles = UE::LWC::ConvertArrayType<FVector::FReal>(Info.Angles);
935       Объявляет — const TArray<FVector::FReal> Radii = UE::LWC::ConvertArrayType<FVector::FReal>(Info.Radii);
937       Вызывает DetourCrowd->setObstacleAvoidancePattern(Idx, Angles.GetData(), Radii.GetData(), Angles.Num())
941   Вызывает UpdateAvoidanceConfig()
943   Вызывает AgentFlags.Reset()
944   Вызывает AgentFlags.AddZeroed(MaxAgents)
946   Цикл — for (auto It = ActiveAgents.CreateIterator(); It; ++It)
948     Вызывает AddAgent(It.Key(), It.Value())
```

<a id="sym-1160272"></a>

## UCrowdManager::DestroyCrowdManager

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 953 · function

```
void UCrowdManager::DestroyCrowdManager()
```

AST · строки 953–958

```
956 Вызывает dtFreeCrowd(DetourCrowd)
957 Записывает в DetourCrowd значение NULL
```

<a id="sym-1160273"></a>

## UCrowdManager::GetDebugDrawingWorld

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 961 · function

```
UWorld * UCrowdManager::GetDebugDrawingWorld() const
```

AST · строки 961–983

```
963 Объявляет — UWorld* DebugDrawingWorld = GetWorld();
965 Ветка препроцессора — #if WITH_EDITORONLY_DATA
967   Если (DebugDrawingWorld != nullptr && DebugDrawingWorld->GetNetMode() == ENetMode::NM_DedicatedServer)
970     Объявляет — const TIndirectArray<FWorldContext>& WorldContexts = GEngine->GetWorldContexts();
971     Перебор — for (const FWorldContext& Context : WorldContexts)
973       Если (Context.World()->IsGameWorld() && Context.World()->GetNetMode() != ENetMode::NM_DedicatedServer)
975         Записывает в DebugDrawingWorld значение Context.World()
976         Выходит из ближайшего цикла или switch — break;
982 Возвращает DebugDrawingWorld
```

<a id="sym-1160274"></a>

## UCrowdManager::DrawDebugCorners

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 985 · function

```
void UCrowdManager::DrawDebugCorners(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 985–1004

```
987 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
990 Объявляет — FVector P0 = Recast2UnrealPoint(CrowdAgent->npos);
991 Цикл — for (int32 Idx = 0; Idx < CrowdAgent->ncorners; Idx++)
993   Объявляет — FVector P1 = Recast2UnrealPoint(&CrowdAgent->cornerVerts[Idx * 3]);
994   Вызывает DrawDebugLine(DebugDrawingWorld, P0 + FCrowdDebug::Offset, P1 + FCrowdDebug::Offset, FCrowdDebug::Corner, false, -1.0f, SDPG_World, 2.0f)
995   Записывает в P0 значение P1
999 Если (CrowdAgent->ncorners > 0 && (CrowdAgent->cornerFlags[CrowdAgent->ncorners - 1] & DT_STRAIGHTPATH_OFFMESH_CONNECTION))
1001   Объявляет — FVector P0 = Recast2UnrealPoint(&CrowdAgent->cornerVerts[(CrowdAgent->ncorners - 1) * 3]);
1002   Вызывает DrawDebugLine(DebugDrawingWorld, P0, P0 + FCrowdDebug::Offset * 2.0f, FCrowdDebug::CornerLink, false, -1.0f, SDPG_World, 2.0f)
```

<a id="sym-1160275"></a>

## UCrowdManager::DrawDebugCollisionSegments

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1006 · function

```
void UCrowdManager::DrawDebugCollisionSegments(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 1006–1026

```
1008 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1010 Объявляет — FVector Center = Recast2UnrealPoint(CrowdAgent->boundary.getCenter()) + FCrowdDebug::Offset;
1011 Вызывает DrawDebugCylinder(DebugDrawingWorld, Center - FCrowdDebug::Offset, Center, UE_REAL_TO_FLOAT_CLAMPED_MAX(CrowdAgent->params.collisionQueryRange), 32, FCrowdDebug::CollisionRange)
1013 Цикл — for (int32 Idx = 0; Idx < CrowdAgent->boundary.getSegmentCount(); Idx++)
1015   Объявляет — const FVector::FReal* s = CrowdAgent->boundary.getSegment(Idx);
1016   Объявляет — const int32 SegFlags = CrowdAgent->boundary.getSegmentFlags(Idx);
1017   Объявляет — const FColor Color = (SegFlags & DT_CROWD_BOUNDARY_IGNORE) ? FCrowdDebug::CollisionSegIgnored : (dtTriArea2D(CrowdAgent->npos, s, s + 3) < 0.0f) ? FCrowdDebug::CollisionSeg1 : FCrowdDebug::CollisionSeg0;
1021   Объявляет — FVector Pt0 = Recast2UnrealPoint(s);
1022   Объявляет — FVector Pt1 = Recast2UnrealPoint(s + 3);
1024   Вызывает DrawDebugLine(DebugDrawingWorld, Pt0 + FCrowdDebug::Offset, Pt1 + FCrowdDebug::Offset, Color, false, -1.0f, SDPG_World, 3.5f)
```

<a id="sym-1160276"></a>

## UCrowdManager::DrawDebugPath

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1028 · function

```
void UCrowdManager::DrawDebugPath(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 1028–1065

```
1030 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1032 Объявляет — ARecastNavMesh* NavMesh = Cast<ARecastNavMesh>(MyNavData);
1033 Если (NavMesh == NULL)
1035   Завершает вызов без значения
1038 Вызывает NavMesh->BeginBatchQuery()
1040 Объявляет — const dtPolyRef* Path = CrowdAgent->corridor.getPath();
1041 Объявляет — TArray<FVector> Verts;
1043 Цикл — for (int32 Idx = 0; Idx < CrowdAgent->corridor.getPathCount(); Idx++)
1045   Вызывает Verts.Reset()
1046   Вызывает NavMesh->GetPolyVerts(Path[Idx], Verts)
1048   Объявляет — uint16 PolyFlags = 0;
1049   Объявляет — uint16 AreaFlags = 0;
1050   Вызывает NavMesh->GetPolyFlags(Path[Idx], PolyFlags, AreaFlags)
1051   Объявляет — const FColor PolyColor = AreaFlags != 1 ? FCrowdDebug::Path : FCrowdDebug::PathSpecial;
1053   Цикл — for (int32 VertIdx = 0; VertIdx < Verts.Num(); VertIdx++)
1055     Объявляет — const FVector Pt0 = Verts[VertIdx];
1056     Объявляет — const FVector Pt1 = Verts[(VertIdx + 1) % Verts.Num()];
1058     Вызывает DrawDebugLine(DebugDrawingWorld, Pt0 + FCrowdDebug::Offset * 0.5f, Pt1 + FCrowdDebug::Offset * 0.5f, PolyColor, false , /*LifeTime*/-1.f, /*DepthPriority*/0 , /*Thickness*/FCrowdDebug::LineThickness)
1064 Вызывает NavMesh->FinishBatchQuery()
```

<a id="sym-1160277"></a>

## UCrowdManager::DrawDebugVelocityObstacles

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1067 · function

```
void UCrowdManager::DrawDebugVelocityObstacles(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 1067–1104

```
1069 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1071 Объявляет — FVector Center = Recast2UnrealPoint(CrowdAgent->npos) + FCrowdDebug::Offset;
1072 Вызывает DrawDebugCylinder(DebugDrawingWorld, Center - FCrowdDebug::Offset, Center, UE_REAL_TO_FLOAT_CLAMPED_MAX(CrowdAgent->params.maxSpeed), 32, FCrowdDebug::AvoidanceRange)
1074 Объявляет — const FVector::FReal InvQueryMultiplier = 1.0f / (float)CrowdAgent->params.avoidanceQueryMultiplier;
1075 Объявляет — float BestSampleScore = -1.0f;
1076 Объявляет — FVector BestSampleLocation = FVector::ZeroVector;
1078 Цикл — for (int32 Idx = 0; Idx < DetourAvoidanceDebug->getSampleCount(); Idx++)
1080   Объявляет — const FVector::FReal* p = DetourAvoidanceDebug->getSampleVelocity(Idx);
1081   Объявляет — const float sr = UE_REAL_TO_FLOAT_CLAMPED_MAX(DetourAvoidanceDebug->getSampleSize(Idx) * InvQueryMultiplier);
1082   Объявляет — const float pen = UE_REAL_TO_FLOAT(DetourAvoidanceDebug->getSamplePenalty(Idx));
1083   Объявляет — const float pen2 = UE_REAL_TO_FLOAT(DetourAvoidanceDebug->getSamplePreferredSidePenalty(Idx));
1085   Объявляет — FVector SamplePos = Center + Recast2UnrealPoint(p);
1087   Если (BestSampleScore <= -1.0f || pen < BestSampleScore)
1089     Записывает в BestSampleScore значение pen
1090     Записывает в BestSampleLocation значение SamplePos
1093   Объявляет — float SamplePenalty = pen * 0.75f + pen2 * 0.25f;
1094   Объявляет — FColor SampleColor = FColor::MakeRedToGreenColorFromScalar(1.0f - SamplePenalty);
1096   Объявляет — FPlane Plane(0, 0, 1, SamplePos.Z);
1097   Вызывает DrawDebugSolidPlane(DebugDrawingWorld, Plane, SamplePos, sr, SampleColor)
1100 Если (BestSampleScore >= 0.0f)
1102   Вызывает DrawDebugLine(DebugDrawingWorld, BestSampleLocation + FVector(0, 0, 100), BestSampleLocation + FVector(0, 0, -100), FColor::Green)
```

<a id="sym-1160278"></a>

## UCrowdManager::DrawDebugPathOptimization

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1106 · function

```
void UCrowdManager::DrawDebugPathOptimization(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 1106–1114

```
1108 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1110 Объявляет — FVector Pt0 = Recast2UnrealPoint(DetourAgentDebug->optStart) + FCrowdDebug::Offset * 1.25f;
1111 Объявляет — FVector Pt1 = Recast2UnrealPoint(DetourAgentDebug->optEnd) + FCrowdDebug::Offset * 1.25f;
1113 Вызывает DrawDebugLine(DebugDrawingWorld, Pt0, Pt1, FCrowdDebug::PathOpt, false, -1.0f, SDPG_World, 2.5f)
```

<a id="sym-1160279"></a>

## UCrowdManager::DrawDebugNeighbors

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1116 · function

```
void UCrowdManager::DrawDebugNeighbors(const dtCrowdAgent * CrowdAgent) const
```

AST · строки 1116–1132

```
1118 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1120 Объявляет — FVector Center = Recast2UnrealPoint(CrowdAgent->npos) + FCrowdDebug::Offset;
1121 Вызывает DrawDebugCylinder(DebugDrawingWorld, Center - FCrowdDebug::Offset, Center, UE_REAL_TO_FLOAT_CLAMPED_MAX(CrowdAgent->params.collisionQueryRange), 32, FCrowdDebug::CollisionRange)
1123 Цикл — for (int32 Idx = 0; Idx < CrowdAgent->nneis; Idx++)
1125   Объявляет — const dtCrowdAgent* nei = DetourCrowd->getAgent(CrowdAgent->neis[Idx].idx);
1126   Если (nei)
1128     Объявляет — FVector Pt0 = Recast2UnrealPoint(nei->npos) + FCrowdDebug::Offset;
1129     Вызывает DrawDebugLine(DebugDrawingWorld, Center, Pt0, FCrowdDebug::Neighbor)
```

<a id="sym-1160280"></a>

## UCrowdManager::DrawDebugSharedBoundary

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1134 · function

```
void UCrowdManager::DrawDebugSharedBoundary() const
```

AST · строки 1134–1155

```
1136 Объявляет — UWorld* DebugDrawingWorld = GetDebugDrawingWorld();
1138 Объявляет — FColor Colors[] = { FColorList::Red, FColorList::Orange };
1140 Объявляет — const dtSharedBoundary* sharedBounds = DetourCrowd->getSharedBoundary();
1141 Цикл — for (int32 Idx = 0; Idx < sharedBounds->Data.Num(); Idx++)
1143   Объявляет — FColor Color = Colors[Idx % UE_ARRAY_COUNT(Colors)];
1144   Объявляет — const FVector Center = Recast2UnrealPoint(sharedBounds->Data[Idx].Center);
1145   Вызывает DrawDebugCylinder(DebugDrawingWorld, Center - FCrowdDebug::Offset, Center, UE_REAL_TO_FLOAT_CLAMPED_MAX(sharedBounds->Data[Idx].Radius), 32, Color)
1147   Цикл — for (int32 WallIdx = 0; WallIdx < sharedBounds->Data[Idx].Edges.Num(); WallIdx++)
1149     Объявляет — const FVector WallV0 = Recast2UnrealPoint(sharedBounds->Data[Idx].Edges[WallIdx].v0) + FCrowdDebug::Offset;
1150     Объявляет — const FVector WallV1 = Recast2UnrealPoint(sharedBounds->Data[Idx].Edges[WallIdx].v1) + FCrowdDebug::Offset;
1152     Вызывает DrawDebugLine(DebugDrawingWorld, WallV0, WallV1, Color)
```

<a id="sym-1160281"></a>

## UCrowdManager::DebugTick

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1162 · function

```
void UCrowdManager::DebugTick() const
```

AST · строки 1162–1302

```
1164 Ветка препроцессора — #if WITH_RECAST
1165   Если (DetourCrowd == NULL || DetourAgentDebug == NULL)
1167     Завершает вызов без значения
1170   Цикл — for (auto It = ActiveAgents.CreateConstIterator(); It; ++It)
1172     Объявляет — const FCrowdAgentData& AgentData = It.Value();
1173     Если (AgentData.IsValid())
1175       Вызывает UpdateSelectedDebug(It.Key(), AgentData.AgentIndex)
1179   Ветка препроцессора — #if ENABLE_DRAW_DEBUG
1181     Объявляет — const dtCrowdAgent* SelectedAgent = DetourAgentDebug->idx >= 0 ? DetourCrowd->getAgent(DetourAgentDebug->idx) : NULL;
1182     Если (SelectedAgent && FCrowdDebug::DebugSelectedActors)
1184       Если (FCrowdDebug::DrawDebugCorners)
1186         Вызывает DrawDebugCorners(SelectedAgent)
1189       Если (FCrowdDebug::DrawDebugCollisionSegments)
1191         Вызывает DrawDebugCollisionSegments(SelectedAgent)
1194       Если (FCrowdDebug::DrawDebugPath)
1196         Вызывает DrawDebugPath(SelectedAgent)
1199       Если (FCrowdDebug::DrawDebugVelocityObstacles)
1201         Вызывает DrawDebugVelocityObstacles(SelectedAgent)
1204       Если (FCrowdDebug::DrawDebugPathOptimization)
1206         Вызывает DrawDebugPathOptimization(SelectedAgent)
1209       Если (FCrowdDebug::DrawDebugNeighbors)
1211         Вызывает DrawDebugNeighbors(SelectedAgent)
1215     Если (FCrowdDebug::DrawDebugBoundaries)
1217       Вызывает DrawDebugSharedBoundary()
1222   Если (FCrowdDebug::DebugVisLog)
1224     Цикл — for (auto It = ActiveAgents.CreateConstIterator(); It; ++It)
1226       Объявляет — const ICrowdAgentInterface* IAgent = It.Key();
1227       Объявляет — const UObject* AgentOb = IAgent ? Cast<const UObject>(IAgent) : NULL;
1228       Объявляет — const AActor* LogOwner = AgentOb ? Cast<const AActor>(AgentOb->GetOuter()) : NULL;
1230       Объявляет — const FCrowdAgentData& AgentData = It.Value();
1231       Объявляет — const dtCrowdAgent* CrowdAgent = AgentData.IsValid() ? DetourCrowd->getAgent(AgentData.AgentIndex) : NULL;
1233       Если (CrowdAgent && LogOwner)
1235         Объявляет — FString LogData = DetourAgentDebug->agentLog.FindRef(AgentData.AgentIndex);
1236         Если (LogData.Len() > 0)
1238           Вызывает UE_VLOG(LogOwner, LogCrowdFollowing, Log, TEXT("%s"), *LogData)
1242         Объявляет — FVector P0 = Recast2UnrealPoint(CrowdAgent->npos);
1243         Цикл — for (int32 Idx = 0; Idx < CrowdAgent->ncorners; Idx++)
1245           Объявляет — FVector P1 = Recast2UnrealPoint(&CrowdAgent->cornerVerts[Idx * 3]);
1246           Вызывает UE_VLOG_SEGMENT(LogOwner, LogCrowdFollowing, Log, P0 + FCrowdDebug::Offset, P1 + FCrowdDebug::Offset, FCrowdDebug::Corner, TEXT(""))
1247           Вызывает UE_VLOG_BOX(LogOwner, LogCrowdFollowing, Log, FBox::BuildAABB(P1 + FCrowdDebug::Offset, FVector(2, 2, 2)), FCrowdDebug::Corner, TEXT("%d"), CrowdAgent->cornerFlags[Idx])
1248           Записывает в P0 значение P1
1252         Объявляет — ARecastNavMesh* RecastNavData = Cast<ARecastNavMesh>(MyNavData);
1253         Если (RecastNavData)
1255           Цикл — for (int32 Idx = 0; Idx < CrowdAgent->corridor.getPathCount(); Idx++)
1257             Объявляет — dtPolyRef PolyRef = CrowdAgent->corridor.getPath()[Idx];
1258             Объявляет — TArray<FVector> PolyPoints;
1259             Вызывает RecastNavData->GetPolyVerts(PolyRef, PolyPoints)
1261             Вызывает UE_VLOG_CONVEXPOLY(LogOwner, LogCrowdFollowing, Verbose, PolyPoints, FColor::Cyan, TEXT(""))
1265         Если (CrowdAgent->ncorners && (CrowdAgent->cornerFlags[CrowdAgent->ncorners - 1] & DT_STRAIGHTPATH_OFFMESH_CONNECTION))
1267           Объявляет — FVector P0 = Recast2UnrealPoint(&CrowdAgent->cornerVerts[(CrowdAgent->ncorners - 1) * 3]);
1268           Вызывает UE_VLOG_SEGMENT(LogOwner, LogCrowdFollowing, Log, P0, P0 + FCrowdDebug::Offset * 2.0f, FCrowdDebug::CornerLink, TEXT(""))
1271         Если (CrowdAgent->corridor.hasNextFixedCorner())
1273           Объявляет — FVector P0 = Recast2UnrealPoint(CrowdAgent->corridor.getNextFixedCorner());
1274           Вызывает UE_VLOG_BOX(LogOwner, LogCrowdFollowing, Log, FBox::BuildAABB(P0 + FCrowdDebug::Offset, FVector(10, 10, 10)), FCrowdDebug::CornerFixed, TEXT(""))
1277         Если (CrowdAgent->corridor.hasNextFixedCorner2())
1279           Объявляет — FVector P0 = Recast2UnrealPoint(CrowdAgent->corridor.getNextFixedCorner2());
1280           Вызывает UE_VLOG_BOX(LogOwner, LogCrowdFollowing, Log, FBox::BuildAABB(P0 + FCrowdDebug::Offset, FVector(10, 10, 10)), FCrowdDebug::CornerFixed, TEXT(""))
1283         Цикл — for (int32 Idx = 0; Idx < CrowdAgent->boundary.getSegmentCount(); Idx++)
1285           Объявляет — const FVector::FReal* s = CrowdAgent->boundary.getSegment(Idx);
1286           Объявляет — const int32 SegFlags = CrowdAgent->boundary.getSegmentFlags(Idx);
1287           Объявляет — const FColor Color = (SegFlags & DT_CROWD_BOUNDARY_IGNORE) ? FCrowdDebug::CollisionSegIgnored : (dtTriArea2D(CrowdAgent->npos, s, s + 3) < 0.0f) ? FCrowdDebug::CollisionSeg1 : FCrowdDebug::CollisionSeg0;
1291           Объявляет — FVector Pt0 = Recast2UnrealPoint(s);
1292           Объявляет — FVector Pt1 = Recast2UnrealPoint(s + 3);
1294           Вызывает UE_VLOG_SEGMENT_THICK(LogOwner, LogCrowdFollowing, Log, Pt0 + FCrowdDebug::Offset, Pt1 + FCrowdDebug::Offset, Color, 3, TEXT(""))
1300   Вызывает DetourAgentDebug->agentLog.Reset()
```

<a id="sym-1160282"></a>

## UCrowdManager::UpdateNavData

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1306 · function

```
void UCrowdManager::UpdateNavData()
```

AST · строки 1306–1323

```
1308 Если (MyNavData == NULL)
1310   Объявляет — UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(GetOuter());
1311   Если (NavSys)
1313     Перебор — for (ANavigationData* NavData : NavSys->NavDataSet)
1315       Если (NavData && IsSuitableNavData(*NavData))
1317         Вызывает SetNavData(NavData)
1318         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160283"></a>

## UCrowdManager::SetNavData

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1325 · function

```
void UCrowdManager::SetNavData(ANavigationData * NavData,const bool bFindNewNavDataIfNull)
```

AST · строки 1325–1354

```
1327 Если (NavData != MyNavData && MyNavData != nullptr)
1330   Объявляет — ARecastNavMesh* AsRecastNavData = Cast<ARecastNavMesh>(MyNavData);
1331   Если (AsRecastNavData)
1333     Вызывает AsRecastNavData->OnNavMeshUpdate.RemoveAll(this)
1337 Если (NavData)
1339   Объявляет — ARecastNavMesh* AsRecastNavData = Cast<ARecastNavMesh>(NavData);
1340   Если (AsRecastNavData)
1342     Вызывает AsRecastNavData->OnNavMeshUpdate.AddUObject(this, &UCrowdManager::OnNavMeshUpdate)
1346 Записывает в MyNavData значение NavData
1347 Вызывает UE_VLOG(this, LogCrowdFollowing, Log, TEXT("Setting cached nav data to %s") , MyNavData ? *MyNavData->GetFullName() : TEXT("NONE"))
1350 Если (NavData || bFindNewNavDataIfNull)
1352   Вызывает OnNavMeshUpdate()
```

<a id="sym-1160284"></a>

## UCrowdManager::OnNavMeshUpdate

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1356 · function

```
void UCrowdManager::OnNavMeshUpdate()
```

AST · строки 1356–1362

```
1358 Ветка препроцессора — #if WITH_RECAST
1359   Вызывает DestroyCrowdManager()
1360   Вызывает CreateCrowdManager()
```

<a id="sym-1160285"></a>

## UCrowdManager::IsSuitableNavData

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1364 · function

```
bool UCrowdManager::IsSuitableNavData(const ANavigationData & NavData) const
```

AST · строки 1364–1367

```
1366 Возвращает NavData.IsSupportingDefaultAgent() && Cast<ARecastNavMesh>(&NavData)
```

<a id="sym-1160286"></a>

## UCrowdManager::OnNavDataRegistered

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1369 · function

```
void UCrowdManager::OnNavDataRegistered(ANavigationData & NavData)
```

AST · строки 1369–1375

```
1371 Если (MyNavData == nullptr && IsSuitableNavData(NavData))
1373   Вызывает SetNavData(&NavData)
```

<a id="sym-1160287"></a>

## UCrowdManager::OnNavDataUnregistered

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1377 · function

```
void UCrowdManager::OnNavDataUnregistered(ANavigationData & NavData)
```

AST · строки 1377–1392

```
1379 Если (MyNavData == &NavData)
1381   Вызывает UE_VLOG(this, LogCrowdFollowing, Warning, TEXT("%s is being unregistered. Will look for new nav data") , *NavData.GetName())
1385   Вызывает SetNavData(nullptr, /*bFindNewNavDataIfNull=*/true)
1387   Если (MyNavData == nullptr)
1389     Вызывает UE_VLOG(this, LogCrowdFollowing, Warning, TEXT("Failed to find suitable navigation data instance (no navmesh). Shutting down."))
```

<a id="sym-1160288"></a>

## UCrowdManager::UpdateAvoidanceConfig

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1394 · function

```
void UCrowdManager::UpdateAvoidanceConfig()
```

AST · строки 1394–1423

```
1396 Ветка препроцессора — #if WITH_RECAST
1397   Если (DetourCrowd == NULL)
1399     Завершает вызов без значения
1402   Цикл — for (int32 Idx = 0; Idx < AvoidanceConfig.Num(); Idx++)
1404     Объявляет — const FCrowdAvoidanceConfig& ConfigInfo = AvoidanceConfig[Idx];
1406     Объявляет — dtObstacleAvoidanceParams params;
1407     Записывает в params.velBias значение ConfigInfo.VelocityBias
1408     Записывает в params.weightDesVel значение ConfigInfo.DesiredVelocityWeight
1409     Записывает в params.weightCurVel значение ConfigInfo.CurrentVelocityWeight
1410     Записывает в params.weightSide значение ConfigInfo.SideBiasWeight
1411     Записывает в params.weightToi значение ConfigInfo.ImpactTimeWeight
1412     Записывает в params.horizTime значение ConfigInfo.ImpactTimeRange
1413     Записывает в params.sideBiasThreshold значение ConfigInfo.SideBiasThreshold
1414     Записывает в params.weightRightBias значение ConfigInfo.RightSideBias
1415     Записывает в params.patternIdx значение ConfigInfo.CustomPatternIdx
1416     Записывает в params.adaptiveDivs значение ConfigInfo.AdaptiveDivisions
1417     Записывает в params.adaptiveRings значение ConfigInfo.AdaptiveRings
1418     Записывает в params.adaptiveDepth значение ConfigInfo.AdaptiveDepth
1420     Вызывает DetourCrowd->setObstacleAvoidanceParams(Idx, &params)
```

<a id="sym-1160289"></a>

## UCrowdManager::PostProximityUpdate

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1425 · function

```
void UCrowdManager::PostProximityUpdate()
```

AST · строки 1425–1428

```
1426 Пустое тело функции.
```

<a id="sym-1160290"></a>

## UCrowdManager::PostMovePointUpdate

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1430 · function

```
void UCrowdManager::PostMovePointUpdate()
```

AST · строки 1430–1482

```
1432 Ветка препроцессора — #if WITH_RECAST
1433   Объявляет — const uint8 UpdateDestinationFlag = 1;
1436   Перебор — for (auto& AgentTuple : ActiveAgents)
1438     Объявляет — UCrowdFollowingComponent* PathComp = Cast<UCrowdFollowingComponent>(AgentTuple.Key);
1439     Объявляет — const FCrowdAgentData& AgentData = AgentTuple.Value;
1440     Объявляет — FVector NewGoalPosition;
1442     Объявляет — const bool bUpdateTargetPos = PathComp ? PathComp->ShouldTrackMovingGoal(NewGoalPosition) : false;
1443     Если (bUpdateTargetPos && AgentFlags.IsValidIndex(AgentData.AgentIndex))
1445       Вызывает PathComp->UpdateDestinationForMovingGoal(NewGoalPosition)
1447       Объявляет — const dtCrowdAgent* Agent = DetourCrowd->getAgent(AgentData.AgentIndex);
1448       Объявляет — dtCrowdAgent* MutableAgent = (dtCrowdAgent*)Agent;
1449       Объявляет — const FVector RcTargetPos = Unreal2RecastPoint(NewGoalPosition);
1451       Вызывает dtVcopy(MutableAgent->targetPos, &RcTargetPos.X)
1452       Обновляет AgentFlags[AgentData.AgentIndex] операцией |= с UpdateDestinationFlag
1456   Объявляет — dtCrowdAgent** ActiveDetourAgents = DetourCrowd->getActiveAgents();
1457   Цикл — for (int32 Idx = 0; Idx < DetourCrowd->getNumActiveAgents(); Idx++)
1459     Объявляет — dtCrowdAgent* Agent = ActiveDetourAgents[Idx];
1460     Если (Agent->state == DT_CROWDAGENT_STATE_WALKING && Agent->ncorners == 1 && Agent->corridor.getPathCount() < 5 && (Agent->cornerFlags[0] & DT_STRAIGHTPATH_OFFMESH_CONNECTION) == 0)
1464       Объявляет — const int32 AgentIndex = DetourCrowd->getAgentIndex(Agent);
1466       Если (AgentFlags.IsValidIndex(AgentIndex) && (AgentFlags[AgentIndex] & UpdateDestinationFlag) != 0)
1468         Вызывает dtVcopy(Agent->cornerVerts, Agent->targetPos)
1473   Перебор — for (auto& AgentTuple : ActiveAgents)
1475     Объявляет — const FCrowdAgentData& AgentData = AgentTuple.Value;
1476     Если (AgentFlags.IsValidIndex(AgentData.AgentIndex))
1478       Обновляет AgentFlags[AgentData.AgentIndex] операцией &= с ~UpdateDestinationFlag
```

<a id="sym-1160291"></a>

## UCrowdManager::GetWorld

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1484 · function

```
UWorld * UCrowdManager::GetWorld() const
```

AST · строки 1484–1488

```
1486 Объявляет — UNavigationSystemV1* NavSys = Cast<UNavigationSystemV1>(GetOuter());
1487 Возвращает NavSys ? NavSys->GetWorld() : NULL
```

<a id="sym-1160292"></a>

## UCrowdManager::GetCurrent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1490 · function

```
UCrowdManager * UCrowdManager::GetCurrent(UObject * WorldContextObject)
```

AST · строки 1490–1494

```
1492 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(WorldContextObject);
1493 Возвращает NavSys ? Cast<UCrowdManager>(NavSys->GetCrowdManager()) : NULL
```

<a id="sym-1160293"></a>

## UCrowdManager::GetCurrent

Source/Runtime/AIModule/Private/Navigation/CrowdManager.cpp, строка 1496 · function

```
UCrowdManager * UCrowdManager::GetCurrent(UWorld * World)
```

AST · строки 1496–1500

```
1498 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(World);
1499 Возвращает NavSys ? Cast<UCrowdManager>(NavSys->GetCrowdManager()) : NULL
```

<a id="sym-1160294"></a>

## UGeneratedNavLinksProxy::UGeneratedNavLinksProxy

Source/Runtime/AIModule/Private/Navigation/GeneratedNavLinksProxy.cpp, строка 17 · function

```
UGeneratedNavLinksProxy::UGeneratedNavLinksProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–20

```
18 Инициализирует — : Super(ObjectInitializer)
19 Пустое тело функции.
```

<a id="sym-1160295"></a>

## UGeneratedNavLinksProxy::OnLinkMoveStarted

Source/Runtime/AIModule/Private/Navigation/GeneratedNavLinksProxy.cpp, строка 22 · function

```
bool UGeneratedNavLinksProxy::OnLinkMoveStarted(UObject * PathComp,const FVector & DestPoint)
```

AST · строки 22–26

```
24 Вызывает NotifySmartLinkReached(PathComp, DestPoint)
25 Возвращает true
```

<a id="sym-1160296"></a>

## UGeneratedNavLinksProxy::NotifySmartLinkReached

Source/Runtime/AIModule/Private/Navigation/GeneratedNavLinksProxy.cpp, строка 28 · function

```
void UGeneratedNavLinksProxy::NotifySmartLinkReached(UObject * PathingAgent,const FVector DestPoint)
```

AST · строки 28–43

```
30 Объявляет — UPathFollowingComponent* PathComp = Cast<UPathFollowingComponent>(PathingAgent);
31 Если (PathComp)
33   Объявляет — AActor* PathOwner = PathComp->GetOwner();
34   Объявляет — const AController* ControllerOwner = Cast<AController>(PathOwner);
35   Если (ControllerOwner)
37     Записывает в PathOwner значение ControllerOwner->GetPawn()
40   Вызывает ReceiveSmartLinkReached(PathOwner, DestPoint)
41   Вызывает OnSmartLinkReached.Broadcast(PathOwner, DestPoint)
```

<a id="sym-1160297"></a>

## UGeneratedNavLinksProxy::GetWorld

Source/Runtime/AIModule/Private/Navigation/GeneratedNavLinksProxy.cpp, строка 45 · function

```
UWorld * UGeneratedNavLinksProxy::GetWorld() const
```

AST · строки 45–61

```
47 Ветка препроцессора — #if WITH_EDITOR
48   Если (GEditor)
50     Объявляет — constexpr bool bEnsureIsGWorld = false;
51     Возвращает GEditor->GetEditorWorldContext(bEnsureIsGWorld).World()
55 Если (UGameEngine* GameEngine = Cast<UGameEngine>(GEngine))
57   Возвращает GameEngine->GetGameWorld()
60 Возвращает Super::GetWorld()
```

<a id="sym-1160298"></a>

## UGridPathFollowingComponent::UGridPathFollowingComponent

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 9 · function

```
UGridPathFollowingComponent::UGridPathFollowingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–18

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ActiveGridIdx значение INDEX_NONE
12 Записывает в ActiveGridId значение INDEX_NONE
13 Записывает в GridMoveSegmentEndIndex значение 0
14 Записывает в MoveSegmentStartIndexOffGrid значение 0
15 Записывает в GridManager значение nullptr
16 Записывает в bIsPathEndInsideGrid значение false
17 Записывает в bHasGridPath значение false
```

<a id="sym-1160299"></a>

## UGridPathFollowingComponent::Initialize

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 20 · function

```
void UGridPathFollowingComponent::Initialize()
```

AST · строки 20–25

```
22 Вызывает Super::Initialize()
24 Записывает в GridManager значение UNavLocalGridManager::GetCurrent(this)
```

<a id="sym-1160300"></a>

## UGridPathFollowingComponent::Reset

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 27 · function

```
void UGridPathFollowingComponent::Reset()
```

AST · строки 27–37

```
29 Вызывает Super::Reset()
31 Записывает в ActiveGridIdx значение INDEX_NONE
32 Записывает в ActiveGridId значение INDEX_NONE
33 Записывает в GridMoveSegmentEndIndex значение 0
34 Записывает в MoveSegmentStartIndexOffGrid значение 0
35 Записывает в bIsPathEndInsideGrid значение false
36 Записывает в bHasGridPath значение false
```

<a id="sym-1160301"></a>

## UGridPathFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 39 · function

```
void UGridPathFollowingComponent::OnPathUpdated()
```

AST · строки 39–46

```
41 Вызывает Super::OnPathUpdated()
44 Записывает в ActiveGridIdx значение INDEX_NONE
45 Записывает в ActiveGridId значение INDEX_NONE
```

<a id="sym-1160302"></a>

## UGridPathFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 48 · function

```
void UGridPathFollowingComponent::UpdatePathSegment()
```

AST · строки 48–111

```
50 Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector;
51 Вызывает UpdateActiveGrid(CurrentLocation)
53 Если (HasActiveGrid() && bHasGridPath)
55   Если (HasReachedDestination(CurrentLocation))
58     Вызывает OnSegmentFinished()
59     Вызывает OnPathFinished(EPathFollowingResult::Success, FPathFollowingResultFlags::None)
61   Иначе
61     Если (HasReachedCurrentTarget(CurrentLocation))
63       Операция — GridMoveSegmentEndIndex++
64       Если (GridPathPoints.IsValidIndex(GridMoveSegmentEndIndex))
66         Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Switching to next segment in grid path"))
67         Вызывает UE_VLOG_BOX(this, LogPathFollowing, Log, FBox::BuildAABB(GridPathPoints[GridMoveSegmentEndIndex], FVector(5, 5, 5)), FColor::Red, TEXT("next corner"))
69         Вызывает CurrentDestination.Set(nullptr, GridPathPoints[GridMoveSegmentEndIndex])
70         Записывает в MoveSegmentDirection значение (GridPathPoints[GridMoveSegmentEndIndex] - GridPathPoints[GridMoveSegmentEndIndex - 1]).GetSafeNormal()
71         Вызывает UpdateMoveFocus()
73       Иначе
73         Если (bIsPathEndInsideGrid)
75           Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Last grid segment reached, finishing move"))
77           Вызывает OnSegmentFinished()
78           Вызывает OnPathFinished(EPathFollowingResult::Success, FPathFollowingResultFlags::None)
80         Иначе
82           Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Last grid segment reached, resuming path from segment %d"), MoveSegmentStartIndexOffGrid)
84           Вызывает GridPathPoints.Empty()
85           Записывает в bHasGridPath значение false
87           Вызывает OnSegmentFinished()
88           Вызывает SetMoveSegment(MoveSegmentStartIndexOffGrid)
92 Иначе
95   Если (GridPathPoints.Num())
97     Если (HasReachedCurrentTarget(GridPathPoints.Last()))
99       Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Leaving grid and resuming path from segment %d"), MoveSegmentStartIndexOffGrid)
101       Вызывает OnSegmentFinished()
102       Вызывает SetMoveSegment(MoveSegmentStartIndexOffGrid)
105     Записывает в bHasGridPath значение false
106     Вызывает GridPathPoints.Empty()
109   Вызывает Super::UpdatePathSegment()
```

<a id="sym-1160303"></a>

## UGridPathFollowingComponent::UpdateActiveGrid

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 113 · function

```
void UGridPathFollowingComponent::UpdateActiveGrid(const FVector & CurrentLocation)
```

AST · строки 113–170

```
115 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("NavGrid: UpdateActive"), STAT_GridUpdate, STATGROUP_AI)
116 Если (GridManager && Path.IsValid())
118   Объявляет — const int32 GridIdx = GridManager->GetGridIndex(CurrentLocation);
119   Если (GridIdx != INDEX_NONE)
121     Объявляет — const FNavLocalGridData& GridData = GridManager->GetGridData(GridIdx);
122     Если (ActiveGridId != GridData.GetGridId())
124       Записывает в ActiveGridId значение GridData.GetGridId()
125       Записывает в ActiveGridIdx значение GridIdx
127       Вызывает GridManager->UpdateAccessTime(GridIdx)
128       Вызывает GridData.FindPathForMovingAgent(*Path.Get(), CurrentLocation, MoveSegmentStartIndex, GridPathPoints, MoveSegmentStartIndexOffGrid)
130       Записывает в bHasGridPath значение GridPathPoints.Num() > 1
131       Если (bHasGridPath)
133         Записывает в GridMoveSegmentEndIndex значение 1
134         Записывает в bIsPathEndInsideGrid значение GridData.GetCellIndex(Path->GetEndLocation()) != INDEX_NONE
135         Вызывает CurrentDestination.Set(nullptr, GridPathPoints[GridMoveSegmentEndIndex])
136         Записывает в MoveSegmentDirection значение (GridPathPoints[1] - GridPathPoints[0]).GetSafeNormal()
137         Вызывает UpdateMoveFocus()
139         Ветка препроцессора — #if ENABLE_VISUAL_LOG
140           Объявляет — const FVector DebugDrawOffset(0, 0, 15.0f);
141           Объявляет — const FVector DebugPathPointExtent(5, 5, 5);
143           Вызывает UE_VLOG_BOX(this, LogPathFollowing, Verbose, GridData.WorldBounds, FColor::Cyan, TEXT(""))
144           Вызывает UE_VLOG_BOX(this, LogPathFollowing, Log, FBox::BuildAABB(GridPathPoints[0] + DebugDrawOffset, DebugPathPointExtent), FColor::Yellow, TEXT(""))
145           Цикл — for (int32 Idx = 1; Idx < GridPathPoints.Num(); Idx++)
147             Вызывает UE_VLOG_BOX(this, LogPathFollowing, Log, FBox::BuildAABB(GridPathPoints[Idx] + DebugDrawOffset, DebugPathPointExtent), FColor::Yellow, TEXT(""))
148             Вызывает UE_VLOG_SEGMENT_THICK(this, LogPathFollowing, Log, GridPathPoints[Idx - 1] + DebugDrawOffset, GridPathPoints[Idx] + DebugDrawOffset, FColor::Yellow, 3, TEXT(""))
151           Цикл — for (int32 Idx = 0; Idx < GridData.GetCellsCount(); Idx++)
153             Если (GridData.GetCellAtIndexUnsafe(Idx))
155               Вызывает UE_VLOG_BOX(this, LogPathFollowing, Verbose, GridData.GetWorldCellBox(Idx), FColor::Red, TEXT(""))
162   Иначе
164     Записывает в ActiveGridId значение INDEX_NONE
165     Записывает в ActiveGridIdx значение INDEX_NONE
166     Записывает в bHasGridPath значение false
```

<a id="sym-1160304"></a>

## UGridPathFollowingComponent::ResumeMove

Source/Runtime/AIModule/Private/Navigation/GridPathFollowingComponent.cpp, строка 172 · function

```
void UGridPathFollowingComponent::ResumeMove(FAIRequestID RequestID)
```

AST · строки 172–189

```
174 Если (RequestID.IsEquivalent(GetCurrentRequestId()) && RequestID.IsValid())
176   Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector;
177   Вызывает UpdateActiveGrid(CurrentLocation)
179   Если (HasActiveGrid())
181     Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("ResumeMove: RequestID(%u) is on grid"), RequestID.GetID())
182     Вызывает SetStatus(EPathFollowingStatus::Moving)
184   Иначе
186     Вызывает Super::ResumeMove()
```

<a id="sym-1160305"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 14 · function

```
FMetaNavMeshPath::FMetaNavMeshPath()
```

AST · строки 14–27

```
16 Записывает в PathType значение FMetaNavMeshPath::Type
20 Записывает в WaypointSwitchRadius значение 200.0f
22 Записывает в ApproximateLength значение 0.
23 Записывает в PathGoalTetherDistance значение 0.0f
26 Записывает в TargetWaypointIdx значение 0
```

<a id="sym-1160306"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 29 · function

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FMetaPathWayPoint> & InWaypoints,const ANavigationData & NavData)
```

AST · строки 29–34

```
30 Инициализирует — : FMetaNavMeshPath()
32 Вызывает SetNavigationDataUsed(&NavData)
33 Вызывает SetWaypoints(InWaypoints)
```

<a id="sym-1160307"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 36 · function

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FMetaPathWayPoint> & InWaypoints,const AController & Owner)
```

AST · строки 36–51

```
37 Инициализирует — : FMetaNavMeshPath()
39 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Owner.GetWorld());
40 Объявляет — const ANavigationData* NavData = NavSys ? NavSys->GetNavDataForProps(Owner.GetNavAgentPropertiesRef(), Owner.GetNavAgentLocation()) : nullptr;
42 Если (ensure(NavData))
44   Вызывает SetNavigationDataUsed(NavData)
45   Вызывает SetWaypoints(InWaypoints)
47 Иначе
49   Вызывает UE_VLOG(&Owner, LogNavigation, Error, TEXT("Unable to assign navigation data to MetaNavMeshPath!"))
```

<a id="sym-1160308"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 53 · function

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FVector> & InWaypoints,const ANavigationData & NavData)
```

AST · строки 53–57

```
53 Инициализирует — : FMetaNavMeshPath()
55 Вызывает SetNavigationDataUsed(&NavData)
56 Вызывает SetWaypoints(InWaypoints)
```

<a id="sym-1160309"></a>

## FMetaNavMeshPath::FMetaNavMeshPath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 59 · function

```
FMetaNavMeshPath::FMetaNavMeshPath(const TArray<FVector> & InWaypoints,const AController & Owner)
```

AST · строки 59–73

```
59 Инициализирует — : FMetaNavMeshPath()
61 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(Owner.GetWorld());
62 Объявляет — const ANavigationData* NavData = NavSys ? NavSys->GetNavDataForProps(Owner.GetNavAgentPropertiesRef(), Owner.GetNavAgentLocation()) : nullptr;
64 Если (ensure(NavData))
66   Вызывает SetNavigationDataUsed(NavData)
67   Вызывает SetWaypoints(InWaypoints)
69 Иначе
71   Вызывает UE_VLOG(&Owner, LogNavigation, Error, TEXT("Unable to assign navigation data to MetaNavMeshPath!"))
```

<a id="sym-1160310"></a>

## FMetaNavMeshPath::Initialize

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 75 · function

```
void FMetaNavMeshPath::Initialize(const FVector & AgentLocation)
```

AST · строки 75–93

```
77 Если (TargetWaypointIdx == 0)
79   Вызывает UE_VLOG(GetSourceActor(), LogNavigation, Log, TEXT("Initializing meta path, Waypoints:%d GoalActor:%s"), Waypoints.Num(), *GetNameSafe(GetGoalActor()))
82   Записывает в PathGoal значение MakeWeakObjectPtr(const_cast<AActor*>(GetGoalActor()))
83   Записывает в PathGoalTetherDistance значение GetGoalActorTetherDistance()
84   Вызывает DisableGoalActorObservation()
86   Цикл — for (int32 Idx = 1; Idx < Waypoints.Num(); Idx++)
88     Записывает в ApproximateLength значение FVector::Dist(Waypoints[Idx - 1], Waypoints[Idx])
91   Вызывает MoveToNextSection(AgentLocation)
```

<a id="sym-1160311"></a>

## FMetaNavMeshPath::SetWaypoints

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 95 · function

```
bool FMetaNavMeshPath::SetWaypoints(const TArray<FMetaPathWayPoint> & InWaypoints)
```

AST · строки 95–113

```
97 Если (TargetWaypointIdx == 0)
99   Записывает в Waypoints значение InWaypoints
101   Если (Waypoints.Num() >= 2)
103     Вызывает PathPoints.SetNum(2)
104     Записывает в PathPoints[0] значение Waypoints[0]
105     Записывает в PathPoints[1] значение Waypoints.Last()
108   Вызывает MarkReady()
109   Возвращает true
112 Возвращает false
```

<a id="sym-1160312"></a>

## FMetaNavMeshPath::SetWaypoints

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 115 · function

```
bool FMetaNavMeshPath::SetWaypoints(const TArray<FVector> & InWaypoints)
```

AST · строки 115–137

```
117 Если (TargetWaypointIdx == 0)
119   Вызывает Waypoints.Reset()
120   Перебор — for (const FVector& Location : InWaypoints)
122     Вызывает Waypoints.Add(Location)
125   Если (Waypoints.Num() >= 2)
127     Вызывает PathPoints.SetNum(2)
128     Записывает в PathPoints[0] значение Waypoints[0]
129     Записывает в PathPoints[1] значение Waypoints.Last()
132   Вызывает MarkReady()
133   Возвращает true
136 Возвращает false
```

<a id="sym-1160313"></a>

## FMetaNavMeshPath::ConditionalMoveToNextSection

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 139 · function

```
bool FMetaNavMeshPath::ConditionalMoveToNextSection(const FVector & AgentLocation,EMetaPathUpdateReason Reason)
```

AST · строки 139–152

```
141 Если (Waypoints.IsValidIndex(TargetWaypointIdx))
143   Объявляет — const FVector::FReal DistSq = FVector::DistSquared(AgentLocation, Waypoints[TargetWaypointIdx]);
144   Если (((Reason == EMetaPathUpdateReason::PathFinished) || (DistSq < FMath::Square(WaypointSwitchRadius))) && (GetSourceActorAsNavAgent() == nullptr || GetSourceActorAsNavAgent()->ShouldPostponePathUpdates() == false))
147     Возвращает MoveToNextSection(AgentLocation)
151 Возвращает false
```

<a id="sym-1160314"></a>

## FMetaNavMeshPath::ForceMoveToNextSection

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 154 · function

```
bool FMetaNavMeshPath::ForceMoveToNextSection(const FVector & AgentLocation)
```

Возвращает результат MoveToNextSection с аргументами AgentLocation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает MoveToNextSection(AgentLocation)
```

<a id="sym-1160315"></a>

## FMetaNavMeshPath::MoveToNextSection

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 159 · function

```
bool FMetaNavMeshPath::MoveToNextSection(const FVector & AgentLocation)
```

AST · строки 159–168

```
161 Если (Waypoints.IsValidIndex(TargetWaypointIdx + 1))
163   Операция — TargetWaypointIdx++
164   Возвращает UpdatePath(AgentLocation)
167 Возвращает false
```

<a id="sym-1160316"></a>

## FMetaNavMeshPath::UpdatePath

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 170 · function

```
bool FMetaNavMeshPath::UpdatePath(const FVector & AgentLocation)
```

AST · строки 170–201

```
172 Объявляет — ANavigationData* NavData = NavigationDataUsed.Get();
173 Если (Waypoints.IsValidIndex(TargetWaypointIdx) && ensure(NavData))
175   Записывает в PathFindingQueryData.StartLocation значение AgentLocation
176   Записывает в PathFindingQueryData.EndLocation значение Waypoints[TargetWaypointIdx]
177   Записывает в bUpdateEndPointOnRepath значение false
180   Объявляет — const bool bIsLastSection = IsLastSection();
181   Если (bIsLastSection)
183     Объявляет — AActor* PathGoalOb = PathGoal.Get();
184     Если (PathGoalOb)
186       Вызывает SetGoalActorObservation(*PathGoalOb, PathGoalTetherDistance)
187       Записывает в bUpdateEndPointOnRepath значение true
191   Вызывает PathPoints.SetNum(2)
192   Записывает в PathPoints[0] значение FNavPathPoint(AgentLocation)
193   Записывает в PathPoints[1] значение FNavPathPoint(PathFindingQueryData.EndLocation)
195   Вызывает UE_VLOG(GetSourceActor(), LogNavigation, Log, TEXT("Updating meta path, waypoint:%d/%d"), TargetWaypointIdx, Waypoints.Num() - 1)
196   Вызывает NavData->RequestRePath(AsShared(), ENavPathUpdateType::MetaPathUpdate)
197   Возвращает true
200 Возвращает false
```

<a id="sym-1160317"></a>

## FMetaNavMeshPath::CopyFrom

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 203 · function

```
void FMetaNavMeshPath::CopyFrom(const FMetaNavMeshPath & Other)
```

AST · строки 203–214

```
205 Вызывает ResetForRepath()
207 Записывает в TargetWaypointIdx значение 0
208 Вызывает SetWaypoints(Other.Waypoints)
210 Записывает в WaypointSwitchRadius значение Other.WaypointSwitchRadius
211 Записывает в PathGoal значение Other.PathGoal
212 Записывает в PathGoalTetherDistance значение Other.PathGoalTetherDistance
213 Записывает в ApproximateLength значение Other.ApproximateLength
```

<a id="sym-1160318"></a>

## FMetaNavMeshPath::GetLengthFromPosition

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 216 · function

```
FVector::FReal FMetaNavMeshPath::GetLengthFromPosition(FVector SegmentStart,uint32 NextPathPointIndex) const
```

AST · строки 216–220

```
219 Возвращает ApproximateLength
```

<a id="sym-1160319"></a>

## FMetaNavMeshPath::GetCostFromIndex

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 222 · function

```
FVector::FReal FMetaNavMeshPath::GetCostFromIndex(int32 PathPointIndex) const
```

AST · строки 222–228

```
225 Объявляет — const UNavArea* DefaultAreaOb = static_cast<const UNavArea*>(FNavigationSystem::GetDefaultWalkableArea().GetDefaultObject());
226 Объявляет — const float DefaultAreaCost = DefaultAreaOb ? DefaultAreaOb->DefaultCost : 1.0f;
227 Возвращает ApproximateLength * DefaultAreaCost
```

<a id="sym-1160320"></a>

## FMetaNavMeshPath::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 231 · function

```
void FMetaNavMeshPath::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 231–251

```
233 Вызывает Super::DescribeSelfToVisLog(Snapshot)
235 Если (Waypoints.Num())
237   Объявляет — FVisualLogShapeElement Element(EVisualLoggerShapeElement::Path);
238   Записывает в Element.Category значение LogNavigation.GetCategoryName()
239   Вызывает Element.SetColor(FColorList::Yellow)
240   Вызывает Element.Points.Reserve(Waypoints.Num())
241   Записывает в Element.Thickness значение 3
243   Объявляет — const FVector DrawingOffset(0, 0, 50);
244   Цикл — for (int32 Idx = 0; Idx < Waypoints.Num(); Idx++)
246     Вызывает Element.Points.Add(Waypoints[Idx] + DrawingOffset)
249   Вызывает Snapshot->ElementsToDraw.Add(Element)
```

<a id="sym-1160321"></a>

## FMetaNavMeshPath::DebugDraw

Source/Runtime/AIModule/Private/Navigation/MetaNavMeshPath.cpp, строка 254 · function

```
void FMetaNavMeshPath::DebugDraw(const ANavigationData * NavData,const FColor PathColor,UCanvas * Canvas,const bool bPersistent,const float LifeTime,const uint32 NextPathPointIndex) const
```

AST · строки 254–275

```
256 Ветка препроцессора — #if ENABLE_DRAW_DEBUG
257   Если (Waypoints.Num() > 0)
259     Вызывает Super::DebugDraw(NavData, PathColor, Canvas, bPersistent, LifeTime, NextPathPointIndex)
261     Объявляет — static const FVector DrawingOffset(0, 0, 50);
262     Объявляет — const UWorld* World = NavData->GetWorld();
263     Объявляет — FVector WaypointLocation = Waypoints[0];
265     Цикл — for (int32 WaypointIndex = 1; WaypointIndex < Waypoints.Num(); ++WaypointIndex)
267       Объявляет — const FVector NextWaypoint = Waypoints[WaypointIndex];
268       Вызывает DrawDebugLine(World, WaypointLocation + NavigationDebugDrawing::PathOffset, NextWaypoint + NavigationDebugDrawing::PathOffset , FColor::Orange, bPersistent, LifeTime, /*DepthPriority*/0 , /*Thickness*/NavigationDebugDrawing::PathLineThickness + 1)
271       Записывает в WaypointLocation значение NextWaypoint
```

<a id="sym-1160322"></a>

## UNavFilter_AIControllerDefault::UNavFilter_AIControllerDefault

Source/Runtime/AIModule/Private/Navigation/NavFilter_AIControllerDefault.cpp, строка 9 · function

```
UNavFilter_AIControllerDefault::UNavFilter_AIControllerDefault(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bIsMetaFilter значение true
```

<a id="sym-1160323"></a>

## UNavFilter_AIControllerDefault::GetSimpleFilterForAgent

Source/Runtime/AIModule/Private/Navigation/NavFilter_AIControllerDefault.cpp, строка 15 · function

```
TSubclassOf<UNavigationQueryFilter> UNavFilter_AIControllerDefault::GetSimpleFilterForAgent(const UObject & Querier) const
```

AST · строки 15–21

```
17 Объявляет — const APawn* AsPawn = Cast<const APawn>(&Querier);
18 Объявляет — const AAIController* AsAIController = Cast<const AAIController>(AsPawn ? AsPawn->GetController() : &Querier);
20 Возвращает ensure(AsAIController) ? AsAIController->GetDefaultNavigationFilterClass() : nullptr
```

<a id="sym-1160324"></a>

## UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 30 · function

```
void UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged(ANavLinkProxy & LinkProxy,const UWorld & World,const UClass * NavAreaClass)
```

AST · строки 30–52

```
32 Если (&World != LinkProxy.GetWorld())
34   Завершает вызов без значения
37 Объявляет — bool bUpdateActor = false;
39 Перебор — for (const FNavigationLink& NavLink : LinkProxy.PointLinks)
41   Если (NavLink.GetAreaClass() == NavAreaClass)
43     Записывает в bUpdateActor значение true
44     Выходит из ближайшего цикла или switch — break;
48 Если (bUpdateActor)
50   Вызывает FNavigationSystem::UpdateActorData(LinkProxy)
```

<a id="sym-1160325"></a>

## ANavLinkProxy::ANavLinkProxy

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 56 · function

```
ANavLinkProxy::ANavLinkProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 56–110

```
56 Инициализирует — : Super(ObjectInitializer)
58 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("PositionComponent"));
59 Записывает в RootComponent значение SceneComponent
61 Вызывает SetHidden(true)
63 Ветка препроцессора — #if WITH_EDITORONLY_DATA
64   Записывает в EdRenderComp значение CreateDefaultSubobject<UNavLinkRenderingComponent>(TEXT("EdRenderComp"))
65   Вызывает EdRenderComp->SetupAttachment(RootComponent)
68 Ветка препроцессора — #if WITH_EDITOR
69   Записывает в SpriteComponent значение CreateEditorOnlyDefaultSubobject<UBillboardComponent>(TEXT("Sprite"))
70   Если (!IsRunningCommandlet() && (SpriteComponent != NULL))
72     Операция — struct FConstructorStatics { ConstructorHelpers::FObjectFinderOptional<UTexture2D> SpriteTexture; FName ID_Decals; FText NAME_Decals; FConstructorStatics() : SpriteTexture(TEXT("/Engine/EditorResources/AI/S_NavLink")) , ID_Decals(TEXT("Navigation")) , NAME_Decals(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation")) { } }
84     Объявляет — static FConstructorStatics ConstructorStatics;
86     Записывает в SpriteComponent->Sprite значение ConstructorStatics.SpriteTexture.Get()
87     Вызывает SpriteComponent->SetRelativeScale3D(FVector(0.5f, 0.5f, 0.5f))
88     Записывает в SpriteComponent->bHiddenInGame значение true
89     Вызывает SpriteComponent->SetVisibleFlag(true)
90     Записывает в SpriteComponent->SpriteInfo.Category значение ConstructorStatics.ID_Decals
91     Записывает в SpriteComponent->SpriteInfo.DisplayName значение ConstructorStatics.NAME_Decals
92     Вызывает SpriteComponent->SetupAttachment(RootComponent)
93     Вызывает SpriteComponent->SetUsingAbsoluteScale(true)
94     Записывает в SpriteComponent->bIsScreenSizeScaled значение true
98 Записывает в SmartLinkComp значение CreateDefaultSubobject<UNavLinkCustomComponent>(TEXT("SmartLinkComp"))
99 Вызывает SmartLinkComp->SetNavigationRelevancy(false)
100 Вызывает SmartLinkComp->SetMoveReachedLink(this, &ANavLinkProxy::NotifySmartLinkReached)
101 Записывает в bSmartLinkIsRelevant значение false
103 Объявляет — FNavigationLink DefLink;
104 Вызывает DefLink.SetAreaClass(UNavArea_Default::StaticClass())
106 Вызывает PointLinks.Add(DefLink)
108 Вызывает SetActorEnableCollision(false)
109 Вызывает SetCanBeDamaged(false)
```

<a id="sym-1160326"></a>

## ANavLinkProxy::ANavLinkProxy::FConstructorStatics::FConstructorStatics

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 77 · function

```
ANavLinkProxy::ANavLinkProxy::FConstructorStatics::FConstructorStatics()
```

AST · строки 77–82

```
78 Инициализирует — : SpriteTexture(TEXT("/Engine/EditorResources/AI/S_NavLink")) , ID_Decals(TEXT("Navigation")) , NAME_Decals(NSLOCTEXT("SpriteCategory", "Navigation", "Navigation"))
81 Пустое тело функции.
```

<a id="sym-1160327"></a>

## ANavLinkProxy::PostInitProperties

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 112 · function

```
void ANavLinkProxy::PostInitProperties()
```

AST · строки 112–124

```
114 Вызывает Super::PostInitProperties()
116 Ветка препроцессора — #if WITH_EDITOR
118   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject) && !IsInAsyncLoadingThread())
120     Записывает в OnNavAreaRegisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaRegisteredDelegate().AddUObject(this, &ANavLinkProxy::OnNavAreaRegistered)
121     Записывает в OnNavAreaUnregisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaUnregisteredDelegate().AddUObject(this, &ANavLinkProxy::OnNavAreaUnregistered)
```

<a id="sym-1160328"></a>

## ANavLinkProxy::BeginDestroy

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 126 · function

```
void ANavLinkProxy::BeginDestroy()
```

AST · строки 126–137

```
128 Ветка препроцессора — #if WITH_EDITOR
129   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
131     Вызывает UNavigationSystemBase::OnNavAreaRegisteredDelegate().Remove(OnNavAreaRegisteredDelegateHandle)
132     Вызывает UNavigationSystemBase::OnNavAreaUnregisteredDelegate().Remove(OnNavAreaUnregisteredDelegateHandle)
136 Вызывает Super::BeginDestroy()
```

<a id="sym-1160329"></a>

## ANavLinkProxy::OnNavAreaRegistered

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 141 · function

```
void ANavLinkProxy::OnNavAreaRegistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1160330"></a>

## ANavLinkProxy::OnNavAreaUnregistered

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 147 · function

```
void ANavLinkProxy::OnNavAreaUnregistered(const UWorld & World,const UClass * NavAreaClass)
```

Передаёт управление UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged с аргументами *this, World, NavAreaClass. Сам вызов записан как отдельная инструкция.

AST · строки 147–150

```
149 Вызывает UE::Navigation::LinkProxy::Private::OnNavAreaRegistrationChanged(*this, World, NavAreaClass)
```

<a id="sym-1160331"></a>

## ANavLinkProxy::PostEditChangeProperty

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 152 · function

```
void ANavLinkProxy::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 152–191

```
154 Объявляет — static const FName NAME_SmartLinkIsRelevant = GET_MEMBER_NAME_CHECKED(ANavLinkProxy, bSmartLinkIsRelevant);
155 Объявляет — static const FName NAME_PointLinks = GET_MEMBER_NAME_CHECKED(ANavLinkProxy, PointLinks);
156 Объявляет — static const FName NAME_AreaClass = "AreaClass";
157 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
158 Объявляет — const FName MemberPropertyName = PropertyChangedEvent.MemberProperty ? PropertyChangedEvent.MemberProperty->GetFName() : NAME_None;
160 Объявляет — bool bUpdateInNavOctree = false;
161 Если (PropertyName == NAME_SmartLinkIsRelevant)
163   Вызывает SmartLinkComp->SetNavigationRelevancy(bSmartLinkIsRelevant)
164   Записывает в bUpdateInNavOctree значение true
167 Объявляет — const FName CategoryName = FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.Property);
168 Объявляет — const FName MemberCategoryName = FObjectEditorUtils::GetCategoryFName(PropertyChangedEvent.MemberProperty);
169 Если (CategoryName == TEXT("SimpleLink") || MemberCategoryName == TEXT("SimpleLink"))
171   Записывает в bUpdateInNavOctree значение true
172   Если (PropertyName == NAME_AreaClass && MemberPropertyName == NAME_PointLinks)
174     Перебор — for (FNavigationLink& Link : PointLinks)
176       Вызывает Link.InitializeAreaClass(/*bForceRefresh=*/true)
181 Если (bUpdateInNavOctree)
183   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
184   Если (NavSys)
186     Вызывает FNavigationSystem::UpdateActorData(*this)
190 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-1160332"></a>

## ANavLinkProxy::PostEditUndo

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 193 · function

```
void ANavLinkProxy::PostEditUndo()
```

AST · строки 193–201

```
195 Вызывает Super::PostEditUndo()
197 Перебор — for (FNavigationLink& Link : PointLinks)
199   Вызывает Link.InitializeAreaClass(/*bForceRefresh=*/true)
```

<a id="sym-1160333"></a>

## ANavLinkProxy::PostEditImport

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 203 · function

```
void ANavLinkProxy::PostEditImport()
```

AST · строки 203–211

```
205 Вызывает Super::PostEditImport()
207 Перебор — for (FNavigationLink& Link : PointLinks)
209   Вызывает Link.InitializeAreaClass(/*bForceRefresh=*/true)
```

<a id="sym-1160334"></a>

## ANavLinkProxy::PostRegisterAllComponents

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 214 · function

```
void ANavLinkProxy::PostRegisterAllComponents()
```

AST · строки 214–224

```
218 Если (SmartLinkComp)
220   Вызывает SmartLinkComp->SetNavigationRelevancy(bSmartLinkIsRelevant)
223 Вызывает Super::PostRegisterAllComponents()
```

<a id="sym-1160335"></a>

## ANavLinkProxy::PostLoad

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 226 · function

```
void ANavLinkProxy::PostLoad()
```

AST · строки 226–242

```
228 Вызывает Super::PostLoad()
230 Ветка препроцессора — #if WITH_EDITOR
231   Если (GIsEditor && !HasAnyFlags(RF_ClassDefaultObject))
233     Записывает в OnNavAreaRegisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaRegisteredDelegate().AddUObject(this, &ANavLinkProxy::OnNavAreaRegistered)
234     Записывает в OnNavAreaUnregisteredDelegateHandle значение UNavigationSystemBase::OnNavAreaUnregisteredDelegate().AddUObject(this, &ANavLinkProxy::OnNavAreaUnregistered)
238 Перебор — for (FNavigationLink& Link : PointLinks)
240   Вызывает Link.InitializeAreaClass()
```

<a id="sym-1160336"></a>

## ANavLinkProxy::BeginPlay

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 245 · function

```
void ANavLinkProxy::BeginPlay()
```

AST · строки 245–254

```
247 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
248 Если (NavSys)
250   Вызывает REDIRECT_OBJECT_TO_VLOG(this, NavSys)
253 Вызывает Super::BeginPlay()
```

<a id="sym-1160337"></a>

## ANavLinkProxy::GetNavigationData

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 257 · function

```
void ANavLinkProxy::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 257–261

```
259 Вызывает NavigationHelper::ProcessNavLinkAndAppend(&Data.Modifiers, this, PointLinks)
260 Вызывает NavigationHelper::ProcessNavLinkSegmentAndAppend(&Data.Modifiers, this, SegmentLinks)
```

<a id="sym-1160338"></a>

## ANavLinkProxy::GetNavigationBounds

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 263 · function

```
FBox ANavLinkProxy::GetNavigationBounds() const
```

Возвращает результат GetComponentsBoundingBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает GetComponentsBoundingBox()
```

<a id="sym-1160339"></a>

## ANavLinkProxy::IsNavigationRelevant

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 268 · function

```
bool ANavLinkProxy::IsNavigationRelevant() const
```

AST · строки 268–271

```
270 Возвращает (PointLinks.Num() > 0) || (SegmentLinks.Num() > 0) || bSmartLinkIsRelevant
```

<a id="sym-1160340"></a>

## ANavLinkProxy::GetNavigationLinksClasses

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 273 · function

```
bool ANavLinkProxy::GetNavigationLinksClasses(TArray<TSubclassOf<UNavLinkDefinition>> & OutClasses) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–276

```
275 Возвращает false
```

<a id="sym-1160341"></a>

## ANavLinkProxy::GetNavigationLinksArray

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 278 · function

```
bool ANavLinkProxy::GetNavigationLinksArray(TArray<FNavigationLink> & OutLink,TArray<FNavigationSegmentLink> & OutSegments) const
```

AST · строки 278–291

```
280 Вызывает OutLink.Append(PointLinks)
282 Объявляет — const bool bIsSmartLinkActive = (SmartLinkComp && SmartLinkComp->IsNavigationRelevant());
283 Если (bIsSmartLinkActive)
285   Вызывает OutLink.Add(SmartLinkComp->GetLinkModifier())
288 Вызывает OutSegments.Append(SegmentLinks)
290 Возвращает (PointLinks.Num() > 0) || (SegmentLinks.Num() > 0) || bIsSmartLinkActive
```

<a id="sym-1160342"></a>

## ANavLinkProxy::GetComponentsBoundingBox

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 293 · function

```
FBox ANavLinkProxy::GetComponentsBoundingBox(bool bNonColliding,bool bIncludeFromChildActors) const
```

AST · строки 293–325

```
295 Объявляет — FBox LinksBB(FVector(0.f, 0.f, -10.f), FVector(0.f,0.f,10.f));
297 Цикл — for (int32 i = 0; i < PointLinks.Num(); ++i)
299   Объявляет — const FNavigationLink& Link = PointLinks[i];
300   Обновляет LinksBB операцией += с Link.Left
301   Обновляет LinksBB операцией += с Link.Right
304 Цикл — for (int32 i = 0; i < SegmentLinks.Num(); ++i)
306   Объявляет — const FNavigationSegmentLink& SegmentLink = SegmentLinks[i];
307   Обновляет LinksBB операцией += с SegmentLink.LeftStart
308   Обновляет LinksBB операцией += с SegmentLink.LeftEnd
309   Обновляет LinksBB операцией += с SegmentLink.RightStart
310   Обновляет LinksBB операцией += с SegmentLink.RightEnd
313 Если (RootComponent)
315   Записывает в LinksBB значение LinksBB.TransformBy(RootComponent->GetComponentTransform())
318 Если (SmartLinkComp && SmartLinkComp->IsNavigationRelevant())
320   Обновляет LinksBB операцией += с SmartLinkComp->GetStartPoint()
321   Обновляет LinksBB операцией += с SmartLinkComp->GetEndPoint()
324 Возвращает LinksBB
```

<a id="sym-1160343"></a>

## ANavLinkProxy::NotifySmartLinkReached

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 327 · function

```
void ANavLinkProxy::NotifySmartLinkReached(UNavLinkCustomComponent * LinkComp,UObject * PathingAgent,const FVector & DestPoint)
```

AST · строки 327–342

```
329 Объявляет — UPathFollowingComponent* PathComp = Cast<UPathFollowingComponent>(PathingAgent);
330 Если (PathComp)
332   Объявляет — AActor* PathOwner = PathComp->GetOwner();
333   Объявляет — AController* ControllerOwner = Cast<AController>(PathOwner);
334   Если (ControllerOwner)
336     Записывает в PathOwner значение ControllerOwner->GetPawn()
339   Вызывает ReceiveSmartLinkReached(PathOwner, DestPoint)
340   Вызывает OnSmartLinkReached.Broadcast(PathOwner, DestPoint)
```

<a id="sym-1160344"></a>

## ANavLinkProxy::ResumePathFollowing

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 344 · function

```
void ANavLinkProxy::ResumePathFollowing(AActor * Agent)
```

AST · строки 344–363

```
346 Если (Agent)
348   Объявляет — UPathFollowingComponent* PathComp = Agent->FindComponentByClass<UPathFollowingComponent>();
349   Если (PathComp == NULL)
351     Объявляет — APawn* PawnOwner = Cast<APawn>(Agent);
352     Если (PawnOwner && PawnOwner->GetController())
354       Записывает в PathComp значение PawnOwner->GetController()->FindComponentByClass<UPathFollowingComponent>()
358   Если (PathComp)
360     Вызывает PathComp->FinishUsingCustomLink(SmartLinkComp)
```

<a id="sym-1160345"></a>

## ANavLinkProxy::IsSmartLinkEnabled

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 365 · function

```
bool ANavLinkProxy::IsSmartLinkEnabled() const
```

Возвращает результат SmartLinkComp->IsEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–368

```
367 Возвращает SmartLinkComp->IsEnabled()
```

<a id="sym-1160346"></a>

## ANavLinkProxy::SetSmartLinkEnabled

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 370 · function

```
void ANavLinkProxy::SetSmartLinkEnabled(bool bEnabled)
```

Передаёт управление SmartLinkComp->SetEnabled с аргументами bEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает SmartLinkComp->SetEnabled(bEnabled)
```

<a id="sym-1160347"></a>

## ANavLinkProxy::HasMovingAgents

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 375 · function

```
bool ANavLinkProxy::HasMovingAgents() const
```

Возвращает результат SmartLinkComp->HasMovingAgents без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 375–378

```
377 Возвращает SmartLinkComp->HasMovingAgents()
```

<a id="sym-1160348"></a>

## ANavLinkProxy::CopyEndPointsFromSimpleLinkToSmartLink

Source/Runtime/AIModule/Private/Navigation/NavLinkProxy.cpp, строка 381 · function

```
void ANavLinkProxy::CopyEndPointsFromSimpleLinkToSmartLink()
```

AST · строки 381–395

```
383 Если (PointLinks.Num() && SmartLinkComp)
386   Объявляет — const FScopedTransaction Transaction(LOCTEXT("SetLinkData", "Set Link Data"));
387   Вызывает SmartLinkComp->Modify()
388   Вызывает SmartLinkComp->SetLinkData(PointLinks[0].Left, PointLinks[0].Right, PointLinks[0].Direction)
390   Если (EdRenderComp)
392     Вызывает EdRenderComp->MarkRenderStateDirty()
```

<a id="sym-1160349"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 10 · function

```
FNavLocalGridData::FNavLocalGridData(const FVector & Center,float Extent2D)
```

AST · строки 10–22

```
10 Инициализирует — : GridId(0)
12 Объявляет — const float UseCellSize = UNavLocalGridManager::GetCellSize();
13 Объявляет — const FVector CenterOnGrid(FMath::RoundToInt(Center.X / UseCellSize) * UseCellSize, FMath::RoundToInt(Center.Y / UseCellSize) * UseCellSize, FMath::RoundToInt(Center.Z / UseCellSize) * UseCellSize);
14 Объявляет — const FBox UseBounds = FBox::BuildAABB(CenterOnGrid, FVector(Extent2D, Extent2D, 0.0f));
15 Вызывает Init(UseCellSize, UseBounds)
17 Объявляет — const int32 OriginX = IntCastChecked<int32>(FMath::TruncToInt(Origin.X / UseCellSize));
18 Объявляет — const int32 OriginY = IntCastChecked<int32>(FMath::TruncToInt(Origin.Y / UseCellSize));
19 Объявляет — const int32 OriginZ = IntCastChecked<int32>(FMath::TruncToInt(Origin.Z / UseCellSize));
21 Записывает в OriginWorldCoord значение FIntVector(OriginX, OriginY, OriginZ)
```

<a id="sym-1160350"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 24 · function

```
FNavLocalGridData::FNavLocalGridData(const FVector & Center,const FVector2D & Extent2D)
```

AST · строки 24–36

```
24 Инициализирует — : GridId(0)
26 Объявляет — const float UseCellSize = UNavLocalGridManager::GetCellSize();
27 Объявляет — const FVector CenterOnGrid(FMath::RoundToInt(Center.X / UseCellSize) * UseCellSize, FMath::RoundToInt(Center.Y / UseCellSize) * UseCellSize, FMath::RoundToInt(Center.Z / UseCellSize) * UseCellSize);
28 Объявляет — const FBox UseBounds = FBox::BuildAABB(CenterOnGrid, FVector(Extent2D.X, Extent2D.Y, 0.0f));
29 Вызывает Init(UseCellSize, UseBounds)
31 Объявляет — const int32 OriginX = IntCastChecked<int32>(FMath::TruncToInt(Origin.X / UseCellSize));
32 Объявляет — const int32 OriginY = IntCastChecked<int32>(FMath::TruncToInt(Origin.Y / UseCellSize));
33 Объявляет — const int32 OriginZ = IntCastChecked<int32>(FMath::TruncToInt(Origin.Z / UseCellSize));
35 Записывает в OriginWorldCoord значение FIntVector(OriginX, OriginY, OriginZ)
```

<a id="sym-1160351"></a>

## FNavLocalGridData::FNavLocalGridData

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 38 · function

```
FNavLocalGridData::FNavLocalGridData(const TArray<FNavLocalGridData> & SourceGrids)
```

AST · строки 38–76

```
38 Инициализирует — : GridId(0)
40 Если (SourceGrids.Num() == 0)
42   Завершает вызов без значения
45 Объявляет — FBox CombinedBounds(ForceInit);
46 Цикл — for (int32 Idx = 0; Idx < SourceGrids.Num(); Idx++)
48   Обновляет CombinedBounds операцией += с SourceGrids[Idx].WorldBounds
51 Объявляет — const float UseCellSize = UNavLocalGridManager::GetCellSize();
52 Вызывает Init(UseCellSize, CombinedBounds)
54 Объявляет — const int32 OriginX = IntCastChecked<int32>(FMath::TruncToInt(Origin.X / UseCellSize));
55 Объявляет — const int32 OriginY = IntCastChecked<int32>(FMath::TruncToInt(Origin.Y / UseCellSize));
56 Объявляет — const int32 OriginZ = IntCastChecked<int32>(FMath::TruncToInt(Origin.Z / UseCellSize));
58 Цикл — for (int32 Idx = 0; Idx < Cells.Num(); Idx++)
60   Объявляет — const FIntVector WorldPos = GetGlobalCoords(Idx);
61   Объявляет — bool bIsSet = false;
63   Цикл — for (int32 SourceIdx = 0; SourceIdx < SourceGrids.Num() && !bIsSet; SourceIdx++)
65     Объявляет — const FNavLocalGridData& SourceData = SourceGrids[SourceIdx];
66     Объявляет — const int32 CellIdx = SourceData.GetCellIndexFromGlobalCoords2D(WorldPos);
68     Если (CellIdx != INDEX_NONE)
70       Записывает в bIsSet значение SourceData[CellIdx] != 0
74   Записывает в Cells[Idx] значение bIsSet ? 1 : 0
```

<a id="sym-1160352"></a>

## FNavLocalGridData::GetCellIndexFromGlobalCoords2D

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 78 · function

```
int32 FNavLocalGridData::GetCellIndexFromGlobalCoords2D(const FIntVector & WorldCoords) const
```

AST · строки 78–90

```
80 Объявляет — const int32 PosX = WorldCoords.X - OriginWorldCoord.X;
81 Объявляет — const int32 PosY = WorldCoords.Y - OriginWorldCoord.Y;
83 Если (PosX >= 0 && PosX < (int32)GridSize.Width && PosY >= 0 && PosY < (int32)GridSize.Height)
86   Возвращает GetCellIndexUnsafe(PosX, PosY)
89 Возвращает INDEX_NONE
```

<a id="sym-1160353"></a>

## FNavLocalGridData::MarkPointObstacle

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 92 · function

```
void FNavLocalGridData::MarkPointObstacle(const FVector & Center)
```

AST · строки 92–99

```
94 Объявляет — const int32 CellIndex = GetCellIndex(Center);
95 Если (CellIndex != INDEX_NONE)
97   Записывает в Cells[CellIndex] значение 1
```

<a id="sym-1160354"></a>

## FNavLocalGridData::MarkBoxObstacle

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 101 · function

```
void FNavLocalGridData::MarkBoxObstacle(const FVector & Center,const FVector & Extent,const FQuat & Quat)
```

AST · строки 101–139

```
103 Если (Quat.IsIdentity())
105   Объявляет — const FIntVector ClampedBoxMin = GetCellCoords(Center - Extent);
106   Объявляет — const FIntVector ClampedBoxMax = GetCellCoords(Center + Extent);
108   Цикл — for (int32 IdxX = ClampedBoxMin.X; IdxX <= ClampedBoxMax.X; IdxX++)
110     Цикл — for (int32 IdxY = ClampedBoxMin.Y; IdxY <= ClampedBoxMax.Y; IdxY++)
112       Объявляет — const int32 CellIndex = GetCellIndexUnsafe(IdxX, IdxY);
113       Записывает в Cells[CellIndex] значение 1
117 Иначе
119   Объявляет — TArray<FVector2D> Verts2D;
120   Вызывает Verts2D.Add(FVector2D(Center + Quat.RotateVector(FVector(Extent.X, Extent.Y, Extent.Z))))
121   Вызывает Verts2D.Add(FVector2D(Center + Quat.RotateVector(FVector(-Extent.X, Extent.Y, Extent.Z))))
122   Вызывает Verts2D.Add(FVector2D(Center + Quat.RotateVector(FVector(-Extent.X, -Extent.Y, Extent.Z))))
123   Вызывает Verts2D.Add(FVector2D(Center + Quat.RotateVector(FVector(Extent.X, -Extent.Y, Extent.Z))))
125   Цикл — for (int32 IdxX = 0; IdxX < (int32)GridSize.Width; IdxX++)
127     Цикл — for (int32 IdxY = 0; IdxY < (int32)GridSize.Height; IdxY++)
129       Объявляет — const FVector GridCellLocation = GetWorldCellCenter(IdxX, IdxY);
130       Объявляет — const bool bIsInside = FGeomTools2D::IsPointInPolygon(FVector2D(GridCellLocation), Verts2D);
131       Если (bIsInside)
133         Объявляет — const int32 CellIndex = GetCellIndexUnsafe(IdxX, IdxY);
134         Записывает в Cells[CellIndex] значение 1
```

<a id="sym-1160355"></a>

## FNavLocalGridData::MarkCapsuleObstacle

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 141 · function

```
void FNavLocalGridData::MarkCapsuleObstacle(const FVector & Center,float Radius,float HalfHeight)
```

AST · строки 141–160

```
143 Объявляет — const float RadiusSq = FMath::Square(Radius);
144 Цикл — for (int32 IdxX = 0; IdxX < (int32)GridSize.Width; IdxX++)
146   Цикл — for (int32 IdxY = 0; IdxY < (int32)GridSize.Height; IdxY++)
148     Объявляет — const FVector GridCellLocation = GetWorldCellCenter(IdxX, IdxY);
149     Объявляет — const FVector::FReal Dist2DSq = (GridCellLocation - Center).SizeSquared2D();
150     Объявляет — const FVector::FReal DistZ = FMath::Abs(GridCellLocation.Z - Center.Z);
152     Объявляет — const bool bIsInside = (Dist2DSq < RadiusSq) && (DistZ < HalfHeight);
153     Если (bIsInside)
155       Объявляет — const int32 CellIndex = GetCellIndexUnsafe(IdxX, IdxY);
156       Записывает в Cells[CellIndex] значение 1
```

<a id="sym-1160356"></a>

## FNavLocalGridData::SetHeight

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 162 · function

```
void FNavLocalGridData::SetHeight(float ExtentZ)
```

AST · строки 162–167

```
164 Объявляет — const FVector::FReal CenterZ = (WorldBounds.Max.Z + WorldBounds.Min.Z) * 0.5;
165 Записывает в WorldBounds.Min.Z значение CenterZ - ExtentZ
166 Записывает в WorldBounds.Max.Z значение CenterZ + ExtentZ
```

<a id="sym-1160357"></a>

## FNavLocalGridData::SetGridId

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 169 · function

```
void FNavLocalGridData::SetGridId(int32 NewId)
```

Выполняет присваивание GridId из NewId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в GridId значение NewId
```

<a id="sym-1160358"></a>

## FNavLocalGridData::FindPathForMovingAgent

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 174 · function

```
void FNavLocalGridData::FindPathForMovingAgent(const FNavigationPath & SourcePath,const FVector & EntryLocation,int32 EntrySegmentStart,TArray<FVector> & PathPointsInside,int32 & NextSegmentStart) const
```

AST · строки 174–244

```
177 Объявляет — FIntVector StartPos = GetCellCoords(EntryLocation);
178 Объявляет — FIntVector EndPos = GetCellCoords(SourcePath.GetEndLocation());
180 Объявляет — int32 NextSegmentEnd = EntrySegmentStart + 1;
181 Цикл — for (; NextSegmentEnd < SourcePath.GetPathPoints().Num(); NextSegmentEnd++)
183   Объявляет — const bool bIsSegmentEndInside = WorldBounds.IsInside(SourcePath.GetPathPoints()[NextSegmentEnd].Location);
184   Если (!bIsSegmentEndInside)
186     Объявляет — FVector HitLocation, DummyNormal;
187     Объявляет — float DummyTime;
189     Вызывает FMath::LineExtentBoxIntersection(WorldBounds, SourcePath.GetPathPoints()[NextSegmentEnd].Location, SourcePath.GetPathPoints()[NextSegmentEnd - 1].Location, FVector::ZeroVector, HitLocation, DummyNormal, DummyTime)
190     Записывает в EndPos значение GetCellCoords(HitLocation)
192     Выходит из ближайшего цикла или switch — break;
196 Объявляет — const FIntVector OrgStartPos = StartPos;
197 Объявляет — int32 StartCellIdx = GetCellIndex(StartPos.X, StartPos.Y);
198 Объявляет — bool bHasAdjustedStart = false;
200 Если (StartCellIdx == INDEX_NONE || GetCellAtIndexUnsafe(StartCellIdx) != 0)
202   Объявляет — const FVector AdjustDirection = (EntryLocation - SourcePath.GetEndLocation()).GetSafeNormal();
203   Объявляет — const float MaxAdjustDistance = 150.0f;
204   Объявляет — const int32 MaxAdjustSteps = 15;
206   Объявляет — FIntVector PrevTestPos = StartPos;
207   Цикл — for (int32 StepIdx = 1; StepIdx < MaxAdjustSteps; StepIdx++)
209     Объявляет — FIntVector TestPos = GetCellCoords(EntryLocation + (AdjustDirection * MaxAdjustDistance * StepIdx / MaxAdjustSteps));
210     Если (TestPos != PrevTestPos)
212       Записывает в PrevTestPos значение TestPos
214       Записывает в StartCellIdx значение GetCellIndex(TestPos.X, TestPos.Y)
215       Если (StartCellIdx != INDEX_NONE && GetCellAtIndexUnsafe(StartCellIdx) == 0)
217         Записывает в StartPos значение TestPos
218         Записывает в bHasAdjustedStart значение true
219         Выходит из ближайшего цикла или switch — break;
225 Записывает в NextSegmentStart значение NextSegmentEnd - 1
226 Вызывает PathPointsInside.Reset()
229 Объявляет — TArray<FIntVector> PathCoords;
231 Объявляет — const bool bResult = FindPath(StartPos, EndPos, PathCoords);
232 Если (bResult)
234   Если (bHasAdjustedStart)
236     Вызывает PathPointsInside.Add(GetProjectedCellCenter(OrgStartPos.X, OrgStartPos.Y))
239   Цикл — for (int32 Idx = 0; Idx < PathCoords.Num(); Idx++)
241     Вызывает PathPointsInside.Add(GetProjectedCellCenter(PathCoords[Idx].X, PathCoords[Idx].Y))
```

<a id="sym-1160359"></a>

## FGridHelpers::FGridPathFilter::FGridPathFilter

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 252 · function

```
FGridHelpers::FGridPathFilter::FGridPathFilter(const FNavLocalGridData & InGridRef)
```

AST · строки 252–252

```
252 Инициализирует — : GridRef(InGridRef)
252 Пустое тело функции.
```

<a id="sym-1160360"></a>

## FGridHelpers::FGridPathFilter::GetHeuristicScale

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 254 · function

```
FVector::FReal FGridHelpers::FGridPathFilter::GetHeuristicScale() const
```

AST · строки 254–257

```
256 Возвращает 1.
```

<a id="sym-1160361"></a>

## FGridHelpers::FGridPathFilter::GetHeuristicCost

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 259 · function

```
FVector::FReal FGridHelpers::FGridPathFilter::GetHeuristicCost(const int32 StartNodeRef,const int32 EndNodeRef) const
```

Возвращает результат GetTraversalCost с аргументами StartNodeRef, EndNodeRef. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает GetTraversalCost(StartNodeRef, EndNodeRef)
```

<a id="sym-1160362"></a>

## FGridHelpers::FGridPathFilter::GetTraversalCost

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 264 · function

```
FVector::FReal FGridHelpers::FGridPathFilter::GetTraversalCost(const int32 StartNodeRef,const int32 EndNodeRef) const
```

AST · строки 264–268

```
267 Возвращает FMath::Abs(GridRef.GetCellCoordX(StartNodeRef) - GridRef.GetCellCoordX(EndNodeRef)) + FMath::Abs(GridRef.GetCellCoordY(StartNodeRef) - GridRef.GetCellCoordY(EndNodeRef))
```

<a id="sym-1160363"></a>

## FGridHelpers::FGridPathFilter::IsTraversalAllowed

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 270 · function

```
bool FGridHelpers::FGridPathFilter::IsTraversalAllowed(const int32 NodeA,const int32 NodeB) const
```

AST · строки 270–273

```
272 Возвращает GridRef[NodeB] == 0
```

<a id="sym-1160364"></a>

## FGridHelpers::FGridPathFilter::WantsPartialSolution

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 275 · function

```
bool FGridHelpers::FGridPathFilter::WantsPartialSolution() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 275–278

```
277 Возвращает true
```

<a id="sym-1160365"></a>

## FNavLocalGridData::FindPath

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 286 · function

```
bool FNavLocalGridData::FindPath(const FIntVector & StartCoords,const FIntVector & EndCoords,TArray<FIntVector> & PathCoords) const
```

AST · строки 286–303

```
288 Объявляет — const int32 StartIdx = GetCellIndex(StartCoords.X, StartCoords.Y);
289 Объявляет — const int32 EndIdx = GetCellIndex(EndCoords.X, EndCoords.Y);
291 Объявляет — TArray<int32> PathIndices;
292 Объявляет — FGraphAStar<FNavLocalGridData> Pathfinder(*this);
293 Вызывает Pathfinder.FindPath(StartIdx, EndIdx, FGridHelpers::FGridPathFilter(*this), PathIndices)
295 Если (PathIndices.Num())
297   Вызывает PathCoords.Reset()
298   Вызывает PostProcessPath(StartCoords, EndCoords, PathIndices, PathCoords)
299   Возвращает true
302 Возвращает false
```

<a id="sym-1160366"></a>

## FNavLocalGridData::PostProcessPath

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 305 · function

```
void FNavLocalGridData::PostProcessPath(const FIntVector & StartCoords,const FIntVector & EndCoords,const TArray<int32> & PathIndices,TArray<FIntVector> & PathCoords) const
```

AST · строки 305–328

```
308 Вызывает PathCoords.Reserve(PathIndices.Num())
309 Вызывает PathCoords.Add(StartCoords)
311 Если (PathIndices.Num() > 2)
313   Объявляет — FIntVector PrevCoords(StartCoords);
314   Цикл — for (int32 Idx = 2; Idx < PathIndices.Num(); Idx++)
316     Объявляет — const FIntVector TestCoords(GetCellCoords(PathIndices[Idx]));
317     Объявляет — const bool bHit = IsLineObstructed(PrevCoords, TestCoords);
318     Если (bHit)
320       Записывает в PrevCoords значение GetCellCoords(PathIndices[Idx - 1])
321       Вызывает PathCoords.Add(PrevCoords)
326 Вызывает PathCoords.Add(EndCoords)
327 Вызывает PathCoords.Shrink()
```

<a id="sym-1160367"></a>

## FNavLocalGridData::IsLineObstructed

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 330 · function

```
bool FNavLocalGridData::IsLineObstructed(const FIntVector & StartCoords,const FIntVector & EndCoords) const
```

AST · строки 330–387

```
332 Если (HasObstacleUnsafe(StartCoords.X, StartCoords.Y))
334   Возвращает true
338 Объявляет — int32 DX = FMath::Abs(EndCoords.X - StartCoords.X);
339 Объявляет — int32 DY = FMath::Abs(EndCoords.Y - StartCoords.Y);
340 Объявляет — const int32 StepX = (EndCoords.X > StartCoords.X) ? 1 : -1;
341 Объявляет — const int32 StepY = (EndCoords.Y > StartCoords.Y) ? 1 : -1;
342 Обновляет DX операцией <<= с 1
343 Обновляет DY операцией <<= с 1
345 Объявляет — int32 PosX = StartCoords.X;
346 Объявляет — int32 PosY = StartCoords.Y;
347 Если (DX > DY)
349   Объявляет — int32 ErrorAcc = DY - (DX >> 1);
350   Цикл с условием — while (PosX != EndCoords.X)
352     Если (ErrorAcc >= 0)
354       Обновляет PosY операцией += с StepY
355       Обновляет ErrorAcc операцией -= с DX
357     Обновляет PosX операцией += с StepX
358     Обновляет ErrorAcc операцией += с DY
360     Если (HasObstacleUnsafe(PosX, PosY))
362       Возвращает true
366 Иначе
368   Объявляет — int32 ErrorAcc = DX - (DY >> 1);
369   Цикл с условием — while (PosY != EndCoords.Y)
371     Если (ErrorAcc >= 0)
373       Обновляет PosX операцией += с StepX
374       Обновляет ErrorAcc операцией -= с DY
376     Обновляет PosY операцией += с StepY
377     Обновляет ErrorAcc операцией += с DX
379     Если (HasObstacleUnsafe(PosX, PosY))
381       Возвращает true
386 Возвращает false
```

<a id="sym-1160368"></a>

## FNavLocalGridData::GetNeighbour

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 389 · function

```
int32 FNavLocalGridData::GetNeighbour(const int32 NodeRef,const int32 NeiIndex) const
```

AST · строки 389–392

```
391 Возвращает GetCellIndex(GetCellCoordX(NodeRef) + FGridHelpers::Directions[NeiIndex].X, GetCellCoordY(NodeRef) + FGridHelpers::Directions[NeiIndex].Y)
```

<a id="sym-1160369"></a>

## FNavLocalGridData::ProjectCells

Source/Runtime/AIModule/Private/Navigation/NavLocalGridData.cpp, строка 394 · function

```
void FNavLocalGridData::ProjectCells(const ANavigationData & NavData)
```

AST · строки 394–439

```
396 Объявляет — const bool bAssignBoundsHeight = FMath::IsNearlyZero(WorldBounds.GetExtent().Z);
397 Если (bAssignBoundsHeight)
399   Вызывает SetHeight(FloatCastChecked<float>(NavData.GetDefaultQueryExtent().Z, UE::LWC::DefaultFloatPrecision))
402 Объявляет — TArray<FNavigationProjectionWork> Workload;
403 Цикл — for (int32 Idx = 0; Idx < Cells.Num(); Idx++)
405   Если (Cells[Idx] == 0)
407     Объявляет — FNavigationProjectionWork CellProjectionInfo(GetWorldCellCenter(Idx));
408     Записывает в CellProjectionInfo.bHintProjection2D значение true
410     Вызывает Workload.Add(CellProjectionInfo)
414 Объявляет — const FVector ProjectionExtent(GridCellSize * 0.25f, GridCellSize * 0.25f, (WorldBounds.Max.Z - WorldBounds.Min.Z) * 0.5f);
415 Объявляет — const FVector::FReal Extent2DSq = FMath::Square(ProjectionExtent.X);
416 Вызывает NavData.BatchProjectPoints(Workload, ProjectionExtent)
418 Объявляет — const FVector::FReal BoundsMidZ = (WorldBounds.Max.Z + WorldBounds.Min.Z) * 0.5;
419 Вызывает CellZ.Init(BoundsMidZ, Cells.Num())
421 Объявляет — int32 WorkloadIdx = 0;
422 Цикл — for (int32 Idx = 0; Idx < Cells.Num(); Idx++)
424   Если (Cells[Idx] == 0)
426     Объявляет — const FNavigationProjectionWork& ProjectionData = Workload[WorkloadIdx];
427     Если (!ProjectionData.bResult || FVector::DistSquaredXY(ProjectionData.OutLocation.Location, ProjectionData.Point) > Extent2DSq)
429       Записывает в Cells[Idx] значение 1
431     Иначе
433       Записывает в CellZ[Idx] значение ProjectionData.OutLocation.Location.Z
436     Операция — WorkloadIdx++
```

<a id="sym-1160370"></a>

## UNavLocalGridManager::UNavLocalGridManager

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 13 · function

```
UNavLocalGridManager::UNavLocalGridManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в NextGridId значение 1
16 Записывает в VersionNum значение 0
```

<a id="sym-1160371"></a>

## UNavLocalGridManager::AddGridData

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 19 · function

```
int32 UNavLocalGridManager::AddGridData(const FNavLocalGridData & GridData,bool bUpdate)
```

AST · строки 19–39

```
21 Объявляет — const double GameTime = HasSourceGridLimit() ? GetWorld()->GetTimeSeconds() : 0.;
22 Объявляет — const int32 NewGridIdx = SourceGrids.Add(GridData);
24 Вызывает SourceGrids[NewGridIdx].SetGridId(NextGridId)
25 Записывает в SourceGrids[NewGridIdx].LastAccessTime значение GameTime
27 Объявляет — const int32 UsedId = SourceGrids[NewGridIdx].GetGridId();
28 Операция — NextGridId++
30 Вызывает UpdateSourceGrids()
32 Записывает в bNeedsRebuilds значение true
33 Если (bUpdate)
35   Вызывает RebuildGrids()
38 Возвращает UsedId
```

<a id="sym-1160372"></a>

## UNavLocalGridManager::RemoveGridData

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 41 · function

```
void UNavLocalGridManager::RemoveGridData(int32 GridId,bool bUpdate)
```

AST · строки 41–57

```
43 Цикл — for (int32 Idx = 0; Idx < SourceGrids.Num(); Idx++)
45   Если (SourceGrids[Idx].GetGridId() == GridId)
47     Вызывает SourceGrids.RemoveAt(Idx, EAllowShrinking::No)
49     Записывает в bNeedsRebuilds значение true
50     Если (bUpdate)
52       Вызывает RebuildGrids()
54     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160373"></a>

## UNavLocalGridManager::SetCellSize

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 59 · function

```
bool UNavLocalGridManager::SetCellSize(float CellSize)
```

AST · строки 59–68

```
61 Если (SourceGrids.Num() == 0)
63   Записывает в UNavLocalGridManager::GridCellSize значение CellSize
64   Возвращает true
67 Возвращает false
```

<a id="sym-1160374"></a>

## UNavLocalGridManager::RebuildGrids

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 70 · function

```
void UNavLocalGridManager::RebuildGrids()
```

AST · строки 70–199

```
72 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("NavGrid: Rebuild"), STAT_GridRebuild, STATGROUP_AI)
73 Если (!bNeedsRebuilds)
75   Завершает вызов без значения
78 Объявляет — TArray<FCombinedNavGridData> PrevCombinedGrids = CombinedGrids;
79 Вызывает CombinedGrids.Reset()
81 Записывает в bNeedsRebuilds значение false
82 Если (SourceGrids.Num() == 0)
84   Операция — VersionNum++
85   Завершает вызов без значения
89 Объявляет — TArray<int32> MergedId;
92 Объявляет — TArray<FBox> MergedBounds;
95 Объявляет — const int32 NumGrids = SourceGrids.Num();
96 Вызывает MergedId.SetNum(NumGrids)
97 Вызывает MergedBounds.SetNum(NumGrids)
98 Цикл — for (int32 Idx = 0; Idx < NumGrids; Idx++)
100   Записывает в MergedId[Idx] значение Idx
101   Записывает в MergedBounds[Idx] значение SourceGrids[Idx].WorldBounds
105 Объявляет — const int32 MaxIters = FMath::Square(NumGrids);
106 Цикл — for (int32 IterIdx = 0; IterIdx < MaxIters; IterIdx++)
108   Объявляет — int32 NumMerges = 0;
110   Цикл — for (int32 IdxOuter = 0; IdxOuter < NumGrids; IdxOuter++)
112     Если (MergedId[IdxOuter] != IdxOuter)
115       Переходит к следующей итерации — continue;
118     Цикл — for (int32 IdxInner = 0; IdxInner < NumGrids; IdxInner++)
123       Если (MergedId[IdxInner] == IdxInner && IdxInner != IdxOuter && MergedBounds[IdxOuter].Intersect(MergedBounds[IdxInner]))
127         Записывает в MergedId[IdxInner] значение IdxOuter
128         Обновляет MergedBounds[IdxOuter] операцией += с MergedBounds[IdxInner]
129         Операция — NumMerges++
134   Если (NumMerges == 0)
136     Выходит из ближайшего цикла или switch — break;
141 Объявляет — TArray<FNavLocalGridData> GridsToCombine;
142 Объявляет — TArray<int32> SourceIds;
143 Объявляет — TArray<int32> ChangedIndices;
145 Цикл — for (int32 IdxOuter = 0; IdxOuter < NumGrids; IdxOuter++)
147   Вызывает GridsToCombine.Reset()
148   Вызывает SourceIds.Reset()
150   Цикл — for (int32 IdxInner = 0; IdxInner < NumGrids; IdxInner++)
152     Объявляет — int32 ParentId = MergedId[IdxInner];
153     Цикл с условием — while (ParentId != MergedId[ParentId])
155       Записывает в ParentId значение MergedId[ParentId]
158     Если (ParentId != IdxOuter)
160       Переходит к следующей итерации — continue;
163     Вызывает GridsToCombine.Add(SourceGrids[IdxInner])
164     Вызывает SourceIds.Add(SourceGrids[IdxInner].GetGridId())
167   Если (GridsToCombine.Num())
170     Объявляет — bool bFound = false;
171     Цикл — for (int32 IdxOld = 0; IdxOld < PrevCombinedGrids.Num(); IdxOld++)
173       Если (PrevCombinedGrids[IdxOld].SourceIds == SourceIds)
175         Вызывает CombinedGrids.Add(PrevCombinedGrids[IdxOld])
176         Записывает в bFound значение true
177         Выходит из ближайшего цикла или switch — break;
181     Если (!bFound)
183       Объявляет — FCombinedNavGridData NewData(GridsToCombine);
184       Вызывает NewData.SetGridId(NextGridId)
185       Записывает в NewData.SourceIds значение SourceIds
186       Операция — NextGridId++
188       Вызывает ChangedIndices.Add(CombinedGrids.Num())
189       Вызывает CombinedGrids.Add(NewData)
194 Если (ChangedIndices.Num())
196   Вызывает ProjectGrids(ChangedIndices)
197   Операция — VersionNum++
```

<a id="sym-1160375"></a>

## UNavLocalGridManager::ProjectGrids

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 201 · function

```
void UNavLocalGridManager::ProjectGrids(const TArray<int32> & GridIndices)
```

AST · строки 201–215

```
203 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("NavGrid: Project"), STAT_GridProject, STATGROUP_AI)
205 Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
206 Объявляет — const ANavigationData* NavData = NavSys ? NavSys->GetDefaultNavDataInstance() : nullptr;
208 Если (NavData)
210   Цикл — for (int32 Idx = 0; Idx < GridIndices.Num(); Idx++)
212     Вызывает CombinedGrids[GridIndices[Idx]].ProjectCells(*NavData)
```

<a id="sym-1160376"></a>

## UNavLocalGridManager::UpdateAccessTime

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 217 · function

```
void UNavLocalGridManager::UpdateAccessTime(int32 CombinedGridIdx)
```

AST · строки 217–232

```
219 Если (CombinedGrids.IsValidIndex(CombinedGridIdx))
221   Объявляет — const double GameTime = GetWorld()->GetTimeSeconds();
223   Цикл — for (int32 Idx = 0; Idx < CombinedGrids[CombinedGridIdx].SourceIds.Num(); Idx++)
225     Объявляет — const int32 SourceGridIdx = CombinedGrids[CombinedGridIdx].SourceIds[Idx];
226     Если (SourceGrids.IsValidIndex(SourceGridIdx))
228       Записывает в SourceGrids[SourceGridIdx].LastAccessTime значение GameTime
```

<a id="sym-1160377"></a>

## UNavLocalGridManager::SetMaxActiveSources

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 234 · function

```
void UNavLocalGridManager::SetMaxActiveSources(int32 NumActiveSources)
```

AST · строки 234–243

```
236 Записывает в MaxActiveSourceGrids значение NumActiveSources
238 Объявляет — const bool bUpdated = UpdateSourceGrids();
239 Если (bUpdated)
241   Вызывает RebuildGrids()
```

<a id="sym-1160378"></a>

## UNavLocalGridManager::UpdateSourceGrids

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 245 · function

```
bool UNavLocalGridManager::UpdateSourceGrids()
```

AST · строки 245–271

```
247 Если (SourceGrids.Num() < MaxActiveSourceGrids || !HasSourceGridLimit())
249   Возвращает false
252 Цикл с условием — while (SourceGrids.Num() > MaxActiveSourceGrids)
254   Объявляет — double BestScore = DBL_MAX;
255   Объявляет — int32 BestIdx = 0;
257   Цикл — for (int32 Idx = 0; Idx < SourceGrids.Num(); Idx++)
259     Объявляет — const FNavLocalGridData& GridData = SourceGrids[Idx];
260     Если (BestScore > GridData.LastAccessTime)
262       Записывает в BestScore значение GridData.LastAccessTime
263       Записывает в BestIdx значение Idx
267   Вызывает SourceGrids.RemoveAt(BestIdx, EAllowShrinking::No)
270 Возвращает true
```

<a id="sym-1160379"></a>

## UNavLocalGridManager::GetGridIndex

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 273 · function

```
int32 UNavLocalGridManager::GetGridIndex(const FVector & WorldLocation) const
```

AST · строки 273–286

```
275 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("NavGrid: GetIndex"), STAT_GridFind, STATGROUP_AI)
277 Цикл — for (int32 Idx = 0; Idx < CombinedGrids.Num(); Idx++)
279   Если (CombinedGrids[Idx].WorldBounds.IsInside(WorldLocation))
281     Возвращает Idx
285 Возвращает INDEX_NONE
```

<a id="sym-1160380"></a>

## UNavLocalGridManager::GetGridValueAt

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 288 · function

```
uint8 UNavLocalGridManager::GetGridValueAt(const FVector & WorldLocation) const
```

AST · строки 288–292

```
290 Объявляет — const int32 GridIndex = GetGridIndex(WorldLocation);
291 Возвращает (GridIndex != INDEX_NONE) ? CombinedGrids[GridIndex].GetCellAtWorldLocation(WorldLocation) : 0
```

<a id="sym-1160381"></a>

## UNavLocalGridManager::FindPath

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 294 · function

```
bool UNavLocalGridManager::FindPath(const FVector & Start,const FVector & End,TArray<FVector> & PathPoints) const
```

AST · строки 294–320

```
296 Объявляет — const int32 StartGridIdx = GetGridIndex(Start);
297 Объявляет — const int32 EndGridIdx = GetGridIndex(End);
299 Если (StartGridIdx == EndGridIdx && StartGridIdx != INDEX_NONE)
301   Объявляет — const FNavLocalGridData& GridData = CombinedGrids[StartGridIdx];
302   Объявляет — const FIntVector StartCoords = GridData.GetCellCoords(Start);
303   Объявляет — const FIntVector EndCoords = GridData.GetCellCoords(End);
304   Объявляет — TArray<FIntVector> PathCoords;
306   Объявляет — const bool bHasPath = CombinedGrids[StartGridIdx].FindPath(StartCoords, EndCoords, PathCoords);
307   Если (bHasPath)
309     Вызывает PathPoints.SetNum(PathCoords.Num())
310     Цикл — for (int32 Idx = 0; Idx < PathCoords.Num(); Idx++)
312       Записывает в PathPoints[Idx] значение GridData.GetProjectedCellCenter(PathCoords[Idx].X, PathCoords[Idx].Y)
315     Возвращает true
319 Возвращает false
```

<a id="sym-1160382"></a>

## UNavLocalGridManager::AddLocalNavigationGridForPoint

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 322 · function

```
int32 UNavLocalGridManager::AddLocalNavigationGridForPoint(UObject * WorldContextObject,const FVector & Location,const int32 Radius2D,const float Height,bool bRebuildGrids)
```

AST · строки 322–338

```
324 Объявляет — int32 GridId = 0;
326 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
327 Вызывает UE_CVLOG_UELOG(Radius2D <= 0, WorldContextObject, LogNavigation, Warning, TEXT("%hs must be called with a positive non-zero Radius2D but received %d."), __FUNCTION__, Radius2D)
328 Если (GridManager && Radius2D > 0)
330   Объявляет — FNavLocalGridData GridData(Location, UNavLocalGridManager::GridCellSize * Radius2D);
331   Вызывает GridData.SetHeight(Height)
332   Вызывает GridData.MarkPointObstacle(Location)
334   Записывает в GridId значение GridManager->AddGridData(GridData, bRebuildGrids)
337 Возвращает GridId
```

<a id="sym-1160383"></a>

## UNavLocalGridManager::AddLocalNavigationGridForPoints

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 340 · function

```
int32 UNavLocalGridManager::AddLocalNavigationGridForPoints(UObject * WorldContextObject,const TArray<FVector> & Locations,const int32 Radius2D,const float Height,bool bRebuildGrids)
```

AST · строки 340–364

```
342 Объявляет — int32 GridId = 0;
344 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
345 Вызывает UE_CVLOG_UELOG(Locations.IsEmpty(), WorldContextObject, LogNavigation, Warning, TEXT("%hs must be called with a non-empty list of locations."), __FUNCTION__)
346 Вызывает UE_CVLOG_UELOG(Radius2D <= 0, WorldContextObject, LogNavigation, Warning, TEXT("%hs must be called with a positive non-zero Radius2D but received %d."), __FUNCTION__, Radius2D)
347 Если (GridManager && Locations.Num() > 0 && Radius2D > 0)
349   Объявляет — const FBox Bounds(Locations);
350   Объявляет — const float BoundsSize2D = FloatCastChecked<float>(FMath::Max(Bounds.Max.X - Bounds.Min.X, Bounds.Max.Y - Bounds.Min.Y), UE::LWC::DefaultFloatPrecision);
352   Объявляет — FNavLocalGridData GridData(Bounds.GetCenter(), (UNavLocalGridManager::GridCellSize * Radius2D) + BoundsSize2D);
353   Вызывает GridData.SetHeight(Height)
355   Цикл — for (int32 Idx = 0; Idx < Locations.Num(); Idx++)
357     Вызывает GridData.MarkPointObstacle(Locations[Idx])
360   Записывает в GridId значение GridManager->AddGridData(GridData, bRebuildGrids)
363 Возвращает GridId
```

<a id="sym-1160384"></a>

## UNavLocalGridManager::AddLocalNavigationGridForBox

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 366 · function

```
int32 UNavLocalGridManager::AddLocalNavigationGridForBox(UObject * WorldContextObject,const FVector & Location,FVector Extent,FRotator Rotation,const int32 Radius2D,const float Height,bool bRebuildGrids)
```

AST · строки 366–382

```
368 Объявляет — int32 GridId = 0;
370 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
371 Вызывает UE_CVLOG_UELOG(Radius2D <= 0, WorldContextObject, LogNavigation, Warning, TEXT("%hs must be called with a positive non-zero Radius2D but received %d."), __FUNCTION__, Radius2D)
372 Если (GridManager && Radius2D > 0)
374   Объявляет — FNavLocalGridData GridData(Location, FVector2D(Extent.X + UNavLocalGridManager::GridCellSize * Radius2D, Extent.Y + UNavLocalGridManager::GridCellSize * Radius2D));
375   Вызывает GridData.SetHeight(FloatCastChecked<float>(Height + Extent.Z, UE::LWC::DefaultFloatPrecision))
376   Вызывает GridData.MarkBoxObstacle(Location, Extent, Rotation.Quaternion())
378   Записывает в GridId значение GridManager->AddGridData(GridData, bRebuildGrids)
381 Возвращает GridId
```

<a id="sym-1160385"></a>

## UNavLocalGridManager::AddLocalNavigationGridForCapsule

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 384 · function

```
int32 UNavLocalGridManager::AddLocalNavigationGridForCapsule(UObject * WorldContextObject,const FVector & Location,float CapsuleRadius,float CapsuleHalfHeight,const int32 Radius2D,const float Height,bool bRebuildGrids)
```

AST · строки 384–400

```
386 Объявляет — int32 GridId = 0;
388 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
389 Вызывает UE_CVLOG_UELOG(Radius2D <= 0, WorldContextObject, LogNavigation, Warning, TEXT("%hs must be called with a positive non-zero Radius2 Dbut received %d."), __FUNCTION__, Radius2D)
390 Если (GridManager && Radius2D > 0)
392   Объявляет — FNavLocalGridData GridData(Location, FVector2D(CapsuleRadius + UNavLocalGridManager::GridCellSize * Radius2D, CapsuleRadius + UNavLocalGridManager::GridCellSize * Radius2D));
393   Вызывает GridData.SetHeight(Height + CapsuleHalfHeight)
394   Вызывает GridData.MarkCapsuleObstacle(Location, CapsuleRadius, CapsuleHalfHeight)
396   Записывает в GridId значение GridManager->AddGridData(GridData, bRebuildGrids)
399 Возвращает GridId
```

<a id="sym-1160386"></a>

## UNavLocalGridManager::RemoveLocalNavigationGrid

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 402 · function

```
void UNavLocalGridManager::RemoveLocalNavigationGrid(UObject * WorldContextObject,int32 GridId,bool bRebuildGrids)
```

AST · строки 402–409

```
404 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
405 Если (GridManager)
407   Вызывает GridManager->RemoveGridData(GridId, bRebuildGrids)
```

<a id="sym-1160387"></a>

## UNavLocalGridManager::FindLocalNavigationGridPath

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 411 · function

```
bool UNavLocalGridManager::FindLocalNavigationGridPath(UObject * WorldContextObject,const FVector & Start,const FVector & End,TArray<FVector> & PathPoints)
```

AST · строки 411–420

```
413 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
414 Если (GridManager)
416   Возвращает GridManager->FindPath(Start, End, PathPoints)
419 Возвращает false
```

<a id="sym-1160388"></a>

## UNavLocalGridManager::SetLocalNavigationGridDensity

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 422 · function

```
bool UNavLocalGridManager::SetLocalNavigationGridDensity(UObject * WorldContextObject,float CellSize)
```

AST · строки 422–431

```
424 Объявляет — UNavLocalGridManager* GridManager = UNavLocalGridManager::GetCurrent(WorldContextObject);
425 Если (GridManager)
427   Возвращает GridManager->SetCellSize(CellSize)
430 Возвращает false
```

<a id="sym-1160389"></a>

## UNavLocalGridManager::GetCurrent

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 433 · function

```
UNavLocalGridManager * UNavLocalGridManager::GetCurrent(UWorld * World)
```

AST · строки 433–437

```
435 Объявляет — UAISystem* AISys = World ? UAISystem::GetCurrent(*World) : nullptr;
436 Возвращает AISys ? AISys->GetNavLocalGridManager() : nullptr
```

<a id="sym-1160390"></a>

## UNavLocalGridManager::GetCurrent

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 439 · function

```
UNavLocalGridManager * UNavLocalGridManager::GetCurrent(const UObject * WorldContextObject)
```

AST · строки 439–444

```
441 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
442 Объявляет — UAISystem* AISys = World ? UAISystem::GetCurrent(*World) : nullptr;
443 Возвращает AISys ? AISys->GetNavLocalGridManager() : nullptr
```

<a id="sym-1160391"></a>

## UNavLocalGridManager::GetWorld

Source/Runtime/AIModule/Private/Navigation/NavLocalGridManager.cpp, строка 447 · function

```
UWorld * UNavLocalGridManager::GetWorld() const
```

AST · строки 447–450

```
449 Возвращает GetOuter()->GetWorld()
```

<a id="sym-1160392"></a>

## UCrowdAgentInterface::UCrowdAgentInterface

Source/Runtime/AIModule/Private/Navigation/NavigationInterfaces.cpp, строка 6 · function

```
UCrowdAgentInterface::UCrowdAgentInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 6–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1160393"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogPathFollowing)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1160394"></a>

## UE::Navigation::Private::FindGoalLocation

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 35 · function

```
FVector UE::Navigation::Private::FindGoalLocation(const UPathFollowingComponent & Component,const AActor & GoalActor,const INavAgentInterface * GoalNavAgent,float & GoalRadius,float & GoalHalfHeight)
```

AST · строки 35–49

```
37 Если (GoalNavAgent)
39   Объявляет — const AActor* OwnerActor = Component.GetOwner();
40   Объявляет — FVector GoalOffset;
41   Вызывает GoalNavAgent->GetMoveGoalReachTest(OwnerActor, Component.GetMoveGoalLocationOffset(), GoalOffset, GoalRadius, GoalHalfHeight)
43   Возвращает FQuatRotationTranslationMatrix(GoalActor.GetActorQuat(), GoalNavAgent->GetNavAgentLocation()).TransformPosition(GoalOffset)
45 Иначе
47   Возвращает GoalActor.GetActorLocation()
```

<a id="sym-1160395"></a>

## FPathFollowingResult::FPathFollowingResult

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 52 · function

```
FPathFollowingResult::FPathFollowingResult(uint16 InFlags)
```

AST · строки 52–60

```
52 Инициализирует — : Flags(InFlags)
54 Записывает в Code значение HasFlag(FPathFollowingResultFlags::Success) && !HasFlag(FPathFollowingResultFlags::Blocked | FPathFollowingResultFlags::OffPath | FPathFollowingResultFlags::UserAbort) ? EPathFollowingResult::Success : HasFlag(FPathFollowingResultFlags::Blocked) && !HasFlag(FPathFollowingResultFlags::Success | FPathFollowingResultFlags::OffPath | FPathFollowingResultFlags::UserAbort) ? EPathFollowingResult::Blocked : HasFlag(FPathFollowingResultFlags::OffPath) && !HasFlag(FPathFollowingResultFlags::Success | FPathFollowingResultFlags::Blocked | FPathFollowingResultFlags::UserAbort) ? EPathFollowingResult::OffPath : HasFlag(FPathFollowingResultFlags::UserAbort) && !HasFlag(FPathFollowingResultFlags::Success | FPathFollowingResultFlags::Blocked | FPathFollowingResultFlags::OffPath) ? EPathFollowingResult::Aborted : EPathFollowingResult::Invalid
```

<a id="sym-1160396"></a>

## FPathFollowingResult::FPathFollowingResult

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 62 · function

```
FPathFollowingResult::FPathFollowingResult(EPathFollowingResult::Type ResultCode,uint16 ExtraFlags)
```

AST · строки 62–74

```
62 Инициализирует — : Code(ResultCode)
64 Объявляет — static uint16 CodeLookup[6] = { FPathFollowingResultFlags::Success, // EPathFollowingResult::Success FPathFollowingResultFlags::Blocked, // EPathFollowingResult::Blocked FPathFollowingResultFlags::OffPath, // EPathFollowingResult::OffPath FPathFollowingResultFlags::UserAbort, // EPathFollowingResult::Aborted 0, // EPathFollowingResult::Skipped_DEPRECATED 0, // EPathFollowingResult::Invalid };
73 Записывает в Flags значение CodeLookup[ResultCode] | ExtraFlags
```

<a id="sym-1160397"></a>

## FPathFollowingResult::ToString

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 76 · function

```
FString FPathFollowingResult::ToString() const
```

AST · строки 76–80

```
78 Объявляет — static UEnum* ResultEnum = StaticEnum<EPathFollowingResult::Type>();
79 Возвращает FString::Printf(TEXT("%s[%s]"), ResultEnum ? *ResultEnum->GetNameStringByValue(Code) : TEXT("??"), *FPathFollowingResultFlags::ToString(Flags))
```

<a id="sym-1160398"></a>

## FPathFollowingResultFlags::ToString

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 82 · function

```
FString FPathFollowingResultFlags::ToString(uint16 Value)
```

AST · строки 82–119

```
84 Объявляет — static FString FlagDesc[] = { GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, Success), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, Blocked), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, OffPath), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, UserAbort), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, OwnerFinished), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, InvalidPath), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, MovementStop), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, NewRequest), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, ForcedScript), GET_FUNCTION_NAME_STRING_CHECKED(FPathFollowingResultFlags, AlreadyAtGoal), };
97 Объявляет — FString CombinedDesc;
98 Цикл — for (int32 Idx = 0; Idx < FirstGameplayFlagShift; Idx++)
100   Если (Value & (1 << Idx))
102     Обновляет CombinedDesc операцией += с FlagDesc[Idx]
103     Обновляет CombinedDesc операцией += с TEXT(' ')
107 Записывает в Value значение Value >> FirstGameplayFlagShift
108 Цикл — for (int32 Idx = 0; Value; Idx++, Value /= 2)
110   Если (Value & 1)
112     Обновляет CombinedDesc операцией += с TEXT("Game")
113     Обновляет CombinedDesc операцией += с TTypeToString<int32>::ToString(Idx)
114     Обновляет CombinedDesc операцией += с TEXT(' ')
118 Возвращает CombinedDesc.LeftChop(1)
```

<a id="sym-1160399"></a>

## UPathFollowingComponent::UPathFollowingComponent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 127 · function

```
UPathFollowingComponent::UPathFollowingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 127–170

```
127 Инициализирует — : Super(ObjectInitializer)
129 Записывает в PrimaryComponentTick.bCanEverTick значение true
132 Записывает в bTickComponentOnlyWhenMoving значение StaticClass() == GetClass()
133 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение !bTickComponentOnlyWhenMoving
134 Записывает в bAutoActivate значение !bTickComponentOnlyWhenMoving
136 Записывает в MinAgentRadiusPct значение 1.1f
137 Записывает в MinAgentHalfHeightPct значение 1.05f
138 Записывает в BlockDetectionDistance значение 10.0f
139 Записывает в BlockDetectionInterval значение 0.5f
140 Записывает в BlockDetectionSampleCount значение 10
141 Записывает в WaitingTimeout значение 1.0f
142 Записывает в LastSampleTime значение 0.0f
143 Записывает в NextSampleIdx значение 0
144 Записывает в bUseBlockDetection значение true
145 Записывает в bLastMoveReachedGoal значение false
146 Записывает в bStopMovementOnFinish значение true
147 Записывает в bIsUsingMetaPath значение false
149 Записывает в MoveSegmentStartIndex значение 0
150 Записывает в MoveSegmentEndIndex значение 1
151 Записывает в MoveSegmentStartRef значение INVALID_NAVNODEREF
152 Записывает в MoveSegmentEndRef значение INVALID_NAVNODEREF
153 Записывает в bMoveSegmentIsUsingCustomLinkReachCondition значение false
155 Записывает в CachedBrakingDistance значение 100.0f
156 Записывает в CachedBrakingMaxSpeed значение 0.0f
157 Записывает в DecelerationSegmentIndex значение INDEX_NONE
159 Записывает в bReachTestIncludesAgentRadius значение true
160 Записывает в bReachTestIncludesGoalRadius значение true
161 Записывает в bMoveToGoalOnLastSegment значение true
162 Записывает в bMoveToGoalClampedToNavigation значение false
164 Записывает в Status значение EPathFollowingStatus::Idle
166 Записывает в CurrentMoveInput значение FVector::ZeroVector
167 Ветка препроцессора — #if !UE_BUILD_SHIPPING
168   Записывает в DEBUG_bMovingDirectlyToGoal значение false
```

<a id="sym-1160400"></a>

## UPathFollowingComponent::SetStatus

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 172 · function

```
void UPathFollowingComponent::SetStatus(const EPathFollowingStatus::Type InStatus)
```

AST · строки 172–193

```
174 Записывает в Status значение InStatus
176 Если (bTickComponentOnlyWhenMoving)
178   Если (Status == EPathFollowingStatus::Moving)
180     Если (!IsActive())
182       Вызывает Activate()
185   Иначе
187     Если (IsActive())
189       Вызывает Deactivate()
```

<a id="sym-1160401"></a>

## UPathFollowingComponent::LogPathHelper

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 195 · function

```
void UPathFollowingComponent::LogPathHelper(const AActor * LogOwner,FNavigationPath * InLogPath,const AActor * LogGoalActor)
```

AST · строки 195–221

```
197 Ветка препроцессора — #if ENABLE_VISUAL_LOG
198   Объявляет — FVisualLogger& Vlog = FVisualLogger::Get();
199   Если (Vlog.IsRecording() && InLogPath && InLogPath->IsValid() && InLogPath->GetPathPoints().Num())
202     Объявляет — const FVector PathEnd = *InLogPath->GetPathPointLocation(InLogPath->GetPathPoints().Num() - 1);
204     Если (FVisualLogEntry* Entry = FVisualLogger::GetEntryToWrite(LogOwner, LogPathFollowing))
206       Вызывает InLogPath->DescribeSelfToVisLog(Entry)
207       Если (LogGoalActor)
209         Объявляет — const FVector GoalLoc = LogGoalActor->GetActorLocation();
210         Если (FVector::DistSquared(GoalLoc, PathEnd) > 1.0f)
212           Вызывает UE_VLOG_LOCATION(LogOwner, LogPathFollowing, Verbose, GoalLoc, 30, FColor::Green, TEXT("GoalActor"))
213           Вызывает UE_VLOG_SEGMENT(LogOwner, LogPathFollowing, Verbose, GoalLoc, PathEnd, FColor::Green, TEXT_EMPTY)
218     Вызывает UE_VLOG_BOX(LogOwner, LogPathFollowing, Verbose, FBox(PathEnd - FVector(30.0f), PathEnd + FVector(30.0f)), FColor::Green, TEXT("PathEnd"))
```

<a id="sym-1160402"></a>

## UPathFollowingComponent::LogPathHelper

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 223 · function

```
void UPathFollowingComponent::LogPathHelper(const AActor * LogOwner,FNavPathSharedPtr InLogPath,const AActor * LogGoalActor)
```

AST · строки 223–231

```
225 Ветка препроцессора — #if ENABLE_VISUAL_LOG
226   Если (InLogPath.IsValid())
228     Вызывает LogPathHelper(LogOwner, InLogPath.Get(), LogGoalActor)
```

<a id="sym-1160403"></a>

## LogBlockHelper

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 233 · function

```
void LogBlockHelper(AActor * LogOwner,INavMovementInterface * NavMoveInterface,float RadiusPct,float HeightPct,const FVector & SegmentStart,const FVector & SegmentEnd)
```

AST · строки 233–254

```
235 Ветка препроцессора — #if ENABLE_VISUAL_LOG
236   Если (NavMoveInterface && LogOwner)
238     Объявляет — const FVector AgentLocation = NavMoveInterface->GetFeetLocation();
239     Объявляет — const FVector ToTarget = (SegmentEnd - AgentLocation);
240     Объявляет — const FVector::FReal SegmentDot = FVector::DotProduct(ToTarget.GetSafeNormal(), (SegmentEnd - SegmentStart).GetSafeNormal());
241     Вызывает UE_VLOG(LogOwner, LogPathFollowing, Verbose, TEXT("[agent to segment end] dot [segment dir]: %f"), SegmentDot)
243     Объявляет — float AgentRadius = 0.0f;
244     Объявляет — float AgentHalfHeight = 0.0f;
245     Вызывает NavMoveInterface->GetSimpleCollisionCylinder(AgentRadius, AgentHalfHeight)
247     Объявляет — const FVector::FReal Dist2D = ToTarget.Size2D();
248     Вызывает UE_VLOG(LogOwner, LogPathFollowing, Verbose, TEXT("dist 2d: %f (agent radius: %f [%f])"), Dist2D, AgentRadius, AgentRadius * (1 + RadiusPct))
250     Объявляет — const FVector::FReal ZDiff = FMath::Abs(ToTarget.Z);
251     Вызывает UE_VLOG(LogOwner, LogPathFollowing, Verbose, TEXT("Z diff: %f (agent halfZ: %f [%f])"), ZDiff, AgentHalfHeight, AgentHalfHeight * (1 + HeightPct))
```

<a id="sym-1160404"></a>

## GetPathDescHelper

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 256 · function

```
FString GetPathDescHelper(FNavPathSharedPtr Path)
```

AST · строки 256–261

```
258 Возвращает !Path.IsValid() ? TEXT("missing") : !Path->IsValid() ? TEXT("invalid") : FString::Printf(TEXT("%s:%d"), Path->IsPartial() ? TEXT("partial") : TEXT("complete"), Path->GetPathPoints().Num())
```

<a id="sym-1160405"></a>

## UPathFollowingComponent::OnPathEvent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 263 · function

```
void UPathFollowingComponent::OnPathEvent(FNavigationPath * InPath,ENavPathEvent::Type Event)
```

AST · строки 263–294

```
265 Объявляет — const static UEnum* NavPathEventEnum = StaticEnum<ENavPathEvent::Type>();
266 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("OnPathEvent: %s"), *NavPathEventEnum->GetNameStringByValue(Event))
268 Если (InPath && Path.Get() == InPath)
270   Выбор ветви — switch (Event)
272     Ветка ENavPathEvent::UpdatedDueToGoalMoved
273     Ветка ENavPathEvent::UpdatedDueToNavigationChanged
274     Ветка ENavPathEvent::MetaPathUpdate
276       Объявляет — const bool bIsPathAccepted = HandlePathUpdateEvent();
277       Если (!bIsPathAccepted)
279         Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT(">> updated path was not accepcted, aborting move"))
280         Вызывает OnPathFinished(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath)
282       Иначе
282         Если (InPath->IsPartial() && InPath->GetGoalActor())
284           Объявляет — float IgnoreGoalRadius, IgnoreGoalHalfHeight;
285           Записывает в OriginalMoveRequestGoalLocation значение UE::Navigation::Private::FindGoalLocation(*this, *InPath->GetGoalActor(), InPath->GetGoalActorAsNavAgent(), IgnoreGoalRadius, IgnoreGoalHalfHeight)
288       Выходит из ближайшего цикла или switch — break;
290     Ветка default
291       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160406"></a>

## UPathFollowingComponent::HandlePathUpdateEvent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 296 · function

```
bool UPathFollowingComponent::HandlePathUpdateEvent()
```

AST · строки 296–339

```
298 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("HandlePathUpdateEvent Path(%s) Status(%s)"), *GetPathDescHelper(Path), *GetStatusDesc())
299 Вызывает LogPathHelper(GetOwner(), Path, DestinationActor.Get())
301 Если (Status == EPathFollowingStatus::Waiting && Path.IsValid() && !Path->IsValid())
303   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Error, TEXT("Received unusable path in Waiting state! (ready:%d upToDate:%d pathPoints:%d)"), Path->IsReady() ? 1 : 0, Path->IsUpToDate() ? 1 : 0, Path->GetPathPoints().Num())
309 Если (Status == EPathFollowingStatus::Idle || !Path.IsValid() || !Path->IsValid())
311   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT(">> invalid request"))
312   Возвращает false
315 Объявляет — const AActor* PathGoalActor = Path->GetGoalActor();
316 Если (PathGoalActor)
318   Объявляет — float IgnoreGoalRadius, IgnoreGoalHalfHeight;
319   Записывает в OriginalMoveRequestGoalLocation значение UE::Navigation::Private::FindGoalLocation(*this, *PathGoalActor, Path->GetGoalActorAsNavAgent(), IgnoreGoalRadius, IgnoreGoalHalfHeight)
321 Если (FAISystem::IsValidLocation(OriginalMoveRequestGoalLocation))
323   Записывает в PreciseAcceptanceRadiusCheckStartNodeIndex значение FindPreciseAcceptanceRadiusTestsStartNodeIndex(*Path, OriginalMoveRequestGoalLocation)
326 Вызывает OnPathUpdated()
327 Вызывает GetWorld()->GetTimerManager().ClearTimer(WaitingForPathTimer)
328 Вызывает UpdateDecelerationData()
330 Если (Status == EPathFollowingStatus::Waiting || Status == EPathFollowingStatus::Moving)
332   Вызывает SetStatus(EPathFollowingStatus::Moving)
334   Объявляет — const int32 CurrentSegment = DetermineStartingPathPoint(Path.Get());
335   Вызывает SetMoveSegment(CurrentSegment)
338 Возвращает true
```

<a id="sym-1160407"></a>

## UPathFollowingComponent::SetAcceptanceRadius

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 341 · function

```
void UPathFollowingComponent::SetAcceptanceRadius(const float InAcceptanceRadius)
```

AST · строки 341–349

```
343 Записывает в AcceptanceRadius значение InAcceptanceRadius
344 Если (Path.IsValid() && Path->IsValid() && FAISystem::IsValidLocation(OriginalMoveRequestGoalLocation))
347   Записывает в PreciseAcceptanceRadiusCheckStartNodeIndex значение FindPreciseAcceptanceRadiusTestsStartNodeIndex(*Path, OriginalMoveRequestGoalLocation)
```

<a id="sym-1160408"></a>

## UPathFollowingComponent::RequestMove

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 351 · function

```
FAIRequestID UPathFollowingComponent::RequestMove(const FAIMoveRequest & RequestData,FNavPathSharedPtr InPath)
```

AST · строки 351–467

```
353 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("RequestMove: Path(%s) %s"), *GetPathDescHelper(InPath), *RequestData.ToString())
354 Вызывает LogPathHelper(GetOwner(), InPath, RequestData.GetGoalActor())
356 Если (ResourceLock.IsLocked())
358   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Rejecting move request due to resource lock by %s"), *ResourceLock.GetLockPriorityName())
359   Возвращает FAIRequestID::InvalidRequest
362 Объявляет — const float UseAcceptanceRadius = (RequestData.GetAcceptanceRadius() == UPathFollowingComponent::DefaultAcceptanceRadius) ? MyDefaultAcceptanceRadius : RequestData.GetAcceptanceRadius();
363 Если (!InPath.IsValid() || UseAcceptanceRadius < 0.0f)
365   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("RequestMove: invalid request"))
366   Возвращает FAIRequestID::InvalidRequest
370 Если (!UpdateMovementComponent())
372   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Warning, TEXT("RequestMove: missing movement component"))
373   Возвращает FAIRequestID::InvalidRequest
376 Объявляет — FAIRequestID MoveId = CurrentRequestId;
379 Если (Status == EPathFollowingStatus::Paused && Path.IsValid() && InPath.Get() == Path.Get() && DestinationActor == RequestData.GetGoalActor())
381   Вызывает ResumeMove()
383 Иначе
385   Если (Status != EPathFollowingStatus::Idle)
388     Записывает в bStopMovementOnFinish значение false
389     Вызывает OnPathFinished(EPathFollowingResult::Aborted, FPathFollowingResultFlags::NewRequest)
394   Записывает в bStopMovementOnFinish значение true
396   Вызывает Reset()
397   Вызывает StoreRequestId()
400   Записывает в MoveId значение CurrentRequestId
403   Записывает в Path значение InPath
404   Вызывает Path->AddObserver(FNavigationPath::FPathObserverDelegate::FDelegate::CreateUObject(this, &UPathFollowingComponent::OnPathEvent))
405   Если (NavMovementInterface.IsValid() && NavMovementInterface->GetOwnerAsObject())
407     Если (AActor* OwnerAsActor = Cast<AActor>(NavMovementInterface->GetOwnerAsObject()))
409       Вызывает Path->SetSourceActor(*(OwnerAsActor))
413   Записывает в OriginalMoveRequestGoalLocation значение RequestData.GetGoalActor() ? RequestData.GetGoalActor()->GetActorLocation() : RequestData.GetGoalLocation()
416   Объявляет — FMetaNavMeshPath* MetaNavPath = Path->CastPath<FMetaNavMeshPath>();
417   Если (MetaNavPath)
419     Записывает в bIsUsingMetaPath значение true
421     Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FAISystem::InvalidLocation;
422     Вызывает MetaNavPath->Initialize(CurrentLocation)
425   Записывает в NavigationFilter значение ExtractNavigationFilter(RequestData, Path)
427   Записывает в PathTimeWhenPaused значение 0.
428   Вызывает OnPathUpdated()
432   Если (CurrentRequestId == MoveId)
434     Записывает в AcceptanceRadius значение UseAcceptanceRadius
435     Записывает в bReachTestIncludesAgentRadius значение RequestData.IsReachTestIncludingAgentRadius()
436     Записывает в bReachTestIncludesGoalRadius значение RequestData.IsReachTestIncludingGoalRadius()
437     Записывает в GameData значение RequestData.GetUserData()
438     Вызывает SetDestinationActor(RequestData.GetGoalActor())
439     Вызывает SetAcceptanceRadius(UseAcceptanceRadius)
440     Вызывает UpdateDecelerationData()
442     Ветка препроцессора — #if ENABLE_VISUAL_LOG
443       Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector;
444       Объявляет — const FVector DestLocation = InPath->GetDestinationLocation();
445       Объявляет — const FVector ToDest = DestLocation - CurrentLocation;
446       Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("RequestMove: accepted, ID(%u) dist2D(%.0f) distZ(%.0f)"), MoveId.GetID(), ToDest.Size2D(), FMath::Abs(ToDest.Z))
450     Если (!bIsUsingMetaPath && Path.IsValid() && Path->IsValid())
452       Вызывает SetStatus(EPathFollowingStatus::Moving)
455       Объявляет — const uint32 CurrentSegment = DetermineStartingPathPoint(InPath.Get());
456       Вызывает SetMoveSegment(CurrentSegment)
458     Иначе
460       Вызывает SetStatus(EPathFollowingStatus::Waiting)
461       Вызывает GetWorld()->GetTimerManager().SetTimer(WaitingForPathTimer, this, &UPathFollowingComponent::OnWaitingPathTimeout, WaitingTimeout)
466 Возвращает MoveId
```

<a id="sym-1160409"></a>

## UPathFollowingComponent::AbortMove

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 469 · function

```
void UPathFollowingComponent::AbortMove(const UObject & Instigator,FPathFollowingResultFlags::Type AbortFlags,FAIRequestID RequestID,EPathFollowingVelocityMode VelocityMode)
```

AST · строки 469–478

```
471 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("AbortMove: RequestID(%u) Instigator(%s)"), RequestID.GetID(), *Instigator.GetName())
473 Если ((Status != EPathFollowingStatus::Idle) && RequestID.IsEquivalent(GetCurrentRequestId()))
475   Записывает в bStopMovementOnFinish значение (VelocityMode == EPathFollowingVelocityMode::Reset)
476   Вызывает OnPathFinished(FPathFollowingResult(EPathFollowingResult::Aborted, AbortFlags & FPathFollowingResultFlags::UserAbortFlagMask))
```

<a id="sym-1160410"></a>

## UPathFollowingComponent::RequestMoveWithImmediateFinish

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 480 · function

```
FAIRequestID UPathFollowingComponent::RequestMoveWithImmediateFinish(EPathFollowingResult::Type Result,EPathFollowingVelocityMode VelocityMode)
```

AST · строки 480–493

```
483 Записывает в bStopMovementOnFinish значение (VelocityMode == EPathFollowingVelocityMode::Reset)
485 Если (Status != EPathFollowingStatus::Idle)
487   Вызывает OnPathFinished(EPathFollowingResult::Aborted, FPathFollowingResultFlags::NewRequest)
489 Вызывает StoreRequestId()
490 Объявляет — const FAIRequestID MoveId = CurrentRequestId;
491 Вызывает OnPathFinished(Result, FPathFollowingResultFlags::None)
492 Возвращает MoveId
```

<a id="sym-1160411"></a>

## UPathFollowingComponent::PauseMove

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 495 · function

```
void UPathFollowingComponent::PauseMove(FAIRequestID RequestID,EPathFollowingVelocityMode VelocityMode)
```

AST · строки 495–516

```
497 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("PauseMove: RequestID(%u)"), RequestID.GetID())
498 Если (Status == EPathFollowingStatus::Paused)
500   Завершает вызов без значения
503 Если (RequestID.IsEquivalent(GetCurrentRequestId()))
505   Если ((VelocityMode == EPathFollowingVelocityMode::Reset) && NavMovementInterface.IsValid() && HasMovementAuthority())
507     Вызывает NavMovementInterface->StopMovementKeepPathing()
510   Записывает в LocationWhenPaused значение NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector
511   Записывает в PathTimeWhenPaused значение Path.IsValid() ? Path->GetTimeStamp() : 0.
512   Записывает в Status значение EPathFollowingStatus::Paused
514   Вызывает UpdateMoveFocus()
```

<a id="sym-1160412"></a>

## UPathFollowingComponent::ResumeMove

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 518 · function

```
void UPathFollowingComponent::ResumeMove(FAIRequestID RequestID)
```

AST · строки 518–556

```
520 Если (RequestID.IsEquivalent(CurrentRequestId) && RequestID.IsValid())
522   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("ResumeMove: RequestID(%u)"), RequestID.GetID())
524   Объявляет — const bool bMovedDuringPause = ShouldCheckPathOnResume();
525   Объявляет — const bool bIsOnPath = IsOnPath();
526   Если (bIsOnPath)
528     Вызывает SetStatus(EPathFollowingStatus::Moving)
530     Объявляет — const bool bWasPathUpdatedRecently = Path.IsValid() ? (Path->GetTimeStamp() > PathTimeWhenPaused) : false;
531     Если (bMovedDuringPause || bWasPathUpdatedRecently)
533       Объявляет — const int32 CurrentSegment = DetermineStartingPathPoint(Path.Get());
534       Вызывает SetMoveSegment(CurrentSegment)
536     Иначе
538       Вызывает UpdateMoveFocus()
541   Иначе
541     Если (Path.IsValid() && Path->IsValid() && Path->GetNavigationDataUsed() == NULL)
544       Вызывает SetStatus(EPathFollowingStatus::Moving)
545       Вызывает UpdateMoveFocus()
547     Иначе
549       Вызывает OnPathFinished(EPathFollowingResult::OffPath, FPathFollowingResultFlags::None)
552 Иначе
554   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("ResumeMove: RequestID(%u) is neither \'AnyRequest\' not CurrentRequestId(%u). Ignoring."), RequestID.GetID(), CurrentRequestId.GetID())
```

<a id="sym-1160413"></a>

## UPathFollowingComponent::ShouldCheckPathOnResume

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 558 · function

```
bool UPathFollowingComponent::ShouldCheckPathOnResume() const
```

AST · строки 558–576

```
560 Объявляет — bool bCheckPath = true;
561 Если (NavMovementInterface != nullptr)
563   Объявляет — float AgentRadius = 0.0f, AgentHalfHeight = 0.0f;
564   Вызывает NavMovementInterface->GetSimpleCollisionCylinder(AgentRadius, AgentHalfHeight)
566   Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
567   Объявляет — const FVector::FReal DeltaMove2DSq = (CurrentLocation - LocationWhenPaused).SizeSquared2D();
568   Объявляет — const FVector::FReal DeltaZ = FMath::Abs(CurrentLocation.Z - LocationWhenPaused.Z);
569   Если (DeltaMove2DSq < FMath::Square(AgentRadius) && DeltaZ < (AgentHalfHeight * 0.5))
571     Записывает в bCheckPath значение false
575 Возвращает bCheckPath
```

<a id="sym-1160414"></a>

## UPathFollowingComponent::OnPathFinished

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 578 · function

```
void UPathFollowingComponent::OnPathFinished(const FPathFollowingResult & Result)
```

AST · строки 578–621

```
580 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("OnPathFinished: %s"), *Result.ToString())
582 Объявляет — INavLinkCustomInterface* CustomNavLink = Cast<INavLinkCustomInterface>(CurrentCustomLinkOb.Get());
583 Если (CustomNavLink)
585   Вызывает CustomNavLink->OnLinkMoveFinished(this)
586   Вызывает CurrentCustomLinkOb.Reset()
590 Если (bIsUsingMetaPath && Result.IsSuccess() && NavMovementInterface.IsValid())
592   Объявляет — FMetaNavMeshPath* MetaNavPath = Path->CastPath<FMetaNavMeshPath>();
593   Объявляет — const bool bNeedPathUpdate = MetaNavPath && MetaNavPath->ConditionalMoveToNextSection(NavMovementInterface->GetFeetLocation(), EMetaPathUpdateReason::PathFinished);
594   Если (bNeedPathUpdate)
597     Завершает вызов без значения
602 Записывает в bLastMoveReachedGoal значение Result.IsSuccess() && !HasPartialPath()
605 Объявляет — const FAIRequestID FinishedMoveId = CurrentRequestId;
607 Вызывает Reset()
608 Вызывает UpdateMoveFocus()
610 Если (ShouldStopMovementOnPathFinished())
612   Вызывает NavMovementInterface->StopMovementKeepPathing()
616 Вызывает OnRequestFinished.Broadcast(FinishedMoveId, Result)
618 Объявляет — FAIMessage Msg(UBrainComponent::AIMessage_MoveFinished, this, FinishedMoveId, Result.IsSuccess());
619 Вызывает Msg.SetFlag(Result.Flags & 0xff)
620 Вызывает FAIMessage::Send(Cast<AController>(GetOwner()), Msg)
```

<a id="sym-1160415"></a>

## UPathFollowingComponent::ShouldStopMovementOnPathFinished

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 623 · function

```
bool UPathFollowingComponent::ShouldStopMovementOnPathFinished() const
```

AST · строки 623–626

```
625 Возвращает bStopMovementOnFinish && NavMovementInterface.IsValid() && HasMovementAuthority() && !NavMovementInterface->UseAccelerationForPathFollowing()
```

<a id="sym-1160416"></a>

## UPathFollowingComponent::OnSegmentFinished

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 628 · function

```
void UPathFollowingComponent::OnSegmentFinished()
```

AST · строки 628–631

```
630 Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Verbose, TEXT("OnSegmentFinished"))
```

<a id="sym-1160417"></a>

## UPathFollowingComponent::OnPathUpdated

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 633 · function

```
void UPathFollowingComponent::OnPathUpdated()
```

AST · строки 633–635

```
634 Пустое тело функции.
```

<a id="sym-1160418"></a>

## UPathFollowingComponent::SetMovementComponent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 637 · function

```
void UPathFollowingComponent::SetMovementComponent(UNavMovementComponent * MoveComp)
```

AST · строки 637–640

```
639 Вызывает SetNavMovementInterface(Cast<INavMovementInterface>(MoveComp))
```

<a id="sym-1160419"></a>

## UPathFollowingComponent::Initialize

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 642 · function

```
void UPathFollowingComponent::Initialize()
```

AST · строки 642–646

```
644 Вызывает UpdateCachedComponents()
645 Вызывает LocationSamples.Reserve(BlockDetectionSampleCount)
```

<a id="sym-1160420"></a>

## UPathFollowingComponent::Cleanup

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 648 · function

```
void UPathFollowingComponent::Cleanup()
```

AST · строки 648–652

```
650 Вызывает SetNavMovementInterface(nullptr)
651 Вызывает Reset()
```

<a id="sym-1160421"></a>

## UPathFollowingComponent::UpdateCachedComponents

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 654 · function

```
void UPathFollowingComponent::UpdateCachedComponents()
```

Передаёт управление UpdateMovementComponent с аргументами /*bForce=*/true. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает UpdateMovementComponent(/*bForce=*/true)
```

<a id="sym-1160422"></a>

## UPathFollowingComponent::OnNewPawn

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 659 · function

```
void UPathFollowingComponent::OnNewPawn(APawn * NewPawn)
```

Передаёт управление UpdateCachedComponents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает UpdateCachedComponents()
```

<a id="sym-1160423"></a>

## UPathFollowingComponent::OnRegister

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 664 · function

```
void UPathFollowingComponent::OnRegister()
```

AST · строки 664–673

```
666 Вызывает Super::OnRegister()
667 Объявляет — AController* ControllerOwner = Cast<AController>(GetOwner());
669 Если (ControllerOwner)
671   Вызывает ControllerOwner->GetOnNewPawnNotifier().AddUObject(this, &UPathFollowingComponent::OnNewPawn)
```

<a id="sym-1160424"></a>

## UPathFollowingComponent::TickComponent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 675 · function

```
void UPathFollowingComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 675–690

```
677 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
679 Если (Status == EPathFollowingStatus::Moving)
682   Вызывает UpdatePathSegment()
685 Если (Status == EPathFollowingStatus::Moving)
688   Вызывает FollowPathSegment(DeltaTime)
```

<a id="sym-1160425"></a>

## UPathFollowingComponent::SetNavMovementInterface

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 692 · function

```
void UPathFollowingComponent::SetNavMovementInterface(INavMovementInterface * NavMoveInterface)
```

AST · строки 692–726

```
694 Если (!NavMoveInterface && NavMovementInterface.IsValid() && NavMovementInterface->GetPathFollowingAgent() == this)
696   Вызывает NavMovementInterface->SetPathFollowingAgent(nullptr)
699 Записывает в NavMovementInterface значение NavMoveInterface
700 Записывает в MyNavData значение nullptr
702 Если (NavMovementInterface.IsValid())
704   Объявляет — const FNavAgentProperties& NavAgentProps = NavMovementInterface->GetNavAgentPropertiesRef();
705   Записывает в MyDefaultAcceptanceRadius значение NavAgentProps.AgentRadius * 0.1f
706   Вызывает NavMovementInterface->SetPathFollowingAgent(Cast<IPathFollowingAgentInterface>(this))
708   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
710   Если (NavSys)
712     Записывает в MyNavData значение NavSys->GetNavDataForProps(NavAgentProps, NavMovementInterface->GetLocation())
713     Если (MyNavData == nullptr)
715       Если (NavSys->IsInitialized() == false)
717         Вызывает NavSys->OnNavigationInitDone.AddUObject(this, &UPathFollowingComponent::OnNavigationInitDone)
719       Иначе
721         Вызывает NavSys->OnNavDataRegisteredEvent.AddUniqueDynamic(this, &UPathFollowingComponent::OnNavDataRegistered)
```

<a id="sym-1160426"></a>

## UPathFollowingComponent::OnNavigationInitDone

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 728 · function

```
void UPathFollowingComponent::OnNavigationInitDone()
```

AST · строки 728–739

```
730 Объявляет — UWorld* MyWorld = GetWorld();
731 Если (NavMovementInterface.IsValid() && MyWorld)
733   Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(MyWorld);
734   Вызывает check(NavSys)
735   Объявляет — const FNavAgentProperties& NavAgentProps = NavMovementInterface->GetNavAgentPropertiesRef();
736   Записывает в MyNavData значение NavSys->GetNavDataForProps(NavAgentProps, NavMovementInterface->GetLocation())
737   Вызывает NavSys->OnNavigationInitDone.RemoveAll(this)
```

<a id="sym-1160427"></a>

## UPathFollowingComponent::OnNavDataRegistered

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 741 · function

```
void UPathFollowingComponent::OnNavDataRegistered(ANavigationData * NavData)
```

AST · строки 741–755

```
743 Если (NavData && NavMovementInterface.IsValid())
745   Объявляет — const FNavAgentProperties& NavAgentProps = NavMovementInterface->GetNavAgentPropertiesRef();
746   Если (NavData->DoesSupportAgent(NavAgentProps))
748     Записывает в MyNavData значение NavData
749     Объявляет — UWorld* MyWorld = GetWorld();
750     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(MyWorld);
751     Вызывает check(NavSys)
752     Вызывает NavSys->OnNavDataRegisteredEvent.RemoveAll(this)
```

<a id="sym-1160428"></a>

## UPathFollowingComponent::GetMoveFocus

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 757 · function

```
FVector UPathFollowingComponent::GetMoveFocus(bool bAllowStrafe) const
```

AST · строки 757–771

```
759 Объявляет — FVector MoveFocus = FVector::ZeroVector;
760 Если (bAllowStrafe && DestinationActor.IsValid())
762   Записывает в MoveFocus значение DestinationActor->GetActorLocation()
764 Иначе
766   Объявляет — const FVector CurrentMoveDirection = GetCurrentDirection();
767   Записывает в MoveFocus значение *CurrentDestination + (CurrentMoveDirection * FAIConfig::Navigation::FocalPointDistance)
770 Возвращает MoveFocus
```

<a id="sym-1160429"></a>

## UPathFollowingComponent::ExtractNavigationFilter

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 773 · function

```
FSharedConstNavQueryFilter UPathFollowingComponent::ExtractNavigationFilter(const FAIMoveRequest & RequestData,FNavPathSharedPtr InPath) const
```

AST · строки 773–799

```
775 Если (InPath.IsValid() && !InPath->CastPath<FAbstractNavigationPath>() && InPath->GetFilter() != nullptr)
777   Возвращает InPath->GetFilter()
780 Если (MyNavData)
782   Если (RequestData.GetNavigationFilter() != nullptr)
784     Возвращает UNavigationQueryFilter::GetQueryFilter(*MyNavData, GetOwner(), RequestData.GetNavigationFilter())
787   Если (const AAIController* AIOwner = Cast<AAIController>(GetOwner()))
789     Если (AIOwner->GetDefaultNavigationFilterClass() != nullptr)
791       Возвращает UNavigationQueryFilter::GetQueryFilter(*MyNavData, AIOwner->GetDefaultNavigationFilterClass())
795   Возвращает MyNavData->GetDefaultQueryFilter()
798 Возвращает FSharedConstNavQueryFilter()
```

<a id="sym-1160430"></a>

## UPathFollowingComponent::Reset

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 801 · function

```
void UPathFollowingComponent::Reset()
```

AST · строки 801–834

```
803 Записывает в MoveSegmentStartIndex значение 0
804 Записывает в MoveSegmentStartRef значение INVALID_NAVNODEREF
805 Записывает в MoveSegmentEndRef значение INVALID_NAVNODEREF
806 Записывает в DecelerationSegmentIndex значение INDEX_NONE
807 Вызывает ResetMoveSegmentCustomLinkCache()
809 Вызывает LocationSamples.Reset()
810 Записывает в LastSampleTime значение 0.0f
811 Записывает в NextSampleIdx значение 0
813 Вызывает Path.Reset()
814 Вызывает GameData.Reset()
815 Вызывает DestinationActor.Reset()
816 Вызывает CurrentDestination.Clear()
817 Записывает в AcceptanceRadius значение MyDefaultAcceptanceRadius
818 Записывает в bReachTestIncludesAgentRadius значение true
819 Записывает в bReachTestIncludesGoalRadius значение true
820 Записывает в bCollidedWithGoal значение false
821 Записывает в bIsUsingMetaPath значение false
822 Записывает в bWalkingNavLinkStart значение false
823 Записывает в PreciseAcceptanceRadiusCheckStartNodeIndex значение INDEX_NONE
824 Записывает в OriginalMoveRequestGoalLocation значение FAISystem::InvalidLocation
826 Записывает в CurrentRequestId значение FAIRequestID::InvalidRequest
827 Вызывает SetStatus(EPathFollowingStatus::Idle)
829 Если (WaitingForPathTimer.IsValid())
831   Вызывает GetWorld()->GetTimerManager().ClearTimer(WaitingForPathTimer)
832   Вызывает WaitingForPathTimer.Invalidate()
```

<a id="sym-1160431"></a>

## UPathFollowingComponent::DetermineStartingPathPoint

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 836 · function

```
int32 UPathFollowingComponent::DetermineStartingPathPoint(const FNavigationPath * ConsideredPath) const
```

AST · строки 836–886

```
838 Объявляет — int32 PickedPathPoint = INDEX_NONE;
840 Если (ConsideredPath && ConsideredPath->IsValid())
844   Если (MoveSegmentStartRef != INVALID_NAVNODEREF && MoveSegmentEndRef != INVALID_NAVNODEREF && ConsideredPath->GetNavigationDataUsed() != NULL)
849     Цикл — for (int32 PathPoint = 0; PathPoint < ConsideredPath->GetPathPoints().Num() - 1; ++PathPoint)
851       Если (ConsideredPath->GetPathPoints()[PathPoint].NodeRef == MoveSegmentStartRef && ConsideredPath->GetPathPoints()[PathPoint + 1].NodeRef == MoveSegmentEndRef)
854         Записывает в PickedPathPoint значение PathPoint
855         Выходит из ближайшего цикла или switch — break;
860   Если (NavMovementInterface.IsValid() && PickedPathPoint == INDEX_NONE)
862     Если (ConsideredPath->GetPathPoints().Num() > 2)
865       Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
866       Объявляет — const FVector PathPt0 = *ConsideredPath->GetPathPointLocation(0);
867       Объявляет — const FVector PathPt1 = *ConsideredPath->GetPathPointLocation(1);
870       Объявляет — const FVector::FReal SqDistToFirstPoint = (CurrentLocation - PathPt0).SizeSquared2D();
871       Объявляет — const FVector::FReal SqDistToSecondPoint = (CurrentLocation - PathPt1).SizeSquared2D();
873       Записывает в PickedPathPoint значение FMath::IsNearlyEqual(SqDistToFirstPoint, SqDistToSecondPoint) ? ((FMath::Abs(CurrentLocation.Z - PathPt0.Z) < FMath::Abs(CurrentLocation.Z - PathPt1.Z)) ? 0 : 1) : ((SqDistToFirstPoint < SqDistToSecondPoint) ? 0 : 1)
877     Иначе
880       Записывает в PickedPathPoint значение 0
885 Возвращает PickedPathPoint
```

<a id="sym-1160432"></a>

## UPathFollowingComponent::SetDestinationActor

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 888 · function

```
void UPathFollowingComponent::SetDestinationActor(const AActor * InDestinationActor)
```

AST · строки 888–895

```
890 Записывает в DestinationActor значение MakeWeakObjectPtr(const_cast<AActor*>(InDestinationActor))
891 Записывает в DestinationAgent значение Cast<const INavAgentInterface>(InDestinationActor)
893 Объявляет — const AActor* OwnerActor = GetOwner();
894 Записывает в MoveOffset значение DestinationAgent ? DestinationAgent->GetMoveGoalOffset(OwnerActor) : FVector::ZeroVector
```

<a id="sym-1160433"></a>

## UPathFollowingComponent::SetMoveSegment

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 897 · function

```
void UPathFollowingComponent::SetMoveSegment(int32 SegmentStartIndex)
```

AST с фрагментами · строки 897–970

```
899 Объявляет — SHIPPING_STATIC const float PathPointAcceptanceRadius = GET_AI_CONFIG_VAR(PathfollowingRegularPathPointAcceptanceRadius);
900 Объявляет — SHIPPING_STATIC const float NavLinkAcceptanceRadius = GET_AI_CONFIG_VAR(PathfollowingNavLinkAcceptanceRadius);
902 Объявляет — int32 EndSegmentIndex = SegmentStartIndex + 1;
903 Объявляет — const FNavigationPath* PathInstance = Path.Get();
904 Если (PathInstance != nullptr && PathInstance->GetPathPoints().IsValidIndex(SegmentStartIndex) && PathInstance->GetPathPoints().IsValidIndex(EndSegmentIndex))
906   Записывает в EndSegmentIndex значение DetermineCurrentTargetPathPoint(SegmentStartIndex)
908   Записывает в MoveSegmentStartIndex значение SegmentStartIndex
909   Записывает в MoveSegmentEndIndex значение EndSegmentIndex
910   Объявляет — const FNavPathPoint& PathPt0 = PathInstance->GetPathPoints()[MoveSegmentStartIndex];
911   Объявляет — const FNavPathPoint& PathPt1 = PathInstance->GetPathPoints()[MoveSegmentEndIndex];
913   Записывает в MoveSegmentStartRef значение PathPt0.NodeRef
914   Записывает в MoveSegmentEndRef значение PathPt1.NodeRef
916   Записывает в CurrentDestination значение PathInstance->GetPathPointLocation(MoveSegmentEndIndex)
917   Объявляет — const FVector SegmentStart = *PathInstance->GetPathPointLocation(MoveSegmentStartIndex);
918   Объявляет — FVector SegmentEnd = *CurrentDestination;
921   Если (SegmentStart.Equals(SegmentEnd) && PathInstance->GetPathPoints().IsValidIndex(MoveSegmentEndIndex + 1))
923     Операция — MoveSegmentEndIndex++
925     Записывает в CurrentDestination значение PathInstance->GetPathPointLocation(MoveSegmentEndIndex)
926     Записывает в SegmentEnd значение *CurrentDestination
930   Если (PathPt1.CustomNavLinkId != FNavLinkId::Invalid)
932     Объявляет — const UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
933     Если (const INavLinkCustomInterface* MoveSegmentCustomLink = NavSys->GetCustomLink(PathPt1.CustomNavLinkId))
936       Записывает в MoveSegmentCustomLinkOb значение Cast<const UObject>(MoveSegmentCustomLink)
937       Записывает в bMoveSegmentIsUsingCustomLinkReachCondition значение MoveSegmentCustomLink->IsLinkUsingCustomReachCondition(this)
939     Иначе
941       Вызывает ResetMoveSegmentCustomLinkCache()
944   Иначе
946     Вызывает ResetMoveSegmentCustomLinkCache()
949   Записывает в CurrentAcceptanceRadius значение (PathInstance->GetPathPoints().Num() == (MoveSegmentEndIndex + 1)) ? GetFinalAcceptanceRadius(*PathInstance, OriginalMoveRequestGoalLocation) // pick appropriate value base on whether we're going to nav link or not : (FNavMeshNodeFlags(PathPt1.Flags).IsNavLink() == false ? PathPointAcceptanceRadius : NavLinkAcceptanceRadius)
954   Записывает в MoveSegmentDirection значение (SegmentEnd - SegmentStart).GetSafeNormal()
956   Записывает в bWalkingNavLinkStart значение FNavMeshNodeFlags(PathPt0.Flags).IsNavLink()
959   Если (PathPt0.CustomNavLinkId != FNavLinkId::Invalid)
961     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
962     Объявляет — INavLinkCustomInterface* CustomNavLink = NavSys->GetCustomLink(PathPt0.CustomNavLinkId);
963     Вызывает StartUsingCustomLink(CustomNavLink, SegmentEnd)
967   Вызывает UpdateMoveFocus()
968   Вызывает UpdateDecelerationData()
```

<a id="sym-1160434"></a>

## UPathFollowingComponent::DetermineCurrentTargetPathPoint

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 972 · function

```
int32 UPathFollowingComponent::DetermineCurrentTargetPathPoint(int32 StartIndex)
```

AST · строки 972–975

```
974 Возвращает StartIndex + 1
```

<a id="sym-1160435"></a>

## UPathFollowingComponent::UpdatePathSegment

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 977 · function

```
void UPathFollowingComponent::UpdatePathSegment()
```

AST · строки 977–1114

```
979 Ветка препроцессора — #if !UE_BUILD_SHIPPING
980   Записывает в DEBUG_bMovingDirectlyToGoal значение false
983 Если ((Path.IsValid() == false) || !NavMovementInterface.IsValid())
985   Вызывает UE_CVLOG(Path.IsValid() == false, this, LogPathFollowing, Log, TEXT("Aborting move due to not having a valid path object"))
986   Вызывает OnPathFinished(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath)
987   Завершает вызов без значения
990 Вызывает checkf(NavMovementInterface.IsValid() , TEXT("Temporary comment: if you hit this, check other threads to see what could stump the NavMovementInterface."))
991 Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
992 Объявляет — const bool bCanUpdateState = HasMovementAuthority();
994 Если (!Path->IsValid())
996   Если (!Path->IsWaitingForRepath())
998     Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Aborting move due to path being invalid and not waiting for repath"))
999     Вызывает OnPathFinished(EPathFollowingResult::Aborted, FPathFollowingResultFlags::InvalidPath)
1000     Завершает вызов без значения
1002   Иначе
1002     Если (HasStartedNavLinkMove() && bCanUpdateState && Status == EPathFollowingStatus::Moving)
1005       Если (HasReachedCurrentTarget(CurrentLocation))
1007         Вызывает OnSegmentFinished()
1008         Вызывает SetNextMoveSegment()
1011     Иначе
1015       Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Updating path points in invalid & pending path!"))
1019 Объявляет — FMetaNavMeshPath* MetaNavPath = bIsUsingMetaPath ? Path->CastPath<FMetaNavMeshPath>() : nullptr;
1024 Объявляет — const FAIRequestID MoveRequestId = GetCurrentRequestId();
1027 Если (bCanUpdateState && Status == EPathFollowingStatus::Moving)
1029   Объявляет — const int32 LastSegmentEndIndex = Path->GetPathPoints().Num() - 1;
1030   Объявляет — const bool bFollowingLastSegment = (MoveSegmentEndIndex >= LastSegmentEndIndex);
1031   Объявляет — const bool bLastPathChunk = (MetaNavPath == nullptr || MetaNavPath->IsLastSection());
1033   Если (bCollidedWithGoal)
1036     Вызывает OnSegmentFinished()
1037     Вызывает OnPathFinished(EPathFollowingResult::Success, FPathFollowingResultFlags::None)
1039   Иначе
1039     Если (MoveSegmentEndIndex > PreciseAcceptanceRadiusCheckStartNodeIndex && HasReachedDestination(CurrentLocation))
1041       Вызывает OnSegmentFinished()
1042       Вызывает OnPathFinished(EPathFollowingResult::Success, FPathFollowingResultFlags::None)
1044     Иначе
1044       Если (bFollowingLastSegment && bMoveToGoalOnLastSegment && bLastPathChunk)
1048         Если (DestinationActor.IsValid() && Path->IsPartial() == false)
1050           Объявляет — const FVector AgentLocation = DestinationAgent ? DestinationAgent->GetNavAgentLocation() : DestinationActor->GetActorLocation();
1051           Объявляет — FVector GoalLocation = FQuatRotationTranslationMatrix(DestinationActor->GetActorQuat(), AgentLocation).TransformPosition(MoveOffset);
1053           Если (bMoveToGoalClampedToNavigation && NavigationFilter)
1055             Объявляет — FVector HitLocation;
1056             Если (MyNavData->Raycast(CurrentLocation, GoalLocation, HitLocation, NavigationFilter))
1058               Записывает в GoalLocation значение HitLocation
1062           Вызывает CurrentDestination.Set(NULL, GoalLocation)
1064           Вызывает UE_VLOG(this, LogPathFollowing, Log, TEXT("Moving directly to move goal rather than following last path segment"))
1065           Вызывает UE_VLOG_LOCATION(this, LogPathFollowing, VeryVerbose, GoalLocation, 30, FColor::Green, TEXT("Last-segment-to-actor"))
1066           Вызывает UE_VLOG_SEGMENT(this, LogPathFollowing, VeryVerbose, CurrentLocation, GoalLocation, FColor::Green, TEXT_EMPTY)
1069         Вызывает UpdateMoveFocus()
1071         Ветка препроцессора — #if !UE_BUILD_SHIPPING
1072           Записывает в DEBUG_bMovingDirectlyToGoal значение true
1076       Иначе
1076         Если (HasReachedCurrentTarget(CurrentLocation))
1078           Вызывает OnSegmentFinished()
1079           Вызывает SetNextMoveSegment()
1083 Если (bCanUpdateState && Status == EPathFollowingStatus::Moving // still the same move request && MoveRequestId == GetCurrentRequestId())
1089   Если (MetaNavPath)
1091     Вызывает MetaNavPath->ConditionalMoveToNextSection(CurrentLocation, EMetaPathUpdateReason::MoveTick)
1095   Объявляет — const bool bHasNewSample = UpdateBlockDetection();
1096   Если (bHasNewSample && IsBlocked())
1098     Если (Path->GetPathPoints().IsValidIndex(MoveSegmentEndIndex) && Path->GetPathPoints().IsValidIndex(MoveSegmentStartIndex))
1100       Вызывает LogBlockHelper(GetOwner(), NavMovementInterface.Get(), MinAgentRadiusPct, MinAgentHalfHeightPct, *Path->GetPathPointLocation(MoveSegmentStartIndex), *Path->GetPathPointLocation(MoveSegmentEndIndex))
1104     Иначе
1106       Если ((GetOwner() != nullptr) && (NavMovementInterface != nullptr))
1108         Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Verbose, TEXT("Path blocked, but move segment indices are not valid: start %d, end %d of %d"), MoveSegmentStartIndex, MoveSegmentEndIndex, Path->GetPathPoints().Num())
1111     Вызывает OnPathFinished(EPathFollowingResult::Blocked, FPathFollowingResultFlags::None)
```

<a id="sym-1160436"></a>

## UPathFollowingComponent::FollowPathSegment

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1116 · function

```
void UPathFollowingComponent::FollowPathSegment(float DeltaTime)
```

AST · строки 1116–1161

```
1118 Если (!Path.IsValid() || NavMovementInterface == nullptr)
1120   Завершает вызов без значения
1123 Объявляет — const FVector CurrentLocation = NavMovementInterface->GetFeetLocation();
1124 Объявляет — const FVector CurrentTarget = GetCurrentTargetLocation();
1127 Записывает в bIsDecelerating значение false
1129 Объявляет — const bool bAccelerationBased = NavMovementInterface->UseAccelerationForPathFollowing();
1130 Если (bAccelerationBased)
1132   Записывает в CurrentMoveInput значение (CurrentTarget - CurrentLocation).GetSafeNormal()
1134   Если (bStopMovementOnFinish && (MoveSegmentStartIndex >= DecelerationSegmentIndex))
1136     Объявляет — const FVector PathEnd = Path->GetEndLocation();
1137     Объявляет — const FVector::FReal DistToEndSq = FVector::DistSquared(CurrentLocation, PathEnd);
1138     Объявляет — const bool bShouldDecelerate = DistToEndSq < FMath::Square(CachedBrakingDistance);
1139     Если (bShouldDecelerate)
1141       Записывает в bIsDecelerating значение true
1143       Объявляет — const FVector::FReal SpeedPct = FMath::Clamp(FMath::Sqrt(DistToEndSq) / CachedBrakingDistance, 0., 1.);
1144       Обновляет CurrentMoveInput операцией *= с SpeedPct
1148   Вызывает PostProcessMove.ExecuteIfBound(this, CurrentMoveInput)
1149   Вызывает NavMovementInterface->RequestPathMove(CurrentMoveInput)
1151 Иначе
1151   Если (DeltaTime != 0.f)
1153     Объявляет — FVector MoveVelocity = (CurrentTarget - CurrentLocation) / DeltaTime;
1155     Объявляет — const int32 LastSegmentStartIndex = Path->GetPathPoints().Num() - 2;
1156     Объявляет — const bool bNotFollowingLastSegment = (MoveSegmentStartIndex < LastSegmentStartIndex);
1158     Вызывает PostProcessMove.ExecuteIfBound(this, MoveVelocity)
1159     Вызывает NavMovementInterface->RequestDirectMove(MoveVelocity, bNotFollowingLastSegment)
```

<a id="sym-1160437"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1163 · function

```
bool UPathFollowingComponent::HasReached(const FVector & TestPoint,EPathFollowingReachMode ReachMode,float InAcceptanceRadius) const
```

AST · строки 1163–1176

```
1166 Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector;
1167 Объявляет — const float GoalRadius = 0.0f;
1168 Объявляет — const float GoalHalfHeight = 0.0f;
1169 Если (InAcceptanceRadius == UPathFollowingComponent::DefaultAcceptanceRadius)
1171   Записывает в InAcceptanceRadius значение MyDefaultAcceptanceRadius
1174 Объявляет — const float AgentRadiusMod = (ReachMode == EPathFollowingReachMode::ExactLocation) || (ReachMode == EPathFollowingReachMode::OverlapGoal) ? 0.0f : MinAgentRadiusPct;
1175 Возвращает HasReachedInternal(TestPoint, GoalRadius, GoalHalfHeight, CurrentLocation, InAcceptanceRadius, AgentRadiusMod)
```

<a id="sym-1160438"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1178 · function

```
bool UPathFollowingComponent::HasReached(const AActor & TestGoal,EPathFollowingReachMode ReachMode,float InAcceptanceRadius,bool bUseNavAgentGoalLocation) const
```

AST · строки 1178–1216

```
1181 Объявляет — float GoalRadius = 0.0f;
1182 Объявляет — float GoalHalfHeight = 0.0f;
1183 Объявляет — FVector GoalOffset = FVector::ZeroVector;
1184 Объявляет — FVector TestPoint = TestGoal.GetActorLocation();
1185 Если (InAcceptanceRadius == UPathFollowingComponent::DefaultAcceptanceRadius)
1187   Записывает в InAcceptanceRadius значение MyDefaultAcceptanceRadius
1190 Объявляет — const INavAgentInterface* NavAgent = Cast<const INavAgentInterface>(&TestGoal);
1191 Если (NavAgent)
1193   Объявляет — const AActor* OwnerActor = GetOwner();
1194   Объявляет — const FVector GoalMoveOffset = NavAgent->GetMoveGoalOffset(OwnerActor);
1195   Вызывает NavAgent->GetMoveGoalReachTest(OwnerActor, GoalMoveOffset, GoalOffset, GoalRadius, GoalHalfHeight)
1197   Если (bUseNavAgentGoalLocation)
1199     Записывает в TestPoint значение FQuatRotationTranslationMatrix(TestGoal.GetActorQuat(), NavAgent->GetNavAgentLocation()).TransformPosition(GoalOffset)
1201     Если ((ReachMode == EPathFollowingReachMode::ExactLocation) || (ReachMode == EPathFollowingReachMode::OverlapAgent))
1203       Записывает в GoalRadius значение 0.0f
1207   Если ((ReachMode == EPathFollowingReachMode::ExactLocation) || (ReachMode == EPathFollowingReachMode::OverlapAgent))
1209     Записывает в GoalRadius значение 0.0f
1213 Объявляет — const FVector CurrentLocation = NavMovementInterface.IsValid() ? NavMovementInterface->GetFeetLocation() : FVector::ZeroVector;
1214 Объявляет — const float AgentRadiusMod = (ReachMode == EPathFollowingReachMode::ExactLocation) || (ReachMode == EPathFollowingReachMode::OverlapGoal) ? 0.0f : MinAgentRadiusPct;
1215 Возвращает HasReachedInternal(TestPoint, GoalRadius, GoalHalfHeight, CurrentLocation, InAcceptanceRadius, AgentRadiusMod)
```

<a id="sym-1160439"></a>

## UPathFollowingComponent::HasReached

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1218 · function

```
bool UPathFollowingComponent::HasReached(const FAIMoveRequest & MoveRequest) const
```

AST · строки 1218–1227

```
1220 Объявляет — const EPathFollowingReachMode ReachMode = MoveRequest.IsReachTestIncludingAgentRadius() ? (MoveRequest.IsReachTestIncludingGoalRadius() ? EPathFollowingReachMode::OverlapAgentAndGoal : EPathFollowingReachMode::OverlapAgent) : (MoveRequest.IsReachTestIncludingGoalRadius() ? EPathFollowingReachMode::OverlapGoal : EPathFollowingReachMode::ExactLocation);
1224 Возвращает MoveRequest.IsMoveToActorRequest() ? (MoveRequest.GetGoalActor() ? HasReached(*MoveRequest.GetGoalActor(), ReachMode, MoveRequest.GetAcceptanceRadius()) : false) : HasReached(MoveRequest.GetGoalLocation(), ReachMode, MoveRequest.GetAcceptanceRadius())
```

<a id="sym-1160440"></a>

## UPathFollowingComponent::HasReachedDestination

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1229 · function

```
bool UPathFollowingComponent::HasReachedDestination(const FVector & CurrentLocation) const
```

AST · строки 1229–1263

```
1232 Объявляет — FVector GoalLocation = *Path->GetPathPointLocation(Path->GetPathPoints().Num() - 1);
1233 Объявляет — float GoalRadius = 0.0f;
1234 Объявляет — float GoalHalfHeight = 0.0f;
1237 Если (!Path->IsPartial() && bMoveToGoalOnLastSegment)
1239   Записывает в GoalLocation значение *CurrentDestination
1242   Если (GoalLocation.IsNearlyZero() && DestinationActor.IsValid() && !bMoveToGoalClampedToNavigation)
1245     Если (DestinationAgent)
1247       Объявляет — const AActor* OwnerActor = GetOwner();
1248       Объявляет — FVector GoalOffset;
1249       Вызывает DestinationAgent->GetMoveGoalReachTest(OwnerActor, MoveOffset, GoalOffset, GoalRadius, GoalHalfHeight)
1251       Записывает в GoalLocation значение FQuatRotationTranslationMatrix(DestinationActor->GetActorQuat(), DestinationAgent->GetNavAgentLocation()).TransformPosition(GoalOffset)
1253     Иначе
1255       Записывает в GoalLocation значение DestinationActor->GetActorLocation()
1260 Объявляет — const float AcceptanceRangeToUse = GetFinalAcceptanceRadius(*Path, OriginalMoveRequestGoalLocation);
1261 Возвращает HasReachedInternal(GoalLocation, bReachTestIncludesGoalRadius ? GoalRadius : 0.0f, GoalHalfHeight, CurrentLocation , AcceptanceRangeToUse, bReachTestIncludesAgentRadius ? MinAgentRadiusPct : 0.0f)
```

<a id="sym-1160441"></a>

## UPathFollowingComponent::HasReachedCurrentTarget

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1265 · function

```
bool UPathFollowingComponent::HasReachedCurrentTarget(const FVector & CurrentLocation) const
```

AST · строки 1265–1310

```
1267 Если (NavMovementInterface == NULL)
1269   Возвращает false
1273 Если (bMoveSegmentIsUsingCustomLinkReachCondition)
1275   Если (const INavLinkCustomInterface* MoveSegmentCustomLink = Cast<const INavLinkCustomInterface>(MoveSegmentCustomLinkOb.Get()))
1277     Если (ensureMsgf(Path.IsValid(), TEXT("%hs: Path should be valid when we get here. Owner [%s]."), __FUNCTION__, *GetNameSafe(GetOwner())))
1279       Объявляет — const FNavPathPoint& LinkStart = Path->GetPathPoints()[MoveSegmentEndIndex];
1280       Если (Path->GetPathPoints().IsValidIndex(MoveSegmentEndIndex + 1))
1282         Объявляет — const FNavPathPoint& LinkEnd = Path->GetPathPoints()[MoveSegmentEndIndex + 1];
1283         Возвращает MoveSegmentCustomLink->HasReachedLinkStart(this, CurrentLocation, LinkStart, LinkEnd)
1285       Иначе
1287         Вызывает UE_LOGF(LogPathFollowing, Error, "%s: NavLink has a start, but no end. Custom reach condition won't be called. NavLinkID [%llu] - LinkStartPos [%ls] - Owner [%ls]", __FUNCTION__, LinkStart.CustomNavLinkId.GetId(), *LinkStart.Location.ToString(), *GetNameSafe(GetOwner()))
1293 Объявляет — const FVector CurrentTarget = GetCurrentTargetLocation();
1294 Объявляет — const FVector CurrentDirection = GetCurrentDirection();
1297 Объявляет — const FVector ToTarget = (CurrentTarget - NavMovementInterface->GetFeetLocation());
1298 Объявляет — const FVector::FReal SegmentDot = FVector::DotProduct(ToTarget, CurrentDirection);
1299 Если (SegmentDot < 0.)
1301   Возвращает true
1306 Объявляет — const float GoalRadius = 0.0f;
1307 Объявляет — const float GoalHalfHeight = 0.0f;
1309 Возвращает HasReachedInternal(CurrentTarget, GoalRadius, GoalHalfHeight, CurrentLocation, CurrentAcceptanceRadius, 0.05f)
```

<a id="sym-1160442"></a>

## UPathFollowingComponent::HasReachedInternal

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1312 · function

```
bool UPathFollowingComponent::HasReachedInternal(const FVector & GoalLocation,float GoalRadius,float GoalHalfHeight,const FVector & AgentLocation,float RadiusThreshold,float AgentRadiusMultiplier) const
```

AST · строки 1312–1342

```
1314 Если (NavMovementInterface == NULL)
1316   Возвращает false
1320 Объявляет — float AgentRadius = 0.0f;
1321 Объявляет — float AgentHalfHeight = 0.0f;
1322 Вызывает NavMovementInterface->GetSimpleCollisionCylinder(AgentRadius, AgentHalfHeight)
1325 Объявляет — const FVector ToGoal = GoalLocation - AgentLocation;
1327 Объявляет — const FVector::FReal Dist2DSq = ToGoal.SizeSquared2D();
1328 Объявляет — const FVector::FReal UseRadius = RadiusThreshold + GoalRadius + (AgentRadius * AgentRadiusMultiplier);
1329 Если (Dist2DSq > FMath::Square(UseRadius))
1331   Возвращает false
1334 Объявляет — const FVector::FReal ZDiff = FMath::Abs(ToGoal.Z);
1335 Объявляет — const FVector::FReal UseHeight = GoalHalfHeight + (AgentHalfHeight * MinAgentHalfHeightPct);
1336 Если (ZDiff > UseHeight)
1338   Возвращает false
1341 Возвращает true
```

<a id="sym-1160443"></a>

## UPathFollowingComponent::FindPreciseAcceptanceRadiusTestsStartNodeIndex

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1344 · function

```
int32 UPathFollowingComponent::FindPreciseAcceptanceRadiusTestsStartNodeIndex(const FNavigationPath & PathInstance,const FVector & GoalLocation) const
```

AST · строки 1344–1374

```
1346 Объявляет — const float DistanceFromEndOfPath = GetFinalAcceptanceRadius(PathInstance, GoalLocation);
1349 Объявляет — int32 TestStartIndex = MAX_int32;
1350 Объявляет — const TArray<FNavPathPoint>& PathPoints = PathInstance.GetPathPoints();
1352 Если (PathPoints.Num() > 1)
1354   Объявляет — FVector::FReal DistanceSum = 0.f;
1355   Объявляет — int32 NodeIndex = PathPoints.Num() - 1;
1356   Объявляет — FVector PrevLocation = PathPoints[NodeIndex].Location;
1357   Операция — --NodeIndex
1358   Цикл — for (; NodeIndex >= 0; --NodeIndex)
1360     Объявляет — const FVector CurrentLocation = PathPoints[NodeIndex].Location;
1361     Обновляет DistanceSum операцией += с FVector::Dist(CurrentLocation, PrevLocation)
1362     Если (DistanceSum > DistanceFromEndOfPath)
1364       Записывает в TestStartIndex значение NodeIndex
1365       Выходит из ближайшего цикла или switch — break;
1368     Записывает в PrevLocation значение CurrentLocation
1369     Записывает в TestStartIndex значение NodeIndex
1373 Возвращает TestStartIndex
```

<a id="sym-1160444"></a>

## UPathFollowingComponent::GetFinalAcceptanceRadius

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1376 · function

```
float UPathFollowingComponent::GetFinalAcceptanceRadius(const FNavigationPath & PathInstance,const FVector OriginalGoalLocation,const FVector * PathEndOverride) const
```

AST · строки 1376–1391

```
1378 Если (PathInstance.IsPartial())
1380   Вызывает ensure(FAISystem::IsValidLocation(OriginalGoalLocation))
1382   Объявляет — const FVector::FReal PathEndToGoalDistance = FVector::Dist(PathEndOverride ? *PathEndOverride : PathInstance.GetEndLocation(), OriginalGoalLocation);
1383   Объявляет — const FVector::FReal Remaining = AcceptanceRadius - PathEndToGoalDistance;
1387   Возвращает FloatCastChecked<float>(FMath::Max(Remaining, (FVector::FReal)MyDefaultAcceptanceRadius), UE::LWC::DefaultFloatPrecision)
1390 Возвращает AcceptanceRadius
```

<a id="sym-1160445"></a>

## UPathFollowingComponent::DebugReachTest

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1393 · function

```
void UPathFollowingComponent::DebugReachTest(float & CurrentDot,float & CurrentDistance,float & CurrentHeight,uint8 & bDotFailed,uint8 & bDistanceFailed,uint8 & bHeightFailed) const
```

AST · строки 1393–1452

```
1395 Если (!Path.IsValid() || NavMovementInterface == nullptr || NavMovementInterface->GetUpdatedObject() == nullptr)
1397   Завершает вызов без значения
1400 Объявляет — const int32 LastSegmentEndIndex = Path->GetPathPoints().Num() - 1;
1401 Объявляет — const bool bFollowingLastSegment = (MoveSegmentEndIndex >= LastSegmentEndIndex);
1403 Объявляет — float GoalRadius = 0.0f;
1404 Объявляет — float GoalHalfHeight = 0.0f;
1405 Объявляет — float RadiusThreshold = 0.0f;
1406 Объявляет — float AgentRadiusPct = 0.05f;
1408 Объявляет — FVector AgentLocation = NavMovementInterface->GetFeetLocation();
1409 Объявляет — FVector GoalLocation = GetCurrentTargetLocation();
1410 Записывает в RadiusThreshold значение CurrentAcceptanceRadius
1412 Если (bFollowingLastSegment)
1414   Записывает в GoalLocation значение *Path->GetPathPointLocation(Path->GetPathPoints().Num() - 1)
1415   Записывает в AgentRadiusPct значение MinAgentRadiusPct
1418   Если (DestinationActor.IsValid() && !Path->IsPartial())
1420     Если (DestinationAgent)
1422       Объявляет — const AActor* OwnerActor = GetOwner();
1423       Объявляет — FVector GoalOffset;
1424       Вызывает DestinationAgent->GetMoveGoalReachTest(OwnerActor, MoveOffset, GoalOffset, GoalRadius, GoalHalfHeight)
1426       Записывает в GoalLocation значение FQuatRotationTranslationMatrix(DestinationActor->GetActorQuat(), DestinationAgent->GetNavAgentLocation()).TransformPosition(GoalOffset)
1428     Иначе
1430       Записывает в GoalLocation значение DestinationActor->GetActorLocation()
1435 Объявляет — const FVector ToGoal = (GoalLocation - AgentLocation);
1436 Объявляет — const FVector CurrentDirection = GetCurrentDirection();
1437 Записывает в CurrentDot значение FloatCastChecked<float>(FVector::DotProduct(ToGoal.GetSafeNormal(), CurrentDirection), /* Precision */ 1./128.)
1438 Записывает в bDotFailed значение (CurrentDot < 0.0f) ? 1 : 0
1441 Объявляет — float AgentRadius = 0.0f;
1442 Объявляет — float AgentHalfHeight = 0.0f;
1443 Вызывает NavMovementInterface->GetSimpleCollisionCylinder(AgentRadius, AgentHalfHeight)
1445 Записывает в CurrentDistance значение FloatCastChecked<float>(ToGoal.Size2D(), UE::LWC::DefaultFloatPrecision)
1446 Объявляет — const float UseRadius = FMath::Max(RadiusThreshold, GoalRadius + (AgentRadius * AgentRadiusPct));
1447 Записывает в bDistanceFailed значение (CurrentDistance > UseRadius) ? 1 : 0
1449 Записывает в CurrentHeight значение FloatCastChecked<float>(FMath::Abs(ToGoal.Z), UE::LWC::DefaultFloatPrecision)
1450 Объявляет — const float UseHeight = GoalHalfHeight + (AgentHalfHeight * MinAgentHalfHeightPct);
1451 Записывает в bHeightFailed значение (CurrentHeight > UseHeight) ? 1 : 0
```

<a id="sym-1160446"></a>

## UPathFollowingComponent::StartUsingCustomLink

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1454 · function

```
void UPathFollowingComponent::StartUsingCustomLink(INavLinkCustomInterface * CustomNavLink,const FVector & DestPoint)
```

AST · строки 1454–1479

```
1456 Объявляет — INavLinkCustomInterface* PrevNavLink = Cast<INavLinkCustomInterface>(CurrentCustomLinkOb.Get());
1457 Если (PrevNavLink)
1459   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Force finish custom move using navlink: %s"), *GetPathNameSafe(CurrentCustomLinkOb.Get()))
1461   Вызывает PrevNavLink->OnLinkMoveFinished(this)
1462   Вызывает CurrentCustomLinkOb.Reset()
1465 Объявляет — UObject* NewNavLinkOb = Cast<UObject>(CustomNavLink);
1466 Если (NewNavLinkOb)
1468   Записывает в CurrentCustomLinkOb значение NewNavLinkOb
1470   Объявляет — const bool bCustomMove = CustomNavLink->OnLinkMoveStarted(this, DestPoint);
1471   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("%s navlink: %s"), bCustomMove ? TEXT("Custom move using") : TEXT("Notify"), *GetPathNameSafe(NewNavLinkOb))
1474   Если (!bCustomMove)
1476     Записывает в CurrentCustomLinkOb значение NULL
```

<a id="sym-1160447"></a>

## UPathFollowingComponent::FinishUsingCustomLink

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1481 · function

```
void UPathFollowingComponent::FinishUsingCustomLink(INavLinkCustomInterface * CustomNavLink)
```

AST · строки 1481–1494

```
1483 Если (CustomNavLink)
1485   Объявляет — UObject* NavLinkOb = Cast<UObject>(CustomNavLink);
1486   Если (CurrentCustomLinkOb == NavLinkOb)
1488     Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Finish custom move using navlink: %s"), *GetPathNameSafe(NavLinkOb))
1490     Вызывает CustomNavLink->OnLinkMoveFinished(this)
1491     Вызывает CurrentCustomLinkOb.Reset()
```

<a id="sym-1160448"></a>

## UPathFollowingComponent::UpdateMovementComponent

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1496 · function

```
bool UPathFollowingComponent::UpdateMovementComponent(bool bForce)
```

AST · строки 1496–1519

```
1498 Если (NavMovementInterface == NULL || bForce == true)
1500   Объявляет — APawn* MyPawn = Cast<APawn>(GetOwner());
1501   Если (MyPawn == NULL)
1503     Объявляет — AController* MyController = Cast<AController>(GetOwner());
1504     Если (MyController)
1506       Записывает в MyPawn значение MyController->GetPawn()
1510   Если (MyPawn)
1512     Вызывает MyPawn->OnActorHit.AddUniqueDynamic(this, &UPathFollowingComponent::OnActorBump)
1514     Вызывает SetNavMovementInterface(MyPawn->FindComponentByInterface<INavMovementInterface>())
1518 Возвращает (NavMovementInterface != nullptr)
```

<a id="sym-1160449"></a>

## UPathFollowingComponent::OnActorBump

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1521 · function

```
void UPathFollowingComponent::OnActorBump(AActor * SelfActor,AActor * OtherActor,FVector NormalImpulse,const FHitResult & Hit)
```

AST · строки 1521–1528

```
1523 Если (Path.IsValid() && DestinationActor.IsValid() && DestinationActor.Get() == OtherActor)
1525   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Verbose, TEXT("Collided with goal actor"))
1526   Записывает в bCollidedWithGoal значение true
```

<a id="sym-1160450"></a>

## UPathFollowingComponent::ResetMoveSegmentCustomLinkCache

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1530 · function

```
void UPathFollowingComponent::ResetMoveSegmentCustomLinkCache()
```

AST · строки 1530–1534

```
1532 Вызывает MoveSegmentCustomLinkOb.Reset()
1533 Записывает в bMoveSegmentIsUsingCustomLinkReachCondition значение false
```

<a id="sym-1160451"></a>

## UPathFollowingComponent::IsOnPath

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1536 · function

```
bool UPathFollowingComponent::IsOnPath() const
```

AST · строки 1536–1554

```
1538 Объявляет — bool bOnPath = false;
1539 Если (Path.IsValid() && Path->IsValid() && Path->GetNavigationDataUsed() != NULL)
1541   Объявляет — const bool bHasNavigationCorridor = (Path->CastPath<FNavMeshPath>() != NULL);
1542   Если (bHasNavigationCorridor)
1544     Объявляет — FNavLocation NavLoc = GetCurrentNavLocation();
1545     Записывает в bOnPath значение Path->ContainsNode(NavLoc.NodeRef)
1547   Иначе
1549     Записывает в bOnPath значение true
1553 Возвращает bOnPath
```

<a id="sym-1160452"></a>

## UPathFollowingComponent::IsBlocked

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1556 · function

```
bool UPathFollowingComponent::IsBlocked() const
```

AST · строки 1556–1585

```
1558 Объявляет — bool bBlocked = false;
1560 Если (LocationSamples.Num() == BlockDetectionSampleCount && BlockDetectionSampleCount > 0)
1562   Объявляет — const FVector::FReal BlockDetectionDistanceSq = FMath::Square(BlockDetectionDistance);
1564   Объявляет — FVector Center = FVector::ZeroVector;
1565   Цикл — for (int32 SampleIndex = 0; SampleIndex < LocationSamples.Num(); SampleIndex++)
1567     Обновляет Center операцией += с *LocationSamples[SampleIndex]
1570   Обновляет Center операцией /= с LocationSamples.Num()
1571   Записывает в bBlocked значение true
1573   Цикл — for (int32 SampleIndex = 0; SampleIndex < LocationSamples.Num(); SampleIndex++)
1575     Объявляет — const FVector::FReal TestDistanceSq = FVector::DistSquared(*LocationSamples[SampleIndex], Center);
1576     Если (TestDistanceSq > BlockDetectionDistanceSq)
1578       Записывает в bBlocked значение false
1579       Выходит из ближайшего цикла или switch — break;
1584 Возвращает bBlocked
```

<a id="sym-1160453"></a>

## UPathFollowingComponent::UpdateBlockDetection

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1587 · function

```
bool UPathFollowingComponent::UpdateBlockDetection()
```

AST · строки 1587–1608

```
1589 Объявляет — const double GameTime = GetWorld()->GetTimeSeconds();
1590 Если (bUseBlockDetection && NavMovementInterface.IsValid() && GameTime > (LastSampleTime + BlockDetectionInterval) && BlockDetectionSampleCount > 0)
1595   Записывает в LastSampleTime значение GameTime
1597   Если (LocationSamples.Num() == NextSampleIdx)
1599     Вызывает LocationSamples.AddZeroed(1)
1602   Записывает в LocationSamples[NextSampleIdx] значение NavMovementInterface->GetFeetLocationBased()
1603   Записывает в NextSampleIdx значение (NextSampleIdx + 1) % BlockDetectionSampleCount
1604   Возвращает true
1607 Возвращает false
```

<a id="sym-1160454"></a>

## UPathFollowingComponent::SetBlockDetection

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1610 · function

```
void UPathFollowingComponent::SetBlockDetection(float DistanceThreshold,float Interval,int32 NumSamples)
```

AST · строки 1610–1616

```
1612 Записывает в BlockDetectionDistance значение DistanceThreshold
1613 Записывает в BlockDetectionInterval значение Interval
1614 Записывает в BlockDetectionSampleCount значение NumSamples
1615 Вызывает ResetBlockDetectionData()
```

<a id="sym-1160455"></a>

## UPathFollowingComponent::SetBlockDetectionState

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1618 · function

```
void UPathFollowingComponent::SetBlockDetectionState(bool bEnable)
```

AST · строки 1618–1622

```
1620 Записывает в bUseBlockDetection значение bEnable
1621 Вызывает ResetBlockDetectionData()
```

<a id="sym-1160456"></a>

## UPathFollowingComponent::ResetBlockDetectionData

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1624 · function

```
void UPathFollowingComponent::ResetBlockDetectionData()
```

AST · строки 1624–1629

```
1626 Записывает в LastSampleTime значение 0.0f
1627 Записывает в NextSampleIdx значение 0
1628 Вызывает LocationSamples.Reset()
```

<a id="sym-1160457"></a>

## UPathFollowingComponent::ForceBlockDetectionUpdate

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1631 · function

```
void UPathFollowingComponent::ForceBlockDetectionUpdate()
```

Выполняет присваивание LastSampleTime из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1631–1634

```
1633 Записывает в LastSampleTime значение 0.0f
```

<a id="sym-1160458"></a>

## UPathFollowingComponent::UpdateDecelerationData

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1636 · function

```
void UPathFollowingComponent::UpdateDecelerationData()
```

AST · строки 1636–1681

```
1639 Если (NavMovementInterface == nullptr)
1641   Завершает вызов без значения
1644 Если (!bStopMovementOnFinish)
1646   Завершает вызов без значения
1649 Объявляет — const float CurrentMaxSpeed = NavMovementInterface->GetMaxSpeedForNavMovement();
1650 Объявляет — bool bUpdatePathSegment = (DecelerationSegmentIndex == INDEX_NONE);
1651 Если (CurrentMaxSpeed != CachedBrakingMaxSpeed)
1653   Объявляет — const float PrevBrakingDistance = CachedBrakingDistance;
1654   Записывает в CachedBrakingDistance значение NavMovementInterface->GetPathFollowingBrakingDistance(CurrentMaxSpeed)
1655   Записывает в CachedBrakingMaxSpeed значение CurrentMaxSpeed
1657   Записывает в bUpdatePathSegment значение bUpdatePathSegment || (PrevBrakingDistance != CachedBrakingDistance)
1660 Если (bUpdatePathSegment && Path.IsValid())
1662   Записывает в DecelerationSegmentIndex значение 0
1664   Объявляет — const TArray<FNavPathPoint>& PathPoints = Path->GetPathPoints();
1665   Объявляет — FVector::FReal PathLengthFromEnd = 0.;
1667   Цикл — for (int32 Idx = PathPoints.Num() - 1; Idx > 0; Idx--)
1669     Объявляет — const FVector::FReal PathSegmentLength = FVector::Dist(PathPoints[Idx].Location, PathPoints[Idx - 1].Location);
1670     Обновляет PathLengthFromEnd операцией += с PathSegmentLength
1672     Если (PathLengthFromEnd > CachedBrakingDistance)
1674       Записывает в DecelerationSegmentIndex значение Idx - 1
1675       Выходит из ближайшего цикла или switch — break;
1679   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Updated deceleration segment: %d (MaxSpeed:%.2f, BrakingDistance:%.2f"), DecelerationSegmentIndex, CachedBrakingMaxSpeed, CachedBrakingDistance)
```

<a id="sym-1160459"></a>

## UPathFollowingComponent::UpdateMoveFocus

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1683 · function

```
void UPathFollowingComponent::UpdateMoveFocus()
```

AST · строки 1683–1698

```
1685 Объявляет — AAIController* AIOwner = Cast<AAIController>(GetOwner());
1686 Если (AIOwner != NULL)
1688   Если (Status == EPathFollowingStatus::Moving)
1690     Объявляет — const FVector MoveFocus = GetMoveFocus(AIOwner->bAllowStrafe);
1691     Вызывает AIOwner->SetFocalPoint(MoveFocus, EAIFocusPriority::Move)
1693   Иначе
1693     Если (Status == EPathFollowingStatus::Idle)
1695       Вызывает AIOwner->ClearFocus(EAIFocusPriority::Move)
```

<a id="sym-1160460"></a>

## UPathFollowingComponent::SetPreciseReachThreshold

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1700 · function

```
void UPathFollowingComponent::SetPreciseReachThreshold(float AgentRadiusMultiplier,float AgentHalfHeightMultiplier)
```

AST · строки 1700–1704

```
1702 Записывает в MinAgentRadiusPct значение AgentRadiusMultiplier
1703 Записывает в MinAgentHalfHeightPct значение AgentHalfHeightMultiplier
```

<a id="sym-1160461"></a>

## UPathFollowingComponent::GetRemainingPathCost

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1706 · function

```
FVector::FReal UPathFollowingComponent::GetRemainingPathCost() const
```

AST · строки 1706–1717

```
1708 Объявляет — FVector::FReal Cost = 0.;
1710 Если (Path.IsValid() && Path->IsValid() && Status == EPathFollowingStatus::Moving)
1712   Объявляет — const FNavLocation& NavLocation = GetCurrentNavLocation();
1713   Записывает в Cost значение Path->GetCostFromNode(NavLocation.NodeRef)
1716 Возвращает Cost
```

<a id="sym-1160462"></a>

## UPathFollowingComponent::GetCurrentNavLocation

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1719 · function

```
FNavLocation UPathFollowingComponent::GetCurrentNavLocation() const
```

AST · строки 1719–1745

```
1722 Если (NavMovementInterface == nullptr)
1724   Возвращает FNavLocation()
1727 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
1728 Если (NavSys == nullptr)
1730   Возвращает FNavLocation()
1733 Объявляет — const FVector OwnerLoc = NavMovementInterface->GetNavLocation();
1734 Объявляет — const float Tolerance = 1.0f;
1737 Если (!OwnerLoc.Equals(CurrentNavLocation.Location, Tolerance))
1739   Объявляет — const FVector OwnerExtent = NavMovementInterface.IsValid() ? NavMovementInterface->GetSimpleCollisionCylinderExtent() : FVector::ZeroVector;
1741   Вызывает NavSys->ProjectPointToNavigation(OwnerLoc, CurrentNavLocation, OwnerExtent, MyNavData)
1744 Возвращает CurrentNavLocation
```

<a id="sym-1160463"></a>

## UPathFollowingComponent::IsCurrentSegmentNavigationLink

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1747 · function

```
bool UPathFollowingComponent::IsCurrentSegmentNavigationLink() const
```

AST · строки 1747–1750

```
1749 Возвращает Path.IsValid() && Path->GetPathPoints().IsValidIndex(MoveSegmentStartIndex) && FNavMeshNodeFlags(Path->GetPathPoints()[MoveSegmentStartIndex].Flags).IsNavLink()
```

<a id="sym-1160464"></a>

## UPathFollowingComponent::GetCurrentDirection

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1752 · function

```
FVector UPathFollowingComponent::GetCurrentDirection() const
```

AST · строки 1752–1765

```
1754 Если (CurrentDestination.Base)
1757   Объявляет — const FVector SegmentStartLocation = *Path->GetPathPointLocation(MoveSegmentStartIndex);
1758   Объявляет — const FVector SegmentEndLocation = *CurrentDestination;
1760   Возвращает (SegmentEndLocation - SegmentStartLocation).GetSafeNormal()
1764 Возвращает MoveSegmentDirection
```

<a id="sym-1160465"></a>

## UPathFollowingComponent::HasDirectPath

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1767 · function

```
bool UPathFollowingComponent::HasDirectPath() const
```

AST · строки 1767–1770

```
1769 Возвращает Path.IsValid() ? (Path->CastPath<FNavMeshPath>() == NULL) : false
```

<a id="sym-1160466"></a>

## UPathFollowingComponent::GetStatusDesc

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1772 · function

```
FString UPathFollowingComponent::GetStatusDesc() const
```

AST · строки 1772–1781

```
1774 Объявляет — const static UEnum* StatusEnum = StaticEnum<EPathFollowingStatus::Type>();
1775 Если (StatusEnum)
1777   Возвращает StatusEnum->GetNameStringByValue(Status)
1780 Возвращает TEXT("Unknown")
```

<a id="sym-1160467"></a>

## UPathFollowingComponent::GetResultDesc

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1783 · function

```
FString UPathFollowingComponent::GetResultDesc(EPathFollowingResult::Type Result) const
```

AST · строки 1783–1792

```
1785 Объявляет — const static UEnum* ResultEnum = StaticEnum<EPathFollowingResult::Type>();
1786 Если (ResultEnum)
1788   Возвращает ResultEnum->GetNameStringByValue(Result)
1791 Возвращает TEXT("Unknown")
```

<a id="sym-1160468"></a>

## UPathFollowingComponent::DisplayDebug

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1794 · function

```
void UPathFollowingComponent::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos) const
```

AST · строки 1794–1808

```
1796 Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
1797 Вызывает DisplayDebugManager.SetDrawColor(FColor::Blue)
1798 Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("  Move status: %s"), *GetStatusDesc()))
1800 Если (Status == EPathFollowingStatus::Moving)
1802   Объявляет — const int32 NumMoveSegments = (Path.IsValid() && Path->IsValid()) ? Path->GetPathPoints().Num() : -1;
1803   Объявляет — FString TargetDesc = FString::Printf(TEXT("  Move target [%d/%d]: %s (%s)"), MoveSegmentEndIndex, NumMoveSegments, *GetCurrentTargetLocation().ToString(), *GetNameSafe(DestinationActor.Get()));
1806   Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("  Move status: %s"), *GetStatusDesc()))
```

<a id="sym-1160469"></a>

## UPathFollowingComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1811 · function

```
void UPathFollowingComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 1811–1843

```
1813 Объявляет — FVisualLogStatusCategory Category;
1814 Записывает в Category.Category значение TEXT("Path following")
1816 Если (DestinationActor.IsValid())
1818   Вызывает Category.Add(TEXT("Goal"), GetNameSafe(DestinationActor.Get()))
1821 Объявляет — FString StatusDesc = GetStatusDesc();
1822 Если (Status == EPathFollowingStatus::Moving && Path.IsValid())
1824   Обновляет StatusDesc операцией += с FString::Printf(TEXT(" [%d..%d/%d]%s%s"), MoveSegmentStartIndex + 1, MoveSegmentEndIndex + 1, Path->GetPathPoints().Num() , bWalkingNavLinkStart ? TEXT("navlink") : TEXT(""), Path->IsValid() ? TEXT("") : TEXT(" Invalidated"))
1828 Вызывает Category.Add(TEXT("Status"), StatusDesc)
1829 Вызывает Category.Add(TEXT("MoveID"), GetCurrentRequestId().ToString())
1830 Вызывает Category.Add(TEXT("Path"), !Path.IsValid() ? TEXT("none") : (Path->CastPath<FNavMeshPath>() != NULL) ? TEXT("navmesh") : (Path->CastPath<FAbstractNavigationPath>() != NULL) ? TEXT("direct") : TEXT("unknown"))
1834 Вызывает Category.Add(TEXT("Block detection"), bUseBlockDetection ? FString::Printf(TEXT("last sample time %.2f"), LastSampleTime) : TEXT("Disabled"))
1836 Объявляет — UObject* CustomNavLinkOb = CurrentCustomLinkOb.Get();
1837 Если (CustomNavLinkOb)
1839   Вызывает Category.Add(TEXT("Custom NavLink"), CustomNavLinkOb->GetName())
1842 Вызывает Snapshot->Status.Add(Category)
```

<a id="sym-1160470"></a>

## UPathFollowingComponent::GetDebugStringTokens

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1846 · function

```
void UPathFollowingComponent::GetDebugStringTokens(TArray<FString> & Tokens,TArray<EPathFollowingDebugTokens::Type> & Flags) const
```

AST · строки 1846–1897

```
1848 Вызывает Tokens.Add(GetStatusDesc())
1849 Вызывает Flags.Add(EPathFollowingDebugTokens::Description)
1851 Если (Status != EPathFollowingStatus::Moving)
1853   Завершает вызов без значения
1856 Объявляет — FString& StatusDesc = Tokens[0];
1857 Если (Path.IsValid())
1859   Объявляет — const int32 NumMoveSegments = (Path.IsValid() && Path->IsValid()) ? Path->GetPathPoints().Num() : -1;
1860   Объявляет — const bool bIsDirect = (Path->CastPath<FAbstractNavigationPath>() != NULL);
1861   Объявляет — const bool bIsCustomLink = CurrentCustomLinkOb.IsValid();
1863   Если (!bIsDirect)
1865     Обновляет StatusDesc операцией += с FString::Printf(TEXT(" (%d..%d/%d)%s"), MoveSegmentStartIndex + 1, MoveSegmentEndIndex + 1, NumMoveSegments, bIsCustomLink ? TEXT(" (custom NavLink)") : TEXT(""))
1868   Иначе
1870     Обновляет StatusDesc операцией += с TEXT(" (direct)")
1873 Иначе
1875   Обновляет StatusDesc операцией += с TEXT(" (invalid path)")
1879 Объявляет — float CurrentDot = 0.0f, CurrentDistance = 0.0f, CurrentHeight = 0.0f;
1880 Объявляет — uint8 bFailedDot = 0, bFailedDistance = 0, bFailedHeight = 0;
1881 Вызывает DebugReachTest(CurrentDot, CurrentDistance, CurrentHeight, bFailedHeight, bFailedDistance, bFailedHeight)
1883 Вызывает Tokens.Add(TEXT("dot"))
1884 Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1885 Вызывает Tokens.Add(FString::Printf(TEXT("%.2f"), CurrentDot))
1886 Вызывает Flags.Add(bFailedDot ? EPathFollowingDebugTokens::FailedValue : EPathFollowingDebugTokens::PassedValue)
1888 Вызывает Tokens.Add(TEXT("dist2D"))
1889 Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1890 Вызывает Tokens.Add(FString::Printf(TEXT("%.0f"), CurrentDistance))
1891 Вызывает Flags.Add(bFailedDistance ? EPathFollowingDebugTokens::FailedValue : EPathFollowingDebugTokens::PassedValue)
1893 Вызывает Tokens.Add(TEXT("distZ"))
1894 Вызывает Flags.Add(EPathFollowingDebugTokens::ParamName)
1895 Вызывает Tokens.Add(FString::Printf(TEXT("%.0f"), CurrentHeight))
1896 Вызывает Flags.Add(bFailedHeight ? EPathFollowingDebugTokens::FailedValue : EPathFollowingDebugTokens::PassedValue)
```

<a id="sym-1160471"></a>

## UPathFollowingComponent::GetDebugString

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1899 · function

```
FString UPathFollowingComponent::GetDebugString() const
```

AST · строки 1899–1914

```
1901 Объявляет — TArray<FString> Tokens;
1902 Объявляет — TArray<EPathFollowingDebugTokens::Type> Flags;
1904 Вызывает GetDebugStringTokens(Tokens, Flags)
1906 Объявляет — FString Desc;
1907 Цикл — for (int32 TokenIndex = 0; TokenIndex < Tokens.Num(); TokenIndex++)
1909   Обновляет Desc операцией += с Tokens[TokenIndex]
1910   Обновляет Desc операцией += с (Flags.IsValidIndex(TokenIndex) && Flags[TokenIndex] == EPathFollowingDebugTokens::ParamName) ? TEXT(": ") : TEXT(", ")
1913 Возвращает Desc
```

<a id="sym-1160472"></a>

## UPathFollowingComponent::IsFollowingNavLink

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1916 · function

```
bool UPathFollowingComponent::IsFollowingNavLink() const
```

Возвращает результат IsCurrentSegmentNavigationLink без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1916–1919

```
1918 Возвращает IsCurrentSegmentNavigationLink()
```

<a id="sym-1160473"></a>

## UPathFollowingComponent::IsPathFollowingAllowed

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1921 · function

```
bool UPathFollowingComponent::IsPathFollowingAllowed() const
```

AST · строки 1921–1924

```
1923 Возвращает NavMovementInterface.IsValid() && NavMovementInterface->CanStartPathFollowing()
```

<a id="sym-1160474"></a>

## UPathFollowingComponent::OnUnableToMove

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1926 · function

```
void UPathFollowingComponent::OnUnableToMove(const UObject & Instigator)
```

Передаёт управление AbortMove с аргументами Instigator, FPathFollowingResultFlags::MovementStop. Сам вызов записан как отдельная инструкция.

AST · строки 1926–1929

```
1928 Вызывает AbortMove(Instigator, FPathFollowingResultFlags::MovementStop)
```

<a id="sym-1160475"></a>

## UPathFollowingComponent::OnStartedFalling

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1931 · function

```
void UPathFollowingComponent::OnStartedFalling()
```

Выполняет присваивание bWalkingNavLinkStart из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1931–1934

```
1933 Записывает в bWalkingNavLinkStart значение false
```

<a id="sym-1160476"></a>

## UPathFollowingComponent::LockResource

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1936 · function

```
void UPathFollowingComponent::LockResource(EAIRequestPriority::Type LockSource)
```

AST · строки 1936–1947

```
1938 Объявляет — const static UEnum* SourceEnum = StaticEnum<EAILockSource::Type>();
1939 Объявляет — const bool bWasLocked = ResourceLock.IsLocked();
1941 Вызывает ResourceLock.SetLock(LockSource)
1942 Если (bWasLocked == false)
1944   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Locking Move by source %s"), SourceEnum ? *SourceEnum->GetNameStringByValue(Status) : TEXT("invalid"))
1945   Вызывает PauseMove(CurrentRequestId, EPathFollowingVelocityMode::Reset)
```

<a id="sym-1160477"></a>

## UPathFollowingComponent::ClearResourceLock

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1949 · function

```
void UPathFollowingComponent::ClearResourceLock(EAIRequestPriority::Type LockSource)
```

AST · строки 1949–1959

```
1951 Объявляет — const bool bWasLocked = ResourceLock.IsLocked();
1952 Вызывает ResourceLock.ClearLock(LockSource)
1954 Если (bWasLocked && !ResourceLock.IsLocked())
1956   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Unlocking Move"))
1957   Вызывает ResumeMove()
```

<a id="sym-1160478"></a>

## UPathFollowingComponent::ForceUnlockResource

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1961 · function

```
void UPathFollowingComponent::ForceUnlockResource()
```

AST · строки 1961–1971

```
1963 Объявляет — const bool bWasLocked = ResourceLock.IsLocked();
1964 Вызывает ResourceLock.ForceClearAllLocks()
1966 Если (bWasLocked)
1968   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Log, TEXT("Unlocking Move - forced"))
1969   Вызывает ResumeMove()
```

<a id="sym-1160479"></a>

## UPathFollowingComponent::IsResourceLocked

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1973 · function

```
bool UPathFollowingComponent::IsResourceLocked() const
```

Возвращает результат ResourceLock.IsLocked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1973–1976

```
1975 Возвращает ResourceLock.IsLocked()
```

<a id="sym-1160480"></a>

## UPathFollowingComponent::SetLastMoveAtGoal

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1978 · function

```
void UPathFollowingComponent::SetLastMoveAtGoal(bool bFinishedAtGoal)
```

AST · строки 1978–1984

```
1980 Если (Status == EPathFollowingStatus::Idle)
1982   Записывает в bLastMoveReachedGoal значение bFinishedAtGoal
```

<a id="sym-1160481"></a>

## UPathFollowingComponent::OnWaitingPathTimeout

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1986 · function

```
void UPathFollowingComponent::OnWaitingPathTimeout()
```

AST · строки 1986–1993

```
1988 Если (Status == EPathFollowingStatus::Waiting)
1990   Вызывает UE_VLOG(GetOwner(), LogPathFollowing, Warning, TEXT("Waiting for path timeout! Aborting current move"))
1991   Вызывает OnPathFinished(EPathFollowingResult::Invalid, FPathFollowingResultFlags::None)
```

<a id="sym-1160482"></a>

## UPathFollowingComponent::GetPathActionType

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 1996 · function

```
EPathFollowingAction::Type UPathFollowingComponent::GetPathActionType() const
```

AST · строки 1996–2015

```
1998 Выбор ветви — switch (Status)
2000   Ветка EPathFollowingStatus::Idle
2001     Возвращает EPathFollowingAction::NoMove
2003   Ветка EPathFollowingStatus::Waiting
2004   Ветка EPathFollowingStatus::Paused
2005   Ветка EPathFollowingStatus::Moving
2006     Возвращает Path.IsValid() == false ? EPathFollowingAction::Error : Path->CastPath<FAbstractNavigationPath>() ? EPathFollowingAction::DirectMove : Path->IsPartial() ? EPathFollowingAction::PartialPath : EPathFollowingAction::PathToGoal
2010   Ветка default
2011     Выходит из ближайшего цикла или switch — break;
2014 Возвращает EPathFollowingAction::Error
```

<a id="sym-1160483"></a>

## UPathFollowingComponent::GetPathDestination

Source/Runtime/AIModule/Private/Navigation/PathFollowingComponent.cpp, строка 2017 · function

```
FVector UPathFollowingComponent::GetPathDestination() const
```

AST · строки 2017–2020

```
2019 Возвращает Path.IsValid() ? Path->GetDestinationLocation() : FVector::ZeroVector
```

<a id="sym-1160484"></a>

## UPathFollowingManager::UPathFollowingManager

Source/Runtime/AIModule/Private/Navigation/PathFollowingManager.cpp, строка 12 · function

```
UPathFollowingManager::UPathFollowingManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–24

```
13 Инициализирует — : Super(ObjectInitializer)
15 Операция — struct FDelegatesInitializer { FDelegatesInitializer() { IPathFollowingManagerInterface::StopMovementDelegate().BindStatic(&UPathFollowingManager::StopMovement); IPathFollowingManagerInterface::IsFollowingAPathDelegate().BindStatic(&UPathFollowingManager::IsFollowingAPath); } }
23 Объявляет — static FDelegatesInitializer DelegatesInitializer;
```

<a id="sym-1160485"></a>

## UPathFollowingManager::UPathFollowingManager::FDelegatesInitializer::FDelegatesInitializer

Source/Runtime/AIModule/Private/Navigation/PathFollowingManager.cpp, строка 17 · function

```
UPathFollowingManager::UPathFollowingManager::FDelegatesInitializer::FDelegatesInitializer()
```

AST · строки 17–21

```
19 Вызывает IPathFollowingManagerInterface::StopMovementDelegate().BindStatic(&UPathFollowingManager::StopMovement)
20 Вызывает IPathFollowingManagerInterface::IsFollowingAPathDelegate().BindStatic(&UPathFollowingManager::IsFollowingAPath)
```

<a id="sym-1160486"></a>

## UPathFollowingManager::StopMovement

Source/Runtime/AIModule/Private/Navigation/PathFollowingManager.cpp, строка 26 · function

```
void UPathFollowingManager::StopMovement(const AController & Controller)
```

AST · строки 26–35

```
28 Вызывает UE_VLOG(&Controller, LogNavigation, Log, TEXT("AController::StopMovement: %s STOP MOVEMENT"), *GetNameSafe(Controller.GetPawn()))
30 Объявляет — UPathFollowingComponent* PathFollowingComp = Controller.FindComponentByClass<UPathFollowingComponent>();
31 Если (PathFollowingComp != nullptr)
33   Вызывает PathFollowingComp->AbortMove(Controller, FPathFollowingResultFlags::MovementStop)
```

<a id="sym-1160487"></a>

## UPathFollowingManager::IsFollowingAPath

Source/Runtime/AIModule/Private/Navigation/PathFollowingManager.cpp, строка 37 · function

```
bool UPathFollowingManager::IsFollowingAPath(const AController & Controller)
```

AST · строки 37–41

```
39 Объявляет — UPathFollowingComponent* PathFollowingComp = Controller.FindComponentByClass<UPathFollowingComponent>();
40 Возвращает (PathFollowingComp != nullptr) && (PathFollowingComp->GetStatus() != EPathFollowingStatus::Idle)
```

<a id="sym-1160488"></a>

## FRecastGraphWrapper::Initialize

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 14 · function

```
void FRecastGraphWrapper::Initialize(const ARecastNavMesh * InRecastNavMeshActor)
```

AST · строки 14–21

```
16 Записывает в RecastNavMeshActor значение InRecastNavMeshActor
17 Вызывает check(RecastNavMeshActor)
18 Вызывает check(RecastNavMeshActor->GetRecastNavMeshImpl())
19 Записывает в DetourNavMesh значение RecastNavMeshActor->GetRecastNavMeshImpl()->GetRecastMesh()
20 Вызывает check(DetourNavMesh)
```

<a id="sym-1160489"></a>

## FRecastGraphWrapper::BindFilter

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 23 · function

```
void FRecastGraphWrapper::BindFilter(FRecastGraphAStarFilter & AStarFilter)
```

AST · строки 23–27

```
25 Записывает в CachedNextLink значение DT_NULL_LINK
26 Вызывает RecastQuery.init(GetDetourNavMesh(), 0, &AStarFilter.GetLinkFilter())
```

<a id="sym-1160490"></a>

## FRecastGraphWrapper::GetNeighbour

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 29 · function

```
FRecastNeighbour FRecastGraphWrapper::GetNeighbour(const FRecastAStarSearchNode & Node,const int32 NeighbourIndex) const
```

AST с фрагментами · строки 29–47

```
31 Если (NeighbourIndex == 0)
33   Вызывает checkSlow(Node.HasValidCacheInfo())
34   Записывает в CachedNextLink значение Node.Poly->firstLink
38 Если (CachedNextLink == DT_NULL_LINK)
40   Возвращает FRecastNeighbour(INVALID_NAVNODEREF)
43 Объявляет — const dtLink& Link = GetDetourNavMesh()->getLink(Node.Tile, CachedNextLink);
44 Записывает в CachedNextLink значение Link.next
46 Возвращает FRecastNeighbour(Link.ref, Link.side)
```

<a id="sym-1160491"></a>

## FRecastGraphWrapper::ConvertToRecastStatus

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 49 · function

```
dtStatus FRecastGraphWrapper::ConvertToRecastStatus(const FRecastAStar & Algo,const FRecastGraphAStarFilter & Filter,const EGraphAStarResult AStarResult) const
```

AST · строки 49–73

```
51 Объявляет — dtStatus FindPathStatus = DT_SUCCESS;
52 Выбор ветви — switch (AStarResult)
54   Ветка SearchSuccess
55     Записывает в FindPathStatus значение DT_SUCCESS
56     Выходит из ближайшего цикла или switch — break;
57   Ветка SearchFail
58     Записывает в FindPathStatus значение DT_FAILURE
59     Выходит из ближайшего цикла или switch — break;
60   Ветка GoalUnreachable
61     Записывает в FindPathStatus значение DT_SUCCESS | DT_PARTIAL_RESULT
62     Выходит из ближайшего цикла или switch — break;
63   Ветка InfiniteLoop
64     Записывает в FindPathStatus значение DT_FAILURE | DT_INVALID_CYCLE_PATH
67 Если (Algo.HasReachMaxSearchNodes(Filter))
69   Обновляет FindPathStatus операцией |= с DT_OUT_OF_NODES
72 Возвращает FindPathStatus
```

<a id="sym-1160492"></a>

## FRecastAStarResult::SetPathInfo

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 77 · function

```
dtPolyRef FRecastAStarResult::SetPathInfo(const int32 Index,const FRecastAStarSearchNode & SearchNode)
```

AST · строки 77–85

```
79 Записывает в data[Index].ref значение SearchNode.NodeRef
80 Записывает в data[Index].cost значение SearchNode.TotalCost
81 Записывает в data[Index].pos[0] значение SearchNode.Position[0]
82 Записывает в data[Index].pos[1] значение SearchNode.Position[1]
83 Записывает в data[Index].pos[2] значение SearchNode.Position[2]
84 Возвращает SearchNode.NodeRef
```

<a id="sym-1160493"></a>

## FRecastGraphAStarFilter::FRecastGraphAStarFilter

Source/Runtime/AIModule/Private/Navigation/RecastGraphAStar.cpp, строка 87 · function

```
FRecastGraphAStarFilter::FRecastGraphAStarFilter(FRecastGraphWrapper & InRecastGraphWrapper,const FRecastQueryFilter & InFilter,const uint32 InMaxSearchNodes,const FVector::FReal InCostLimit,const UObject * Owner)
```

AST · строки 87–95

```
88 Инициализирует — : Filter{ InFilter } , LinkFilter{ FNavigationSystem::GetCurrent<UNavigationSystemV1>(InRecastGraphWrapper.GetRecastNavMeshActor()->GetWorld()), Owner } , RecastGraphWrapper{ InRecastGraphWrapper } , MaxSearchNodes{ InMaxSearchNodes } , CostLimit{ InCostLimit }
94 Вызывает InRecastGraphWrapper.BindFilter(*this)
```

<a id="sym-1160494"></a>

## FActorPerceptionInfo::Merge

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 29 · function

```
void FActorPerceptionInfo::Merge(const FActorPerceptionInfo & Other)
```

AST · строки 29–38

```
31 Цикл — for (uint32 Index = 0; Index < FAISenseID::GetSize(); ++Index)
33   Если (LastSensedStimuli[Index].GetAge() > Other.LastSensedStimuli[Index].GetAge())
35     Записывает в LastSensedStimuli[Index] значение Other.LastSensedStimuli[Index]
```

<a id="sym-1160495"></a>

## FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 43 · function

```
FActorPerceptionBlueprintInfo::FActorPerceptionBlueprintInfo(const FActorPerceptionInfo & Info)
```

AST · строки 43–49

```
45 Записывает в Target значение Info.Target.Get()
46 Записывает в LastSensedStimuli значение Info.LastSensedStimuli
47 Записывает в bIsHostile значение Info.bIsHostile
48 Записывает в bIsFriendly значение Info.bIsFriendly
```

<a id="sym-1160496"></a>

## FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 54 · function

```
FActorPerceptionUpdateInfo::FActorPerceptionUpdateInfo(const int32 InTargetId,const TWeakObjectPtr<AActor> & InTarget,const FAIStimulus & InStimulus)
```

AST · строки 54–59

```
55 Инициализирует — : TargetId(InTargetId) , Target(InTarget) , Stimulus(InStimulus)
58 Пустое тело функции.
```

<a id="sym-1160497"></a>

## UAIPerceptionComponent::UAIPerceptionComponent

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 66 · function

```
UAIPerceptionComponent::UAIPerceptionComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 66–72

```
67 Инициализирует — : Super(ObjectInitializer) , PerceptionListenerId(FPerceptionListenerID::InvalidID()) , bCleanedUp(false)
71 Записывает в bForgetStaleActors значение GET_AI_CONFIG_VAR(bForgetStaleActors)
```

<a id="sym-1160498"></a>

## UAIPerceptionComponent::RequestStimuliListenerUpdate

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 74 · function

```
void UAIPerceptionComponent::RequestStimuliListenerUpdate()
```

AST · строки 74–81

```
76 Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
77 Если (AIPerceptionSys != nullptr)
79   Вызывает AIPerceptionSys->UpdateListener(*this)
```

<a id="sym-1160499"></a>

## __anon768fbc700111::FConfigOfSenseID::FConfigOfSenseID

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 87 · function

```
__anon768fbc700111::FConfigOfSenseID::FConfigOfSenseID(const FAISenseID & InSenseID)
```

AST · строки 87–89

```
88 Инициализирует — : SenseID(InSenseID)
89 Пустое тело функции.
```

<a id="sym-1160500"></a>

## __anon768fbc700111::FConfigOfSenseID::operator ()

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 91 · function

```
bool __anon768fbc700111::FConfigOfSenseID::operator ()(const UAISenseConfig * SenseConfig) const
```

AST · строки 91–94

```
93 Возвращает SenseConfig && SenseConfig->GetSenseID() == SenseID
```

<a id="sym-1160501"></a>

## UAIPerceptionComponent::GetSenseConfig

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 100 · function

```
const UAISenseConfig * UAIPerceptionComponent::GetSenseConfig(const FAISenseID & SenseID) const
```

AST · строки 100–104

```
102 Объявляет — int32 ConfigIndex = SensesConfig.IndexOfByPredicate(FConfigOfSenseID(SenseID));
103 Возвращает ConfigIndex != INDEX_NONE ? SensesConfig[ConfigIndex] : nullptr
```

<a id="sym-1160502"></a>

## UAIPerceptionComponent::GetSenseConfig

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 106 · function

```
UAISenseConfig * UAIPerceptionComponent::GetSenseConfig(const FAISenseID & SenseID)
```

AST · строки 106–110

```
108 Объявляет — int32 ConfigIndex = SensesConfig.IndexOfByPredicate(FConfigOfSenseID(SenseID));
109 Возвращает ConfigIndex != INDEX_NONE ? SensesConfig[ConfigIndex] : nullptr
```

<a id="sym-1160503"></a>

## UAIPerceptionComponent::PostInitProperties

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 112 · function

```
void UAIPerceptionComponent::PostInitProperties()
```

AST · строки 112–120

```
114 Вызывает Super::PostInitProperties()
116 Если (DominantSense)
118   Записывает в DominantSenseID значение UAISense::GetSenseID(DominantSense)
```

<a id="sym-1160504"></a>

## UAIPerceptionComponent::ConfigureSense

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 122 · function

```
void UAIPerceptionComponent::ConfigureSense(UAISenseConfig & Config)
```

AST · строки 122–158

```
125 Объявляет — bool bIsNewConfig = true;
126 Перебор — for (TObjectPtr<UAISenseConfig>& SenseConfig : SensesConfig)
128   Если (SenseConfig != nullptr && SenseConfig->GetClass() == Config.GetClass())
130     Записывает в SenseConfig значение &Config
131     Записывает в bIsNewConfig значение false
132     Выходит из ближайшего цикла или switch — break;
136 Если (bIsNewConfig)
138   Вызывает SensesConfig.Add(&Config)
141 Если (IsRegistered())
143   Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
144   Если (AIPerceptionSys != nullptr)
146     Если (bIsNewConfig)
148       Вызывает RegisterSenseConfig(Config, *AIPerceptionSys)
150     Иначе
152       Вызывает SetMaxStimulusAge(Config.GetSenseID(), Config.GetMaxAge())
154     Вызывает AIPerceptionSys->OnListenerConfigUpdated(Config.GetSenseID(), *this)
```

<a id="sym-1160505"></a>

## UAIPerceptionComponent::GetSensesConfigIterator

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 160 · function

```
UAIPerceptionComponent::TAISenseConfigConstIterator UAIPerceptionComponent::GetSensesConfigIterator() const
```

AST · строки 160–163

```
162 Возвращает ToRawPtrTArrayUnsafe(SensesConfig).CreateConstIterator()
```

<a id="sym-1160506"></a>

## UAIPerceptionComponent::SetMaxStimulusAge

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 165 · function

```
void UAIPerceptionComponent::SetMaxStimulusAge(const FAISenseID SenseID,float MaxAge)
```

AST · строки 165–180

```
167 Если (!ensureMsgf(SenseID.IsValid(), TEXT("Sense must exist to update max age")))
169   Завершает вызов без значения
172 Если (MaxActiveAge.IsValidIndex(SenseID) == false)
174   Вызывает MaxActiveAge.AddUninitialized(SenseID - MaxActiveAge.Num() + 1)
176 Записывает в MaxActiveAge[SenseID] значение MaxAge
```

<a id="sym-1160507"></a>

## UAIPerceptionComponent::OnRegister

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 182 · function

```
void UAIPerceptionComponent::OnRegister()
```

AST · строки 182–232

```
184 Вызывает Super::OnRegister()
186 Записывает в bCleanedUp значение false
188 Объявляет — AActor* Owner = GetOwner();
189 Если (Owner)
191   Вызывает Owner->OnEndPlay.AddUniqueDynamic(this, &UAIPerceptionComponent::OnOwnerEndPlay)
194 Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
195 Если (AIPerceptionSys != nullptr)
197   Вызывает PerceptionFilter.Clear()
199   Если (SensesConfig.Num() > 0)
202     Перебор — for (auto SenseConfig : SensesConfig)
204       Если (SenseConfig)
206         Вызывает RegisterSenseConfig(*SenseConfig, *AIPerceptionSys)
210     Вызывает AIPerceptionSys->UpdateListener(*this)
214 Записывает в AIOwner значение Cast<AAIController>(Owner)
215 Если (AIOwner)
217   Если (AIOwner->GetAIPerceptionComponent() == nullptr)
221     Вызывает AIOwner->SetPerceptionComponent(*this)
223   Иначе
225     Вызывает ensure(AIOwner->GetAIPerceptionComponent() == this || (AIOwner->GetWorld() && AIOwner->GetWorld()->WorldType != EWorldType::Editor))
228 Иначе
228   Если (Owner)
230     Вызывает UE_CVLOG_UELOG(Owner->GetWorld() && (Owner->GetWorld()->WorldType != EWorldType::Editor), Owner, LogAIPerception, Log, TEXT("%s: Owner %s is not an AIController so make sure you bind to OnPerceptionUpdated, otherwise you won't get notified about updated actor perception events"), ANSI_TO_TCHAR(__FUNCTION__), *Owner->GetName())
```

<a id="sym-1160508"></a>

## UAIPerceptionComponent::RegisterSenseConfig

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 234 · function

```
void UAIPerceptionComponent::RegisterSenseConfig(const UAISenseConfig & SenseConfig,UAIPerceptionSystem & AIPerceptionSys)
```

AST · строки 234–250

```
236 Объявляет — const TSubclassOf<UAISense> SenseImplementation = SenseConfig.GetSenseImplementation();
237 Если (SenseImplementation)
240   Объявляет — const FAISenseID SenseID = AIPerceptionSys.RegisterSenseClass(SenseImplementation);
241   Вызывает check(SenseID.IsValid())
243   Если (SenseConfig.GetStartsEnabled())
245     Вызывает PerceptionFilter.AcceptChannel(SenseID)
248   Вызывает SetMaxStimulusAge(SenseID, SenseConfig.GetMaxAge())
```

<a id="sym-1160509"></a>

## UAIPerceptionComponent::OnUnregister

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 252 · function

```
void UAIPerceptionComponent::OnUnregister()
```

AST · строки 252–256

```
254 Вызывает CleanUp()
255 Вызывает Super::OnUnregister()
```

<a id="sym-1160510"></a>

## UAIPerceptionComponent::OnOwnerEndPlay

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 258 · function

```
void UAIPerceptionComponent::OnOwnerEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

AST · строки 258–264

```
260 Если (EndPlayReason != EEndPlayReason::EndPlayInEditor && EndPlayReason != EEndPlayReason::Quit)
262   Вызывает CleanUp()
```

<a id="sym-1160511"></a>

## UAIPerceptionComponent::CleanUp

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 266 · function

```
void UAIPerceptionComponent::CleanUp()
```

AST · строки 266–294

```
268 Если (bCleanedUp == false)
270   Вызывает ForgetAll()
272   Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
273   Если (AIPerceptionSys != nullptr)
275     Вызывает AIPerceptionSys->UnregisterListener(*this)
276     Объявляет — AActor* MutableBodyActor = GetMutableBodyActor();
277     Если (MutableBodyActor)
279       Вызывает AIPerceptionSys->UnregisterSource(*MutableBodyActor)
283   Если (HasAnyFlags(RF_BeginDestroyed) == false)
285     Объявляет — AActor* Owner = GetOwner();
286     Если (Owner != nullptr)
288       Вызывает Owner->OnEndPlay.RemoveDynamic(this, &UAIPerceptionComponent::OnOwnerEndPlay)
292   Записывает в bCleanedUp значение true
```

<a id="sym-1160512"></a>

## UAIPerceptionComponent::BeginDestroy

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 296 · function

```
void UAIPerceptionComponent::BeginDestroy()
```

AST · строки 296–303

```
298 Если (!HasAnyFlags(RF_ClassDefaultObject))
300   Вызывает CleanUp()
302 Вызывает Super::BeginDestroy()
```

<a id="sym-1160513"></a>

## UAIPerceptionComponent::UpdatePerceptionAllowList

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 305 · function

```
void UAIPerceptionComponent::UpdatePerceptionAllowList(const FAISenseID Channel,const bool bNewValue)
```

AST · строки 305–321

```
309 Если (GetSenseConfig(Channel) == nullptr)
311   Вызывает UE_VLOG_UELOG(GetOwner(), LogAIPerception, Warning, TEXT("%s: %s: Channel has no Sense Config. Bailing out!!"), ANSI_TO_TCHAR(__FUNCTION__), *Channel.Name.ToString())
312   Завершает вызов без значения
315 Объявляет — const bool bCurrentValue = PerceptionFilter.ShouldRespondToChannel(Channel);
316 Если (bNewValue != bCurrentValue)
318   Операция — bNewValue ? PerceptionFilter.AcceptChannel(Channel) : PerceptionFilter.FilterOutChannel(Channel)
319   Вызывает RequestStimuliListenerUpdate()
```

<a id="sym-1160514"></a>

## UAIPerceptionComponent::GetFilteredActors

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 323 · function

```
bool UAIPerceptionComponent::GetFilteredActors(const TFunctionRef<bool (const FActorPerceptionInfo &)> & Predicate,TArray<AActor * > & OutActors) const
```

AST · строки 323–344

```
325 Объявляет — bool bDeadDataFound = false;
327 Вызывает OutActors.Reserve(PerceptualData.Num())
328 Цикл — for (FActorPerceptionContainer::TConstIterator DataIt = GetPerceptualDataConstIterator(); DataIt; ++DataIt)
330   Объявляет — const FActorPerceptionInfo& ActorPerceptionInfo = DataIt->Value;
331   Если (Predicate(ActorPerceptionInfo))
333     Если (AActor* Actor = ActorPerceptionInfo.Target.Get())
335       Вызывает OutActors.Add(Actor)
337     Иначе
339       Записывает в bDeadDataFound значение true
343 Возвращает bDeadDataFound
```

<a id="sym-1160515"></a>

## UAIPerceptionComponent::GetHostileActors

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 346 · function

```
void UAIPerceptionComponent::GetHostileActors(TArray<AActor * > & OutActors) const
```

AST · строки 346–358

```
348 Объявляет — const bool bDeadDataFound = GetFilteredActors([](const FActorPerceptionInfo& ActorPerceptionInfo) { return (ActorPerceptionInfo.bIsHostile && ActorPerceptionInfo.HasAnyKnownStimulus()); }, OutActors);
352 Если (bDeadDataFound)
354   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(const_cast<UAIPerceptionComponent*>(this), &UAIPerceptionComponent::RemoveDeadData), GET_STATID(STAT_FSimpleDelegateGraphTask_RequestingRemovalOfDeadPerceptionData), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1160516"></a>

## UAIPerceptionComponent::GetHostileActors::__anon768fbc700202

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 348 · function

```
UAIPerceptionComponent::GetHostileActors::__anon768fbc700202(const FActorPerceptionInfo& ActorPerceptionInfo)
```

Лямбда AST · строки 348–350

```
348 Захват лямбды — []
349 Возвращает (ActorPerceptionInfo.bIsHostile && ActorPerceptionInfo.HasAnyKnownStimulus())
```

<a id="sym-1160517"></a>

## UAIPerceptionComponent::GetHostileActorsBySense

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 360 · function

```
void UAIPerceptionComponent::GetHostileActorsBySense(TSubclassOf<UAISense> SenseToFilterBy,TArray<AActor * > & OutActors) const
```

AST · строки 360–380

```
362 Объявляет — const FAISenseID SenseIdFilter = UAISense::GetSenseID(SenseToFilterBy);
364 Если (SenseIdFilter == FAISenseID::InvalidID())
366   Вызывает UE_VLOG(GetOwner(), LogAIPerception, Warning, TEXT("UAIPerceptionComponent::GetHostileActorsBySense called with an invalid or yet unregistered sense. Bailing out."))
367   Завершает вызов без значения
370 Объявляет — const bool bDeadDataFound = GetFilteredActors([SenseIdFilter](const FActorPerceptionInfo& ActorPerceptionInfo) { return (ActorPerceptionInfo.bIsHostile && ActorPerceptionInfo.HasKnownStimulusOfSense(SenseIdFilter)); }, OutActors);
374 Если (bDeadDataFound)
376   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(const_cast<UAIPerceptionComponent*>(this), &UAIPerceptionComponent::RemoveDeadData), GET_STATID(STAT_FSimpleDelegateGraphTask_RequestingRemovalOfDeadPerceptionData), nullptr, ENamedThreads::GameThread)
```

<a id="sym-1160518"></a>

## UAIPerceptionComponent::GetHostileActorsBySense::__anon768fbc700302

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 370 · function

```
UAIPerceptionComponent::GetHostileActorsBySense::__anon768fbc700302(const FActorPerceptionInfo& ActorPerceptionInfo)
```

Лямбда AST · строки 370–372

```
370 Захват лямбды — [SenseIdFilter]
371 Возвращает (ActorPerceptionInfo.bIsHostile && ActorPerceptionInfo.HasKnownStimulusOfSense(SenseIdFilter))
```

<a id="sym-1160519"></a>

## UAIPerceptionComponent::GetFreshestTrace

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 382 · function

```
const FActorPerceptionInfo * UAIPerceptionComponent::GetFreshestTrace(const FAISenseID Sense) const
```

AST · строки 382–421

```
385 Объявляет — float BestAge = FAIStimulus::NeverHappenedAge;
386 Объявляет — const FActorPerceptionInfo* Result = nullptr;
388 Объявляет — bool bDeadDataFound = false;
390 Цикл — for (FActorPerceptionContainer::TConstIterator DataIt = GetPerceptualDataConstIterator(); DataIt; ++DataIt)
392   Объявляет — const FActorPerceptionInfo* Info = &DataIt->Value;
393   Объявляет — const float Age = Info->LastSensedStimuli[Sense].GetAge();
394   Если (Age < BestAge)
396     Если (Info->Target.IsValid())
398       Записывает в BestAge значение Age
399       Записывает в Result значение Info
400       Если (BestAge == 0.f)
403         Выходит из ближайшего цикла или switch — break;
406     Иначе
408       Записывает в bDeadDataFound значение true
413 Если (bDeadDataFound)
415   Вызывает FSimpleDelegateGraphTask::CreateAndDispatchWhenReady( FSimpleDelegateGraphTask::FDelegate::CreateUObject(const_cast<UAIPerceptionComponent*>(this), &UAIPerceptionComponent::RemoveDeadData), GET_STATID(STAT_FSimpleDelegateGraphTask_RequestingRemovalOfDeadPerceptionData), nullptr, ENamedThreads::GameThread)
420 Возвращает Result
```

<a id="sym-1160520"></a>

## UAIPerceptionComponent::SetDominantSense

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 423 · function

```
void UAIPerceptionComponent::SetDominantSense(TSubclassOf<UAISense> InDominantSense)
```

AST · строки 423–435

```
425 Если (DominantSense != InDominantSense)
427   Записывает в DominantSense значение InDominantSense
428   Записывает в DominantSenseID значение UAISense::GetSenseID(InDominantSense)
430   Цикл — for (FActorPerceptionContainer::TIterator DataIt = GetPerceptualDataIterator(); DataIt; ++DataIt)
432     Записывает в DataIt->Value.DominantSense значение DominantSenseID
```

<a id="sym-1160521"></a>

## UAIPerceptionComponent::GetTeamIdentifier

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 437 · function

```
FGenericTeamId UAIPerceptionComponent::GetTeamIdentifier() const
```

AST · строки 437–440

```
439 Возвращает FGenericTeamId::GetTeamIdentifier(GetOwner())
```

<a id="sym-1160522"></a>

## UAIPerceptionComponent::GetActorLocation

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 442 · function

```
FVector UAIPerceptionComponent::GetActorLocation(const AActor & Actor) const
```

AST · строки 442–447

```
445 Объявляет — const FActorPerceptionInfo* ActorInfo = GetActorInfo(Actor);
446 Возвращает ActorInfo ? ActorInfo->GetLastStimulusLocation() : FAISystem::InvalidLocation
```

<a id="sym-1160523"></a>

## UAIPerceptionComponent::GetLocationAndDirection

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 449 · function

```
void UAIPerceptionComponent::GetLocationAndDirection(FVector & Location,FVector & Direction) const
```

AST · строки 449–458

```
451 Объявляет — const AActor* OwnerActor = Cast<AActor>(GetOuter());
452 Если (OwnerActor != nullptr)
454   Объявляет — FRotator ViewRotation(ForceInitToZero);
455   Вызывает OwnerActor->GetActorEyesViewPoint(Location, ViewRotation)
456   Записывает в Direction значение ViewRotation.Vector()
```

<a id="sym-1160524"></a>

## UAIPerceptionComponent::GetBodyActor

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 460 · function

```
const AActor * UAIPerceptionComponent::GetBodyActor() const
```

AST · строки 460–469

```
462 Объявляет — const AController* OwnerController = Cast<AController>(GetOuter());
463 Если (OwnerController != nullptr)
465   Возвращает OwnerController->GetPawn()
468 Возвращает Cast<AActor>(GetOuter())
```

<a id="sym-1160525"></a>

## UAIPerceptionComponent::GetMutableBodyActor

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 471 · function

```
AActor * UAIPerceptionComponent::GetMutableBodyActor()
```

AST · строки 471–474

```
473 Возвращает const_cast<AActor*>(GetBodyActor())
```

<a id="sym-1160526"></a>

## UAIPerceptionComponent::RegisterStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 476 · function

```
void UAIPerceptionComponent::RegisterStimulus(AActor * Source,const FAIStimulus & Stimulus)
```

AST · строки 476–480

```
478 Объявляет — FStimulusToProcess& StimulusToProcess = StimuliToProcess.Add_GetRef(FStimulusToProcess(Source, Stimulus));
479 Вызывает StimulusToProcess.Stimulus.SetExpirationAge(MaxActiveAge[int32(Stimulus.Type)])
```

<a id="sym-1160527"></a>

## UAIPerceptionComponent::ProcessStimuli

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 482 · function

```
void UAIPerceptionComponent::ProcessStimuli()
```

AST · строки 482–625

```
484 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PercepComp_ProcessStimuli)
486 Если (StimuliToProcess.Num() == 0)
488   Вызывает UE_VLOG(GetOwner(), LogAIPerception, Warning, TEXT("UAIPerceptionComponent::ProcessStimuli called without any Stimuli to process"))
489   Завершает вызов без значения
492 Объявляет — const bool bBroadcastEveryTargetUpdate = OnTargetPerceptionUpdated.IsBound();
493 Объявляет — const bool bBroadcastEveryTargetInfoUpdate = OnTargetPerceptionInfoUpdated.IsBound();
495 Объявляет — TArray<FStimulusToProcess> ProcessingStimuli = MoveTemp(StimuliToProcess);
496 Объявляет — TArray<AActor*> UpdatedActors;
497 Вызывает UpdatedActors.Reserve(ProcessingStimuli.Num())
498 Объявляет — TArray<AActor*> ActorsToForget;
499 Вызывает ActorsToForget.Reserve(ProcessingStimuli.Num())
500 Объявляет — TArray<TObjectKey<AActor>, TInlineAllocator<8>> DataToRemove;
502 Перебор — for (FStimulusToProcess& SourcedStimulus : ProcessingStimuli)
504   Объявляет — const TObjectKey<AActor>& SourceKey = SourcedStimulus.Source;
506   Объявляет — FActorPerceptionInfo* PerceptualInfo = PerceptualData.Find(SourceKey);
507   Объявляет — AActor* SourceActor = nullptr;
509   Если (PerceptualInfo == nullptr)
511     Если (SourcedStimulus.Stimulus.WasSuccessfullySensed() == false)
515       Переходит к следующей итерации — continue;
517     Иначе
519       Записывает в SourceActor значение CastChecked<AActor>(SourceKey.ResolveObjectPtr(), ECastCheckedType::NullAllowed)
522       Если (SourceActor == nullptr)
524         Переходит к следующей итерации — continue;
528       Записывает в PerceptualInfo значение &PerceptualData.Add(SourceKey, FActorPerceptionInfo(SourceActor))
530       Записывает в PerceptualInfo->DominantSense значение DominantSenseID
532       Записывает в PerceptualInfo->bIsHostile значение (FGenericTeamId::GetAttitude(GetOwner(), SourceActor) == ETeamAttitude::Hostile)
533       Записывает в PerceptualInfo->bIsFriendly значение PerceptualInfo->bIsHostile ? false : (FGenericTeamId::GetAttitude(GetOwner(), SourceActor) == ETeamAttitude::Friendly)
537   Если (PerceptualInfo->LastSensedStimuli.Num() <= SourcedStimulus.Stimulus.Type)
539     Объявляет — const int32 NumberToAdd = SourcedStimulus.Stimulus.Type - PerceptualInfo->LastSensedStimuli.Num() + 1;
540     Вызывает PerceptualInfo->LastSensedStimuli.AddDefaulted(NumberToAdd)
543   Вызывает check(SourcedStimulus.Stimulus.Type.IsValid())
545   Объявляет — FAIStimulus& StimulusStore = PerceptualInfo->LastSensedStimuli[SourcedStimulus.Stimulus.Type];
546   Объявляет — const bool bActorInfoUpdated = SourcedStimulus.Stimulus.WantsToNotifyOnlyOnPerceptionChange() == false || SourcedStimulus.Stimulus.WasSuccessfullySensed() != StimulusStore.WasSuccessfullySensed();
549   Объявляет — bool bRequiresUpdate = bActorInfoUpdated;
551   Если (SourcedStimulus.Stimulus.WasSuccessfullySensed())
553     Обновляет bRequiresUpdate операцией |= с ConditionallyStoreSuccessfulStimulus(StimulusStore, SourcedStimulus.Stimulus)
556   Иначе
556     Если (StimulusStore.IsExpired() == false)
558       Если (bActorInfoUpdated)
562         Вызывает StimulusStore.MarkNoLongerSensed()
563         Вызывает StimulusStore.SetStimulusAge(0)
566     Иначе
568       Вызывает HandleExpiredStimulus(StimulusStore)
570       Если (bForgetStaleActors && !PerceptualInfo->HasAnyCurrentStimulus())
572         Если (AActor* ActorToForget = PerceptualInfo->Target.Get())
574           Вызывает ActorsToForget.Add(ActorToForget)
580   Если (bRequiresUpdate)
583     Записывает в SourceActor значение (SourceActor == nullptr) ? CastChecked<AActor>(SourceKey.ResolveObjectPtr(), ECastCheckedType::NullAllowed) : SourceActor
584     Если (SourceActor == nullptr)
586       Вызывает DataToRemove.Add(SourceKey)
588     Иначе
590       Вызывает UpdatedActors.AddUnique(SourceActor)
591       Если (bBroadcastEveryTargetUpdate)
593         Вызывает OnTargetPerceptionUpdated.Broadcast(SourceActor, StimulusStore)
597     Если (bBroadcastEveryTargetInfoUpdate)
599       Вызывает OnTargetPerceptionInfoUpdated.Broadcast(FActorPerceptionUpdateInfo(GetTypeHash(SourceKey), PerceptualInfo->Target, StimulusStore))
604 Если (UpdatedActors.Num() > 0)
606   Если (AIOwner != nullptr)
608     Вызывает AIOwner->ActorsPerceptionUpdated(UpdatedActors)
611   Вызывает OnPerceptionUpdated.Broadcast(UpdatedActors)
615 Перебор — for (AActor* ActorToForget : ActorsToForget)
617   Вызывает ForgetActor(ActorToForget)
621 Перебор — for (const TObjectKey<AActor>& SourceKey : DataToRemove)
623   Вызывает PerceptualData.Remove(SourceKey)
```

<a id="sym-1160528"></a>

## UAIPerceptionComponent::RefreshStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 627 · function

```
void UAIPerceptionComponent::RefreshStimulus(FAIStimulus & StimulusStore,const FAIStimulus & NewStimulus)
```

Передаёт управление ConditionallyStoreSuccessfulStimulus с аргументами StimulusStore, NewStimulus. Сам вызов записан как отдельная инструкция.

AST · строки 627–630

```
629 Вызывает ConditionallyStoreSuccessfulStimulus(StimulusStore, NewStimulus)
```

<a id="sym-1160529"></a>

## UAIPerceptionComponent::ConditionallyStoreSuccessfulStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 632 · function

```
bool UAIPerceptionComponent::ConditionallyStoreSuccessfulStimulus(FAIStimulus & StimulusStore,const FAIStimulus & NewStimulus)
```

AST · строки 632–643

```
637 Если (NewStimulus.GetAge() <= StimulusStore.GetAge() || StimulusStore.Strength < NewStimulus.Strength)
639   Записывает в StimulusStore значение NewStimulus
642 Возвращает false
```

<a id="sym-1160530"></a>

## UAIPerceptionComponent::HandleExpiredStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 645 · function

```
void UAIPerceptionComponent::HandleExpiredStimulus(FAIStimulus & StimulusStore)
```

AST · строки 645–648

```
647 Вызывает ensure(StimulusStore.IsExpired() == true)
```

<a id="sym-1160531"></a>

## UAIPerceptionComponent::AgeStimuli

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 650 · function

```
bool UAIPerceptionComponent::AgeStimuli(const float ConstPerceptionAgingRate)
```

AST · строки 650–677

```
652 Объявляет — bool bExpiredStimuli = false;
654 Цикл — for (FActorPerceptionContainer::TIterator It(PerceptualData); It; ++It)
656   Объявляет — FActorPerceptionInfo& ActorPerceptionInfo = It->Value;
658   Перебор — for (FAIStimulus& Stimulus : ActorPerceptionInfo.LastSensedStimuli)
661     Если (Stimulus.AgeStimulus(ConstPerceptionAgingRate) == false && (Stimulus.IsActive() || Stimulus.WantsToNotifyOnlyOnPerceptionChange()) && Stimulus.IsExpired() == false)
665       Объявляет — AActor* TargetActor = ActorPerceptionInfo.Target.Get();
666       Если (TargetActor)
668         Вызывает Stimulus.MarkExpired()
669         Вызывает RegisterStimulus(TargetActor, Stimulus)
670         Записывает в bExpiredStimuli значение true
676 Возвращает bExpiredStimuli
```

<a id="sym-1160532"></a>

## UAIPerceptionComponent::ForgetActor

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 679 · function

```
void UAIPerceptionComponent::ForgetActor(AActor * ActorToForget)
```

AST · строки 679–697

```
681 Если (PerceptualData.Num() > 0)
683   Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
684   Если (AIPerceptionSys != nullptr && ActorToForget != nullptr)
686     Вызывает AIPerceptionSys->OnListenerForgetsActor(*this, *ActorToForget)
689   Объявляет — const int32 NumRemoved = PerceptualData.Remove(ActorToForget);
692   Если (NumRemoved > 0 && OnTargetPerceptionForgotten.IsBound())
694     Вызывает OnTargetPerceptionForgotten.Broadcast(ActorToForget)
```

<a id="sym-1160533"></a>

## UAIPerceptionComponent::ForgetAll

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 699 · function

```
void UAIPerceptionComponent::ForgetAll()
```

AST · строки 699–723

```
701 Если (PerceptualData.Num() > 0)
703   Объявляет — UAIPerceptionSystem* AIPerceptionSys = UAIPerceptionSystem::GetCurrent(GetWorld());
704   Если (AIPerceptionSys != nullptr)
706     Вызывает AIPerceptionSys->OnListenerForgetsAll(*this)
710   Если (OnTargetPerceptionForgotten.IsBound())
712     Цикл — for (FActorPerceptionContainer::TConstIterator DataIt = GetPerceptualDataConstIterator(); DataIt; ++DataIt)
714       Если (AActor* ActorToForget = DataIt.Value().Target.Get())
716         Вызывает OnTargetPerceptionForgotten.Broadcast(ActorToForget)
721   Вызывает PerceptualData.Reset()
```

<a id="sym-1160534"></a>

## UAIPerceptionComponent::GetYoungestStimulusAge

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 725 · function

```
float UAIPerceptionComponent::GetYoungestStimulusAge(const AActor & Source) const
```

AST · строки 725–747

```
727 Объявляет — const FActorPerceptionInfo* Info = GetActorInfo(Source);
728 Если (Info == nullptr)
730   Возвращает FAIStimulus::NeverHappenedAge
733 Объявляет — float SmallestAge = FAIStimulus::NeverHappenedAge;
734 Цикл — for (int32 SenseID = 0; SenseID < Info->LastSensedStimuli.Num(); ++SenseID)
736   Если (Info->LastSensedStimuli[SenseID].WasSuccessfullySensed())
738     Объявляет — float SenseAge = Info->LastSensedStimuli[SenseID].GetAge();
739     Если (SenseAge < SmallestAge)
741       Записывает в SmallestAge значение SenseAge
746 Возвращает SmallestAge
```

<a id="sym-1160535"></a>

## UAIPerceptionComponent::HasAnyActiveStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 749 · function

```
bool UAIPerceptionComponent::HasAnyActiveStimulus(const AActor & Source) const
```

AST · строки 749–758

```
751 Объявляет — const FActorPerceptionInfo* Info = GetActorInfo(Source);
752 Если (Info == nullptr)
754   Возвращает false
757 Возвращает Info->HasAnyKnownStimulus()
```

<a id="sym-1160536"></a>

## UAIPerceptionComponent::HasAnyCurrentStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 760 · function

```
bool UAIPerceptionComponent::HasAnyCurrentStimulus(const AActor & Source) const
```

AST · строки 760–769

```
762 Объявляет — const FActorPerceptionInfo* Info = GetActorInfo(Source);
763 Если (Info == nullptr)
765   Возвращает false
768 Возвращает Info->HasAnyCurrentStimulus()
```

<a id="sym-1160537"></a>

## UAIPerceptionComponent::HasActiveStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 771 · function

```
bool UAIPerceptionComponent::HasActiveStimulus(const AActor & Source,const FAISenseID Sense) const
```

AST · строки 771–779

```
773 Объявляет — const FActorPerceptionInfo* Info = GetActorInfo(Source);
774 Возвращает (Info && Info->LastSensedStimuli.IsValidIndex(Sense) && Info->LastSensedStimuli[Sense].WasSuccessfullySensed() && Info->LastSensedStimuli[Sense].GetAge() < FAIStimulus::NeverHappenedAge && (Info->LastSensedStimuli[Sense].GetAge() <= MaxActiveAge[Sense] || MaxActiveAge[Sense] == 0.f))
```

<a id="sym-1160538"></a>

## UAIPerceptionComponent::RemoveDeadData

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 781 · function

```
void UAIPerceptionComponent::RemoveDeadData()
```

AST · строки 781–790

```
783 Цикл — for (FActorPerceptionContainer::TIterator It(PerceptualData); It; ++It)
785   Если (It->Value.Target.IsValid() == false)
787     Вызывает It.RemoveCurrent()
```

<a id="sym-1160539"></a>

## UAIPerceptionComponent::GetPerceivedHostileActors

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 795 · function

```
void UAIPerceptionComponent::GetPerceivedHostileActors(TArray<AActor * > & OutActors) const
```

Передаёт управление GetHostileActors с аргументами OutActors. Сам вызов записан как отдельная инструкция.

AST · строки 795–798

```
797 Вызывает GetHostileActors(OutActors)
```

<a id="sym-1160540"></a>

## UAIPerceptionComponent::GetPerceivedHostileActorsBySense

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 800 · function

```
void UAIPerceptionComponent::GetPerceivedHostileActorsBySense(const TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

Передаёт управление GetHostileActorsBySense с аргументами SenseToUse, OutActors. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает GetHostileActorsBySense(SenseToUse, OutActors)
```

<a id="sym-1160541"></a>

## UAIPerceptionComponent::GetCurrentlyPerceivedActors

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 805 · function

```
void UAIPerceptionComponent::GetCurrentlyPerceivedActors(TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

AST · строки 805–821

```
807 Объявляет — const FAISenseID SenseID = UAISense::GetSenseID(SenseToUse);
809 Вызывает OutActors.Reserve(PerceptualData.Num())
810 Цикл — for (FActorPerceptionContainer::TConstIterator DataIt = GetPerceptualDataConstIterator(); DataIt; ++DataIt)
812   Объявляет — const bool bCurrentlyPerceived = (SenseToUse == nullptr) ? DataIt->Value.HasAnyCurrentStimulus() : DataIt->Value.IsSenseActive(SenseID);
813   Если (bCurrentlyPerceived)
815     Если (AActor* Actor = DataIt->Value.Target.Get())
817       Вызывает OutActors.Add(Actor)
```

<a id="sym-1160542"></a>

## UAIPerceptionComponent::GetKnownPerceivedActors

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 823 · function

```
void UAIPerceptionComponent::GetKnownPerceivedActors(TSubclassOf<UAISense> SenseToUse,TArray<AActor * > & OutActors) const
```

AST · строки 823–839

```
825 Объявляет — const FAISenseID SenseID = UAISense::GetSenseID(SenseToUse);
827 Вызывает OutActors.Reserve(PerceptualData.Num())
828 Цикл — for (FActorPerceptionContainer::TConstIterator DataIt = GetPerceptualDataConstIterator(); DataIt; ++DataIt)
830   Объявляет — const bool bWasEverPerceived = (SenseToUse == nullptr) ? DataIt->Value.HasAnyKnownStimulus() : DataIt->Value.HasKnownStimulusOfSense(SenseID);
831   Если (bWasEverPerceived)
833     Если (DataIt->Value.Target.IsValid())
835       Вызывает OutActors.Add(DataIt->Value.Target.Get())
```

<a id="sym-1160543"></a>

## UAIPerceptionComponent::GetActorsPerception

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 841 · function

```
bool UAIPerceptionComponent::GetActorsPerception(AActor * Actor,FActorPerceptionBlueprintInfo & Info)
```

AST · строки 841–855

```
843 Объявляет — bool bInfoFound = false;
844 Если (Actor != nullptr && Actor->IsPendingKillPending() == false)
846   Объявляет — const FActorPerceptionInfo* PerceivedInfo = GetActorInfo(*Actor);
847   Если (PerceivedInfo)
849     Записывает в Info значение FActorPerceptionBlueprintInfo(*PerceivedInfo)
850     Записывает в bInfoFound значение true
854 Возвращает bInfoFound
```

<a id="sym-1160544"></a>

## UAIPerceptionComponent::SetSenseEnabled

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 857 · function

```
void UAIPerceptionComponent::SetSenseEnabled(TSubclassOf<UAISense> SenseClass,const bool bEnable)
```

AST · строки 857–864

```
859 Объявляет — const FAISenseID SenseID = UAISense::GetSenseID(SenseClass);
860 Если (SenseID.IsValid())
862   Вызывает UpdatePerceptionAllowList(SenseID, bEnable)
```

<a id="sym-1160545"></a>

## UAIPerceptionComponent::IsSenseEnabled

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 866 · function

```
bool UAIPerceptionComponent::IsSenseEnabled(TSubclassOf<UAISense> SenseClass) const
```

AST · строки 866–875

```
868 Объявляет — const FAISenseID SenseID = UAISense::GetSenseID(SenseClass);
869 Если (!SenseID.IsValid() || GetSenseConfig(SenseID) == nullptr)
871   Возвращает false
874 Возвращает PerceptionFilter.ShouldRespondToChannel(SenseID)
```

<a id="sym-1160546"></a>

## UAIPerceptionComponent::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 881 · function

```
void UAIPerceptionComponent::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory * DebuggerCategory) const
```

AST · строки 881–918

```
883 Если (DebuggerCategory == nullptr)
885   Завершает вызов без значения
888 Цикл — for (UAIPerceptionComponent::FActorPerceptionContainer::TConstIterator It(GetPerceptualDataConstIterator()); It; ++It)
890   Объявляет — const FActorPerceptionInfo& ActorPerceptionInfo = It->Value;
891   Объявляет — const AActor* Target = ActorPerceptionInfo.Target.Get();
892   Если (Target != nullptr)
894     Объявляет — const FVector TargetLocation = Target->GetActorLocation();
895     Перебор — for (const FAIStimulus& Stimulus : ActorPerceptionInfo.LastSensedStimuli)
897       Объявляет — const UAISenseConfig* SenseConfig = GetSenseConfig(Stimulus.Type);
898       Если (Stimulus.IsValid() && (Stimulus.IsExpired() == false) && SenseConfig)
900         Объявляет — const FString Description = FString::Printf(TEXT("%s: %.2f age:%.2f"), *SenseConfig->GetSenseName(), Stimulus.Strength, Stimulus.GetAge());
901         Объявляет — const FColor DebugColor = SenseConfig->GetDebugColor();
903         Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakePoint(Stimulus.StimulusLocation + FVector(0, 0, 30), 30.0f, DebugColor, Description))
904         Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(Stimulus.ReceiverLocation, Stimulus.StimulusLocation, DebugColor))
905         Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(TargetLocation, Stimulus.StimulusLocation, FColor::Black))
911 Перебор — for (const UAISenseConfig* SenseConfig : SensesConfig)
913   Если (SenseConfig)
915     Вызывает SenseConfig->DescribeSelfToGameplayDebugger(this, DebuggerCategory)
```

<a id="sym-1160547"></a>

## UAIPerceptionComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/Perception/AIPerceptionComponent.cpp, строка 922 · function

```
void UAIPerceptionComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 922–925

```
923 Пустое тело функции.
```

<a id="sym-1160548"></a>

## UAIPerceptionListenerInterface::UAIPerceptionListenerInterface

Source/Runtime/AIModule/Private/Perception/AIPerceptionListenerInterface.cpp, строка 7 · function

```
UAIPerceptionListenerInterface::UAIPerceptionListenerInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1160549"></a>

## UAIPerceptionStimuliSourceComponent::UAIPerceptionStimuliSourceComponent

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 10 · function

```
UAIPerceptionStimuliSourceComponent::UAIPerceptionStimuliSourceComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer) , bAutoRegisterAsSource(false)
14 Записывает в bSuccessfullyRegistered значение false
```

<a id="sym-1160550"></a>

## UAIPerceptionStimuliSourceComponent::OnRegister

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 17 · function

```
void UAIPerceptionStimuliSourceComponent::OnRegister()
```

AST с фрагментами · строки 17–36

```
19 Вызывает Super::OnRegister()
21 Ветка препроцессора — #if WITH_EDITOR
24   Если (!GIsEditor || GIsPlayInEditorWorld)
24     Операция — 
27 Вызывает RegisterAsSourceForSenses.RemoveAllSwap([](const TSubclassOf<UAISense>& SenseClass) { return SenseClass == nullptr; })
32 Если (bAutoRegisterAsSource)
34   Вызывает RegisterWithPerceptionSystem()
```

<a id="sym-1160551"></a>

## UAIPerceptionStimuliSourceComponent::OnRegister::__anonbe5108880102

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 27 · function

```
UAIPerceptionStimuliSourceComponent::OnRegister::__anonbe5108880102(const TSubclassOf<UAISense>& SenseClass)
```

Лямбда AST · строки 27–29

```
27 Захват лямбды — []
28 Возвращает SenseClass == nullptr
```

<a id="sym-1160552"></a>

## UAIPerceptionStimuliSourceComponent::RegisterWithPerceptionSystem

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 38 · function

```
void UAIPerceptionStimuliSourceComponent::RegisterWithPerceptionSystem()
```

AST · строки 38–73

```
40 Если (bSuccessfullyRegistered)
42   Завершает вызов без значения
44 Если (RegisterAsSourceForSenses.Num() == 0)
46   Записывает в bSuccessfullyRegistered значение true
47   Завершает вызов без значения
50 Объявляет — AActor* OwnerActor = GetOwner();
51 Если (OwnerActor == nullptr)
53   Завершает вызов без значения
56 Объявляет — UWorld* World = OwnerActor->GetWorld();
57 Если (World)
59   Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(World);
60   Если (PerceptionSystem)
62     Перебор — for (auto& SenseClass : RegisterAsSourceForSenses)
64       Если (SenseClass)
66         Вызывает PerceptionSystem->RegisterSourceForSenseClass(SenseClass, *OwnerActor)
67         Записывает в bSuccessfullyRegistered значение true
```

<a id="sym-1160553"></a>

## UAIPerceptionStimuliSourceComponent::RegisterForSense

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 75 · function

```
void UAIPerceptionStimuliSourceComponent::RegisterForSense(TSubclassOf<UAISense> SenseClass)
```

AST · строки 75–103

```
77 Если (!SenseClass)
79   Завершает вызов без значения
82 Объявляет — AActor* OwnerActor = GetOwner();
83 Если (OwnerActor == nullptr)
85   Завершает вызов без значения
88 Объявляет — UWorld* World = OwnerActor->GetWorld();
89 Если (World)
91   Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(World);
92   Если (PerceptionSystem)
94     Вызывает UE_CVLOG(bSuccessfullyRegistered == false && RegisterAsSourceForSenses.Num(), OwnerActor, LogAIPerception, Warning , TEXT("Registering as stimuli source for sense %s while the UAIPerceptionStimuliSourceComponent has not registered with the AIPerceptionSystem just yet. This will result in posing as a source for only this one sense.") , *SenseClass->GetName())
98     Вызывает PerceptionSystem->RegisterSourceForSenseClass(SenseClass, *OwnerActor)
99     Вызывает RegisterAsSourceForSenses.AddUnique(SenseClass)
100     Записывает в bSuccessfullyRegistered значение true
```

<a id="sym-1160554"></a>

## UAIPerceptionStimuliSourceComponent::UnregisterFromPerceptionSystem

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 105 · function

```
void UAIPerceptionStimuliSourceComponent::UnregisterFromPerceptionSystem()
```

AST · строки 105–132

```
107 Если (bSuccessfullyRegistered == false)
109   Завершает вызов без значения
112 Объявляет — AActor* OwnerActor = GetOwner();
113 Если (OwnerActor == nullptr)
115   Завершает вызов без значения
118 Объявляет — UWorld* World = OwnerActor->GetWorld();
119 Если (World)
121   Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(World);
122   Если (PerceptionSystem)
124     Перебор — for (auto& SenseClass : RegisterAsSourceForSenses)
126       Вызывает PerceptionSystem->UnregisterSource(*OwnerActor, SenseClass)
131 Записывает в bSuccessfullyRegistered значение false
```

<a id="sym-1160555"></a>

## UAIPerceptionStimuliSourceComponent::UnregisterFromSense

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 134 · function

```
void UAIPerceptionStimuliSourceComponent::UnregisterFromSense(TSubclassOf<UAISense> SenseClass)
```

AST · строки 134–158

```
136 Если (!SenseClass)
138   Завершает вызов без значения
141 Объявляет — AActor* OwnerActor = GetOwner();
142 Если (OwnerActor == nullptr)
144   Завершает вызов без значения
147 Объявляет — UWorld* World = OwnerActor->GetWorld();
148 Если (World)
150   Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(World);
151   Если (PerceptionSystem)
153     Вызывает PerceptionSystem->UnregisterSource(*OwnerActor, SenseClass)
154     Вызывает RegisterAsSourceForSenses.RemoveSingleSwap(SenseClass, EAllowShrinking::No)
155     Записывает в bSuccessfullyRegistered значение RegisterAsSourceForSenses.Num() > 0
```

<a id="sym-1160556"></a>

## UAIPerceptionStimuliSourceComponent::PostEditChangeProperty

Source/Runtime/AIModule/Private/Perception/AIPerceptionStimuliSourceComponent.cpp, строка 161 · function

```
void UAIPerceptionStimuliSourceComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 161–194

```
163 Объявляет — static const FName NAME_RegisterAsSourceForSenses = GET_MEMBER_NAME_CHECKED(UAIPerceptionStimuliSourceComponent, RegisterAsSourceForSenses);
165 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
167 Если (PropertyChangedEvent.Property != nullptr)
169   Если (PropertyChangedEvent.Property->GetFName() == NAME_RegisterAsSourceForSenses)
171     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::Duplicate)
173       Объявляет — const int32 ChangeAtIndex = PropertyChangedEvent.GetArrayIndex(NAME_RegisterAsSourceForSenses.ToString());
174       Если (ensure(ChangeAtIndex != INDEX_NONE))
177         Записывает в RegisterAsSourceForSenses[ChangeAtIndex] значение nullptr
180     Иначе
180       Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
182         Объявляет — TArray<TSubclassOf<UAISense>> TmpCopy = RegisterAsSourceForSenses;
183         Вызывает RegisterAsSourceForSenses.Empty(RegisterAsSourceForSenses.Num())
184         Перебор — for (TSubclassOf<UAISense> Sense : TmpCopy)
186           Если (Sense)
188             Вызывает RegisterAsSourceForSenses.AddUnique(Sense)
```

<a id="sym-1160557"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 28 · prototype

```
DEFINE_LOG_CATEGORY(LogAIPerception)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1160558"></a>

## UAISenseConfig::GetSenseID

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 33 · function

```
FAISenseID UAISenseConfig::GetSenseID() const
```

AST · строки 33–37

```
35 Объявляет — TSubclassOf<UAISense> SenseClass = GetSenseImplementation();
36 Возвращает UAISense::GetSenseID(SenseClass)
```

<a id="sym-1160559"></a>

## UAIPerceptionSystem::UAIPerceptionSystem

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 42 · function

```
UAIPerceptionSystem::UAIPerceptionSystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 42–50

```
43 Инициализирует — : Super(ObjectInitializer) , PerceptionAgingRate(0.3f) , bHandlePawnNotification(false) , NextStimuliAgingTick(0.) , CurrentTime(0.)
49 Вызывает StimuliSourceEndPlayDelegate.BindDynamic(this, &UAIPerceptionSystem::OnPerceptionStimuliSourceEndPlay)
```

<a id="sym-1160560"></a>

## UAIPerceptionSystem::RegisterSenseClass

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 52 · function

```
FAISenseID UAIPerceptionSystem::RegisterSenseClass(TSubclassOf<UAISense> SenseClass)
```

AST · строки 52–100

```
54 Вызывает check(SenseClass)
55 Объявляет — FAISenseID SenseID = UAISense::GetSenseID(SenseClass);
56 Если (SenseID.IsValid() == false)
58   Объявляет — UAISense* SenseCDO = GetMutableDefault<UAISense>(SenseClass);
59   Записывает в SenseID значение SenseCDO->UpdateSenseID()
61   Если (SenseID.IsValid() == false)
64     Возвращает FAISenseID::InvalidID()
68 Если (SenseID.Index >= Senses.Num())
70   Объявляет — const int32 ItemsToAdd = SenseID.Index - Senses.Num() + 1;
71   Вызывает Senses.AddZeroed(ItemsToAdd)
74 Если (Senses[SenseID] == nullptr)
76   Записывает в Senses[SenseID] значение NewObject<UAISense>(this, SenseClass)
77   Вызывает check(Senses[SenseID])
78   Обновляет bHandlePawnNotification операцией |= с Senses[SenseID]->ShouldAutoRegisterAllPawnsAsSources() || Senses[SenseID]->WantsNewPawnNotification()
80   Если (Senses[SenseID]->ShouldAutoRegisterAllPawnsAsSources())
82     Объявляет — UWorld* World = GetWorld();
83     Если (World->HasBegunPlay())
89       Вызывает World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateUObject(this, &UAIPerceptionSystem::RegisterAllPawnsAsSourcesForSense, SenseID))
95   Вызывает REDIRECT_OBJECT_TO_VLOG(Senses[SenseID], this)
96   Вызывает UE_VLOG(this, LogAIPerception, Log, TEXT("Registering sense %s"), *Senses[SenseID]->GetName())
99 Возвращает SenseID
```

<a id="sym-1160561"></a>

## UAIPerceptionSystem::GetStatId

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 102 · function

```
TStatId UAIPerceptionSystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAIPerceptionSystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAIPerceptionSystem, STATGROUP_Tickables)
```

<a id="sym-1160562"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 107 · function

```
void UAIPerceptionSystem::RegisterSource(FAISenseID SenseID,AActor & SourceActor)
```

AST · строки 107–111

```
109 Вызывает ensure(IsSenseInstantiated(SenseID))
110 Вызывает SourcesToRegister.AddUnique(FPerceptionSourceRegistration(SenseID, &SourceActor))
```

<a id="sym-1160563"></a>

## UAIPerceptionSystem::PerformSourceRegistration

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 113 · function

```
void UAIPerceptionSystem::PerformSourceRegistration()
```

AST · строки 113–135

```
115 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PerceptionSys)
117 Перебор — for (const FPerceptionSourceRegistration& PercSource : SourcesToRegister)
119   Объявляет — AActor* SourceActor = PercSource.Source.Get();
120   Если (SourceActor != nullptr && SourceActor->IsPendingKillPending() == false && Senses[PercSource.SenseID] != nullptr)
122     Вызывает Senses[PercSource.SenseID]->RegisterSource(*SourceActor)
125     Вызывает SourceActor->OnEndPlay.AddUnique(StimuliSourceEndPlayDelegate)
128     Объявляет — FPerceptionStimuliSource& StimuliSource = RegisteredStimuliSources.FindOrAdd(SourceActor);
129     Записывает в StimuliSource.SourceActor значение SourceActor
130     Вызывает StimuliSource.RelevantSenses.AcceptChannel(PercSource.SenseID)
134 Вызывает SourcesToRegister.Reset()
```

<a id="sym-1160564"></a>

## UAIPerceptionSystem::OnNewListener

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 137 · function

```
void UAIPerceptionSystem::OnNewListener(const FPerceptionListener & NewListener)
```

AST · строки 137–147

```
139 Перебор — for (UAISense* const SenseInstance : Senses)
142   Если (SenseInstance != nullptr && NewListener.HasSense(SenseInstance->GetSenseID()))
144     Вызывает SenseInstance->OnNewListener(NewListener)
```

<a id="sym-1160565"></a>

## UAIPerceptionSystem::OnListenerUpdate

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 149 · function

```
void UAIPerceptionSystem::OnListenerUpdate(const FPerceptionListener & UpdatedListener)
```

AST · строки 149–158

```
151 Перебор — for (UAISense* const SenseInstance : Senses)
153   Если (SenseInstance != nullptr)
155     Вызывает SenseInstance->OnListenerUpdate(UpdatedListener)
```

<a id="sym-1160566"></a>

## UAIPerceptionSystem::Tick

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 160 · function

```
void UAIPerceptionSystem::Tick(float DeltaSeconds)
```

AST · строки 160–241

```
162 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PerceptionSys)
163 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Overall)
164 Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(AIPerception)
170 Объявляет — UWorld* World = GEngine->GetWorldFromContextObjectChecked(GetOuter());
171 Вызывает check(World)
173 Если (World->bPlayersOnly == false)
176   Записывает в CurrentTime значение World->GetTimeSeconds()
178   Если (SourcesToRegister.Num() > 0)
180     Вызывает PerformSourceRegistration()
183   Объявляет — bool bSomeListenersNeedUpdateDueToStimuliAging = false;
184   Если (NextStimuliAgingTick <= CurrentTime)
186     Объявляет — constexpr double Precision = 1./64.;
187     Объявляет — const float AgingDt = FloatCastChecked<float>(CurrentTime - NextStimuliAgingTick, Precision);
188     Записывает в bSomeListenersNeedUpdateDueToStimuliAging значение AgeStimuli(PerceptionAgingRate + AgingDt)
189     Записывает в NextStimuliAgingTick значение CurrentTime + PerceptionAgingRate
192   Объявляет — bool bNeedsUpdate = false;
193   Перебор — for (UAISense* const SenseInstance : Senses)
195     Обновляет bNeedsUpdate операцией |= с SenseInstance != nullptr && SenseInstance->ProgressTime(DeltaSeconds)
198   Если (bNeedsUpdate)
201     Цикл — for (AIPerception::FListenerMap::TIterator ListenerIt(ListenerContainer); ListenerIt; ++ListenerIt)
203       Если (ListenerIt->Value.Listener.IsValid())
205         Вызывает ListenerIt->Value.CacheLocation()
207       Иначе
209         Вызывает OnListenerRemoved(ListenerIt->Value)
210         Вызывает ListenerIt.RemoveCurrent()
214     Перебор — for (UAISense* const SenseInstance : Senses)
216       Если (SenseInstance != nullptr)
218         Вызывает SenseInstance->Tick()
223   Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Perception_ProcessStim)
225   Объявляет — const bool bStimuliDelivered = DeliverDelayedStimuli(bNeedsUpdate ? RequiresSorting : NoNeedToSort);
227   Если (bNeedsUpdate || bStimuliDelivered || bSomeListenersNeedUpdateDueToStimuliAging)
229     Цикл — for (AIPerception::FListenerMap::TIterator ListenerIt(ListenerContainer); ListenerIt; ++ListenerIt)
231       Вызывает check(ListenerIt->Value.Listener.IsValid())
233       Если (ListenerIt->Value.HasAnyNewStimuli())
235         Вызывает ListenerIt->Value.ProcessStimuli()
```

<a id="sym-1160567"></a>

## UAIPerceptionSystem::AgeStimuli

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 243 · function

```
bool UAIPerceptionSystem::AgeStimuli(const float Amount)
```

AST · строки 243–262

```
245 Вызывает ensure(Amount >= 0.f)
246 Объявляет — bool bTagged = false;
248 Цикл — for (AIPerception::FListenerMap::TIterator ListenerIt(ListenerContainer); ListenerIt; ++ListenerIt)
250   Объявляет — FPerceptionListener& Listener = ListenerIt->Value;
251   Если (Listener.Listener.IsValid())
254     Если (Listener.Listener->AgeStimuli(Amount))
256       Вызывает Listener.MarkForStimulusProcessing()
257       Записывает в bTagged значение true
261 Возвращает bTagged
```

<a id="sym-1160568"></a>

## UAIPerceptionSystem::GetCurrent

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 264 · function

```
UAIPerceptionSystem * UAIPerceptionSystem::GetCurrent(UObject * WorldContextObject)
```

AST · строки 264–280

```
266 Объявляет — UWorld* World = Cast<UWorld>(WorldContextObject);
267 Если (World == nullptr && WorldContextObject != nullptr)
269   Записывает в World значение GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull)
272 Если (World && World->GetAISystem())
274   Объявляет — UAISystem* AISys = CastChecked<UAISystem>(World->GetAISystem());
276   Возвращает AISys->GetPerceptionSystem()
279 Возвращает nullptr
```

<a id="sym-1160569"></a>

## UAIPerceptionSystem::GetCurrent

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 282 · function

```
UAIPerceptionSystem * UAIPerceptionSystem::GetCurrent(UWorld & World)
```

AST · строки 282–293

```
284 Если (World.GetAISystem())
286   Вызывает check(Cast<UAISystem>(World.GetAISystem()))
287   Объявляет — UAISystem* AISys = (UAISystem*)(World.GetAISystem());
289   Возвращает AISys->GetPerceptionSystem()
292 Возвращает nullptr
```

<a id="sym-1160570"></a>

## UAIPerceptionSystem::UpdateListener

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 295 · function

```
void UAIPerceptionSystem::UpdateListener(UAIPerceptionComponent & Listener)
```

AST · строки 295–322

```
297 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PerceptionSys)
299 Если (!IsValid(&Listener))
301   Вызывает UnregisterListener(Listener)
302   Завершает вызов без значения
305 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerId();
307 Если (ListenerId != FPerceptionListenerID::InvalidID())
309   Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer[ListenerId];
310   Вызывает ListenerEntry.UpdateListenerProperties(Listener)
311   Вызывает OnListenerUpdate(ListenerEntry)
313 Иначе
315   Объявляет — const FPerceptionListenerID NewListenerId = FPerceptionListenerID::GetNextID();
316   Вызывает Listener.StoreListenerId(NewListenerId)
317   Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer.Add(NewListenerId, FPerceptionListener(Listener));
318   Вызывает ListenerEntry.CacheLocation()
320   Вызывает OnNewListener(ListenerContainer[NewListenerId])
```

<a id="sym-1160571"></a>

## UAIPerceptionSystem::OnListenerConfigUpdated

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 324 · function

```
void UAIPerceptionSystem::OnListenerConfigUpdated(FAISenseID SenseID,const UAIPerceptionComponent & Listener)
```

AST · строки 324–345

```
326 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PerceptionSys)
328 Если (!IsSenseInstantiated(SenseID))
330   Вызывает UE_LOGF(LogAIPerception, Warning, "Sense must exist to update its sense config")
331   Завершает вызов без значения
334 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerId();
335 Если (ListenerId == FPerceptionListenerID::InvalidID() || !ListenerContainer.Contains(ListenerId))
337   Вызывает UE_LOGF(LogAIPerception, Warning, "Listener must have a valid id to update its sense config")
338   Завершает вызов без значения
341 Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer[ListenerId];
342 Вызывает check(ListenerEntry.Listener.IsValid() && ListenerEntry.Listener.Get() == &Listener)
344 Вызывает Senses[SenseID]->OnListenerConfigUpdated(ListenerEntry)
```

<a id="sym-1160572"></a>

## UAIPerceptionSystem::UnregisterListener

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 347 · function

```
void UAIPerceptionSystem::UnregisterListener(UAIPerceptionComponent & Listener)
```

AST · строки 347–365

```
349 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_PerceptionSys)
351 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerId();
355 Если (ListenerId != FPerceptionListenerID::InvalidID() && ListenerContainer.Contains(ListenerId))
357   Вызывает check(ListenerContainer[ListenerId].Listener.IsValid() == false || ListenerContainer[ListenerId].Listener.Get() == &Listener)
359   Вызывает OnListenerRemoved(ListenerContainer[ListenerId])
360   Вызывает ListenerContainer.Remove(ListenerId)
363   Вызывает Listener.StoreListenerId(FPerceptionListenerID::InvalidID())
```

<a id="sym-1160573"></a>

## UAIPerceptionSystem::UnregisterSource

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 367 · function

```
void UAIPerceptionSystem::UnregisterSource(AActor & SourceActor,const TSubclassOf<UAISense> Sense)
```

AST · строки 367–431

```
370 Объявляет — bool bSourceWasKnown = false;
372 Объявляет — FPerceptionStimuliSource* StimuliSource = RegisteredStimuliSources.Find(&SourceActor);
373 Если (StimuliSource)
376   Записывает в bSourceWasKnown значение true
379   Если (Sense)
382     Объявляет — const FAISenseID SenseID = UAISense::GetSenseID(Sense);
383     Если (IsSenseInstantiated(SenseID) && StimuliSource->RelevantSenses.ShouldRespondToChannel(Senses[SenseID]->GetSenseID()))
385       Вызывает Senses[SenseID]->UnregisterSource(SourceActor)
386       Вызывает StimuliSource->RelevantSenses.FilterOutChannel(SenseID)
389   Иначе
392     Перебор — for (UAISense* const SenseInstance : Senses)
394       Если (SenseInstance != nullptr && StimuliSource->RelevantSenses.ShouldRespondToChannel(SenseInstance->GetSenseID()))
396         Вызывает SenseInstance->UnregisterSource(SourceActor)
399     Вызывает StimuliSource->RelevantSenses.Clear()
403   Если (StimuliSource->RelevantSenses.IsEmpty())
405     Вызывает SourceActor.OnEndPlay.Remove(StimuliSourceEndPlayDelegate)
406     Вызывает RegisteredStimuliSources.Remove(&SourceActor)
411 Цикл — for (int32 RemoveIndex = SourcesToRegister.Num() - 1; RemoveIndex >= 0; RemoveIndex--)
413   Если (SourcesToRegister[RemoveIndex].Source == &SourceActor)
416     Записывает в bSourceWasKnown значение true
419     Если (!Sense || SourcesToRegister[RemoveIndex].SenseID == UAISense::GetSenseID(Sense))
421       Вызывает SourcesToRegister.RemoveAt(RemoveIndex, EAllowShrinking::No)
427 Если (!bSourceWasKnown)
429   Вызывает UE_VLOG(this, LogAIPerception, Log, TEXT("UnregisterSource called for %s but it doesn't seem to be registered as a source"), *SourceActor.GetName())
```

<a id="sym-1160574"></a>

## UAIPerceptionSystem::OnListenerRemoved

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 433 · function

```
void UAIPerceptionSystem::OnListenerRemoved(const FPerceptionListener & NewListener)
```

AST · строки 433–442

```
435 Перебор — for (UAISense* const SenseInstance : Senses)
437   Если (SenseInstance != nullptr && NewListener.HasSense(SenseInstance->GetSenseID()))
439     Вызывает SenseInstance->OnListenerRemoved(NewListener)
```

<a id="sym-1160575"></a>

## UAIPerceptionSystem::OnListenerForgetsActor

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 444 · function

```
void UAIPerceptionSystem::OnListenerForgetsActor(const UAIPerceptionComponent & Listener,AActor & ActorToForget)
```

AST · строки 444–460

```
446 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerId();
448 Если (ListenerId != FPerceptionListenerID::InvalidID())
450   Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer[ListenerId];
452   Перебор — for (UAISense* Sense : Senses)
454     Если (Sense != nullptr && Sense->NeedsNotificationOnForgetting() && ListenerEntry.HasSense(Sense->GetSenseID()))
456       Вызывает Sense->OnListenerForgetsActor(ListenerEntry, ActorToForget)
```

<a id="sym-1160576"></a>

## UAIPerceptionSystem::OnListenerForgetsAll

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 462 · function

```
void UAIPerceptionSystem::OnListenerForgetsAll(const UAIPerceptionComponent & Listener)
```

AST · строки 462–478

```
464 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerId();
466 Если (ListenerId != FPerceptionListenerID::InvalidID())
468   Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer[ListenerId];
470   Перебор — for (UAISense* Sense : Senses)
472     Если (Sense != nullptr && Sense->NeedsNotificationOnForgetting() && ListenerEntry.HasSense(Sense->GetSenseID()))
474       Вызывает Sense->OnListenerForgetsAll(ListenerEntry)
```

<a id="sym-1160577"></a>

## UAIPerceptionSystem::RegisterDelayedStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 480 · function

```
void UAIPerceptionSystem::RegisterDelayedStimulus(FPerceptionListenerID ListenerId,float Delay,AActor * Instigator,const FAIStimulus & Stimulus)
```

AST · строки 480–488

```
482 Объявляет — FDelayedStimulus DelayedStimulus;
483 Записывает в DelayedStimulus.DeliveryTimestamp значение CurrentTime + Delay
484 Записывает в DelayedStimulus.ListenerId значение ListenerId
485 Записывает в DelayedStimulus.Instigator значение Instigator
486 Записывает в DelayedStimulus.Stimulus значение Stimulus
487 Вызывает DelayedStimuli.Add(DelayedStimulus)
```

<a id="sym-1160578"></a>

## UAIPerceptionSystem::DeliverDelayedStimuli

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 490 · function

```
bool UAIPerceptionSystem::DeliverDelayedStimuli(UAIPerceptionSystem::EDelayedStimulusSorting Sorting)
```

AST · строки 490–531

```
492 Операция — struct FTimestampSort { bool operator()(const FDelayedStimulus& A, const FDelayedStimulus& B) const { return A.DeliveryTimestamp < B.DeliveryTimestamp; } }
500 Если (DelayedStimuli.Num() <= 0)
502   Возвращает false
505 Если (Sorting == RequiresSorting)
507   Вызывает DelayedStimuli.Sort(FTimestampSort())
510 Объявляет — int Index = 0;
511 Цикл с условием — while (Index < DelayedStimuli.Num() && DelayedStimuli[Index].DeliveryTimestamp < CurrentTime)
513   Объявляет — FDelayedStimulus& DelayedStimulus = DelayedStimuli[Index];
515   Если (DelayedStimulus.ListenerId != FPerceptionListenerID::InvalidID() && ListenerContainer.Contains(DelayedStimulus.ListenerId))
517     Объявляет — FPerceptionListener& ListenerEntry = ListenerContainer[DelayedStimulus.ListenerId];
519     Вызывает check(ListenerEntry.Listener.IsValid())
522     Вызывает ListenerEntry.RegisterStimulus(DelayedStimulus.Instigator.Get(), DelayedStimulus.Stimulus)
525   Операция — ++Index
528 Вызывает DelayedStimuli.RemoveAt(0, Index, EAllowShrinking::No)
530 Возвращает Index > 0
```

<a id="sym-1160579"></a>

## UAIPerceptionSystem::DeliverDelayedStimuli::FTimestampSort::operator ()

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 494 · function

```
bool UAIPerceptionSystem::DeliverDelayedStimuli::FTimestampSort::operator ()(const FDelayedStimulus & A,const FDelayedStimulus & B) const
```

Результат определяет оператор < для левого операнда A.DeliveryTimestamp и правого операнда B.DeliveryTimestamp.

AST · строки 494–497

```
496 Возвращает A.DeliveryTimestamp < B.DeliveryTimestamp
```

<a id="sym-1160580"></a>

## UAIPerceptionSystem::MakeNoiseImpl

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 533 · function

```
void UAIPerceptionSystem::MakeNoiseImpl(AActor * NoiseMaker,float Loudness,APawn * NoiseInstigator,const FVector & NoiseLocation,float MaxRange,FName Tag)
```

AST · строки 533–548

```
535 Вызывает UE_CLOGF(NoiseMaker == nullptr && NoiseInstigator == nullptr, LogAIPerception, Warning , "UAIPerceptionSystem::MakeNoiseImpl called with both NoiseMaker and NoiseInstigator being null. Unable to resolve UWorld context!")
538 Объявляет — UWorld* World = NoiseMaker ? NoiseMaker->GetWorld() : (NoiseInstigator ? NoiseInstigator->GetWorld() : nullptr);
540 Если (World)
542   Вызывает UAIPerceptionSystem::OnEvent(World, FAINoiseEvent(NoiseInstigator ? NoiseInstigator : NoiseMaker , NoiseLocation , Loudness , MaxRange , Tag))
```

<a id="sym-1160581"></a>

## UAIPerceptionSystem::OnNewPawn

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 550 · function

```
void UAIPerceptionSystem::OnNewPawn(APawn & Pawn)
```

AST · строки 550–576

```
552 Если (bHandlePawnNotification == false)
554   Завершает вызов без значения
557 Перебор — for (UAISense* Sense : Senses)
559   Если (Sense == nullptr)
561     Переходит к следующей итерации — continue;
564   Если (Sense->WantsNewPawnNotification())
566     Вызывает Sense->OnNewPawn(Pawn)
569   Если (Sense->ShouldAutoRegisterAllPawnsAsSources())
571     Объявляет — FAISenseID SenseID = Sense->GetSenseID();
572     Вызывает check(IsSenseInstantiated(SenseID))
573     Вызывает RegisterSource(SenseID, Pawn)
```

<a id="sym-1160582"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 578 · function

```
void UAIPerceptionSystem::RegisterSource(AActor & SourceActor)
```

AST · строки 578–593

```
580 Перебор — for (UAISense* Sense : Senses)
582   Если (Sense == nullptr)
584     Переходит к следующей итерации — continue;
587   Объявляет — const FAISenseID SenseID = Sense->GetSenseID();
588   Если (IsSenseInstantiated(SenseID))
590     Вызывает RegisterSource(SenseID, SourceActor)
```

<a id="sym-1160583"></a>

## UAIPerceptionSystem::StartPlay

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 595 · function

```
void UAIPerceptionSystem::StartPlay()
```

AST · строки 595–608

```
597 Перебор — for (UAISense* Sense : Senses)
599   Если (Sense != nullptr && Sense->ShouldAutoRegisterAllPawnsAsSources())
601     Объявляет — FAISenseID SenseID = Sense->GetSenseID();
602     Вызывает RegisterAllPawnsAsSourcesForSense(SenseID)
606 Объявляет — UWorld* World = GetWorld();
607 Записывает в NextStimuliAgingTick значение World ? World->GetTimeSeconds() : 0.
```

<a id="sym-1160584"></a>

## UAIPerceptionSystem::RegisterAllPawnsAsSourcesForSense

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 610 · function

```
void UAIPerceptionSystem::RegisterAllPawnsAsSourcesForSense(FAISenseID SenseID)
```

AST · строки 610–617

```
612 Объявляет — UWorld* World = GetWorld();
613 Цикл — for (TActorIterator<APawn> PawnIt(World); PawnIt; ++PawnIt)
615   Вызывает RegisterSource(SenseID, **PawnIt)
```

<a id="sym-1160585"></a>

## UAIPerceptionSystem::RegisterPerceptionStimuliSource

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 619 · function

```
bool UAIPerceptionSystem::RegisterPerceptionStimuliSource(UObject * WorldContextObject,TSubclassOf<UAISense> Sense,AActor * Target)
```

AST · строки 619–641

```
621 Объявляет — bool bResult = false;
622 Если (Sense && Target)
624   Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
625   Если (World && World->GetAISystem())
627     Объявляет — UAISystem* AISys = Cast<UAISystem>(World->GetAISystem());
628     Если (AISys != nullptr && AISys->GetPerceptionSystem() != nullptr)
631       Объявляет — UAIPerceptionSystem* PerceptionSys = AISys->GetPerceptionSystem();
633       Вызывает PerceptionSys->RegisterSourceForSenseClass(Sense, *Target)
635       Записывает в bResult значение true
640 Возвращает bResult
```

<a id="sym-1160586"></a>

## UAIPerceptionSystem::RegisterSourceForSenseClass

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 643 · function

```
void UAIPerceptionSystem::RegisterSourceForSenseClass(TSubclassOf<UAISense> Sense,AActor & Target)
```

AST · строки 643–652

```
645 Объявляет — FAISenseID SenseID = UAISense::GetSenseID(Sense);
646 Если (IsSenseInstantiated(SenseID) == false)
648   Записывает в SenseID значение RegisterSenseClass(Sense)
651 Вызывает RegisterSource(SenseID, Target)
```

<a id="sym-1160587"></a>

## UAIPerceptionSystem::OnPerceptionStimuliSourceEndPlay

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 654 · function

```
void UAIPerceptionSystem::OnPerceptionStimuliSourceEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

Передаёт управление UnregisterSource с аргументами *Actor. Сам вызов записан как отдельная инструкция.

AST · строки 654–657

```
656 Вызывает UnregisterSource(*Actor)
```

<a id="sym-1160588"></a>

## UAIPerceptionSystem::GetSenseClassForStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 659 · function

```
TSubclassOf<UAISense> UAIPerceptionSystem::GetSenseClassForStimulus(UObject * WorldContextObject,const FAIStimulus & Stimulus)
```

AST · строки 659–669

```
661 Объявляет — TSubclassOf<UAISense> Result = nullptr;
662 Объявляет — UAIPerceptionSystem* PercSys = GetCurrent(WorldContextObject);
663 Если (PercSys && PercSys->Senses.IsValidIndex(Stimulus.Type) && PercSys->Senses[Stimulus.Type] != nullptr)
665   Записывает в Result значение PercSys->Senses[Stimulus.Type]->GetClass()
668 Возвращает Result
```

<a id="sym-1160589"></a>

## UAIPerceptionSystem::ReportEvent

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 674 · function

```
void UAIPerceptionSystem::ReportEvent(UAISenseEvent * PerceptionEvent)
```

AST · строки 674–690

```
676 Если (PerceptionEvent)
678   Объявляет — const FAISenseID SenseID = PerceptionEvent->GetSenseID();
679   Если (SenseID.IsValid() && Senses.IsValidIndex(SenseID) && Senses[SenseID] != nullptr)
681     Вызывает Senses[SenseID]->RegisterWrappedEvent(*PerceptionEvent)
683   Иначе
685     Вызывает UE_VLOG(this, LogAIPerception, Log, TEXT("Skipping perception event %s since related sense class has not been registered (no listeners)") , *PerceptionEvent->GetName())
687     Вызывает PerceptionEvent->DrawToVLog(*this)
```

<a id="sym-1160590"></a>

## UAIPerceptionSystem::ReportPerceptionEvent

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 692 · function

```
void UAIPerceptionSystem::ReportPerceptionEvent(UObject * WorldContextObject,UAISenseEvent * PerceptionEvent)
```

AST · строки 692–699

```
694 Объявляет — UAIPerceptionSystem* PerceptionSys = GetCurrent(WorldContextObject);
695 Если (PerceptionSys != nullptr)
697   Вызывает PerceptionSys->ReportEvent(PerceptionEvent)
```

<a id="sym-1160591"></a>

## UAIPerceptionSystem::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AIPerceptionSystem.cpp, строка 705 · function

```
void UAIPerceptionSystem::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 705–716

```
707 Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("%d Listeners"), ListenerContainer.Num()))
709 Перебор — for (const UAISense* Sense : Senses)
711   Если (Sense)
713     Вызывает Sense->DescribeSelfToGameplayDebugger(*this, DebuggerCategory)
```

<a id="sym-1160592"></a>

## FAIStimulus::FAIStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 22 · function

```
FAIStimulus::FAIStimulus(const UAISense & Sense,float StimulusStrength,const FVector & InStimulusLocation,const FVector & InReceiverLocation,FResult Result,FName InStimulusTag)
```

AST · строки 22–34

```
23 Инициализирует — : Age(0.f) , ExpirationAge(FAIStimulus::NeverHappenedAge) , Strength(Result == SensingSucceeded ? StimulusStrength : -1.f) , StimulusLocation(InStimulusLocation) , ReceiverLocation(InReceiverLocation) , Tag(InStimulusTag) , bWantsToNotifyOnlyOnValueChange(Sense.WantsUpdateOnlyOnPerceptionValueChange()) , bSuccessfullySensed(Result == SensingSucceeded) , bExpired(false)
33 Записывает в Type значение Sense.GetSenseID()
```

<a id="sym-1160593"></a>

## FAIStimulus::GetDebugDescription

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 37 · function

```
FString FAIStimulus::GetDebugDescription() const
```

AST · строки 37–55

```
39 Если (IsValid() == false)
41   Возвращает TEXT("Uninitialized")
44 Если (bExpired)
46   Возвращает FString::Printf(TEXT("%s Expired"), *Type.Name.ToString())
49 Возвращает FString::Printf(TEXT("%s %s %.1fs ago at %s") , *Type.Name.ToString() , bSuccessfullySensed ? TEXT("+") : TEXT("-") , Age , *StimulusLocation.ToString() )
```

<a id="sym-1160594"></a>

## FPerceptionListener::FPerceptionListener

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 63 · function

```
FPerceptionListener::FPerceptionListener()
```

AST · строки 63–70

```
64 Инициализирует — : CachedLocation(FVector::ZeroVector) , CachedDirection(FVector::UpVector) , bHasStimulusToProcess(false) , ListenerID(FPerceptionListenerID::InvalidID())
68 Пустое тело функции.
```

<a id="sym-1160595"></a>

## FPerceptionListener::FPerceptionListener

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 72 · function

```
FPerceptionListener::FPerceptionListener(UAIPerceptionComponent & InListener)
```

AST · строки 72–81

```
73 Инициализирует — : Listener(&InListener) , CachedLocation(FVector::ZeroVector) , CachedDirection(FVector::UpVector) , bHasStimulusToProcess(false) , ListenerID(FPerceptionListenerID::InvalidID())
79 Вызывает UpdateListenerProperties(InListener)
80 Записывает в ListenerID значение InListener.GetListenerId()
```

<a id="sym-1160596"></a>

## FPerceptionListener::CacheLocation

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 83 · function

```
void FPerceptionListener::CacheLocation()
```

AST · строки 83–89

```
85 Если (Listener.IsValid())
87   Вызывает Listener->GetLocationAndDirection(CachedLocation, CachedDirection)
```

<a id="sym-1160597"></a>

## FPerceptionListener::UpdateListenerProperties

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 91 · function

```
void FPerceptionListener::UpdateListenerProperties(UAIPerceptionComponent & InListener)
```

AST · строки 91–98

```
93 Вызывает verify(&InListener == Listener.Get())
96 Записывает в TeamIdentifier значение InListener.GetTeamIdentifier()
97 Записывает в Filter значение InListener.GetPerceptionFilter()
```

<a id="sym-1160598"></a>

## FPerceptionListener::RegisterStimulus

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 100 · function

```
void FPerceptionListener::RegisterStimulus(AActor * Source,const FAIStimulus & Stimulus)
```

AST · строки 100–104

```
102 Записывает в bHasStimulusToProcess значение true
103 Вызывает Listener->RegisterStimulus(Source, Stimulus)
```

<a id="sym-1160599"></a>

## FPerceptionListener::ProcessStimuli

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 106 · function

```
void FPerceptionListener::ProcessStimuli()
```

AST · строки 106–111

```
108 Вызывает ensure(bHasStimulusToProcess)
109 Вызывает Listener->ProcessStimuli()
110 Записывает в bHasStimulusToProcess значение false
```

<a id="sym-1160600"></a>

## FPerceptionListener::GetBodyActorName

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 113 · function

```
FName FPerceptionListener::GetBodyActorName() const
```

AST · строки 113–117

```
115 Объявляет — const AActor* OwnerActor = Listener.IsValid() ? Listener->GetBodyActor() : NULL;
116 Возвращает OwnerActor ? OwnerActor->GetFName() : NAME_None
```

<a id="sym-1160601"></a>

## FPerceptionListener::GetBodyActorUniqueID

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 119 · function

```
uint32 FPerceptionListener::GetBodyActorUniqueID() const
```

AST · строки 119–123

```
121 Объявляет — const AActor* OwnerActor = Listener.IsValid() ? Listener->GetBodyActor() : nullptr;
122 Возвращает OwnerActor ? OwnerActor->GetUniqueID() : FAISystem::InvalidUnsignedID
```

<a id="sym-1160602"></a>

## FPerceptionListener::GetBodyActor

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 125 · function

```
const AActor * FPerceptionListener::GetBodyActor() const
```

AST · строки 125–128

```
127 Возвращает Listener.IsValid() ? Listener->GetBodyActor() : NULL
```

<a id="sym-1160603"></a>

## FPerceptionListener::GetTeamAgent

Source/Runtime/AIModule/Private/Perception/AIPerceptionTypes.cpp, строка 130 · function

```
const IGenericTeamAgentInterface * FPerceptionListener::GetTeamAgent() const
```

AST · строки 130–143

```
132 Объявляет — const UAIPerceptionComponent* PercComponent = Listener.Get();
133 Если (PercComponent == NULL)
137   Возвращает NULL
140 Объявляет — const AActor* OwnerActor = PercComponent->GetOwner();
141 Объявляет — const IGenericTeamAgentInterface* OwnerTeamAgent = Cast<const IGenericTeamAgentInterface>(OwnerActor);
142 Возвращает OwnerTeamAgent != NULL ? OwnerTeamAgent : Cast<const IGenericTeamAgentInterface>(PercComponent->GetBodyActor())
```

<a id="sym-1160604"></a>

## UAISense::UAISense

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 27 · function

```
UAISense::UAISense(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–38

```
28 Инициализирует — : Super(ObjectInitializer) , TimeUntilNextUpdate(SuspendNextUpdate) , SenseID(FAISenseID::InvalidID())
32 Записывает в bNeedsForgettingNotification значение false
34 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
36   Записывает в SenseID значение ((const UAISense*)GetClass()->GetDefaultObject())->GetSenseID()
```

<a id="sym-1160605"></a>

## UAISense::GetWorld

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 40 · function

```
UWorld * UAISense::GetWorld() const
```

AST · строки 40–43

```
42 Возвращает PerceptionSystemInstance ? PerceptionSystemInstance->GetWorld() : nullptr
```

<a id="sym-1160606"></a>

## UAISense::HardcodeSenseID

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 45 · function

```
void UAISense::HardcodeSenseID(TSubclassOf<UAISense> SenseClass,FAISenseID HardcodedID)
```

AST · строки 45–50

```
47 Объявляет — UAISense* MutableCDO = GetMutableDefault<UAISense>(SenseClass);
48 Вызывает check(MutableCDO)
49 Записывает в MutableCDO->SenseID значение HardcodedID
```

<a id="sym-1160607"></a>

## UAISense::PostInitProperties

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 52 · function

```
void UAISense::PostInitProperties()
```

AST · строки 52–60

```
54 Вызывает Super::PostInitProperties()
56 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
58   Записывает в PerceptionSystemInstance значение Cast<UAIPerceptionSystem>(GetOuter())
```

<a id="sym-1160608"></a>

## UAISense::GetListeners

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 62 · function

```
AIPerception::FListenerMap * UAISense::GetListeners()
```

AST · строки 62–66

```
64 Вызывает check(PerceptionSystemInstance)
65 Возвращает &(PerceptionSystemInstance->GetListenersMap())
```

<a id="sym-1160609"></a>

## UAISense::OnNewPawn

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 68 · function

```
void UAISense::OnNewPawn(APawn & NewPawn)
```

AST · строки 68–75

```
70 Если (WantsNewPawnNotification())
72   Вызывает UE_VLOG(GetPerceptionSystem(), LogAIPerception, Warning , TEXT("%s declars it needs New Pawn notification but does not override OnNewPawn"), *GetName())
```

<a id="sym-1160610"></a>

## UAISense::SetSenseID

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 77 · function

```
void UAISense::SetSenseID(FAISenseID Index)
```

AST · строки 77–81

```
79 Вызывает check(Index != FAISenseID::InvalidID())
80 Записывает в SenseID значение Index
```

<a id="sym-1160611"></a>

## UAISense::ForceSenseID

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 83 · function

```
void UAISense::ForceSenseID(FAISenseID InSenseID)
```

AST · строки 83–89

```
85 Вызывает check(GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint) == true)
86 Вызывает ensure(GetClass()->HasAnyClassFlags(CLASS_Abstract) == false)
88 Записывает в SenseID значение InSenseID
```

<a id="sym-1160612"></a>

## UAISense::UpdateSenseID

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 91 · function

```
FAISenseID UAISense::UpdateSenseID()
```

AST · строки 91–101

```
93 Вызывает check(HasAnyFlags(RF_ClassDefaultObject) == true && GetClass()->HasAnyClassFlags(CLASS_Abstract | CLASS_CompiledFromBlueprint) == false)
95 Если (SenseID.IsValid() == false)
97   Записывает в SenseID значение FAISenseID(GetFName())
100 Возвращает SenseID
```

<a id="sym-1160613"></a>

## UAISense::RegisterWrappedEvent

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 103 · function

```
void UAISense::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

AST · строки 103–106

```
105 Вызывает UE_VLOG(GetPerceptionSystem(), LogAIPerception, Error, TEXT("%s did not override UAISense::RegisterWrappedEvent!"), *GetName())
```

<a id="sym-1160614"></a>

## UAISense::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 109 · function

```
void UAISense::DescribeSelfToGameplayDebugger(const UAIPerceptionSystem & PerceptionSystem,FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 109–112

```
111 Вызывает DebuggerCategory.AddTextLine(FString::Printf(TEXT("%s"), *SenseID.Name.ToString()))
```

<a id="sym-1160615"></a>

## UAISenseConfig::UAISenseConfig

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 118 · function

```
UAISenseConfig::UAISenseConfig(const FObjectInitializer & ObjectInitializer)
```

AST · строки 118–121

```
119 Инициализирует — : Super(ObjectInitializer), DebugColor(FColor::White), bStartsEnabled(true)
120 Пустое тело функции.
```

<a id="sym-1160616"></a>

## UAISenseConfig::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 123 · function

```
TSubclassOf<UAISense> UAISenseConfig::GetSenseImplementation() const
```

Возвращает результат UAISense::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает UAISense::StaticClass()
```

<a id="sym-1160617"></a>

## UAISenseConfig::GetSenseName

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 128 · function

```
FString UAISenseConfig::GetSenseName() const
```

AST · строки 128–144

```
130 Если (CachedSenseName.Len() == 0)
132   Записывает в CachedSenseName значение GetSenseImplementation()->GetName()
133   Вызывает CachedSenseName.RemoveFromEnd(TEXT("_C"))
135   Объявляет — int32 SeparatorIdx = INDEX_NONE;
136   Объявляет — const bool bHasSeparator = CachedSenseName.FindLastChar(TEXT('_'), SeparatorIdx);
137   Если (bHasSeparator)
139     Вызывает CachedSenseName.MidInline(SeparatorIdx + 1, MAX_int32, EAllowShrinking::No)
143 Возвращает CachedSenseName
```

<a id="sym-1160618"></a>

## DescribeColorHelper

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 147 · function

```
FString DescribeColorHelper(const FColor & Color)
```

AST · строки 147–159

```
149 Объявляет — const int32 MaxColors = GColorList.GetColorsNum();
150 Цикл — for (int32 Idx = 0; Idx < MaxColors; Idx++)
152   Если (Color == GColorList.GetFColorByIndex(Idx))
154     Возвращает GColorList.GetColorNameByIndex(Idx)
158 Возвращает FString("color")
```

<a id="sym-1160619"></a>

## UAISenseConfig::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 161 · function

```
void UAISenseConfig::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

AST · строки 161–169

```
163 Если (DebuggerCategory)
165   Вызывает DebuggerCategory->AddTextLine( FString::Printf(TEXT("%s: {%s}%s"), *GetSenseName(), *GetDebugColor().ToString(), *DescribeColorHelper(GetDebugColor())) )
```

<a id="sym-1160620"></a>

## UAISenseConfig_Sight::UAISenseConfig_Sight

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 175 · function

```
UAISenseConfig_Sight::UAISenseConfig_Sight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 175–178

```
175 Инициализирует — : Super(ObjectInitializer)
177 Записывает в DebugColor значение FColor::Green
```

<a id="sym-1160621"></a>

## UAISenseConfig_Sight::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 180 · function

```
TSubclassOf<UAISense> UAISenseConfig_Sight::GetSenseImplementation() const
```

AST · строки 180–183

```
182 Возвращает *Implementation
```

<a id="sym-1160622"></a>

## UAISenseConfig_Sight::PostEditChangeChainProperty

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 186 · function

```
void UAISenseConfig_Sight::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 186–203

```
188 Объявляет — static const FName NAME_AutoSuccessRangeFromLastSeenLocation = GET_MEMBER_NAME_CHECKED(UAISenseConfig_Sight, AutoSuccessRangeFromLastSeenLocation);
190 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
192 Если (PropertyChangedEvent.Property)
194   Объявляет — const FName PropName = PropertyChangedEvent.Property->GetFName();
195   Если (PropName == NAME_AutoSuccessRangeFromLastSeenLocation)
197     Если (AutoSuccessRangeFromLastSeenLocation < 0)
199       Записывает в AutoSuccessRangeFromLastSeenLocation значение FAISystem::InvalidRange
```

<a id="sym-1160623"></a>

## UAISenseConfig_Sight::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 207 · function

```
void UAISenseConfig_Sight::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

AST · строки 207–244

```
209 Если (PerceptionComponent == nullptr || DebuggerCategory == nullptr)
211   Завершает вызов без значения
214 Объявляет — FColor SightRangeColor = FColor::Green;
215 Объявляет — FColor LoseSightRangeColor = FColorList::NeonPink;
218 Вызывает DebuggerCategory->AddTextLine( FString::Printf(TEXT("%s: {%s}%s {white}rangeIN:{%s} %.2f (%s) {white} rangeOUT:{%s} %.2f (%s)"), *GetSenseName(), *GetDebugColor().ToString(), *DescribeColorHelper(GetDebugColor()), *SightRangeColor.ToString(), SightRadius, *DescribeColorHelper(SightRangeColor), *LoseSightRangeColor.ToString(), LoseSightRadius, *DescribeColorHelper(LoseSightRangeColor)) )
225 Объявляет — const AActor* BodyActor = PerceptionComponent->GetBodyActor();
226 Если (BodyActor != nullptr)
228   Объявляет — FVector BodyLocation, BodyFacing;
229   Вызывает PerceptionComponent->GetLocationAndDirection(BodyLocation, BodyFacing)
231   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeCylinder(BodyLocation, LoseSightRadius, 25.0f, LoseSightRangeColor))
232   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeCylinder(BodyLocation, SightRadius, 25.0f, SightRangeColor))
234   Объявляет — const float SightPieLength = FMath::Max(LoseSightRadius, SightRadius) + PointOfViewBackwardOffset;
235   Объявляет — const FVector RootLocation = BodyLocation - (BodyFacing * PointOfViewBackwardOffset);
236   Объявляет — const FVector LeftDirection = BodyFacing.RotateAngleAxis(PeripheralVisionAngleDegrees, FVector::UpVector);
237   Объявляет — const FVector RightDirection = BodyFacing.RotateAngleAxis(-PeripheralVisionAngleDegrees, FVector::UpVector);
238   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(RootLocation + (BodyFacing * NearClippingRadius), RootLocation + (BodyFacing * SightPieLength), SightRangeColor))
239   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(RootLocation + (LeftDirection * NearClippingRadius), RootLocation + (LeftDirection * SightPieLength), SightRangeColor))
240   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(RootLocation + (RightDirection * NearClippingRadius), RootLocation + (RightDirection * SightPieLength), SightRangeColor))
241   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(RootLocation + (LeftDirection * NearClippingRadius), RootLocation + (BodyFacing * NearClippingRadius), SightRangeColor))
242   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeSegment(RootLocation + (BodyFacing * NearClippingRadius), RootLocation + (RightDirection * NearClippingRadius), SightRangeColor))
```

<a id="sym-1160624"></a>

## UAISenseConfig_Hearing::UAISenseConfig_Hearing

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 251 · function

```
UAISenseConfig_Hearing::UAISenseConfig_Hearing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 251–255

```
252 Инициализирует — : Super(ObjectInitializer), HearingRange(3000.f)
254 Записывает в DebugColor значение FColor::Yellow
```

<a id="sym-1160625"></a>

## UAISenseConfig_Hearing::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 257 · function

```
TSubclassOf<UAISense> UAISenseConfig_Hearing::GetSenseImplementation() const
```

AST · строки 257–260

```
259 Возвращает *Implementation
```

<a id="sym-1160626"></a>

## UAISenseConfig_Hearing::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 263 · function

```
void UAISenseConfig_Hearing::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

AST · строки 263–288

```
265 Если (PerceptionComponent == nullptr || DebuggerCategory == nullptr)
267   Завершает вызов без значения
270 Объявляет — FColor HearingRangeColor = FColor::Yellow;
271 Объявляет — FColor LoSHearingRangeColor = FColorList::Cyan;
274 Вызывает DebuggerCategory->AddTextLine( FString::Printf(TEXT("%s: {%s}%s {white}range:{%s}%s {white} rangeLoS:{%s}%s"), *GetSenseName(), *GetDebugColor().ToString(), *DescribeColorHelper(GetDebugColor()), *HearingRangeColor.ToString(), *DescribeColorHelper(HearingRangeColor), *LoSHearingRangeColor.ToString(), *DescribeColorHelper(LoSHearingRangeColor)) )
281 Объявляет — const AActor* BodyActor = PerceptionComponent->GetBodyActor();
282 Если (BodyActor != nullptr)
284   Объявляет — FVector OwnerLocation = BodyActor->GetActorLocation();
286   Вызывает DebuggerCategory->AddShape(FGameplayDebuggerShape::MakeCylinder(OwnerLocation, HearingRange, 25.0f, HearingRangeColor))
```

<a id="sym-1160627"></a>

## UAISenseConfig_Prediction::UAISenseConfig_Prediction

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 294 · function

```
UAISenseConfig_Prediction::UAISenseConfig_Prediction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 294–297

```
294 Инициализирует — : Super(ObjectInitializer)
296 Записывает в DebugColor значение FColorList::Grey
```

<a id="sym-1160628"></a>

## UAISenseConfig_Prediction::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 299 · function

```
TSubclassOf<UAISense> UAISenseConfig_Prediction::GetSenseImplementation() const
```

Возвращает результат UAISense_Prediction::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 299–302

```
301 Возвращает UAISense_Prediction::StaticClass()
```

<a id="sym-1160629"></a>

## UAISenseConfig_Blueprint::UAISenseConfig_Blueprint

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 305 · function

```
UAISenseConfig_Blueprint::UAISenseConfig_Blueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 305–308

```
305 Инициализирует — : Super(ObjectInitializer)
307 Записывает в DebugColor значение FColorList::Grey
```

<a id="sym-1160630"></a>

## UAISenseConfig_Blueprint::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 310 · function

```
TSubclassOf<UAISense> UAISenseConfig_Blueprint::GetSenseImplementation() const
```

AST · строки 310–313

```
312 Возвращает *Implementation
```

<a id="sym-1160631"></a>

## UAISenseConfig_Team::UAISenseConfig_Team

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 315 · function

```
UAISenseConfig_Team::UAISenseConfig_Team(const FObjectInitializer & ObjectInitializer)
```

AST · строки 315–318

```
315 Инициализирует — : Super(ObjectInitializer)
317 Записывает в DebugColor значение FColor::Blue
```

<a id="sym-1160632"></a>

## UAISenseConfig_Touch::UAISenseConfig_Touch

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 320 · function

```
UAISenseConfig_Touch::UAISenseConfig_Touch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 320–323

```
320 Инициализирует — : Super(ObjectInitializer)
322 Записывает в DebugColor значение FColor::Cyan
```

<a id="sym-1160633"></a>

## UAISenseConfig_Touch::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISense.cpp, строка 325 · function

```
TSubclassOf<UAISense> UAISenseConfig_Touch::GetSenseImplementation() const
```

Возвращает результат UAISense_Touch::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает UAISense_Touch::StaticClass()
```

<a id="sym-1160634"></a>

## UAISenseConfig_Damage::UAISenseConfig_Damage

Source/Runtime/AIModule/Private/Perception/AISenseConfig_Damage.cpp, строка 7 · function

```
UAISenseConfig_Damage::UAISenseConfig_Damage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
7 Инициализирует — : Super(ObjectInitializer)
9 Записывает в DebugColor значение FColor::Red
```

<a id="sym-1160635"></a>

## UAISenseConfig_Damage::GetSenseImplementation

Source/Runtime/AIModule/Private/Perception/AISenseConfig_Damage.cpp, строка 12 · function

```
TSubclassOf<UAISense> UAISenseConfig_Damage::GetSenseImplementation() const
```

AST · строки 12–15

```
14 Возвращает Implementation
```

<a id="sym-1160636"></a>

## UAISenseEvent_Hearing::UAISenseEvent_Hearing

Source/Runtime/AIModule/Private/Perception/AISenseEvent.cpp, строка 15 · function

```
UAISenseEvent_Hearing::UAISenseEvent_Hearing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–19

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-1160637"></a>

## UAISenseEvent_Hearing::GetSenseID

Source/Runtime/AIModule/Private/Perception/AISenseEvent.cpp, строка 21 · function

```
FAISenseID UAISenseEvent_Hearing::GetSenseID() const
```

AST · строки 21–24

```
23 Возвращает UAISense::GetSenseID<UAISense_Hearing>()
```

<a id="sym-1160638"></a>

## UAISenseEvent_Damage::GetSenseID

Source/Runtime/AIModule/Private/Perception/AISenseEvent.cpp, строка 29 · function

```
FAISenseID UAISenseEvent_Damage::GetSenseID() const
```

AST · строки 29–32

```
31 Возвращает UAISense::GetSenseID<UAISense_Damage>()
```

<a id="sym-1160639"></a>

## UAISense_Blueprint::UAISense_Blueprint

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 18 · function

```
UAISense_Blueprint::UAISense_Blueprint(const FObjectInitializer & ObjectInitializer)
```

AST · строки 18–34

```
19 Инициализирует — : Super(ObjectInitializer)
21 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
23   Вызывает UpdateSenseID()
25   Объявляет — UClass* StopAtClass = UAISense_Blueprint::StaticClass();
26   Вызывает OnNewListenerDelegate.BindUObject(this, &UAISense_Blueprint::OnNewListenerImpl)
27   Вызывает OnListenerRemovedDelegate.BindUObject(this, &UAISense_Blueprint::OnListenerRemovedImpl)
29   Если (BlueprintNodeHelpers::HasBlueprintFunction(TEXT("OnListenerUpdated"), *this, *StopAtClass))
31     Вызывает OnListenerUpdateDelegate.BindUObject(this, &UAISense_Blueprint::OnListenerUpdateImpl)
```

<a id="sym-1160640"></a>

## UAISense_Blueprint::OnNewListenerImpl

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 36 · function

```
void UAISense_Blueprint::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

AST · строки 36–46

```
38 Объявляет — UAIPerceptionComponent* PercComp = NewListener.Listener.Get();
39 Если (PercComp)
41   Вызывает ListenerContainer.AddUnique(PercComp)
42   Вызывает OnListenerRegistered(PercComp->GetOwner(), PercComp)
44   Вызывает RequestImmediateUpdate()
```

<a id="sym-1160641"></a>

## UAISense_Blueprint::OnListenerUpdateImpl

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 48 · function

```
void UAISense_Blueprint::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

AST · строки 48–55

```
50 Объявляет — UAIPerceptionComponent* PercComp = UpdatedListener.Listener.Get();
51 Если (PercComp)
53   Вызывает OnListenerUpdated(PercComp->GetOwner(), PercComp)
```

<a id="sym-1160642"></a>

## UAISense_Blueprint::OnListenerRemovedImpl

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 57 · function

```
void UAISense_Blueprint::OnListenerRemovedImpl(const FPerceptionListener & UpdatedListener)
```

AST · строки 57–65

```
59 Объявляет — UAIPerceptionComponent* PercComp = UpdatedListener.Listener.Get();
60 Если (PercComp)
62   Вызывает ListenerContainer.RemoveSingleSwap(PercComp)
63   Вызывает OnListenerUnregistered(PercComp->GetOwner(), PercComp)
```

<a id="sym-1160643"></a>

## UAISense_Blueprint::RegisterWrappedEvent

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 67 · function

```
void UAISense_Blueprint::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

AST · строки 67–72

```
69 Вызывает UnprocessedEvents.Add(&PerceptionEvent)
71 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160644"></a>

## UAISense_Blueprint::OnNewPawn

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 74 · function

```
void UAISense_Blueprint::OnNewPawn(APawn & NewPawn)
```

Передаёт управление K2_OnNewPawn с аргументами &NewPawn. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает K2_OnNewPawn(&NewPawn)
```

<a id="sym-1160645"></a>

## UAISense_Blueprint::Update

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 79 · function

```
float UAISense_Blueprint::Update()
```

AST · строки 79–84

```
81 Объявляет — const float TimeUntilUpdate = OnUpdate(UnprocessedEvents);
82 Вызывает UnprocessedEvents.Reset()
83 Возвращает TimeUntilUpdate
```

<a id="sym-1160646"></a>

## UAISense_Blueprint::UpdateSenseID

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 86 · function

```
FAISenseID UAISense_Blueprint::UpdateSenseID()
```

AST · строки 86–113

```
88 Ветка препроцессора — #if WITH_EDITOR
90   Если (FKismetEditorUtilities::IsClassABlueprintSkeleton(GetClass()) || GetClass()->HasAnyClassFlags(CLASS_NewerVersionExists) || (GetOutermost() == GetTransientPackage()))
93     Возвращает FAISenseID::InvalidID()
96 Если (GetClass()->HasAnyClassFlags(CLASS_Abstract) == false)
98   Объявляет — const FNameEntryId NameIndex = GetClass()->GetFName().GetDisplayIndex();
99   Объявляет — const FAISenseID* StoredID = BPSenseToSenseID.Find(NameIndex);
100   Если (StoredID != nullptr)
102     Вызывает ForceSenseID(*StoredID)
104   Иначе
106     Объявляет — const FAISenseID NewSenseID = FAISenseID(GetFName());
107     Вызывает ForceSenseID(NewSenseID)
108     Вызывает BPSenseToSenseID.Add(NameIndex, GetSenseID())
112 Возвращает GetSenseID()
```

<a id="sym-1160647"></a>

## UAISense_Blueprint::GetAllListenerActors

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 115 · function

```
void UAISense_Blueprint::GetAllListenerActors(TArray<AActor * > & OutListenerActors) const
```

AST · строки 115–123

```
117 Вызывает OutListenerActors.Reserve(OutListenerActors.Num() + ListenerContainer.Num())
118 Перебор — for (auto Listener : ListenerContainer)
120   Объявляет — AActor* ActorOwner = Listener->GetOwner();
121   Вызывает OutListenerActors.Add(ActorOwner)
```

<a id="sym-1160648"></a>

## UAISense_Blueprint::GetAllListenerComponents

Source/Runtime/AIModule/Private/Perception/AISense_Blueprint.cpp, строка 125 · function

```
void UAISense_Blueprint::GetAllListenerComponents(TArray<UAIPerceptionComponent * > & OutListenerComponents) const
```

Выполняет присваивание OutListenerComponents из ListenerContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в OutListenerComponents значение ListenerContainer
```

<a id="sym-1160649"></a>

## FAIDamageEvent::FAIDamageEvent

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 16 · function

```
FAIDamageEvent::FAIDamageEvent()
```

AST · строки 16–19

```
17 Инициализирует — : Amount(1.f), Location(FAISystem::InvalidLocation), HitLocation(FAISystem::InvalidLocation) , DamagedActor(nullptr), Instigator(nullptr), Tag(NAME_None)
19 Пустое тело функции.
```

<a id="sym-1160650"></a>

## FAIDamageEvent::FAIDamageEvent

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 21 · function

```
FAIDamageEvent::FAIDamageEvent(AActor * InDamagedActor,AActor * InInstigator,float DamageAmount,const FVector & EventLocation,const FVector & InHitLocation,FName InTag)
```

AST · строки 21–25

```
22 Инициализирует — : Amount(DamageAmount), Location(EventLocation), HitLocation(InHitLocation), DamagedActor(InDamagedActor), Instigator(InInstigator), Tag(InTag)
24 Вызывает Compile()
```

<a id="sym-1160651"></a>

## FAIDamageEvent::Compile

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 27 · function

```
void FAIDamageEvent::Compile()
```

AST · строки 27–55

```
29 Если (DamagedActor == nullptr)
32   Завершает вызов без значения
35 Объявляет — const bool bHitLocationValid = FAISystem::IsValidLocation(HitLocation);
36 Объявляет — const bool bEventLocationValid = FAISystem::IsValidLocation(Location);
38 Если (bHitLocationValid != bEventLocationValid)
40   Если (bHitLocationValid)
42     Записывает в HitLocation значение Location
44   Иначе
46     Записывает в Location значение HitLocation
50 Иначе
50   Если ((bHitLocationValid || bEventLocationValid) == false)
52     Записывает в HitLocation значение Location = DamagedActor->GetActorLocation()
```

<a id="sym-1160652"></a>

## FAIDamageEvent::GetDamagedActorAsPerceptionListener

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 57 · function

```
IAIPerceptionListenerInterface * FAIDamageEvent::GetDamagedActorAsPerceptionListener() const
```

AST · строки 57–73

```
59 Объявляет — IAIPerceptionListenerInterface* Listener = nullptr;
60 Если (DamagedActor)
62   Записывает в Listener значение Cast<IAIPerceptionListenerInterface>(DamagedActor)
63   Если (Listener == nullptr)
65     Объявляет — APawn* ListenerAsPawn = Cast<APawn>(DamagedActor);
66     Если (ListenerAsPawn)
68       Записывает в Listener значение Cast<IAIPerceptionListenerInterface>(ListenerAsPawn->GetController())
72 Возвращает Listener
```

<a id="sym-1160653"></a>

## UAISense_Damage::UAISense_Damage

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 77 · function

```
UAISense_Damage::UAISense_Damage(const FObjectInitializer & ObjectInitializer)
```

AST · строки 77–79

```
77 Инициализирует — : Super(ObjectInitializer)
78 Пустое тело функции.
```

<a id="sym-1160654"></a>

## UAISense_Damage::Update

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 81 · function

```
float UAISense_Damage::Update()
```

AST · строки 81–108

```
83 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
85 Перебор — for (const FAIDamageEvent& Event : RegisteredEvents)
87   Объявляет — IAIPerceptionListenerInterface* PerceptionListener = Event.GetDamagedActorAsPerceptionListener();
88   Если (PerceptionListener != nullptr)
90     Объявляет — UAIPerceptionComponent* PerceptionComponent = PerceptionListener->GetPerceptionComponent();
91     Если (PerceptionComponent != nullptr && PerceptionComponent->GetListenerId().IsValid())
94       Объявляет — FPerceptionListener& Listener = ListenersMap[PerceptionComponent->GetListenerId()];
96       Если (Listener.HasSense(GetSenseID()))
98         Вызывает Listener.RegisterStimulus(Event.Instigator, FAIStimulus(*this, Event.Amount, Event.Location, Event.HitLocation, FAIStimulus::SensingSucceeded, Event.Tag))
104 Вызывает RegisteredEvents.Reset()
107 Возвращает SuspendNextUpdate
```

<a id="sym-1160655"></a>

## UAISense_Damage::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 110 · function

```
void UAISense_Damage::RegisterEvent(const FAIDamageEvent & Event)
```

AST · строки 110–118

```
112 Если (Event.IsValid())
114   Вызывает RegisteredEvents.Add(Event)
116   Вызывает RequestImmediateUpdate()
```

<a id="sym-1160656"></a>

## UAISense_Damage::RegisterWrappedEvent

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 120 · function

```
void UAISense_Damage::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

AST · строки 120–128

```
122 Объявляет — UAISenseEvent_Damage* DamageEvent = Cast<UAISenseEvent_Damage>(&PerceptionEvent);
123 Вызывает ensure(DamageEvent)
124 Если (DamageEvent)
126   Вызывает RegisterEvent(DamageEvent->GetDamageEvent())
```

<a id="sym-1160657"></a>

## UAISense_Damage::ReportDamageEvent

Source/Runtime/AIModule/Private/Perception/AISense_Damage.cpp, строка 130 · function

```
void UAISense_Damage::ReportDamageEvent(UObject * WorldContextObject,AActor * DamagedActor,AActor * Instigator,float DamageAmount,FVector EventLocation,FVector HitLocation,FName Tag)
```

AST · строки 130–138

```
132 Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(WorldContextObject);
133 Если (PerceptionSystem)
135   Объявляет — FAIDamageEvent Event(DamagedActor, Instigator, DamageAmount, EventLocation, HitLocation, Tag);
136   Вызывает PerceptionSystem->OnEvent(Event)
```

<a id="sym-1160658"></a>

## FAINoiseEvent::FAINoiseEvent

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 14 · function

```
FAINoiseEvent::FAINoiseEvent()
```

AST · строки 14–18

```
15 Инициализирует — : Age(0.f), NoiseLocation(FAISystem::InvalidLocation), Loudness(1.f), MaxRange(0.f) , Instigator(nullptr), Tag(NAME_None), TeamIdentifier(FGenericTeamId::NoTeam)
17 Пустое тело функции.
```

<a id="sym-1160659"></a>

## FAINoiseEvent::FAINoiseEvent

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 20 · function

```
FAINoiseEvent::FAINoiseEvent(AActor * InInstigator,const FVector & InNoiseLocation,float InLoudness,float InMaxRange,FName InTag)
```

AST · строки 20–25

```
21 Инициализирует — : Age(0.f), NoiseLocation(InNoiseLocation), Loudness(InLoudness), MaxRange(InMaxRange) , Instigator(InInstigator), Tag(InTag), TeamIdentifier(FGenericTeamId::NoTeam)
24 Вызывает Compile()
```

<a id="sym-1160660"></a>

## FAINoiseEvent::Compile

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 27 · function

```
void FAINoiseEvent::Compile()
```

AST · строки 27–34

```
29 Записывает в TeamIdentifier значение FGenericTeamId::GetTeamIdentifier(Instigator)
30 Если (FAISystem::IsValidLocation(NoiseLocation) == false && Instigator != nullptr)
32   Записывает в NoiseLocation значение Instigator->GetActorLocation()
```

<a id="sym-1160661"></a>

## UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 39 · function

```
UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties(const UAISenseConfig_Hearing & SenseConfig)
```

Границы Ctags · строки 39–43

```
41 Записывает в HearingRangeSq значение FMath::Square(SenseConfig.HearingRange)
42 Записывает в AffiliationFlags значение SenseConfig.DetectionByAffiliation.GetAsFlags()
```

<a id="sym-1160662"></a>

## UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 45 · function

```
UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties()
```

Границы Ctags · строки 45–49

```
48 Записывает в AffiliationFlags значение FAISenseAffiliationFilter::DetectAllFlags()
```

<a id="sym-1160663"></a>

## UAISense_Hearing::UAISense_Hearing

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 54 · function

```
UAISense_Hearing::UAISense_Hearing(const FObjectInitializer & ObjectInitializer)
```

AST · строки 54–63

```
55 Инициализирует — : Super(ObjectInitializer)
57 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
59   Вызывает OnNewListenerDelegate.BindUObject(this, &UAISense_Hearing::OnNewListenerImpl)
60   Вызывает OnListenerUpdateDelegate.BindUObject(this, &UAISense_Hearing::OnListenerUpdateImpl)
61   Вызывает OnListenerRemovedDelegate.BindUObject(this, &UAISense_Hearing::OnListenerRemovedImpl)
```

<a id="sym-1160664"></a>

## UAISense_Hearing::PostInitProperties

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 65 · function

```
void UAISense_Hearing::PostInitProperties()
```

AST · строки 65–73

```
67 Вызывает Super::PostInitProperties()
69 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
71   Вызывает RegisterMakeNoiseDelegate()
```

<a id="sym-1160665"></a>

## UAISense_Hearing::RegisterMakeNoiseDelegate

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 75 · function

```
void UAISense_Hearing::RegisterMakeNoiseDelegate()
```

AST · строки 75–78

```
77 Вызывает AActor::SetMakeNoiseDelegate(FMakeNoiseDelegate::CreateStatic(&UAIPerceptionSystem::MakeNoiseImpl))
```

<a id="sym-1160666"></a>

## UAISense_Hearing::ReportNoiseEvent

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 80 · function

```
void UAISense_Hearing::ReportNoiseEvent(UObject * WorldContextObject,FVector NoiseLocation,float Loudness,AActor * Instigator,float MaxRange,FName Tag)
```

AST · строки 80–88

```
82 Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(WorldContextObject);
83 Если (PerceptionSystem)
85   Объявляет — FAINoiseEvent Event(Instigator, NoiseLocation, Loudness, MaxRange, Tag);
86   Вызывает PerceptionSystem->OnEvent(Event)
```

<a id="sym-1160667"></a>

## UAISense_Hearing::OnNewListenerImpl

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 90 · function

```
void UAISense_Hearing::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

AST · строки 90–98

```
92 Объявляет — UAIPerceptionComponent* ListenerPtr = NewListener.Listener.Get();
93 Вызывает check(ListenerPtr)
94 Объявляет — const UAISenseConfig_Hearing* SenseConfig = Cast<const UAISenseConfig_Hearing>(ListenerPtr->GetSenseConfig(GetSenseID()));
95 Вызывает check(SenseConfig)
96 Объявляет — const FDigestedHearingProperties PropertyDigest(*SenseConfig);
97 Вызывает DigestedProperties.Add(NewListener.GetListenerID(), PropertyDigest)
```

<a id="sym-1160668"></a>

## UAISense_Hearing::OnListenerUpdateImpl

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 100 · function

```
void UAISense_Hearing::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

AST · строки 100–116

```
103 Объявляет — const FPerceptionListenerID ListenerID = UpdatedListener.GetListenerID();
105 Если (UpdatedListener.HasSense(GetSenseID()))
107   Объявляет — const UAISenseConfig_Hearing* SenseConfig = Cast<const UAISenseConfig_Hearing>(UpdatedListener.Listener->GetSenseConfig(GetSenseID()));
108   Вызывает check(SenseConfig)
109   Объявляет — FDigestedHearingProperties& PropertiesDigest = DigestedProperties.FindOrAdd(ListenerID);
110   Записывает в PropertiesDigest значение FDigestedHearingProperties(*SenseConfig)
112 Иначе
114   Вызывает DigestedProperties.Remove(ListenerID)
```

<a id="sym-1160669"></a>

## UAISense_Hearing::OnListenerRemovedImpl

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 118 · function

```
void UAISense_Hearing::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

AST · строки 118–121

```
120 Вызывает DigestedProperties.FindAndRemoveChecked(RemovedListener.GetListenerID())
```

<a id="sym-1160670"></a>

## UAISense_Hearing::Update

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 123 · function

```
float UAISense_Hearing::Update()
```

AST · строки 123–173

```
125 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
126 Объявляет — UAIPerceptionSystem* PerceptionSys = GetPerceptionSystem();
127 Объявляет — const float SpeedOfSoundSqScalar = SpeedOfSoundSq > 0.f ? 1.f / SpeedOfSoundSq : 0.f;
129 Цикл — for (AIPerception::FListenerMap::TIterator ListenerIt(ListenersMap); ListenerIt; ++ListenerIt)
131   Объявляет — FPerceptionListener& Listener = ListenerIt->Value;
133   Если (Listener.HasSense(GetSenseID()) == false)
136     Переходит к следующей итерации — continue;
139   Объявляет — const FDigestedHearingProperties& PropDigest = DigestedProperties[Listener.GetListenerID()];
141   Перебор — for (const FAINoiseEvent& Event : NoiseEvents)
143     Объявляет — const float ClampedLoudness = FMath::Max(0.f, Event.Loudness);
144     Объявляет — const FVector::FReal DistToSoundSquared = FVector::DistSquared(Event.NoiseLocation, Listener.CachedLocation);
147     Если (DistToSoundSquared > PropDigest.HearingRangeSq * FMath::Square(ClampedLoudness))
149       Переходит к следующей итерации — continue;
152     Иначе
152       Если (Event.MaxRange > 0.f && DistToSoundSquared > FMath::Square(Event.MaxRange * ClampedLoudness))
154         Переходит к следующей итерации — continue;
157     Если (FAISenseAffiliationFilter::ShouldSenseTeam(Listener.TeamIdentifier, Event.TeamIdentifier, PropDigest.AffiliationFlags) == false)
159       Переходит к следующей итерации — continue;
162     Объявляет — const float Delay = FloatCastChecked<float>(FMath::Sqrt(DistToSoundSquared * SpeedOfSoundSqScalar), UE::LWC::DefaultFloatPrecision);
164     Вызывает PerceptionSys->RegisterDelayedStimulus(Listener.GetListenerID(), Delay, Event.Instigator , FAIStimulus(*this, ClampedLoudness, Event.NoiseLocation, Listener.CachedLocation, FAIStimulus::SensingSucceeded, Event.Tag) )
169 Вызывает NoiseEvents.Reset()
172 Возвращает SuspendNextUpdate
```

<a id="sym-1160671"></a>

## UAISense_Hearing::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 175 · function

```
void UAISense_Hearing::RegisterEvent(const FAINoiseEvent & Event)
```

AST · строки 175–180

```
177 Вызывает NoiseEvents.Add(Event)
179 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160672"></a>

## UAISense_Hearing::RegisterEventsBatch

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 182 · function

```
void UAISense_Hearing::RegisterEventsBatch(const TArray<FAINoiseEvent> & Events)
```

AST · строки 182–187

```
184 Вызывает NoiseEvents.Append(Events)
186 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160673"></a>

## UAISense_Hearing::RegisterWrappedEvent

Source/Runtime/AIModule/Private/Perception/AISense_Hearing.cpp, строка 189 · function

```
void UAISense_Hearing::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

AST · строки 189–197

```
191 Объявляет — UAISenseEvent_Hearing* HearingEvent = Cast<UAISenseEvent_Hearing>(&PerceptionEvent);
192 Вызывает ensure(HearingEvent)
193 Если (HearingEvent)
195   Вызывает RegisterEvent(HearingEvent->GetNoiseEvent())
```

<a id="sym-1160674"></a>

## UAISense_Prediction::UAISense_Prediction

Source/Runtime/AIModule/Private/Perception/AISense_Prediction.cpp, строка 11 · function

```
UAISense_Prediction::UAISense_Prediction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
11 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-1160675"></a>

## UAISense_Prediction::Update

Source/Runtime/AIModule/Private/Perception/AISense_Prediction.cpp, строка 16 · function

```
float UAISense_Prediction::Update()
```

AST · строки 16–49

```
18 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
20 Перебор — for (const FAIPredictionEvent& Event : RegisteredEvents)
22   Если (Event.Requestor != NULL && Event.PredictedActor != NULL)
24     Объявляет — IAIPerceptionListenerInterface* PerceptionListener = Cast<IAIPerceptionListenerInterface>(Event.Requestor);
25     Если (PerceptionListener != NULL)
27       Объявляет — UAIPerceptionComponent* PerceptionComponent = PerceptionListener->GetPerceptionComponent();
28       Если (PerceptionComponent != NULL && ListenersMap.Contains(PerceptionComponent->GetListenerId()))
31         Объявляет — FPerceptionListener& Listener = ListenersMap[PerceptionComponent->GetListenerId()];
33         Если (Listener.HasSense(GetSenseID()))
36           Объявляет — const FVector PredictedLocation = Event.PredictedActor->GetActorLocation() + Event.PredictedActor->GetVelocity() * Event.TimeToPredict;
38           Вызывает Listener.RegisterStimulus(Event.PredictedActor, FAIStimulus(*this, 1.f, PredictedLocation, Listener.CachedLocation))
45 Вызывает RegisteredEvents.Reset()
48 Возвращает SuspendNextUpdate
```

<a id="sym-1160676"></a>

## UAISense_Prediction::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Prediction.cpp, строка 51 · function

```
void UAISense_Prediction::RegisterEvent(const FAIPredictionEvent & Event)
```

AST · строки 51–55

```
53 Вызывает RegisteredEvents.Add(Event)
54 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160677"></a>

## UAISense_Prediction::RequestControllerPredictionEvent

Source/Runtime/AIModule/Private/Perception/AISense_Prediction.cpp, строка 57 · function

```
void UAISense_Prediction::RequestControllerPredictionEvent(AAIController * Requestor,AActor * PredictedActor,float PredictionTime)
```

AST · строки 57–65

```
59 Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(Requestor);
60 Если (PerceptionSystem)
62   Объявляет — FAIPredictionEvent Event(Requestor, PredictedActor, PredictionTime);
63   Вызывает PerceptionSystem->OnEvent(Event)
```

<a id="sym-1160678"></a>

## UAISense_Prediction::RequestPawnPredictionEvent

Source/Runtime/AIModule/Private/Perception/AISense_Prediction.cpp, строка 67 · function

```
void UAISense_Prediction::RequestPawnPredictionEvent(APawn * Requestor,AActor * PredictedActor,float PredictionTime)
```

AST · строки 67–75

```
69 Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(Requestor);
70 Если (PerceptionSystem && Requestor->GetController())
72   Объявляет — FAIPredictionEvent Event(Requestor->GetController(), PredictedActor, PredictionTime);
73   Вызывает PerceptionSystem->OnEvent(Event)
```

<a id="sym-1160679"></a>

## ForEach

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 60 · function

```
EForEachResult ForEach(T & Array,const PREDICATE_CLASS & Predicate)
```

AST · строки 60–70

```
62 Перебор — for (typename T::ElementType& Element : Array)
64   Если (Predicate(Element) == EForEachResult::Break)
66     Возвращает EForEachResult::Break
69 Возвращает EForEachResult::Continue
```

<a id="sym-1160680"></a>

## ReverseForEach

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 79 · function

```
EReverseForEachResult ReverseForEach(T & Array,const PREDICATE_CLASS & Predicate)
```

AST · строки 79–90

```
81 Объявляет — EReverseForEachResult RetVal = EReverseForEachResult::UnTouched;
82 Цикл — for (int32 Index = Array.Num()-1; Index >= 0; --Index)
84   Если (Predicate(Array, Index) == EReverseForEachResult::Modified)
86     Записывает в RetVal значение EReverseForEachResult::Modified
89 Возвращает RetVal
```

<a id="sym-1160681"></a>

## FAISightTarget::FAISightTarget

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 97 · function

```
FAISightTarget::FAISightTarget(AActor * InTarget,FGenericTeamId InTeamId)
```

AST · строки 97–108

```
98 Инициализирует — : Target(InTarget), TeamId(InTeamId)
100 Если (InTarget)
102   Записывает в TargetId значение InTarget->GetUniqueID()
104 Иначе
106   Записывает в TargetId значение InvalidTargetId
```

<a id="sym-1160682"></a>

## UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 113 · function

```
UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties(const UAISenseConfig_Sight & SenseConfig)
```

Границы Ctags · строки 113–123

```
115 Записывает в SightRadiusSq значение FMath::Square(SenseConfig.SightRadius + SenseConfig.PointOfViewBackwardOffset)
116 Записывает в LoseSightRadiusSq значение FMath::Square(SenseConfig.LoseSightRadius + SenseConfig.PointOfViewBackwardOffset)
117 Записывает в PointOfViewBackwardOffset значение SenseConfig.PointOfViewBackwardOffset
118 Записывает в NearClippingRadiusSq значение FMath::Square(SenseConfig.NearClippingRadius)
119 Записывает в PeripheralVisionAngleCos значение FMath::Cos(FMath::Clamp(FMath::DegreesToRadians(SenseConfig.PeripheralVisionAngleDegrees), 0.f, PI))
120 Записывает в AffiliationFlags значение SenseConfig.DetectionByAffiliation.GetAsFlags()
122 Записывает в AutoSuccessRangeSqFromLastSeenLocation значение (SenseConfig.AutoSuccessRangeFromLastSeenLocation == FAISystem::InvalidRange) ? FAISystem::InvalidRange : FMath::Square(SenseConfig.AutoSuccessRangeFromLastSeenLocation)
```

<a id="sym-1160683"></a>

## UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 125 · function

```
UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties()
```

Границы Ctags · строки 125–129

```
128 Записывает в AffiliationFlags значение FAISenseAffiliationFilter::DetectAllFlags()
```

<a id="sym-1160684"></a>

## UAISense_Sight::UAISense_Sight

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 134 · function

```
UAISense_Sight::UAISense_Sight(const FObjectInitializer & ObjectInitializer)
```

AST · строки 134–165

```
135 Инициализирует — : Super(ObjectInitializer) , MaxTracesPerTick(DefaultMaxTracesPerTick) , MaxAsyncTracesPerTick(DefaultMaxAsyncTracesPerTick) , MinQueriesPerTimeSliceCheck(DefaultMinQueriesPerTimeSliceCheck) , MaxTimeSlicePerTick(0.005) // 5ms , HighImportanceQueryDistanceThreshold(300.f) , MaxQueryImportance(60.f) , SightLimitQueryImportance(10.f) , PendingQueriesBudgetReductionRatio(DefaultPendingQueriesBudgetReductionRatio) , bUseAsynchronousTraceForDefaultSightQueries(bDefaultUseAsynchronousTraceForDefaultSightQueries)
146 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
148   Объявляет — UAISenseConfig_Sight* SightConfigCDO = GetMutableDefault<UAISenseConfig_Sight>();
149   Записывает в SightConfigCDO->Implementation значение UAISense_Sight::StaticClass()
151   Вызывает OnNewListenerDelegate.BindUObject(this, &UAISense_Sight::OnNewListenerImpl)
152   Вызывает OnListenerUpdateDelegate.BindUObject(this, &UAISense_Sight::OnListenerUpdateImpl)
153   Вызывает OnListenerRemovedDelegate.BindUObject(this, &UAISense_Sight::OnListenerRemovedImpl)
155   Вызывает OnPendingCanBeSeenQueryProcessedDelegate.BindUObject(this, &UAISense_Sight::OnPendingCanBeSeenQueryProcessed)
156   Вызывает OnPendingTraceQueryProcessedDelegate.BindUObject(this, &UAISense_Sight::OnPendingTraceQueryProcessed)
159 Записывает в NotifyType значение EAISenseNotifyType::OnPerceptionChange
161 Записывает в bAutoRegisterAllPawnsAsSources значение true
162 Записывает в bNeedsForgettingNotification значение true
164 Записывает в DefaultSightCollisionChannel значение GET_AI_CONFIG_VAR(DefaultSightCollisionChannel)
```

<a id="sym-1160685"></a>

## UAISense_Sight::CalcQueryImportance

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 167 · function

```
float UAISense_Sight::CalcQueryImportance(const FPerceptionListener & Listener,const FVector & TargetLocation,const float SightRadiusSq) const
```

AST · строки 167–172

```
169 Объявляет — const FVector::FReal DistanceSq = FVector::DistSquared(Listener.CachedLocation, TargetLocation);
170 Возвращает DistanceSq <= HighImportanceDistanceSquare ? MaxQueryImportance : static_cast<float>(FMath::Clamp((SightLimitQueryImportance - MaxQueryImportance) / SightRadiusSq * DistanceSq + MaxQueryImportance, 0.f, MaxQueryImportance))
```

<a id="sym-1160686"></a>

## UAISense_Sight::PostInitProperties

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 174 · function

```
void UAISense_Sight::PostInitProperties()
```

AST · строки 174–178

```
176 Вызывает Super::PostInitProperties()
177 Записывает в HighImportanceDistanceSquare значение FMath::Square(HighImportanceQueryDistanceThreshold)
```

<a id="sym-1160687"></a>

## UAISense_Sight::ShouldAutomaticallySeeTarget

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 180 · function

```
bool UAISense_Sight::ShouldAutomaticallySeeTarget(const FDigestedSightProperties & PropDigest,FAISightQuery * SightQuery,FPerceptionListener & Listener,AActor * TargetActor,float & OutStimulusStrength) const
```

AST · строки 180–191

```
182 Записывает в OutStimulusStrength значение 1.0f
184 Если ((PropDigest.AutoSuccessRangeSqFromLastSeenLocation != FAISystem::InvalidRange) && (SightQuery->LastSeenLocation != FAISystem::InvalidLocation))
186   Объявляет — const FVector::FReal DistanceToLastSeenLocationSq = FVector::DistSquared(TargetActor->GetActorLocation(), SightQuery->LastSeenLocation);
187   Возвращает (DistanceToLastSeenLocationSq <= PropDigest.AutoSuccessRangeSqFromLastSeenLocation)
190 Возвращает false
```

<a id="sym-1160688"></a>

## UE::AISense_Sight::FTimingSlicingInfo::FTimingSlicingInfo

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 198 · function

```
UE::AISense_Sight::FTimingSlicingInfo::FTimingSlicingInfo()
```

Передаёт управление Start без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–201

```
200 Вызывает Start()
```

<a id="sym-1160689"></a>

## UE::AISense_Sight::FTimingSlicingInfo::Start

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 212 · function

```
void UE::AISense_Sight::FTimingSlicingInfo::Start()
```

AST · строки 212–212

```
212 Записывает в StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1160690"></a>

## UE::AISense_Sight::FTimingSlicingInfo::Stop

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 213 · function

```
void UE::AISense_Sight::FTimingSlicingInfo::Stop()
```

AST · строки 213–213

```
213 Записывает в EndTime значение FPlatformTime::Seconds()
```

<a id="sym-1160691"></a>

## UE::AISense_Sight::FTimingSlicingInfo::PushQueryInfo

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 215 · function

```
void UE::AISense_Sight::FTimingSlicingInfo::PushQueryInfo(const bool bIsInRange,const float Age)
```

AST · строки 215–227

```
217 Если (bIsInRange)
219   Операция — ++InRangeCount
220   Обновляет InRangeAgeSum операцией += с Age
222 Иначе
224   Операция — ++OutOfRangeCount
225   Обновляет OutOfRangeAgeSum операцией += с Age
```

<a id="sym-1160692"></a>

## UE::AISense_Sight::FTimingSlicingInfo::ToString

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 229 · function

```
FString UE::AISense_Sight::FTimingSlicingInfo::ToString() const
```

AST · строки 229–241

```
231 Объявляет — FString Info = FString::Format(TEXT("in {0} seconds"), {EndTime - StartTime});
232 Если (InRangeCount > 0)
234   Вызывает Info.Append(FString::Format(TEXT("[{0} InRange Age:{1}]"), {InRangeCount, InRangeAgeSum/InRangeCount}))
236 Если (OutOfRangeCount > 0)
238   Вызывает Info.Append(FString::Format(TEXT("[{0} OutOfRange Age:{1}]"), {OutOfRangeCount, OutOfRangeAgeSum/OutOfRangeCount}))
240 Возвращает Info
```

<a id="sym-1160693"></a>

## UE::AISense_Sight::IsTraceConsideredVisible

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 245 · function

```
bool UE::AISense_Sight::IsTraceConsideredVisible(const FHitResult * HitResult,const AActor * TargetActor)
```

AST · строки 245–254

```
247 Если (HitResult == nullptr)
249   Возвращает true
252 Объявляет — const AActor* HitResultActor = HitResult->HitObjectHandle.FetchActor();
253 Возвращает (HitResultActor ? HitResultActor->IsOwnedBy(TargetActor) : false)
```

<a id="sym-1160694"></a>

## UAISense_Sight::Update

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 257 · function

```
float UAISense_Sight::Update()
```

AST · строки 257–513

```
259 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight)
261 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(GetPerceptionSystem()->GetOuter(), EGetWorldErrorMode::LogAndReturnNull);
263 Если (World == nullptr)
265   Возвращает SuspendNextUpdate
268 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
272 Объявляет — auto RecalcScore = [](FAISightQuery& SightQuery)->EForEachResult { SightQuery.RecalcScore(); return EForEachResult::Continue; };
278 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_UpdateSort)
280 Если (bSightQueriesOutOfRangeDirty)
282   Вызывает ForEach(SightQueriesOutOfRange, RecalcScore)
283   Вызывает SightQueriesOutOfRange.Sort(FAISightQuery::FSortPredicate())
284   Записывает в NextOutOfRangeIndex значение 0
285   Записывает в bSightQueriesOutOfRangeDirty значение false
289 Вызывает ForEach(SightQueriesInRange, RecalcScore)
290 Вызывает SightQueriesInRange.Sort(FAISightQuery::FSortPredicate())
293 Объявляет — int32 TracesCount = 0;
294 Объявляет — int32 AsyncTracesCount = FMath::Max(0, static_cast<int32>(PendingQueriesBudgetReductionRatio * SightQueriesPending.Num()));
295 Объявляет — int32 NumQueriesProcessed = 0;
296 Объявляет — const double TimeSliceEnd = FPlatformTime::Seconds() + MaxTimeSlicePerTick;
297 Объявляет — bool bHitTimeSliceLimit = false;
298 Ветка препроцессора — #if AISENSE_SIGHT_TIMESLICING_DEBUG
299   Объявляет — UE::AISense_Sight::FTimingSlicingInfo SlicingInfo;
301 Объявляет — constexpr int32 InitialInvalidItemsSize = 16;
302 Операция — enum class EOperationType : uint8 { Remove, SwapList, MoveToPending }
308 Операция — struct FQueryOperation { FQueryOperation(bool bInInRange, EOperationType InOpType, int32 InIndex) : bInRange(bInInRange), OpType(InOpType), Index(InIndex) {} bool bInRange; EOperationType OpType; int32 Index; }
315 Объявляет — TArray<FQueryOperation> QueryOperations;
316 Объявляет — TArray<FAISightTarget::FTargetId> InvalidTargets;
317 Вызывает QueryOperations.Reserve(InitialInvalidItemsSize)
318 Вызывает InvalidTargets.Reserve(InitialInvalidItemsSize)
320 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
322 Объявляет — int32 InRangeItr = 0;
323 Объявляет — int32 OutOfRangeItr = 0;
324 Цикл — for (int32 QueryIndex = 0; QueryIndex < SightQueriesInRange.Num() + SightQueriesOutOfRange.Num(); ++QueryIndex)
327   Операция — NumQueriesProcessed++
328   Если ((NumQueriesProcessed % MinQueriesPerTimeSliceCheck) == 0 && FPlatformTime::Seconds() > TimeSliceEnd)
330     Записывает в bHitTimeSliceLimit значение true
333   Если (bHitTimeSliceLimit || TracesCount >= MaxTracesPerTick || AsyncTracesCount >= MaxAsyncTracesPerTick)
335     Выходит из ближайшего цикла или switch — break;
339   Объявляет — int32 InRangeIndex = SightQueriesInRange.IsValidIndex(InRangeItr) ? InRangeItr : INDEX_NONE;
340   Объявляет — FAISightQuery* InRangeQuery = InRangeIndex != INDEX_NONE ? &SightQueriesInRange[InRangeIndex] : nullptr;
343   Объявляет — int32 OutOfRangeIndex = SightQueriesOutOfRange.IsValidIndex(OutOfRangeItr) ? (NextOutOfRangeIndex + OutOfRangeItr) % SightQueriesOutOfRange.Num() : INDEX_NONE;
344   Объявляет — FAISightQuery* OutOfRangeQuery = OutOfRangeIndex != INDEX_NONE ? &SightQueriesOutOfRange[OutOfRangeIndex] : nullptr;
345   Если (OutOfRangeQuery)
347     Вызывает OutOfRangeQuery->RecalcScore()
351   Объявляет — const bool bIsInRangeQuery = (InRangeQuery && OutOfRangeQuery) ? FAISightQuery::FSortPredicate()(*InRangeQuery,*OutOfRangeQuery) : !OutOfRangeQuery;
352   Объявляет — FAISightQuery* SightQuery = bIsInRangeQuery ? InRangeQuery : OutOfRangeQuery;
353   Вызывает ensure(SightQuery)
355   Ветка препроцессора — #if AISENSE_SIGHT_TIMESLICING_DEBUG
356     Вызывает SlicingInfo.PushQueryInfo(bIsInRangeQuery, SightQuery->GetAge())
359   Операция — bIsInRangeQuery ? ++InRangeItr : ++OutOfRangeItr
361   Объявляет — FPerceptionListener& Listener = ListenersMap[SightQuery->ObserverId];
362   Объявляет — FAISightTarget& Target = ObservedTargets[SightQuery->TargetId];
364   Объявляет — AActor* TargetActor = Target.Target.Get();
365   Объявляет — UAIPerceptionComponent* ListenerPtr = Listener.Listener.Get();
366   Вызывает ensure(ListenerPtr)
369   Если (TargetActor && ListenerPtr)
371     Объявляет — const FDigestedSightProperties& PropDigest = DigestedProperties[SightQuery->ObserverId];
372     Объявляет — const AActor* ListenerBodyActor = ListenerPtr->GetBodyActor();
373     Объявляет — float StimulusStrength = DefaultStimulusStrength;
374     Объявляет — FVector SeenLocation(0.f);
375     Объявляет — int32 NumberOfLoSChecksPerformed = 0;
376     Объявляет — int32 NumberOfAsyncLosCheckRequested = 0;
378     Объявляет — const EVisibilityResult VisibilityResult = ComputeVisibility(World, *SightQuery, Listener, ListenerBodyActor, Target, TargetActor, PropDigest, StimulusStrength, SeenLocation, NumberOfLoSChecksPerformed, NumberOfAsyncLosCheckRequested);
380     Обновляет TracesCount операцией += с NumberOfLoSChecksPerformed
381     Обновляет AsyncTracesCount операцией += с NumberOfAsyncLosCheckRequested
383     Если (VisibilityResult == EVisibilityResult::Pending)
385       Вызывает QueryOperations.Add(FQueryOperation(bIsInRangeQuery, EOperationType::MoveToPending, bIsInRangeQuery ? InRangeIndex : OutOfRangeIndex))
387     Иначе
389       Вызывает UE_CLOGF(VisibilityResult != EVisibilityResult::Visible && VisibilityResult != EVisibilityResult::NotVisible, LogAIPerception, Error, "UAISense_Sight::Update received invalid Visibility result [%d] for query between Listener %ls and Target %ls. We'll consider it as NotVisible", int(VisibilityResult), *GetNameSafe(ListenerBodyActor), *GetNameSafe(TargetActor))
391       Объявляет — const bool bIsVisible = VisibilityResult == EVisibilityResult::Visible;
392       Объявляет — const bool bWasVisible = SightQuery->GetLastResult();
393       Объявляет — const FVector TargetLocation = TargetActor->GetActorLocation();
394       Вызывает UpdateQueryVisibilityStatus(*SightQuery, Listener, bIsVisible, SeenLocation, StimulusStrength, *TargetActor, TargetLocation)
396       Объявляет — const float SightRadiusSq = bWasVisible ? PropDigest.LoseSightRadiusSq : PropDigest.SightRadiusSq;
397       Записывает в SightQuery->Importance значение CalcQueryImportance(Listener, TargetLocation, SightRadiusSq)
398       Объявляет — const bool bShouldBeInRange = SightQuery->Importance > 0.0f;
399       Если (bIsInRangeQuery != bShouldBeInRange)
401         Вызывает QueryOperations.Add(FQueryOperation(bIsInRangeQuery, EOperationType::SwapList, bIsInRangeQuery ? InRangeIndex : OutOfRangeIndex))
405       Вызывает SightQuery->OnProcessed()
408   Иначе
411     Вызывает QueryOperations.Add( FQueryOperation(bIsInRangeQuery, EOperationType::Remove, bIsInRangeQuery ? InRangeIndex : OutOfRangeIndex) )
412     Если (TargetActor == nullptr)
414       Вызывает InvalidTargets.AddUnique(SightQuery->TargetId)
418 Записывает в NextOutOfRangeIndex значение SightQueriesOutOfRange.Num() > 0 ? (NextOutOfRangeIndex + OutOfRangeItr) % SightQueriesOutOfRange.Num() : 0
420 Ветка препроцессора — #if AISENSE_SIGHT_TIMESLICING_DEBUG
421   Вызывает SlicingInfo.Stop()
422   Вызывает UE_LOGF(LogAIPerception, VeryVerbose, "UAISense_Sight::Update processed %d sources %ls [time slice limited? %d]", NumQueriesProcessed, *SlicingInfo.ToString(), bHitTimeSliceLimit ? 1 : 0)
423   Ветка препроцессора — #else
424     Вызывает UE_LOGF(LogAIPerception, VeryVerbose, "UAISense_Sight::Update processed %d sources [time slice limited? %d]", NumQueriesProcessed, bHitTimeSliceLimit ? 1 : 0)
427 Если (QueryOperations.Num() > 0)
429   Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_QueryOperations)
432   Вызывает QueryOperations.Sort([](const FQueryOperation& LHS, const FQueryOperation& RHS)->bool { if (LHS.bInRange != RHS.bInRange) return LHS.bInRange; return LHS.Index > RHS.Index; })
439   Объявляет — TArray<FAISightQuery> SightQueriesOutOfRangeToInsert;
440   Перебор — for (const FQueryOperation& Operation : QueryOperations)
442     Выбор ветви — switch (Operation.OpType)
444       Ветка EOperationType::SwapList
446         Если (Operation.bInRange)
448           Вызывает SightQueriesOutOfRangeToInsert.Push(SightQueriesInRange[Operation.Index])
450         Иначе
452           Вызывает SightQueriesInRange.Add(SightQueriesOutOfRange[Operation.Index])
455         Выходит из ближайшего цикла или switch — break;
457       Ветка EOperationType::MoveToPending
459         Вызывает SightQueriesPending.Add(Operation.bInRange ? SightQueriesInRange[Operation.Index] : SightQueriesOutOfRange[Operation.Index])
461         Выходит из ближайшего цикла или switch — break;
463       Ветка EOperationType::Remove
464         Выходит из ближайшего цикла или switch — break;
466       Ветка default
467         Вызывает check(false)
468         Выходит из ближайшего цикла или switch — break;
471     Если (Operation.bInRange)
474       Вызывает SightQueriesInRange.RemoveAtSwap(Operation.Index, EAllowShrinking::No)
476     Иначе
479       Вызывает SightQueriesOutOfRange.RemoveAt(Operation.Index, EAllowShrinking::No)
480       Если (Operation.Index < NextOutOfRangeIndex)
482         Операция — NextOutOfRangeIndex--
487   Если (SightQueriesOutOfRangeToInsert.Num() > 0)
489     Вызывает SightQueriesOutOfRange.Insert(SightQueriesOutOfRangeToInsert.GetData(), SightQueriesOutOfRangeToInsert.Num(), NextOutOfRangeIndex)
490     Обновляет NextOutOfRangeIndex операцией += с SightQueriesOutOfRangeToInsert.Num()
493   Если (InvalidTargets.Num() > 0)
496     Вызывает UE_VLOG(GetPerceptionSystem(), LogAIPerception, Error, TEXT("Invalid sight targets found during UAISense_Sight::Update call"))
498     Перебор — for (const auto& TargetId : InvalidTargets)
501       Вызывает RemoveAllQueriesToTarget_Internal(TargetId)
503       Вызывает ObservedTargets.Remove(TargetId)
507     Вызывает ObservedTargets.Compact()
512 Возвращает 0.f
```

<a id="sym-1160695"></a>

## UAISense_Sight::Update::__anon4e41b1400102

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 273 · function

```
EForEachResult UAISense_Sight::Update::__anon4e41b1400102(FAISightQuery& SightQuery)
```

Лямбда AST · строки 273–276

```
272 Захват лямбды — []
274 Вызывает SightQuery.RecalcScore()
275 Возвращает EForEachResult::Continue
```

<a id="sym-1160696"></a>

## UAISense_Sight::Update::FQueryOperation::FQueryOperation

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 310 · function

```
UAISense_Sight::Update::FQueryOperation::FQueryOperation(bool bInInRange,EOperationType InOpType,int32 InIndex)
```

AST · строки 310–310

```
310 Инициализирует — : bInRange(bInInRange), OpType(InOpType), Index(InIndex)
310 Пустое тело функции.
```

<a id="sym-1160697"></a>

## UAISense_Sight::Update::__anon4e41b1400202

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 433 · function

```
bool UAISense_Sight::Update::__anon4e41b1400202(const FQueryOperation& LHS, const FQueryOperation& RHS)
```

Лямбда AST · строки 433–437

```
432 Захват лямбды — []
434 Если (LHS.bInRange != RHS.bInRange)
435   Возвращает LHS.bInRange
436 Возвращает LHS.Index > RHS.Index
```

<a id="sym-1160698"></a>

## UAISense_Sight::ComputeVisibility

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 515 · function

```
UAISense_Sight::EVisibilityResult UAISense_Sight::ComputeVisibility(UWorld * World,FAISightQuery & SightQuery,FPerceptionListener & Listener,const AActor * ListenerActor,FAISightTarget & Target,AActor * TargetActor,const FDigestedSightProperties & PropDigest,float & OutStimulusStrength,FVector & OutSeenLocation,int32 & OutNumberOfLoSChecksPerformed,int32 & OutNumberOfAsyncLosCheckRequested) const
```

AST · строки 515–586

```
517 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_ComputeVisibility)
520 Если (ShouldAutomaticallySeeTarget(PropDigest, &SightQuery, Listener, TargetActor, OutStimulusStrength))
522   Записывает в OutSeenLocation значение FAISystem::InvalidLocation
523   Возвращает EVisibilityResult::Visible
526 Объявляет — const FVector TargetLocation = TargetActor->GetActorLocation();
527 Объявляет — const float SightRadiusSq = SightQuery.GetLastResult() ? PropDigest.LoseSightRadiusSq : PropDigest.SightRadiusSq;
528 Если (!FAISystem::CheckIsTargetInSightCone(Listener.CachedLocation, Listener.CachedDirection, PropDigest.PeripheralVisionAngleCos, PropDigest.PointOfViewBackwardOffset, PropDigest.NearClippingRadiusSq, SightRadiusSq, TargetLocation))
530   Возвращает EVisibilityResult::NotVisible
533 Если (IAISightTargetInterface* SightTargetInterface = Target.WeakSightTargetInterface.Get())
535   Объявляет — const bool bWasVisible = SightQuery.GetLastResult();
536   Объявляет — FCanBeSeenFromContext Context;
537   Записывает в Context.SightQueryID значение FAISightQueryID(SightQuery)
538   Записывает в Context.ObserverLocation значение Listener.CachedLocation
539   Записывает в Context.IgnoreActor значение ListenerActor
540   Записывает в Context.bWasVisible значение &bWasVisible
542   Объявляет — const EVisibilityResult Result = SightTargetInterface->CanBeSeenFrom(Context, OutSeenLocation, OutNumberOfLoSChecksPerformed, OutNumberOfAsyncLosCheckRequested, OutStimulusStrength, &SightQuery.UserData, &OnPendingCanBeSeenQueryProcessedDelegate);
543   Если (Result == EVisibilityResult::Pending)
546     Вызывает SightQuery.SetTraceInfo(FTraceHandle())
548   Возвращает Result
550 Иначе
553   Объявляет — const FCollisionQueryParams QueryParams = FCollisionQueryParams(SCENE_QUERY_STAT(AILineOfSight), true, ListenerActor);
554   Если (bUseAsynchronousTraceForDefaultSightQueries)
556     Объявляет — const FTraceHandle TraceHandle = World->AsyncLineTraceByChannel(EAsyncTraceType::Single, Listener.CachedLocation, TargetLocation, DefaultSightCollisionChannel, QueryParams, FCollisionResponseParams::DefaultResponseParam, &OnPendingTraceQueryProcessedDelegate);
557     Если (!TraceHandle.IsValid())
559       Возвращает EVisibilityResult::NotVisible
562     Операция — ++OutNumberOfAsyncLosCheckRequested
565     Вызывает SightQuery.SetTraceInfo(TraceHandle)
566     Возвращает EVisibilityResult::Pending
568   Иначе
570     Объявляет — FHitResult HitResult;
571     Объявляет — const bool bHit = World->LineTraceSingleByChannel(HitResult, Listener.CachedLocation, TargetLocation, DefaultSightCollisionChannel, QueryParams, FCollisionResponseParams::DefaultResponseParam);
573     Операция — ++OutNumberOfLoSChecksPerformed
575     Если (UE::AISense_Sight::IsTraceConsideredVisible(bHit ? &HitResult : nullptr, TargetActor))
577       Записывает в OutSeenLocation значение TargetLocation
578       Возвращает EVisibilityResult::Visible
580     Иначе
582       Возвращает EVisibilityResult::NotVisible
```

<a id="sym-1160699"></a>

## UAISense_Sight::UpdateQueryVisibilityStatus

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 588 · function

```
void UAISense_Sight::UpdateQueryVisibilityStatus(FAISightQuery & SightQuery,FPerceptionListener & Listener,const bool bIsVisible,const FVector & SeenLocation,const float StimulusStrength,AActor * TargetActor,const FVector & TargetLocation) const
```

AST · строки 588–594

```
590 Если (TargetActor)
592   Вызывает UpdateQueryVisibilityStatus(SightQuery, Listener, bIsVisible, SeenLocation, StimulusStrength, *TargetActor, TargetLocation)
```

<a id="sym-1160700"></a>

## UAISense_Sight::UpdateQueryVisibilityStatus

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 596 · function

```
void UAISense_Sight::UpdateQueryVisibilityStatus(FAISightQuery & SightQuery,FPerceptionListener & Listener,const bool bIsVisible,const FVector & SeenLocation,const float StimulusStrength,AActor & TargetActor,const FVector & TargetLocation) const
```

AST · строки 596–617

```
598 Если (bIsVisible)
600   Объявляет — const bool bHasValidSeenLocation = SeenLocation != FAISystem::InvalidLocation;
601   Вызывает Listener.RegisterStimulus(&TargetActor, FAIStimulus(*this, StimulusStrength, bHasValidSeenLocation ? SeenLocation : SightQuery.LastSeenLocation, Listener.CachedLocation))
602   Вызывает SightQuery.SetLastResult(true)
603   Если (bHasValidSeenLocation)
605     Записывает в SightQuery.LastSeenLocation значение SeenLocation
609 Иначе
609   Если (SightQuery.GetLastResult())
611     Вызывает Listener.RegisterStimulus(&TargetActor, FAIStimulus(*this, 0.f, TargetLocation, Listener.CachedLocation, FAIStimulus::SensingFailed))
612     Вызывает SightQuery.SetLastResult(false)
613     Записывает в SightQuery.LastSeenLocation значение FAISystem::InvalidLocation
616 Вызывает SIGHT_LOG_SEGMENT(Listener.GetBodyActor(), Listener.CachedLocation, TargetLocation, bIsVisible ? FColor::Green : FColor::Red, TEXT("Target: %s"), *TargetActor.GetName())
```

<a id="sym-1160701"></a>

## UAISense_Sight::OnPendingCanBeSeenQueryProcessed

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 619 · function

```
void UAISense_Sight::OnPendingCanBeSeenQueryProcessed(const FAISightQueryID & QueryID,const bool bIsVisible,const float StimulusStrength,const FVector & SeenLocation,const TOptional<int32> & UserData)
```

AST · строки 619–638

```
621 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_ProcessPendingQuery)
623 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
625 Объявляет — const int32 QueryIdx = SightQueriesPending.IndexOfByPredicate([&QueryID](const FAISightQuery& Element) { return Element.ObserverId == QueryID.ObserverId && Element.TargetId == QueryID.TargetId; });
631 Если (QueryIdx == INDEX_NONE)
634   Завершает вызов без значения
637 Вызывает OnPendingQueryProcessed(QueryIdx, bIsVisible, StimulusStrength, SeenLocation, UserData)
```

<a id="sym-1160702"></a>

## UAISense_Sight::OnPendingCanBeSeenQueryProcessed::__anon4e41b1400302

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 626 · function

```
UAISense_Sight::OnPendingCanBeSeenQueryProcessed::__anon4e41b1400302(const FAISightQuery& Element)
```

Лямбда AST · строки 626–629

```
625 Захват лямбды — [&QueryID]
627 Возвращает Element.ObserverId == QueryID.ObserverId && Element.TargetId == QueryID.TargetId
```

<a id="sym-1160703"></a>

## UAISense_Sight::OnPendingTraceQueryProcessed

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 640 · function

```
void UAISense_Sight::OnPendingTraceQueryProcessed(const FTraceHandle & TraceHandle,FTraceDatum & TraceDatum)
```

AST · строки 640–665

```
642 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_ProcessPendingQuery)
643 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
645 Объявляет — const int32 QueryIdx = SightQueriesPending.IndexOfByPredicate([&TraceHandle](const FAISightQuery& Element) { return Element.TraceInfo.FrameNumber == TraceHandle._Data.FrameNumber && Element.TraceInfo.Index == TraceHandle._Data.Index; });
651 Если (QueryIdx == INDEX_NONE)
654   Завершает вызов без значения
657 Объявляет — AActor* TargetActor = nullptr;
658 Если (const FAISightTarget* Target = ObservedTargets.Find(SightQueriesPending[QueryIdx].TargetId))
660   Записывает в TargetActor значение Target->Target.Get()
662 Объявляет — const bool bIsVisible = UE::AISense_Sight::IsTraceConsideredVisible(TraceDatum.OutHits.Num() > 0 ? &TraceDatum.OutHits[0] : nullptr, TargetActor);
664 Вызывает OnPendingQueryProcessed(QueryIdx, bIsVisible, DefaultStimulusStrength, TraceDatum.End, NullOpt, TargetActor)
```

<a id="sym-1160704"></a>

## UAISense_Sight::OnPendingTraceQueryProcessed::__anon4e41b1400402

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 646 · function

```
UAISense_Sight::OnPendingTraceQueryProcessed::__anon4e41b1400402(const FAISightQuery& Element)
```

Лямбда AST · строки 646–649

```
645 Захват лямбды — [&TraceHandle]
647 Возвращает Element.TraceInfo.FrameNumber == TraceHandle._Data.FrameNumber && Element.TraceInfo.Index == TraceHandle._Data.Index
```

<a id="sym-1160705"></a>

## UAISense_Sight::OnPendingQueryProcessed

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 667 · function

```
void UAISense_Sight::OnPendingQueryProcessed(const int32 SightQueryIndex,const bool bIsVisible,const float StimulusStrength,const FVector & SeenLocation,const TOptional<int32> & UserData,const TOptional<AActor * > InTargetActor)
```

AST · строки 667–727

```
669 Объявляет — FAISightQuery SightQuery = SightQueriesPending[SightQueryIndex];
670 Вызывает SightQueriesPending.RemoveAtSwap(SightQueryIndex, EAllowShrinking::No)
672 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
673 Объявляет — FPerceptionListener* Listener = ListenersMap.Find(SightQuery.ObserverId);
674 Если (Listener == nullptr)
676   Завершает вызов без значения
679 Объявляет — AActor* TargetActor = nullptr;
680 Если (InTargetActor.IsSet())
682   Записывает в TargetActor значение InTargetActor.GetValue()
684 Иначе
686   Объявляет — const FAISightTarget* Target = ObservedTargets.Find(SightQuery.TargetId);
687   Записывает в TargetActor значение Target ? Target->Target.Get() : nullptr
690 Если (TargetActor == nullptr)
692   Завершает вызов без значения
695 Объявляет — const bool bWasVisible = SightQuery.GetLastResult();
696 Объявляет — const FVector TargetLocation = TargetActor->GetActorLocation();
697 Вызывает UpdateQueryVisibilityStatus(SightQuery, *Listener, bIsVisible, SeenLocation, StimulusStrength, *TargetActor, TargetLocation)
699 Если (UserData.IsSet())
701   Записывает в SightQuery.UserData значение UserData.GetValue()
705 Вызывает SightQuery.OnProcessed()
707 Объявляет — const FDigestedSightProperties& PropDigest = DigestedProperties[SightQuery.ObserverId];
708 Объявляет — const float SightRadiusSq = bWasVisible ? PropDigest.LoseSightRadiusSq : PropDigest.SightRadiusSq;
709 Записывает в SightQuery.Importance значение CalcQueryImportance(*Listener, TargetLocation, SightRadiusSq)
710 Объявляет — const bool bShouldBeInRange = SightQuery.Importance > 0.0f;
711 Если (bShouldBeInRange)
713   Вызывает SightQueriesInRange.Add(SightQuery)
715 Иначе
717   Если (bSightQueriesOutOfRangeDirty)
719     Вызывает SightQueriesOutOfRange.Add(SightQuery)
721   Иначе
723     Вызывает SightQueriesOutOfRange.Insert(SightQuery, NextOutOfRangeIndex)
724     Операция — ++NextOutOfRangeIndex
```

<a id="sym-1160706"></a>

## UAISense_Sight::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 729 · function

```
void UAISense_Sight::RegisterEvent(const FAISightEvent & Event)
```

AST · строки 729–732

```
730 Пустое тело функции.
```

<a id="sym-1160707"></a>

## UAISense_Sight::RegisterSource

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 734 · function

```
void UAISense_Sight::RegisterSource(AActor & SourceActor)
```

Передаёт управление RegisterTarget с аргументами SourceActor. Сам вызов записан как отдельная инструкция.

AST · строки 734–737

```
736 Вызывает RegisterTarget(SourceActor)
```

<a id="sym-1160708"></a>

## UAISense_Sight::UnregisterSource

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 739 · function

```
void UAISense_Sight::UnregisterSource(AActor & SourceActor)
```

AST · строки 739–779

```
741 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
743 Объявляет — const FAISightTarget::FTargetId AsTargetId = SourceActor.GetUniqueID();
744 Объявляет — FAISightTarget AsTarget;
746 Если (ObservedTargets.RemoveAndCopyValue(AsTargetId, AsTarget) && (SightQueriesInRange.Num() + SightQueriesOutOfRange.Num() + SightQueriesPending.Num()) > 0)
749   Объявляет — AActor* TargetActor = AsTarget.Target.Get();
753   Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
754   Объявляет — auto RemoveQuery = [this,&ListenersMap,&AsTargetId,&TargetActor](TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)->EReverseForEachResult { FAISightQuery* SightQuery = &SightQueries[QueryIndex]; if (SightQuery->TargetId == AsTargetId) { if (SightQuery->GetLastResult() && TargetActor) { FPerceptionListener& Listener = ListenersMap[SightQuery->ObserverId]; ensure(Listener.Listener.IsValid()); Listener.RegisterStimulus(TargetActor, FAIStimulus(*this, 0.f, SightQuery->LastSeenLocation, Listener.CachedLocation, FAIStimulus::SensingFailed)); } SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No); return EReverseForEachResult::Modified; } return EReverseForEachResult::UnTouched; };
772   Вызывает ReverseForEach(SightQueriesInRange, RemoveQuery)
773   Если (ReverseForEach(SightQueriesOutOfRange, RemoveQuery) == EReverseForEachResult::Modified)
775     Записывает в bSightQueriesOutOfRangeDirty значение true
777   Вызывает ReverseForEach(SightQueriesPending, RemoveQuery)
```

<a id="sym-1160709"></a>

## UAISense_Sight::UnregisterSource::__anon4e41b1400502

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 755 · function

```
EReverseForEachResult UAISense_Sight::UnregisterSource::__anon4e41b1400502(TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)
```

Лямбда AST · строки 755–771

```
754 Захват лямбды — [this,&ListenersMap,&AsTargetId,&TargetActor]
756 Объявляет — FAISightQuery* SightQuery = &SightQueries[QueryIndex];
757 Если (SightQuery->TargetId == AsTargetId)
759   Если (SightQuery->GetLastResult() && TargetActor)
761     Объявляет — FPerceptionListener& Listener = ListenersMap[SightQuery->ObserverId];
762     Вызывает ensure(Listener.Listener.IsValid())
764     Вызывает Listener.RegisterStimulus(TargetActor, FAIStimulus(*this, 0.f, SightQuery->LastSeenLocation, Listener.CachedLocation, FAIStimulus::SensingFailed))
767   Вызывает SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No)
768   Возвращает EReverseForEachResult::Modified
770 Возвращает EReverseForEachResult::UnTouched
```

<a id="sym-1160710"></a>

## UAISense_Sight::RegisterTarget

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 781 · function

```
bool UAISense_Sight::RegisterTarget(AActor & TargetActor,const TFunction<void (FAISightQuery &)> & OnAddedFunc)
```

AST · строки 781–838

```
783 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_RegisterTarget)
785 Объявляет — FAISightTarget* SightTarget = ObservedTargets.Find(TargetActor.GetUniqueID());
788 Если (SightTarget == nullptr || SightTarget->GetTargetActor() != &TargetActor)
790   Объявляет — FAISightTarget NewSightTarget(&TargetActor);
792   Записывает в SightTarget значение &(ObservedTargets.Add(NewSightTarget.TargetId, NewSightTarget))
797   Если (IAISightTargetInterface* InterfaceComponent = TargetActor.FindComponentByInterface<IAISightTargetInterface>())
799     Записывает в SightTarget->WeakSightTargetInterface значение InterfaceComponent
801   Иначе
803     Записывает в SightTarget->WeakSightTargetInterface значение Cast<IAISightTargetInterface>(&TargetActor)
808 Записывает в SightTarget->TeamId значение FGenericTeamId::GetTeamIdentifier(&TargetActor)
811 Объявляет — bool bNewQueriesAdded = false;
812 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
813 Объявляет — const FVector TargetLocation = TargetActor.GetActorLocation();
815 Цикл — for (AIPerception::FListenerMap::TConstIterator ItListener(ListenersMap); ItListener; ++ItListener)
817   Объявляет — const FPerceptionListener& Listener = ItListener->Value;
818   Если (!Listener.HasSense(GetSenseID()) || Listener.GetBodyActor() == &TargetActor)
820     Переходит к следующей итерации — continue;
823   Объявляет — const FDigestedSightProperties& PropDigest = DigestedProperties[Listener.GetListenerID()];
824   Объявляет — const IGenericTeamAgentInterface* ListenersTeamAgent = Listener.GetTeamAgent();
825   Если (RegisterNewQuery(Listener, ListenersTeamAgent, TargetActor, SightTarget->TargetId, TargetLocation, PropDigest, OnAddedFunc))
827     Записывает в bNewQueriesAdded значение true
832 Если (bNewQueriesAdded)
834   Вызывает RequestImmediateUpdate()
837 Возвращает bNewQueriesAdded
```

<a id="sym-1160711"></a>

## UAISense_Sight::OnNewListenerImpl

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 840 · function

```
void UAISense_Sight::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

AST · строки 840–850

```
842 Объявляет — UAIPerceptionComponent* NewListenerPtr = NewListener.Listener.Get();
843 Вызывает check(NewListenerPtr)
844 Объявляет — const UAISenseConfig_Sight* SenseConfig = Cast<const UAISenseConfig_Sight>(NewListenerPtr->GetSenseConfig(GetSenseID()));
845 Вызывает check(SenseConfig)
846 Объявляет — const FDigestedSightProperties PropertyDigest(*SenseConfig);
847 Вызывает DigestedProperties.Add(NewListener.GetListenerID(), PropertyDigest)
849 Вызывает GenerateQueriesForListener(NewListener, PropertyDigest)
```

<a id="sym-1160712"></a>

## UAISense_Sight::GenerateQueriesForListener

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 852 · function

```
void UAISense_Sight::GenerateQueriesForListener(const FPerceptionListener & Listener,const FDigestedSightProperties & PropertyDigest,const TFunction<void (FAISightQuery &)> & OnAddedFunc)
```

AST · строки 852–879

```
854 Объявляет — bool bNewQueriesAdded = false;
855 Объявляет — const IGenericTeamAgentInterface* ListenersTeamAgent = Listener.GetTeamAgent();
856 Объявляет — const AActor* Avatar = Listener.GetBodyActor();
859 Цикл — for (FTargetsContainer::TConstIterator ItTarget(ObservedTargets); ItTarget; ++ItTarget)
861   Объявляет — const AActor* TargetActor = ItTarget->Value.GetTargetActor();
862   Если (TargetActor == nullptr || TargetActor == Avatar)
864     Переходит к следующей итерации — continue;
867   Объявляет — const FVector TargetLocation = TargetActor->GetActorLocation();
868   Если (RegisterNewQuery(Listener, ListenersTeamAgent, *TargetActor, ItTarget->Key, TargetLocation, PropertyDigest, OnAddedFunc))
870     Записывает в bNewQueriesAdded значение true
875 Если (bNewQueriesAdded)
877   Вызывает RequestImmediateUpdate()
```

<a id="sym-1160713"></a>

## UAISense_Sight::RegisterNewQuery

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 881 · function

```
bool UAISense_Sight::RegisterNewQuery(const FPerceptionListener & Listener,const IGenericTeamAgentInterface * ListenersTeamAgent,const AActor & TargetActor,const FAISightTarget::FTargetId & TargetId,const FVector & TargetLocation,const FDigestedSightProperties & PropDigest,const TFunction<void (FAISightQuery &)> & OnAddedFunc)
```

AST · строки 881–907

```
883 Если (!FAISenseAffiliationFilter::ShouldSenseTeam(ListenersTeamAgent, TargetActor, PropDigest.AffiliationFlags))
885   Возвращает false
889 Объявляет — const float Importance = CalcQueryImportance(Listener, TargetLocation, PropDigest.SightRadiusSq);
890 Объявляет — const bool bInRange = Importance > 0.0f;
891 Если (!bInRange)
893   Записывает в bSightQueriesOutOfRangeDirty значение true
896 Объявляет — FAISightQuery& AddedQuery = bInRange ? SightQueriesInRange.AddDefaulted_GetRef() : SightQueriesOutOfRange.AddDefaulted_GetRef();
897 Записывает в AddedQuery.ObserverId значение Listener.GetListenerID()
898 Записывает в AddedQuery.TargetId значение TargetId
899 Записывает в AddedQuery.Importance значение Importance
901 Если (OnAddedFunc)
903   Вызывает OnAddedFunc(AddedQuery)
906 Возвращает true
```

<a id="sym-1160714"></a>

## UAISense_Sight::OnListenerUpdateImpl

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 909 · function

```
void UAISense_Sight::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

AST · строки 909–976

```
911 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_ListenerUpdate)
918 Объявляет — const FAISightTarget::FTargetId AsTargetId = UpdatedListener.GetBodyActorUniqueID();
919 Объявляет — FAISightTarget* AsTarget = ObservedTargets.Find(AsTargetId);
920 Если (AsTarget != nullptr)
922   Если (AsTarget->Target.IsValid())
925     Объявляет — TSet<FPerceptionListenerID> LastVisibleObservers;
926     Вызывает RemoveAllQueriesToTarget(AsTargetId, [&LastVisibleObservers](const FAISightQuery& Query) { if (Query.GetLastResult()) { LastVisibleObservers.Add(Query.ObserverId); } })
934     Вызывает RegisterTarget(*(AsTarget->Target.Get()), [&LastVisibleObservers](FAISightQuery& Query) { Query.SetLastResult(LastVisibleObservers.Contains(Query.ObserverId)); })
939   Иначе
941     Вызывает RemoveAllQueriesToTarget(AsTargetId)
945 Объявляет — const FPerceptionListenerID ListenerID = UpdatedListener.GetListenerID();
947 Если (UpdatedListener.HasSense(GetSenseID()))
950   Объявляет — TSet<FAISightTarget::FTargetId> LastVisibleTargets;
951   Вызывает RemoveAllQueriesByListener(UpdatedListener, [&LastVisibleTargets](const FAISightQuery& Query) { if (Query.GetLastResult()) { LastVisibleTargets.Add(Query.TargetId); } })
959   Объявляет — const UAISenseConfig_Sight* SenseConfig = Cast<const UAISenseConfig_Sight>(UpdatedListener.Listener->GetSenseConfig(GetSenseID()));
960   Вызывает check(SenseConfig)
961   Объявляет — FDigestedSightProperties& PropertiesDigest = DigestedProperties.FindOrAdd(ListenerID);
962   Записывает в PropertiesDigest значение FDigestedSightProperties(*SenseConfig)
964   Вызывает GenerateQueriesForListener(UpdatedListener, PropertiesDigest, [&LastVisibleTargets](FAISightQuery& Query) { Query.SetLastResult(LastVisibleTargets.Contains(Query.TargetId)); })
969 Иначе
972   Вызывает RemoveAllQueriesByListener(UpdatedListener)
974   Вызывает DigestedProperties.Remove(ListenerID)
```

<a id="sym-1160715"></a>

## UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400602

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 927 · function

```
UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400602(const FAISightQuery& Query)
```

Лямбда AST · строки 927–932

```
926 Захват лямбды — [&LastVisibleObservers]
928 Если (Query.GetLastResult())
930   Вызывает LastVisibleObservers.Add(Query.ObserverId)
```

<a id="sym-1160716"></a>

## UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400702

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 935 · function

```
UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400702(FAISightQuery& Query)
```

Лямбда AST · строки 935–937

```
934 Захват лямбды — [&LastVisibleObservers]
936 Вызывает Query.SetLastResult(LastVisibleObservers.Contains(Query.ObserverId))
```

<a id="sym-1160717"></a>

## UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400802

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 952 · function

```
UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400802(const FAISightQuery& Query)
```

Лямбда AST · строки 952–957

```
951 Захват лямбды — [&LastVisibleTargets]
953 Если (Query.GetLastResult())
955   Вызывает LastVisibleTargets.Add(Query.TargetId)
```

<a id="sym-1160718"></a>

## UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400902

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 965 · function

```
UAISense_Sight::OnListenerUpdateImpl::__anon4e41b1400902(FAISightQuery& Query)
```

Лямбда AST · строки 965–967

```
964 Захват лямбды — [&LastVisibleTargets]
966 Вызывает Query.SetLastResult(LastVisibleTargets.Contains(Query.TargetId))
```

<a id="sym-1160719"></a>

## UAISense_Sight::OnListenerConfigUpdated

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 978 · function

```
void UAISense_Sight::OnListenerConfigUpdated(const FPerceptionListener & UpdatedListener)
```

AST · строки 978–997

```
980 Объявляет — bool bSkipListenerUpdate = false;
981 Объявляет — const FPerceptionListenerID ListenerID = UpdatedListener.GetListenerID();
983 Объявляет — FDigestedSightProperties* PropertiesDigest = DigestedProperties.Find(ListenerID);
984 Если (PropertiesDigest)
987   Объявляет — const UAISenseConfig_Sight* SenseConfig = CastChecked<const UAISenseConfig_Sight>(UpdatedListener.Listener->GetSenseConfig(GetSenseID()));
988   Объявляет — FDigestedSightProperties NewPropertiesDigest(*SenseConfig);
989   Записывает в bSkipListenerUpdate значение NewPropertiesDigest.AffiliationFlags == PropertiesDigest->AffiliationFlags
990   Записывает в *PropertiesDigest значение NewPropertiesDigest
993 Если (!bSkipListenerUpdate)
995   Вызывает Super::OnListenerConfigUpdated(UpdatedListener)
```

<a id="sym-1160720"></a>

## UAISense_Sight::OnListenerRemovedImpl

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1000 · function

```
void UAISense_Sight::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

AST · строки 1000–1009

```
1002 Вызывает RemoveAllQueriesByListener(RemovedListener)
1004 Вызывает DigestedProperties.FindAndRemoveChecked(RemovedListener.GetListenerID())
```

<a id="sym-1160721"></a>

## UAISense_Sight::RemoveAllQueriesByListener

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1011 · function

```
void UAISense_Sight::RemoveAllQueriesByListener(const FPerceptionListener & Listener,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc)
```

AST · строки 1011–1039

```
1013 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_RemoveByListener)
1014 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
1016 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerID();
1018 Объявляет — auto RemoveQuery = [&ListenerId, &OnRemoveFunc](TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)->EReverseForEachResult { const FAISightQuery& SightQuery = SightQueries[QueryIndex]; if (SightQuery.ObserverId == ListenerId) { if (OnRemoveFunc) { OnRemoveFunc(SightQuery); } SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No); return EReverseForEachResult::Modified; } return EReverseForEachResult::UnTouched; };
1033 Вызывает ReverseForEach(SightQueriesInRange, RemoveQuery)
1034 Если (ReverseForEach(SightQueriesOutOfRange, RemoveQuery) == EReverseForEachResult::Modified)
1036   Записывает в bSightQueriesOutOfRangeDirty значение true
1038 Вызывает ReverseForEach(SightQueriesPending, RemoveQuery)
```

<a id="sym-1160722"></a>

## UAISense_Sight::RemoveAllQueriesByListener::__anon4e41b1400a02

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1019 · function

```
EReverseForEachResult UAISense_Sight::RemoveAllQueriesByListener::__anon4e41b1400a02(TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)
```

Лямбда AST · строки 1019–1032

```
1018 Захват лямбды — [&ListenerId, &OnRemoveFunc]
1020 Объявляет — const FAISightQuery& SightQuery = SightQueries[QueryIndex];
1022 Если (SightQuery.ObserverId == ListenerId)
1024   Если (OnRemoveFunc)
1026     Вызывает OnRemoveFunc(SightQuery)
1028   Вызывает SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No)
1029   Возвращает EReverseForEachResult::Modified
1031 Возвращает EReverseForEachResult::UnTouched
```

<a id="sym-1160723"></a>

## UAISense_Sight::RemoveAllQueriesToTarget

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1041 · function

```
void UAISense_Sight::RemoveAllQueriesToTarget(const FAISightTarget::FTargetId & TargetId,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc)
```

AST · строки 1041–1045

```
1043 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
1044 Вызывает RemoveAllQueriesToTarget_Internal(TargetId, OnRemoveFunc)
```

<a id="sym-1160724"></a>

## UAISense_Sight::RemoveAllQueriesToTarget_Internal

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1047 · function

```
void UAISense_Sight::RemoveAllQueriesToTarget_Internal(const FAISightTarget::FTargetId & TargetId,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc)
```

AST · строки 1047–1072

```
1049 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sense_Sight_RemoveToTarget)
1051 Объявляет — auto RemoveQuery = [&TargetId, &OnRemoveFunc](TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)->EReverseForEachResult { const FAISightQuery& SightQuery = SightQueries[QueryIndex]; if (SightQuery.TargetId == TargetId) { if (OnRemoveFunc) { OnRemoveFunc(SightQuery); } SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No); return EReverseForEachResult::Modified; } return EReverseForEachResult::UnTouched; };
1066 Вызывает ReverseForEach(SightQueriesInRange, RemoveQuery)
1067 Если (ReverseForEach(SightQueriesOutOfRange, RemoveQuery) == EReverseForEachResult::Modified)
1069   Записывает в bSightQueriesOutOfRangeDirty значение true
1071 Вызывает ReverseForEach(SightQueriesPending, RemoveQuery)
```

<a id="sym-1160725"></a>

## UAISense_Sight::RemoveAllQueriesToTarget_Internal::__anon4e41b1400b02

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1052 · function

```
EReverseForEachResult UAISense_Sight::RemoveAllQueriesToTarget_Internal::__anon4e41b1400b02(TArray<FAISightQuery>& SightQueries, const int32 QueryIndex)
```

Лямбда AST · строки 1052–1065

```
1051 Захват лямбды — [&TargetId, &OnRemoveFunc]
1053 Объявляет — const FAISightQuery& SightQuery = SightQueries[QueryIndex];
1055 Если (SightQuery.TargetId == TargetId)
1057   Если (OnRemoveFunc)
1059     Вызывает OnRemoveFunc(SightQuery)
1061   Вызывает SightQueries.RemoveAtSwap(QueryIndex, EAllowShrinking::No)
1062   Возвращает EReverseForEachResult::Modified
1064 Возвращает EReverseForEachResult::UnTouched
```

<a id="sym-1160726"></a>

## UAISense_Sight::OnListenerForgetsActor

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1074 · function

```
void UAISense_Sight::OnListenerForgetsActor(const FPerceptionListener & Listener,AActor & ActorToForget)
```

AST · строки 1074–1097

```
1076 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerID();
1077 Объявляет — const uint32 TargetId = ActorToForget.GetUniqueID();
1079 Объявляет — auto ForgetPreviousResult = [&ListenerId, &TargetId](FAISightQuery& SightQuery)->EForEachResult { if (SightQuery.ObserverId == ListenerId && SightQuery.TargetId == TargetId) { // assuming one query per observer-target pair SightQuery.ForgetPreviousResult(); return EForEachResult::Break; } return EForEachResult::Continue; };
1090 Если (ForEach(SightQueriesInRange, ForgetPreviousResult) == EForEachResult::Continue)
1092   Если (ForEach(SightQueriesOutOfRange, ForgetPreviousResult) == EForEachResult::Continue)
1094     Вызывает ForEach(SightQueriesPending, ForgetPreviousResult)
```

<a id="sym-1160727"></a>

## UAISense_Sight::OnListenerForgetsActor::__anon4e41b1400c02

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1080 · function

```
EForEachResult UAISense_Sight::OnListenerForgetsActor::__anon4e41b1400c02(FAISightQuery& SightQuery)
```

Лямбда AST · строки 1080–1088

```
1079 Захват лямбды — [&ListenerId, &TargetId]
1081 Если (SightQuery.ObserverId == ListenerId && SightQuery.TargetId == TargetId)
1084   Вызывает SightQuery.ForgetPreviousResult()
1085   Возвращает EForEachResult::Break
1087 Возвращает EForEachResult::Continue
```

<a id="sym-1160728"></a>

## UAISense_Sight::OnListenerForgetsAll

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1099 · function

```
void UAISense_Sight::OnListenerForgetsAll(const FPerceptionListener & Listener)
```

AST · строки 1099–1117

```
1101 Вызывает UE_MT_SCOPED_WRITE_ACCESS(QueriesListAccessDetector)
1103 Объявляет — const FPerceptionListenerID ListenerId = Listener.GetListenerID();
1105 Объявляет — auto ForgetPreviousResult = [&ListenerId](FAISightQuery& SightQuery)->EForEachResult { if (SightQuery.ObserverId == ListenerId) { SightQuery.ForgetPreviousResult(); } return EForEachResult::Continue; };
1114 Вызывает ForEach(SightQueriesInRange, ForgetPreviousResult)
1115 Вызывает ForEach(SightQueriesOutOfRange, ForgetPreviousResult)
1116 Вызывает ForEach(SightQueriesPending, ForgetPreviousResult)
```

<a id="sym-1160729"></a>

## UAISense_Sight::OnListenerForgetsAll::__anon4e41b1400d02

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1106 · function

```
EForEachResult UAISense_Sight::OnListenerForgetsAll::__anon4e41b1400d02(FAISightQuery& SightQuery)
```

Лямбда AST · строки 1106–1112

```
1105 Захват лямбды — [&ListenerId]
1107 Если (SightQuery.ObserverId == ListenerId)
1109   Вызывает SightQuery.ForgetPreviousResult()
1111 Возвращает EForEachResult::Continue
```

<a id="sym-1160730"></a>

## UAISense_Sight::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Private/Perception/AISense_Sight.cpp, строка 1120 · function

```
void UAISense_Sight::DescribeSelfToGameplayDebugger(const UAIPerceptionSystem & PerceptionSystem,FGameplayDebuggerCategory & DebuggerCategory) const
```

AST · строки 1120–1132

```
1122 Объявляет — const int32 TotalQueriesCount = SightQueriesInRange.Num() + SightQueriesOutOfRange.Num() + SightQueriesPending.Num();
1123 Вызывает DebuggerCategory.AddTextLine( FString::Printf(TEXT("%s: %d Targets, %d Queries (InRange:%d, OutOfRange:%d, Pending:%d)"), *GetSenseID().Name.ToString(), ObservedTargets.Num(), TotalQueriesCount, SightQueriesInRange.Num(), SightQueriesOutOfRange.Num(), SightQueriesPending.Num()) )
```

<a id="sym-1160731"></a>

## FAITeamStimulusEvent::FAITeamStimulusEvent

Source/Runtime/AIModule/Private/Perception/AISense_Team.cpp, строка 10 · function

```
FAITeamStimulusEvent::FAITeamStimulusEvent(AActor * InBroadcaster,AActor * InEnemy,const FVector & InLastKnowLocation,float EventRange,float PassedInfoAge,float InStrength)
```

AST · строки 10–16

```
11 Инициализирует — : LastKnowLocation(InLastKnowLocation), RangeSq(FMath::Square(EventRange)), InformationAge(PassedInfoAge), Strength(InStrength), Broadcaster(InBroadcaster), Enemy(InEnemy)
13 Вызывает CacheBroadcastLocation()
15 Записывает в TeamIdentifier значение FGenericTeamId::GetTeamIdentifier(InBroadcaster)
```

<a id="sym-1160732"></a>

## UAISense_Team::UAISense_Team

Source/Runtime/AIModule/Private/Perception/AISense_Team.cpp, строка 21 · function

```
UAISense_Team::UAISense_Team(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Пустое тело функции.
```

<a id="sym-1160733"></a>

## UAISense_Team::Update

Source/Runtime/AIModule/Private/Perception/AISense_Team.cpp, строка 26 · function

```
float UAISense_Team::Update()
```

AST · строки 26–57

```
28 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
30 Цикл — for (AIPerception::FListenerMap::TIterator ListenerIt(ListenersMap); ListenerIt; ++ListenerIt)
32   Объявляет — FPerceptionListener& Listener = ListenerIt->Value;
34   Если (Listener.HasSense(GetSenseID()) == false)
37     Переходит к следующей итерации — continue;
40   Перебор — for (const FAITeamStimulusEvent& Event : RegisteredEvents)
43     Если (Listener.TeamIdentifier != Event.TeamIdentifier || FVector::DistSquared(Event.GetBroadcastLocation(), Listener.CachedLocation) > Event.RangeSq)
46       Переходит к следующей итерации — continue;
49     Вызывает Listener.RegisterStimulus(Event.Enemy, FAIStimulus(*this, Event.Strength, Event.LastKnowLocation, Event.GetBroadcastLocation(), FAIStimulus::SensingSucceeded).SetStimulusAge(Event.InformationAge))
53 Вызывает RegisteredEvents.Reset()
56 Возвращает SuspendNextUpdate
```

<a id="sym-1160734"></a>

## UAISense_Team::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Team.cpp, строка 59 · function

```
void UAISense_Team::RegisterEvent(const FAITeamStimulusEvent & Event)
```

AST · строки 59–64

```
61 Вызывает RegisteredEvents.Add(Event)
63 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160735"></a>

## FAITouchEvent::GetTouchedActorAsPerceptionListener

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 15 · function

```
IAIPerceptionListenerInterface * FAITouchEvent::GetTouchedActorAsPerceptionListener() const
```

AST · строки 15–31

```
17 Объявляет — IAIPerceptionListenerInterface* Listener = nullptr;
18 Если (TouchReceiver)
20   Записывает в Listener значение Cast<IAIPerceptionListenerInterface>(TouchReceiver)
21   Если (Listener == nullptr)
23     Объявляет — const APawn* ListenerAsPawn = Cast<APawn>(TouchReceiver);
24     Если (ListenerAsPawn)
26       Записывает в Listener значение Cast<IAIPerceptionListenerInterface>(ListenerAsPawn->GetController())
30 Возвращает Listener
```

<a id="sym-1160736"></a>

## UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 36 · function

```
UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties(const UAISenseConfig_Touch & SenseConfig)
```

Границы Ctags · строки 36–39

```
38 Записывает в AffiliationFlags значение SenseConfig.DetectionByAffiliation.GetAsFlags()
```

<a id="sym-1160737"></a>

## UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 41 · function

```
UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties()
```

Границы Ctags · строки 41–44

```
43 Записывает в AffiliationFlags значение FAISenseAffiliationFilter::DetectAllFlags()
```

<a id="sym-1160738"></a>

## UAISense_Touch::UAISense_Touch

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 49 · function

```
UAISense_Touch::UAISense_Touch(const FObjectInitializer & ObjectInitializer)
```

AST · строки 49–58

```
49 Инициализирует — : Super(ObjectInitializer)
52 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
54   Вызывает OnNewListenerDelegate.BindUObject(this, &UAISense_Touch::OnNewListenerImpl)
55   Вызывает OnListenerUpdateDelegate.BindUObject(this, &UAISense_Touch::OnListenerUpdateImpl)
56   Вызывает OnListenerRemovedDelegate.BindUObject(this, &UAISense_Touch::OnListenerRemovedImpl)
```

<a id="sym-1160739"></a>

## UAISense_Touch::OnNewListenerImpl

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 60 · function

```
void UAISense_Touch::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

AST · строки 60–68

```
62 Объявляет — UAIPerceptionComponent* ListenerPtr = NewListener.Listener.Get();
63 Вызывает check(ListenerPtr)
64 Объявляет — const UAISenseConfig_Touch* SenseConfig = Cast<const UAISenseConfig_Touch>(ListenerPtr->GetSenseConfig(GetSenseID()));
65 Вызывает check(SenseConfig)
66 Объявляет — const FDigestedTouchProperties PropertyDigest(*SenseConfig);
67 Вызывает DigestedProperties.Add(NewListener.GetListenerID(), PropertyDigest)
```

<a id="sym-1160740"></a>

## UAISense_Touch::OnListenerUpdateImpl

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 70 · function

```
void UAISense_Touch::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

AST · строки 70–85

```
72 Объявляет — const FPerceptionListenerID ListenerID = UpdatedListener.GetListenerID();
74 Если (UpdatedListener.HasSense(GetSenseID()))
76   Объявляет — const UAISenseConfig_Touch* SenseConfig = Cast<const UAISenseConfig_Touch>(UpdatedListener.Listener->GetSenseConfig(GetSenseID()));
77   Вызывает check(SenseConfig)
78   Объявляет — FDigestedTouchProperties& PropertiesDigest = DigestedProperties.FindOrAdd(ListenerID);
79   Записывает в PropertiesDigest значение FDigestedTouchProperties(*SenseConfig)
81 Иначе
83   Вызывает DigestedProperties.Remove(ListenerID)
```

<a id="sym-1160741"></a>

## UAISense_Touch::OnListenerRemovedImpl

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 87 · function

```
void UAISense_Touch::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

AST · строки 87–90

```
89 Вызывает DigestedProperties.FindAndRemoveChecked(RemovedListener.GetListenerID())
```

<a id="sym-1160742"></a>

## UAISense_Touch::Update

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 92 · function

```
float UAISense_Touch::Update()
```

AST · строки 92–126

```
94 Объявляет — AIPerception::FListenerMap& ListenersMap = *GetListeners();
96 Перебор — for (const FAITouchEvent& Event : RegisteredEvents)
98   Если (Event.TouchReceiver != nullptr && Event.OtherActor != nullptr)
100     Объявляет — IAIPerceptionListenerInterface* PerceptionListener = Event.GetTouchedActorAsPerceptionListener();
101     Если (PerceptionListener != nullptr)
103       Объявляет — const UAIPerceptionComponent* PerceptionComponent = PerceptionListener->GetPerceptionComponent();
104       Если (PerceptionComponent != nullptr && ListenersMap.Contains(PerceptionComponent->GetListenerId()))
107         Объявляет — FPerceptionListener& Listener = ListenersMap[PerceptionComponent->GetListenerId()];
108         Если (Listener.HasSense(GetSenseID()))
110           Объявляет — const FDigestedTouchProperties* PropDigest = DigestedProperties.Find(Listener.GetListenerID());
111           Если (PropDigest && FAISenseAffiliationFilter::ShouldSenseTeam(Listener.TeamIdentifier, Event.TeamIdentifier, PropDigest->AffiliationFlags) == false)
113             Переходит к следующей итерации — continue;
115           Вызывает Listener.RegisterStimulus(Event.OtherActor, FAIStimulus(*this, 1.f, Event.Location, Event.Location))
122 Вызывает RegisteredEvents.Reset()
125 Возвращает SuspendNextUpdate
```

<a id="sym-1160743"></a>

## UAISense_Touch::RegisterEvent

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 128 · function

```
void UAISense_Touch::RegisterEvent(const FAITouchEvent & Event)
```

AST · строки 128–133

```
130 Вызывает RegisteredEvents.Add(Event)
132 Вызывает RequestImmediateUpdate()
```

<a id="sym-1160744"></a>

## UAISense_Touch::ReportTouchEvent

Source/Runtime/AIModule/Private/Perception/AISense_Touch.cpp, строка 135 · function

```
void UAISense_Touch::ReportTouchEvent(UObject * WorldContextObject,AActor * TouchReceiver,AActor * OtherActor,FVector Location)
```

AST · строки 135–143

```
137 Объявляет — UAIPerceptionSystem* PerceptionSystem = UAIPerceptionSystem::GetCurrent(WorldContextObject);
138 Если (PerceptionSystem)
140   Объявляет — const FAITouchEvent Event(TouchReceiver, OtherActor, Location);
141   Вызывает PerceptionSystem->OnEvent(Event)
```

<a id="sym-1160745"></a>

## UAISightTargetInterface::UAISightTargetInterface

Source/Runtime/AIModule/Private/Perception/AISightTargetInterface.cpp, строка 7 · function

```
UAISightTargetInterface::UAISightTargetInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1160746"></a>

## UPawnSensingComponent::UPawnSensingComponent

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 19 · function

```
UPawnSensingComponent::UPawnSensingComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–40

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в LOSHearingThreshold значение 2800.f
23 Записывает в HearingThreshold значение 1400.0f
24 Записывает в SightRadius значение 5000.0f
25 Записывает в PeripheralVisionAngle значение 90.f
26 Записывает в PeripheralVisionCosine значение FMath::Cos(FMath::DegreesToRadians(PeripheralVisionAngle))
28 Записывает в SensingInterval значение 0.5f
29 Записывает в HearingMaxSoundAge значение 1.f
31 Записывает в bOnlySensePlayers значение true
32 Записывает в bHearNoises значение true
33 Записывает в bSeePawns значение true
35 Записывает в PrimaryComponentTick.bCanEverTick значение false
36 Записывает в bWantsInitializeComponent значение true
37 Записывает в bAutoActivate значение false
39 Записывает в bEnableSensingUpdates значение true
```

<a id="sym-1160747"></a>

## UPawnSensingComponent::SetPeripheralVisionAngle

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 43 · function

```
void UPawnSensingComponent::SetPeripheralVisionAngle(const float NewPeripheralVisionAngle)
```

AST · строки 43–47

```
45 Записывает в PeripheralVisionAngle значение NewPeripheralVisionAngle
46 Записывает в PeripheralVisionCosine значение FMath::Cos(FMath::DegreesToRadians(PeripheralVisionAngle))
```

<a id="sym-1160748"></a>

## UPawnSensingComponent::InitializeComponent

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 50 · function

```
void UPawnSensingComponent::InitializeComponent()
```

AST · строки 50–60

```
52 Вызывает Super::InitializeComponent()
53 Вызывает SetPeripheralVisionAngle(PeripheralVisionAngle)
55 Если (bEnableSensingUpdates)
57   Записывает в bEnableSensingUpdates значение false
58   Вызывает SetSensingUpdatesEnabled(true)
```

<a id="sym-1160749"></a>

## UPawnSensingComponent::SetSensingUpdatesEnabled

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 63 · function

```
void UPawnSensingComponent::SetSensingUpdatesEnabled(const bool bEnabled)
```

AST · строки 63–80

```
65 Если (bEnableSensingUpdates != bEnabled)
67   Записывает в bEnableSensingUpdates значение bEnabled
69   Если (bEnabled && SensingInterval > 0.f)
72     Объявляет — const float InitialDelay = (SensingInterval * FMath::SRand()) + KINDA_SMALL_NUMBER;
73     Вызывает SetTimer(InitialDelay)
75   Иначе
77     Вызывает SetTimer(0.f)
```

<a id="sym-1160750"></a>

## UPawnSensingComponent::SetTimer

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 83 · function

```
void UPawnSensingComponent::SetTimer(const float TimeInterval)
```

AST · строки 83–91

```
86 Объявляет — AActor* const Owner = GetOwner();
87 Если (IsValid(Owner) && GEngine->GetNetMode(GetWorld()) < NM_Client)
89   Вызывает Owner->GetWorldTimerManager().SetTimer(TimerHandle_OnTimer, this, &UPawnSensingComponent::OnTimer, TimeInterval, false)
```

<a id="sym-1160751"></a>

## UPawnSensingComponent::SetSensingInterval

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 94 · function

```
void UPawnSensingComponent::SetSensingInterval(const float NewSensingInterval)
```

AST · строки 94–126

```
96 Если (SensingInterval != NewSensingInterval)
98   Записывает в SensingInterval значение NewSensingInterval
100   Объявляет — AActor* const Owner = GetOwner();
101   Если (IsValid(Owner))
103     Если (SensingInterval <= 0.f)
105       Вызывает SetTimer(0.f)
107     Иначе
107       Если (bEnableSensingUpdates)
109         Объявляет — float CurrentElapsed = Owner->GetWorldTimerManager().GetTimerElapsed(TimerHandle_OnTimer);
110         Записывает в CurrentElapsed значение FMath::Max(0.f, CurrentElapsed)
112         Если (CurrentElapsed < SensingInterval)
115           Вызывает SetTimer(SensingInterval - CurrentElapsed)
117         Иначе
117           Если (CurrentElapsed > SensingInterval)
121             Вызывает SetTimer(KINDA_SMALL_NUMBER)
```

<a id="sym-1160752"></a>

## UPawnSensingComponent::OnTimer

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 129 · function

```
void UPawnSensingComponent::OnTimer()
```

AST · строки 129–148

```
131 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Sensing)
133 Объявляет — AActor* const Owner = GetOwner();
134 Если (!IsValid(Owner) || !IsValid(Owner->GetWorld()))
136   Завершает вызов без значения
139 Если (CanSenseAnything())
141   Вызывает UpdateAISensing()
144 Если (bEnableSensingUpdates)
146   Вызывает SetTimer(SensingInterval)
```

<a id="sym-1160753"></a>

## UPawnSensingComponent::GetSensorActor

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 151 · function

```
AActor * UPawnSensingComponent::GetSensorActor() const
```

AST · строки 151–167

```
153 Объявляет — AActor* SensorActor = GetOwner();
154 Объявляет — AController* Controller = Cast<AController>(SensorActor);
155 Если (IsValid(Controller))
158   Записывает в SensorActor значение Controller->GetPawn()
161 Если (!IsValid(SensorActor))
163   Возвращает NULL
166 Возвращает SensorActor
```

<a id="sym-1160754"></a>

## UPawnSensingComponent::GetSensorController

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 169 · function

```
AController * UPawnSensingComponent::GetSensorController() const
```

AST · строки 169–188

```
171 Объявляет — AActor* SensorActor = GetOwner();
172 Объявляет — AController* Controller = Cast<AController>(SensorActor);
174 Если (IsValid(Controller))
176   Возвращает Controller
178 Иначе
180   Объявляет — APawn* Pawn = Cast<APawn>(SensorActor);
181   Если (IsValid(Pawn) && IsValid(Pawn->GetController()))
183     Возвращает Pawn->GetController()
187 Возвращает NULL
```

<a id="sym-1160755"></a>

## UPawnSensingComponent::IsSensorActor

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 190 · function

```
bool UPawnSensingComponent::IsSensorActor(const AActor * Actor) const
```

AST · строки 190–193

```
192 Возвращает (Actor == GetSensorActor())
```

<a id="sym-1160756"></a>

## UPawnSensingComponent::HasLineOfSightTo

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 195 · function

```
bool UPawnSensingComponent::HasLineOfSightTo(const AActor * Other) const
```

AST · строки 195–204

```
197 Объявляет — AController* SensorController = GetSensorController();
198 Если (SensorController == NULL)
200   Возвращает false
203 Возвращает SensorController->LineOfSightTo(Other, FVector::ZeroVector, true)
```

<a id="sym-1160757"></a>

## UPawnSensingComponent::CanSenseAnything

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 206 · function

```
bool UPawnSensingComponent::CanSenseAnything() const
```

AST · строки 206–210

```
208 Возвращает ((bHearNoises && OnHearNoise.IsBound()) || (bSeePawns && OnSeePawn.IsBound()))
```

<a id="sym-1160758"></a>

## UPawnSensingComponent::UpdateAISensing

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 213 · function

```
void UPawnSensingComponent::UpdateAISensing()
```

AST · строки 213–244

```
215 Объявляет — AActor* const Owner = GetOwner();
216 Вызывает check(IsValid(Owner))
217 Вызывает check(IsValid(Owner->GetWorld()))
219 Если (bOnlySensePlayers)
221   Цикл — for (FConstPlayerControllerIterator Iterator = Owner->GetWorld()->GetPlayerControllerIterator(); Iterator; ++Iterator)
223     Объявляет — APlayerController* PC = Iterator->Get();
224     Если (IsValid(PC))
226       Объявляет — APawn* Pawn = PC->GetPawn();
227       Если (IsValid(Pawn) && !IsSensorActor(Pawn))
229         Вызывает SensePawn(*Pawn)
234 Иначе
236   Перебор — for (APawn* Pawn : TActorRange<APawn>(Owner->GetWorld()))
238     Если (!IsSensorActor(Pawn))
240       Вызывает SensePawn(*Pawn)
```

<a id="sym-1160759"></a>

## UPawnSensingComponent::SensePawn

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 247 · function

```
void UPawnSensingComponent::SensePawn(APawn & Pawn)
```

AST · строки 247–297

```
250 Объявляет — bool bHasSeenPawn = false;
251 Объявляет — bool bHasFailedLineOfSightCheck = false;
252 Если (bSeePawns && ShouldCheckVisibilityOf(&Pawn))
254   Если (CouldSeePawn(&Pawn, true))
256     Если (HasLineOfSightTo(&Pawn))
258       Вызывает BroadcastOnSeePawn(Pawn)
259       Записывает в bHasSeenPawn значение true
261     Иначе
263       Записывает в bHasFailedLineOfSightCheck значение true
270 Если (bHasSeenPawn)
272   Завершает вызов без значения
276 Если (!bHearNoises || !OnHearNoise.IsBound())
278   Завершает вызов без значения
281 Объявляет — const UPawnNoiseEmitterComponent* NoiseEmitterComponent = Pawn.GetPawnNoiseEmitterComponent();
282 Если (NoiseEmitterComponent && ShouldCheckAudibilityOf(&Pawn))
288   Если (IsNoiseRelevant(Pawn, *NoiseEmitterComponent, true) && CanHear(Pawn.GetActorLocation(), NoiseEmitterComponent->GetLastNoiseVolume(true), bHasFailedLineOfSightCheck))
290     Вызывает BroadcastOnHearLocalNoise(Pawn, Pawn.GetActorLocation(), NoiseEmitterComponent->GetLastNoiseVolume(true))
292   Иначе
292     Если (IsNoiseRelevant(Pawn, *NoiseEmitterComponent, false) && CanHear(NoiseEmitterComponent->LastRemoteNoisePosition, NoiseEmitterComponent->GetLastNoiseVolume(false), false))
294       Вызывает BroadcastOnHearRemoteNoise(Pawn, NoiseEmitterComponent->LastRemoteNoisePosition, NoiseEmitterComponent->GetLastNoiseVolume(false))
```

<a id="sym-1160760"></a>

## UPawnSensingComponent::BroadcastOnSeePawn

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 300 · function

```
void UPawnSensingComponent::BroadcastOnSeePawn(APawn & Pawn)
```

Передаёт управление OnSeePawn.Broadcast с аргументами &Pawn. Сам вызов записан как отдельная инструкция.

AST · строки 300–303

```
302 Вызывает OnSeePawn.Broadcast(&Pawn)
```

<a id="sym-1160761"></a>

## UPawnSensingComponent::BroadcastOnHearLocalNoise

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 305 · function

```
void UPawnSensingComponent::BroadcastOnHearLocalNoise(APawn & Instigator,const FVector & Location,float Volume)
```

Передаёт управление OnHearNoise.Broadcast с аргументами &Instigator, Location, Volume. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает OnHearNoise.Broadcast(&Instigator, Location, Volume)
```

<a id="sym-1160762"></a>

## UPawnSensingComponent::BroadcastOnHearRemoteNoise

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 310 · function

```
void UPawnSensingComponent::BroadcastOnHearRemoteNoise(APawn & Instigator,const FVector & Location,float Volume)
```

Передаёт управление OnHearNoise.Broadcast с аргументами &Instigator, Location, Volume. Сам вызов записан как отдельная инструкция.

AST · строки 310–313

```
312 Вызывает OnHearNoise.Broadcast(&Instigator, Location, Volume)
```

<a id="sym-1160763"></a>

## UPawnSensingComponent::CouldSeePawn

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 316 · function

```
bool UPawnSensingComponent::CouldSeePawn(const APawn * Other,bool bMaySkipChecks) const
```

AST · строки 316–355

```
318 Если (!Other)
320   Возвращает false
323 Объявляет — const AActor* Owner = GetOwner();
324 Если (!Owner)
326   Возвращает false
329 Объявляет — FVector const OtherLoc = Other->GetActorLocation();
330 Объявляет — FVector const SensorLoc = GetSensorLocation();
331 Объявляет — FVector const SelfToOther = OtherLoc - SensorLoc;
334 Объявляет — FVector::FReal const SelfToOtherDistSquared = SelfToOther.SizeSquared();
335 Если (SelfToOtherDistSquared > FMath::Square(SightRadius))
337   Возвращает false
341 Если (bMaySkipChecks && (FMath::Square(FMath::FRand()) * SelfToOtherDistSquared > FMath::Square(0.4f * SightRadius)))
343   Возвращает false
349 Объявляет — FVector const SelfToOtherDir = SelfToOther.GetSafeNormal();
350 Объявляет — FVector const MyFacingDir = GetSensorRotation().Vector();
354 Возвращает ((SelfToOtherDir | MyFacingDir) >= PeripheralVisionCosine)
```

<a id="sym-1160764"></a>

## UPawnSensingComponent::IsNoiseRelevant

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 358 · function

```
bool UPawnSensingComponent::IsNoiseRelevant(const APawn & Pawn,const UPawnNoiseEmitterComponent & NoiseEmitterComponent,bool bSourceWithinNoiseEmitter) const
```

AST · строки 358–381

```
361 Если (NoiseEmitterComponent.GetLastNoiseVolume(bSourceWithinNoiseEmitter) <= 0.f)
363   Возвращает false
366 Объявляет — float LastNoiseTime = NoiseEmitterComponent.GetLastNoiseTime(bSourceWithinNoiseEmitter);
368 Если (Pawn.GetWorld()->TimeSince(LastNoiseTime) > HearingMaxSoundAge)
370   Возвращает false
374 Объявляет — AActor* SensorActor = GetSensorActor();
375 Если (!SensorActor || (LastNoiseTime < SensorActor->CreationTime))
377   Возвращает false
380 Возвращает true
```

<a id="sym-1160765"></a>

## UPawnSensingComponent::GetSensorLocation

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 383 · function

```
FVector UPawnSensingComponent::GetSensorLocation() const
```

AST · строки 383–395

```
385 Объявляет — FVector SensorLocation(FVector::ZeroVector);
386 Объявляет — const AActor* SensorActor = GetSensorActor();
388 Если (SensorActor != NULL)
390   Объявляет — FRotator ViewRotation;
391   Вызывает SensorActor->GetActorEyesViewPoint(SensorLocation, ViewRotation)
394 Возвращает SensorLocation
```

<a id="sym-1160766"></a>

## UPawnSensingComponent::GetSensorRotation

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 397 · function

```
FRotator UPawnSensingComponent::GetSensorRotation() const
```

AST · строки 397–408

```
399 Объявляет — FRotator SensorRotation(FRotator::ZeroRotator);
400 Объявляет — const AActor* SensorActor = GetSensorActor();
402 Если (SensorActor != NULL)
404   Записывает в SensorRotation значение SensorActor->GetActorRotation()
407 Возвращает SensorRotation
```

<a id="sym-1160767"></a>

## UPawnSensingComponent::CanHear

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 410 · function

```
bool UPawnSensingComponent::CanHear(const FVector & NoiseLoc,float Loudness,bool bFailedLOS) const
```

AST · строки 410–440

```
412 Если (Loudness <= 0.f)
414   Возвращает false
417 Объявляет — const AActor* const Owner = GetOwner();
418 Если (!IsValid(Owner))
420   Возвращает false
423 Объявляет — FVector const HearingLocation = GetSensorLocation();
425 Объявляет — FVector::FReal const LoudnessAdjustedDistSq = (HearingLocation - NoiseLoc).SizeSquared()/(Loudness*Loudness);
426 Если (LoudnessAdjustedDistSq <= FMath::Square(HearingThreshold))
429   Возвращает true
433 Если (bFailedLOS || (LoudnessAdjustedDistSq > FMath::Square(LOSHearingThreshold)))
435   Возвращает false
439 Возвращает !Owner->GetWorld()->LineTraceTestByChannel(HearingLocation, NoiseLoc, ECC_Visibility, FCollisionQueryParams(SCENE_QUERY_STAT(CanHear), true, Owner))
```

<a id="sym-1160768"></a>

## UPawnSensingComponent::ShouldCheckVisibilityOf

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 443 · function

```
bool UPawnSensingComponent::ShouldCheckVisibilityOf(APawn * Pawn) const
```

AST · строки 443–462

```
445 Объявляет — const bool bPawnIsPlayer = (Pawn->GetController() && Pawn->GetController()->PlayerState);
446 Если (!bSeePawns || (bOnlySensePlayers && !bPawnIsPlayer))
448   Возвращает false
451 Если (bPawnIsPlayer && AAIController::AreAIIgnoringPlayers())
453   Возвращает false
456 Если (Pawn->IsHidden())
458   Возвращает false
461 Возвращает true
```

<a id="sym-1160769"></a>

## UPawnSensingComponent::ShouldCheckAudibilityOf

Source/Runtime/AIModule/Private/Perception/PawnSensingComponent.cpp, строка 465 · function

```
bool UPawnSensingComponent::ShouldCheckAudibilityOf(APawn * Pawn) const
```

AST · строки 465–479

```
467 Объявляет — const bool bPawnIsPlayer = (Pawn->GetController() && Pawn->GetController()->PlayerState);
468 Если (!bHearNoises || (bOnlySensePlayers && !bPawnIsPlayer))
470   Возвращает false
473 Если (bPawnIsPlayer && AAIController::AreAIIgnoringPlayers())
475   Возвращает false
478 Возвращает true
```

<a id="sym-1160770"></a>

## UAITask::UAITask

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 11 · function

```
UAITask::UAITask(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в Priority значение uint8(EAITaskPriority::AutonomousAI)
```

<a id="sym-1160771"></a>

## UAITask::GetAIControllerForActor

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 17 · function

```
AAIController * UAITask::GetAIControllerForActor(AActor * Actor)
```

AST · строки 17–31

```
19 Объявляет — AAIController* Result = Cast<AAIController>(Actor);
21 Если (Result == nullptr)
23   Объявляет — APawn* AsPawn = Cast<APawn>(Actor);
24   Если (AsPawn != nullptr)
26     Записывает в Result значение Cast<AAIController>(AsPawn->GetController())
30 Возвращает Result
```

<a id="sym-1160772"></a>

## UAITask::Activate

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 33 · function

```
void UAITask::Activate()
```

AST · строки 33–49

```
35 Вызывает Super::Activate()
37 Если (OwnerController == nullptr)
39   Объявляет — AActor* OwnerActor = GetOwnerActor();
40   Если (OwnerActor)
42     Записывает в OwnerController значение GetAIControllerForActor(OwnerActor)
44   Иначе
```

<a id="sym-1160773"></a>

## UAITask::InitAITask

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 51 · function

```
void UAITask::InitAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,uint8 InPriority)
```

AST · строки 51–60

```
53 Записывает в OwnerController значение &AIOwner
54 Вызывает InitTask(InTaskOwner, InPriority)
56 Если (InPriority == uint8(EAITaskPriority::AutonomousAI))
58   Вызывает AddRequiredResource<UAIResource_Logic>()
```

<a id="sym-1160774"></a>

## UAITask::InitAITask

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 62 · function

```
void UAITask::InitAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner)
```

AST · строки 62–65

```
64 Вызывает InitAITask(AIOwner, InTaskOwner, InTaskOwner.GetGameplayTaskDefaultPriority())
```

<a id="sym-1160775"></a>

## UAITask::RequestAILogicLocking

Source/Runtime/AIModule/Private/Tasks/AITask.cpp, строка 67 · function

```
void UAITask::RequestAILogicLocking()
```

AST · строки 67–70

```
69 Вызывает AddClaimedResource<UAIResource_Logic>()
```

<a id="sym-1160776"></a>

## UAITask_LockLogic::UAITask_LockLogic

Source/Runtime/AIModule/Private/Tasks/AITask_LockLogic.cpp, строка 7 · function

```
UAITask_LockLogic::UAITask_LockLogic(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–9

```
7 Инициализирует — : Super(ObjectInitializer)
8 Пустое тело функции.
```

<a id="sym-1160777"></a>

## UAITask_MoveTo::UAITask_MoveTo

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 14 · function

```
UAITask_MoveTo::UAITask_MoveTo(const FObjectInitializer & ObjectInitializer)
```

AST · строки 14–30

```
15 Инициализирует — : Super(ObjectInitializer)
17 Записывает в bIsPausable значение true
18 Записывает в MoveRequestID значение FAIRequestID::InvalidRequest
20 Вызывает MoveRequest.SetAcceptanceRadius(GET_AI_CONFIG_VAR(AcceptanceRadius))
21 Вызывает MoveRequest.SetReachTestIncludesAgentRadius(GET_AI_CONFIG_VAR(bFinishMoveOnGoalOverlap))
22 Вызывает MoveRequest.SetAllowPartialPath(GET_AI_CONFIG_VAR(bAcceptPartialPaths))
23 Вызывает MoveRequest.SetUsePathfinding(true)
25 Вызывает AddRequiredResource(UAIResource_Movement::StaticClass())
26 Вызывает AddClaimedResource(UAIResource_Movement::StaticClass())
28 Записывает в MoveResult значение EPathFollowingResult::Invalid
29 Записывает в bUseContinuousTracking значение false
```

<a id="sym-1160778"></a>

## UAITask_MoveTo::AIMoveTo

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 32 · function

```
UAITask_MoveTo * UAITask_MoveTo::AIMoveTo(AAIController * Controller,FVector InGoalLocation,AActor * InGoalActor,float AcceptanceRadius,EAIOptionFlag::Type StopOnOverlap,EAIOptionFlag::Type AcceptPartialPath,bool bUsePathfinding,bool bLockAILogic,bool bUseContinuousGoalTracking,EAIOptionFlag::Type ProjectGoalOnNavigation,EAIOptionFlag::Type RequireNavigableEndLocation)
```

AST · строки 32–72

```
37 Объявляет — UAITask_MoveTo* MyTask = Controller ? UAITask::NewAITask<UAITask_MoveTo>(*Controller, EAITaskPriority::High) : nullptr;
38 Если (MyTask)
40   Объявляет — FAIMoveRequest MoveReq;
41   Если (InGoalActor)
43     Вызывает MoveReq.SetGoalActor(InGoalActor)
45   Иначе
47     Вызывает MoveReq.SetGoalLocation(InGoalLocation)
50   Вызывает MoveReq.SetAcceptanceRadius(AcceptanceRadius)
51   Вызывает MoveReq.SetReachTestIncludesAgentRadius(FAISystem::PickAIOption(StopOnOverlap, MoveReq.IsReachTestIncludingAgentRadius()))
52   Вызывает MoveReq.SetAllowPartialPath(FAISystem::PickAIOption(AcceptPartialPath, MoveReq.IsUsingPartialPaths()))
53   Вызывает MoveReq.SetUsePathfinding(bUsePathfinding)
54   Вызывает MoveReq.SetProjectGoalLocation(FAISystem::PickAIOption(ProjectGoalOnNavigation, MoveReq.IsProjectingGoal()))
55   Вызывает MoveReq.SetRequireNavigableEndLocation(FAISystem::PickAIOption(RequireNavigableEndLocation, MoveReq.IsNavigableEndLocationRequired()))
56   Если (Controller)
58     Вызывает MoveReq.SetNavigationFilter(Controller->GetDefaultNavigationFilterClass())
59     Вызывает MoveReq.SetCanStrafe(Controller->bAllowStrafe)
62   Вызывает MyTask->SetUp(Controller, MoveReq)
63   Вызывает MyTask->SetContinuousGoalTracking(bUseContinuousGoalTracking)
65   Если (bLockAILogic)
67     Вызывает MyTask->RequestAILogicLocking()
71 Возвращает MyTask
```

<a id="sym-1160779"></a>

## UAITask_MoveTo::SetUp

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 74 · function

```
void UAITask_MoveTo::SetUp(AAIController * Controller,const FAIMoveRequest & InMoveRequest)
```

AST · строки 74–78

```
76 Записывает в OwnerController значение Controller
77 Записывает в MoveRequest значение InMoveRequest
```

<a id="sym-1160780"></a>

## UAITask_MoveTo::SetContinuousGoalTracking

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 80 · function

```
void UAITask_MoveTo::SetContinuousGoalTracking(bool bEnable)
```

Выполняет присваивание bUseContinuousTracking из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–83

```
82 Записывает в bUseContinuousTracking значение bEnable
```

<a id="sym-1160781"></a>

## UAITask_MoveTo::FinishMoveTask

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 85 · function

```
void UAITask_MoveTo::FinishMoveTask(EPathFollowingResult::Type InResult)
```

AST · строки 85–113

```
87 Если (MoveRequestID.IsValid())
89   Объявляет — UPathFollowingComponent* PFComp = OwnerController ? OwnerController->GetPathFollowingComponent() : nullptr;
90   Если (PFComp && PFComp->GetStatus() != EPathFollowingStatus::Idle)
92     Вызывает ResetObservers()
93     Вызывает PFComp->AbortMove(*this, FPathFollowingResultFlags::OwnerFinished, MoveRequestID)
97 Записывает в MoveResult значение InResult
98 Вызывает EndTask()
100 Если (InResult == EPathFollowingResult::Invalid)
102   Вызывает OnRequestFailed.Broadcast()
104 Иначе
106   Вызывает OnMoveFinished.Broadcast(InResult, OwnerController)
109 Если (OnMoveTaskFinished.IsBound())
111   Вызывает OnMoveTaskFinished.Broadcast(InResult, OwnerController)
```

<a id="sym-1160782"></a>

## UAITask_MoveTo::Activate

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 115 · function

```
void UAITask_MoveTo::Activate()
```

AST · строки 115–124

```
117 Вызывает Super::Activate()
119 Вызывает UE_CVLOG(bUseContinuousTracking, GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("Continuous goal tracking requested, moving to: %s"), MoveRequest.IsMoveToActorRequest() ? TEXT("actor => looping successful moves!") : TEXT("location => will NOT loop"))
122 Записывает в MoveRequestID значение FAIRequestID::InvalidRequest
123 Вызывает ConditionalPerformMove()
```

<a id="sym-1160783"></a>

## UAITask_MoveTo::ConditionalPerformMove

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 126 · function

```
void UAITask_MoveTo::ConditionalPerformMove()
```

AST · строки 126–138

```
128 Если (MoveRequest.IsUsingPathfinding() && OwnerController && OwnerController->ShouldPostponePathUpdates())
130   Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> can't path right now, waiting..."), *GetName())
131   Вызывает OwnerController->GetWorldTimerManager().SetTimer(MoveRetryTimerHandle, this, &UAITask_MoveTo::ConditionalPerformMove, 0.2f, false)
133 Иначе
135   Вызывает MoveRetryTimerHandle.Invalidate()
136   Вызывает PerformMove()
```

<a id="sym-1160784"></a>

## UAITask_MoveTo::PerformMove

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 140 · function

```
void UAITask_MoveTo::PerformMove()
```

AST · строки 140–182

```
142 Объявляет — UPathFollowingComponent* PFComp = OwnerController ? OwnerController->GetPathFollowingComponent() : nullptr;
143 Если (PFComp == nullptr)
145   Вызывает FinishMoveTask(EPathFollowingResult::Invalid)
146   Завершает вызов без значения
149 Вызывает ResetObservers()
150 Вызывает ResetTimers()
153 Объявляет — FNavPathSharedPtr FollowedPath;
154 Объявляет — const FPathFollowingRequestResult ResultData = OwnerController->MoveTo(MoveRequest, &FollowedPath);
156 Выбор ветви — switch (ResultData.Code)
158   Ветка EPathFollowingRequestResult::Failed
159     Вызывает FinishMoveTask(EPathFollowingResult::Invalid)
160     Выходит из ближайшего цикла или switch — break;
162   Ветка EPathFollowingRequestResult::AlreadyAtGoal
163     Записывает в MoveRequestID значение ResultData.MoveId
164     Вызывает OnRequestFinished(ResultData.MoveId, FPathFollowingResult(EPathFollowingResult::Success, FPathFollowingResultFlags::AlreadyAtGoal))
165     Выходит из ближайшего цикла или switch — break;
167   Ветка EPathFollowingRequestResult::RequestSuccessful
168     Записывает в MoveRequestID значение ResultData.MoveId
169     Записывает в PathFinishDelegateHandle значение PFComp->OnRequestFinished.AddUObject(this, &UAITask_MoveTo::OnRequestFinished)
170     Вызывает SetObservedPath(FollowedPath)
172     Если (IsFinished())
174       Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Error, TEXT("%s> re-Activating Finished task!"), *GetName())
176     Выходит из ближайшего цикла или switch — break;
178   Ветка default
179     Вызывает checkNoEntry()
180     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160785"></a>

## UAITask_MoveTo::Pause

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 184 · function

```
void UAITask_MoveTo::Pause()
```

AST · строки 184–193

```
186 Если (OwnerController && MoveRequestID.IsValid())
188   Вызывает OwnerController->PauseMove(MoveRequestID)
191 Вызывает ResetTimers()
192 Вызывает Super::Pause()
```

<a id="sym-1160786"></a>

## UAITask_MoveTo::Resume

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 195 · function

```
void UAITask_MoveTo::Resume()
```

AST · строки 195–204

```
197 Вызывает Super::Resume()
199 Если (!MoveRequestID.IsValid() || (OwnerController && !OwnerController->ResumeMove(MoveRequestID)))
201   Вызывает UE_CVLOG(MoveRequestID.IsValid(), GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> Resume move failed, starting new one."), *GetName())
202   Вызывает ConditionalPerformMove()
```

<a id="sym-1160787"></a>

## UAITask_MoveTo::SetObservedPath

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 206 · function

```
void UAITask_MoveTo::SetObservedPath(FNavPathSharedPtr InPath)
```

AST · строки 206–222

```
208 Если (PathUpdateDelegateHandle.IsValid() && Path.IsValid())
210   Вызывает Path->RemoveObserver(PathUpdateDelegateHandle)
213 Вызывает PathUpdateDelegateHandle.Reset()
215 Записывает в Path значение InPath
216 Если (Path.IsValid())
219   Вызывает Path->EnableRecalculationOnInvalidation(false)
220   Записывает в PathUpdateDelegateHandle значение Path->AddObserver(FNavigationPath::FPathObserverDelegate::FDelegate::CreateUObject(this, &UAITask_MoveTo::OnPathEvent))
```

<a id="sym-1160788"></a>

## UAITask_MoveTo::ResetObservers

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 224 · function

```
void UAITask_MoveTo::ResetObservers()
```

AST · строки 224–251

```
226 Если (Path.IsValid())
228   Вызывает Path->DisableGoalActorObservation()
231 Если (PathFinishDelegateHandle.IsValid())
233   Объявляет — UPathFollowingComponent* PFComp = OwnerController ? OwnerController->GetPathFollowingComponent() : nullptr;
234   Если (PFComp)
236     Вызывает PFComp->OnRequestFinished.Remove(PathFinishDelegateHandle)
239   Вызывает PathFinishDelegateHandle.Reset()
242 Если (PathUpdateDelegateHandle.IsValid())
244   Если (Path.IsValid())
246     Вызывает Path->RemoveObserver(PathUpdateDelegateHandle)
249   Вызывает PathUpdateDelegateHandle.Reset()
```

<a id="sym-1160789"></a>

## UAITask_MoveTo::ResetTimers

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 253 · function

```
void UAITask_MoveTo::ResetTimers()
```

AST · строки 253–262

```
255 Если (IsValid(OwnerController) && IsValid(OwnerController->GetWorld()))
258   Вызывает OwnerController->GetWorldTimerManager().ClearAllTimersForObject(this)
260 Вызывает MoveRetryTimerHandle.Invalidate()
261 Вызывает PathRetryTimerHandle.Invalidate()
```

<a id="sym-1160790"></a>

## UAITask_MoveTo::OnDestroy

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 264 · function

```
void UAITask_MoveTo::OnDestroy(bool bInOwnerFinished)
```

AST · строки 264–283

```
266 Вызывает Super::OnDestroy(bInOwnerFinished)
268 Вызывает ResetObservers()
269 Вызывает ResetTimers()
271 Если (MoveRequestID.IsValid())
273   Объявляет — UPathFollowingComponent* PFComp = OwnerController ? OwnerController->GetPathFollowingComponent() : nullptr;
274   Если (PFComp && PFComp->GetStatus() != EPathFollowingStatus::Idle)
276     Вызывает PFComp->AbortMove(*this, FPathFollowingResultFlags::OwnerFinished, MoveRequestID)
282 Записывает в Path значение nullptr
```

<a id="sym-1160791"></a>

## UAITask_MoveTo::OnRequestFinished

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 285 · function

```
void UAITask_MoveTo::OnRequestFinished(FAIRequestID RequestID,const FPathFollowingResult & Result)
```

AST · строки 285–313

```
287 Если (RequestID == MoveRequestID)
289   Если (Result.HasFlag(FPathFollowingResultFlags::UserAbort) && Result.HasFlag(FPathFollowingResultFlags::NewRequest) && !Result.HasFlag(FPathFollowingResultFlags::ForcedScript))
291     Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> ignoring OnRequestFinished, move was aborted by new request"), *GetName())
293   Иначе
296     Записывает в MoveRequestID значение FAIRequestID::InvalidRequest
298     Если (bUseContinuousTracking && MoveRequest.IsMoveToActorRequest() && Result.IsSuccess())
300       Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> received OnRequestFinished and goal tracking is active! Moving again in next tick"), *GetName())
301       Вызывает GetWorld()->GetTimerManager().SetTimerForNextTick(this, &UAITask_MoveTo::PerformMove)
303     Иначе
305       Вызывает FinishMoveTask(Result.Code)
309 Иначе
309   Если (IsActive())
311     Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Warning, TEXT("%s> received OnRequestFinished with not matching RequestID!"), *GetName())
```

<a id="sym-1160792"></a>

## UAITask_MoveTo::OnPathEvent

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 315 · function

```
void UAITask_MoveTo::OnPathEvent(FNavigationPath * InPath,ENavPathEvent::Type Event)
```

AST с фрагментами · строки 315–353

```
317 Объявляет — const static UEnum* NavPathEventEnum = StaticEnum<ENavPathEvent::Type>();
318 Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> Path event: %s"), *GetName(), *NavPathEventEnum->GetNameStringByValue(Event))
320 Выбор ветви — switch (Event)
322   Ветка ENavPathEvent::NewPath
323   Ветка ENavPathEvent::UpdatedDueToGoalMoved
324   Ветка ENavPathEvent::UpdatedDueToNavigationChanged
325     Если (InPath && InPath->IsPartial() && !MoveRequest.IsUsingPartialPaths())
327       Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT(">> partial path is not allowed, aborting"))
328       Вызывает UPathFollowingComponent::LogPathHelper(OwnerController, InPath, MoveRequest.GetGoalActor())
329       Вызывает FinishMoveTask(EPathFollowingResult::Aborted)
331   Ветка препроцессора — #if ENABLE_VISUAL_LOG
332     Объявляет — else if (!IsActive())
334     Вызывает UPathFollowingComponent::LogPathHelper(OwnerController, InPath, MoveRequest.GetGoalActor())
337   Выходит из ближайшего цикла или switch — break;
339   Ветка ENavPathEvent::Invalidated
340     Вызывает ConditionalUpdatePath()
341     Выходит из ближайшего цикла или switch — break;
343   Ветка ENavPathEvent::Cleared
344   Ветка ENavPathEvent::RePathFailed
345     Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT(">> no path, aborting!"))
346     Вызывает FinishMoveTask(EPathFollowingResult::Aborted)
347     Выходит из ближайшего цикла или switch — break;
349   Ветка ENavPathEvent::MetaPathUpdate
350   Ветка default
351     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1160793"></a>

## UAITask_MoveTo::ConditionalUpdatePath

Source/Runtime/AIModule/Private/Tasks/AITask_MoveTo.cpp, строка 355 · function

```
void UAITask_MoveTo::ConditionalUpdatePath()
```

AST · строки 355–385

```
360 Если (Path.IsValid())
362   Вызывает Path->SetManualRepathWaiting(true)
365 Если (MoveRequest.IsUsingPathfinding() && OwnerController && OwnerController->ShouldPostponePathUpdates())
367   Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> can't path right now, waiting..."), *GetName())
368   Вызывает OwnerController->GetWorldTimerManager().SetTimer(PathRetryTimerHandle, this, &UAITask_MoveTo::ConditionalUpdatePath, 0.2f, false)
370 Иначе
372   Вызывает PathRetryTimerHandle.Invalidate()
374   Объявляет — ANavigationData* NavData = Path.IsValid() ? Path->GetNavigationDataUsed() : nullptr;
375   Если (NavData)
377     Вызывает NavData->RequestRePath(Path, ENavPathUpdateType::NavigationChanged)
379   Иначе
381     Вызывает UE_VLOG(GetGameplayTasksComponent(), LogGameplayTasks, Log, TEXT("%s> unable to repath, aborting!"), *GetName())
382     Вызывает FinishMoveTask(EPathFollowingResult::Aborted)
```

<a id="sym-1160794"></a>

## UAITask_RunEQS::UAITask_RunEQS

Source/Runtime/AIModule/Private/Tasks/AITask_RunEQS.cpp, строка 10 · function

```
UAITask_RunEQS::UAITask_RunEQS(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–15

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bIsPausable значение false
14 Записывает в EQSFinishedDelegate значение FQueryFinishedSignature::CreateUObject(this, &UAITask_RunEQS::OnEQSRequestFinished)
```

<a id="sym-1160795"></a>

## UAITask_RunEQS::RunEQS

Source/Runtime/AIModule/Private/Tasks/AITask_RunEQS.cpp, строка 17 · function

```
UAITask_RunEQS * UAITask_RunEQS::RunEQS(AAIController * Controller,UEnvQuery * QueryTemplate)
```

AST · строки 17–31

```
19 Если (QueryTemplate == nullptr || Controller == nullptr)
21   Возвращает nullptr
24 Объявляет — UAITask_RunEQS* MyTask = UAITask::NewAITask<UAITask_RunEQS>(*Controller, EAITaskPriority::High);
25 Если (MyTask)
27   Записывает в MyTask->EQSRequest.QueryTemplate значение QueryTemplate
30 Возвращает MyTask
```

<a id="sym-1160796"></a>

## UAITask_RunEQS::Activate

Source/Runtime/AIModule/Private/Tasks/AITask_RunEQS.cpp, строка 33 · function

```
void UAITask_RunEQS::Activate()
```

AST · строки 33–42

```
35 Если (EQSRequest.QueryTemplate && OwnerController && OwnerController->GetBlackboardComponent() && OwnerController->GetPawn())
39   Вызывает Super::Activate()
40   Вызывает EQSRequest.Execute(*OwnerController->GetPawn(), OwnerController->GetBlackboardComponent(), EQSFinishedDelegate)
```

<a id="sym-1160797"></a>

## UAITask_RunEQS::OnEQSRequestFinished

Source/Runtime/AIModule/Private/Tasks/AITask_RunEQS.cpp, строка 44 · function

```
void UAITask_RunEQS::OnEQSRequestFinished(TSharedPtr<FEnvQueryResult> Result)
```

AST · строки 44–54

```
46 Если (IsFinished() == false)
48   Записывает в QueryResult значение Result
50   Вызывает NotificationDelegate.ExecuteIfBound(Result)
52   Вызывает EndTask()
```

<a id="sym-1160798"></a>

## FVisualLoggerExtension::DisableEQSRendering

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 16 · function

```
void FVisualLoggerExtension::DisableEQSRendering(AActor * HelperActor)
```

AST · строки 16–31

```
18 Ветка препроцессора — #if USE_EQS_DEBUGGER
19   Если (HelperActor)
21     Записывает в SelectedEQSId значение INDEX_NONE
22     Объявляет — UEQSRenderingComponent* EQSRenderComp = HelperActor->FindComponentByClass<UEQSRenderingComponent>();
23     Если (EQSRenderComp)
25       Вызывает EQSRenderComp->SetHiddenInGame(true)
26       Вызывает EQSRenderComp->Deactivate()
27       Вызывает EQSRenderComp->ClearStoredDebugData()
```

<a id="sym-1160799"></a>

## FVisualLoggerExtension::ResetData

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 35 · function

```
void FVisualLoggerExtension::ResetData(IVisualLoggerEditorInterface * EdInterface)
```

AST · строки 35–38

```
37 Вызывает DisableEQSRendering(EdInterface->GetHelperActor())
```

<a id="sym-1160800"></a>

## FVisualLoggerExtension::OnItemsSelectionChanged

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 40 · function

```
void FVisualLoggerExtension::OnItemsSelectionChanged(IVisualLoggerEditorInterface * EdInterface)
```

Передаёт управление DrawData с аргументами EdInterface, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает DrawData(EdInterface, nullptr)
```

<a id="sym-1160801"></a>

## FVisualLoggerExtension::OnLogLineSelectionChanged

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 45 · function

```
void FVisualLoggerExtension::OnLogLineSelectionChanged(IVisualLoggerEditorInterface * EdInterface,TSharedPtr<struct FLogEntryItem> SelectedItem,int64 UserData)
```

AST · строки 45–50

```
47 Записывает в SelectedEQSId значение SelectedItem.IsValid() ? IntCastChecked<int32>(UserData) : INDEX_NONE
48 Вызывает EdInterface->GetHelperActor()->MarkComponentsRenderStateDirty()
49 Вызывает DrawData(EdInterface, NULL)
```

<a id="sym-1160802"></a>

## FVisualLoggerExtension::DrawData

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 52 · function

```
void FVisualLoggerExtension::DrawData(IVisualLoggerEditorInterface * EdInterface,UCanvas * Canvas)
```

AST · строки 52–113

```
54 Если (Canvas == nullptr)
57   Вызывает DisableEQSRendering(EdInterface->GetHelperActor())
60 Объявляет — UWorld* World = EdInterface->GetWorld();
61 Объявляет — AActor* VisLogHelperActor = EdInterface->GetHelperActor();
62 Если (World == nullptr || VisLogHelperActor == nullptr)
64   Завершает вызов без значения
67 Объявляет — int32 EQSRenderingComponentIndex = 0;
68 Объявляет — TArray<FName> RowNames = EdInterface->GetSelectedRows();
69 Перебор — for (const FName& RowName : RowNames)
71   Если (EdInterface->GetSelectedItemIndex(RowName) != INDEX_NONE )
73     Если (EdInterface->IsItemVisible(RowName, EdInterface->GetSelectedItemIndex(RowName)) == false)
75       Переходит к следующей итерации — continue;
78     Объявляет — const FVisualLogDevice::FVisualLogEntryItem& EntryItem = EdInterface->GetSelectedItem(RowName);
79     Если (Canvas == nullptr)
81       Перебор — for (auto& Component : EQSRenderingComponents)
83         Если (Component.IsValid())
85           Вызывает Component->SetHiddenInGame(true)
86           Вызывает Component->Deactivate()
87           Вызывает Component->ClearStoredDebugData()
91     Перебор — for (const auto& CurrentData : EntryItem.Entry.DataBlocks)
93       Объявляет — const FName TagName = CurrentData.TagName;
94       Если (EdInterface->MatchCategoryFilters(TagName.ToString()))
96         Объявляет — UEQSRenderingComponent* EQSRenderComp = (Canvas == nullptr && EQSRenderingComponents.IsValidIndex(EQSRenderingComponentIndex) ? EQSRenderingComponents[EQSRenderingComponentIndex].Get() : nullptr);
97         Если (EQSRenderComp == nullptr && Canvas == nullptr)
99           Записывает в EQSRenderComp значение NewObject<UEQSRenderingComponent>(VisLogHelperActor)
100           Записывает в EQSRenderComp->bDrawOnlyWhenSelected значение false
101           Вызывает EQSRenderComp->RegisterComponent()
102           Вызывает EQSRenderComp->SetHiddenInGame(false)
103           Вызывает EQSRenderComp->Activate()
104           Вызывает EQSRenderComp->MarkRenderStateDirty()
105           Вызывает EQSRenderingComponents.Add(EQSRenderComp)
107         Вызывает DrawData(World, EQSRenderComp, Canvas, VisLogHelperActor, TagName, CurrentData, EntryItem.Entry.TimeStamp)
109       Операция — EQSRenderingComponentIndex++
```

<a id="sym-1160803"></a>

## FVisualLoggerExtension::DrawData

Source/Runtime/AIModule/Private/VisualLoggerExtension.cpp, строка 115 · function

```
void FVisualLoggerExtension::DrawData(UWorld * InWorld,class UEQSRenderingComponent * EQSRenderComp,UCanvas * Canvas,AActor * HelperActor,const FName & TagName,const FVisualLogDataBlock & DataBlock,double Timestamp)
```

AST · строки 115–184

```
117 Ветка препроцессора — #if USE_EQS_DEBUGGER
118   Если (TagName == *EVisLogTags::TAG_EQS)
120     Объявляет — EQSDebug::FQueryData DebugData;
121     Вызывает UEnvQueryDebugHelpers::BlobArrayToDebugData(DataBlock.Data, DebugData, false)
122     Если (EQSRenderComp && !Canvas && (SelectedEQSId == DebugData.Id || SelectedEQSId == INDEX_NONE))
124       Вызывает EQSRenderComp->SetHiddenInGame(false)
125       Вызывает EQSRenderComp->Activate()
126       Вызывает EQSRenderComp->StoreDebugData(DebugData)
130     Объявляет — int32 BestItemIndex = INDEX_NONE;
131     Если (SelectedEQSId != INDEX_NONE && DebugData.Id == SelectedEQSId && Canvas)
133       Объявляет — FVector FireDir = Canvas->SceneView->GetViewDirection();
134       Объявляет — FVector CamLocation = Canvas->SceneView->ViewMatrices.GetViewOrigin();
136       Объявляет — FVector::FReal bestAim = 0.;
137       Цикл — for (int32 Index = 0; Index < DebugData.RenderDebugHelpers.Num(); ++Index)
139         Объявляет — auto& CurrentItem = DebugData.RenderDebugHelpers[Index];
141         Объявляет — const FVector AimDir = CurrentItem.Location - CamLocation;
142         Объявляет — const FVector::FReal FireDist = AimDir.Size();
144         Объявляет — FVector::FReal newAim = FireDir | AimDir;
145         Записывает в newAim значение newAim / FireDist
146         Если (newAim > bestAim)
148           Записывает в BestItemIndex значение Index
149           Записывает в bestAim значение newAim
153       Если (BestItemIndex != INDEX_NONE)
155         Вызывает DrawDebugSphere(InWorld, DebugData.RenderDebugHelpers[BestItemIndex].Location, DebugData.RenderDebugHelpers[BestItemIndex].Radius, 8, FColor::Red, false)
156         Объявляет — int32 FailedTestIndex = DebugData.RenderDebugHelpers[BestItemIndex].FailedTestIndex;
157         Если (FailedTestIndex != INDEX_NONE)
159           Объявляет — FString FailInfo = FString::Printf(TEXT("Selected item failed with test %d: %s (%s)\n'%s' with score %3.3f") , FailedTestIndex , *DebugData.Tests[FailedTestIndex].ShortName , *DebugData.Tests[FailedTestIndex].Detailed , *DebugData.RenderDebugHelpers[BestItemIndex].AdditionalInformation, DebugData.RenderDebugHelpers[BestItemIndex].FailedScore );
165           Объявляет — float OutX, OutY;
166           Вызывает Canvas->StrLen(GEngine->GetSmallFont(), FailInfo, OutX, OutY)
168           Объявляет — FCanvasTileItem TileItem(FVector2D(10, 10), GWhiteTexture, FVector2D(Canvas->SizeX, 2*OutY), FColor(0, 0, 0, 200));
169           Записывает в TileItem.BlendMode значение SE_BLEND_Translucent
170           Вызывает Canvas->DrawItem(TileItem, 0, Canvas->SizeY - 2*OutY)
172           Объявляет — FCanvasTextItem TextItem(FVector2D::ZeroVector, FText::FromString(FailInfo), GEngine->GetSmallFont(), FLinearColor::White);
173           Записывает в TextItem.Depth значение 1.1f
174           Вызывает TextItem.EnableShadow(FColor::Black, FVector2D(1, 1))
175           Вызывает Canvas->DrawItem(TextItem, 5, Canvas->SizeY - 2*OutY)
```

<a id="sym-1160804"></a>

## FAISystem::FindClosestLocation

Source/Runtime/AIModule/Public/AIHelpers.h, строка 18 · prototype

```
FVector FAISystem::FindClosestLocation(const FVector & Origin,const TArray<FVector> & Locations)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158401)

<a id="sym-1160805"></a>

## FAISystem::CheckIsTargetInSightCone

Source/Runtime/AIModule/Public/AIHelpers.h, строка 51 · prototype

```
bool FAISystem::CheckIsTargetInSightCone(const FVector & StartLocation,const FVector & ConeDirectionNormal,float PeripheralVisionAngleCos,float ConeDirectionBackwardOffset,float NearClippingRadiusSq,float const FarClippingRadiusSq,const FVector & TargetLocation)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158402)

Комментарий исходника

```
----------------------------------------------------------------------//
CheckIsTargetInSightCone
F
*****
*             *
*                     *
*                           *
*                               *
*                                   *
\                                 /
\                               /
\                             /
\             X             /
\                         /
\          ***          /
\     *    N    *     /
\ *               * /
N                 N






B

X = StartLocation
B = Backward offset
N = Near Clipping Radius (from the StartLocation adjusted by Backward offset)
F = Far Clipping Radius (from the StartLocation adjusted by Backward offset)
----------------------------------------------------------------------//
```

<a id="sym-1160806"></a>

## UE::AI::GetYawFromVector

Source/Runtime/AIModule/Public/AIHelpers.h, строка 62 · prototype

```
TOptional<float> UE::AI::GetYawFromVector(const FVector & Vector)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158403)

Комментарий исходника

```
This method will extract the yaw radian from the specified vector (The vector does not need to be normalized)
if it is not possible to compute yaw, the function will return an invalid value	 *
```

<a id="sym-1160807"></a>

## UE::AI::GetYawFromRotator

Source/Runtime/AIModule/Public/AIHelpers.h, строка 69 · prototype

```
TOptional<float> UE::AI::GetYawFromRotator(const FRotator & Rotator)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158404)

Комментарий исходника

```
This method will extract the yaw radian from the specified rotator
if it is not possible to compute yaw, the function will not return an invalid value
```

<a id="sym-1160808"></a>

## UE::AI::GetYawFromQuaternion

Source/Runtime/AIModule/Public/AIHelpers.h, строка 76 · prototype

```
TOptional<float> UE::AI::GetYawFromQuaternion(const FQuat & Quaternion)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158405)

Комментарий исходника

```
This method will extract the yaw radian from the specified quaternion
if it is not possible to compute yaw, the function will not return an invalid value
```

<a id="sym-1160809"></a>

## UE::AI::GetActorClassDefaultComponents

Source/Runtime/AIModule/Public/AIHelpers.h, строка 79 · prototype

```
void UE::AI::GetActorClassDefaultComponents(const TSubclassOf<AActor> & ActorClass,TArray<UActorComponent * > & OutComponents,const TSubclassOf<UActorComponent> & InComponentClass=TSubclassOf<UActorComponent> ())
```

[Разбор связанной реализации](symbols-1159.md#sym-1158406)

<a id="sym-1160810"></a>

## IAIModule::Get

Source/Runtime/AIModule/Public/AIModule.h, строка 26 · function

```
IAIModule & IAIModule::Get()
```

Границы Ctags · строки 26–29

```
28 Возвращает FModuleManager::LoadModuleChecked< IAIModule >( "AIModule" )
```

<a id="sym-1160811"></a>

## IAIModule::IsAvailable

Source/Runtime/AIModule/Public/AIModule.h, строка 36 · function

```
bool IAIModule::IsAvailable()
```

AST · строки 36–39

```
38 Возвращает FModuleManager::Get().IsModuleLoaded( "AIModule" )
```

<a id="sym-1160812"></a>

## IAIModule::GetAIAssetCategoryBit

Source/Runtime/AIModule/Public/AIModule.h, строка 43 · prototype

```
EAssetTypeCategories::Type IAIModule::GetAIAssetCategoryBit() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1160813"></a>

## TBVTree::FElementBox::FElementBox

Source/Runtime/AIModule/Public/BVTree.h, строка 29 · function

```
TBVTree::FElementBox::FElementBox()
```

AST · строки 29–30

```
29 Инициализирует — : FBox(ForceInit), ElementIndex(-1)
30 Пустое тело функции.
```

<a id="sym-1160814"></a>

## TBVTree::FElementBox::FElementBox

Source/Runtime/AIModule/Public/BVTree.h, строка 32 · function

```
TBVTree::FElementBox::FElementBox(const FBox & Box)
```

AST · строки 32–33

```
32 Инициализирует — : FBox(Box), ElementIndex(-1)
33 Пустое тело функции.
```

<a id="sym-1160815"></a>

## TBVTree::TBVTree

Source/Runtime/AIModule/Public/BVTree.h, строка 36 · function

```
TBVTree::TBVTree()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1160816"></a>

## TBVTree::TBVTree

Source/Runtime/AIModule/Public/BVTree.h, строка 38 · function

```
TBVTree::TBVTree(const TArray<FElement> & InElements)
```

Передаёт управление Create с аргументами InElements. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает Create(InElements)
```

<a id="sym-1160817"></a>

## TBVTree::TBVTree

Source/Runtime/AIModule/Public/BVTree.h, строка 43 · function

```
TBVTree::TBVTree(TArray<FElement> && InElements)
```

AST · строки 43–46

```
45 Вызывает Create(MoveTemp(InElements))
```

<a id="sym-1160818"></a>

## TBVTree::RecreateTree

Source/Runtime/AIModule/Public/BVTree.h, строка 50 · function

```
void TBVTree::RecreateTree()
```

AST · строки 50–55

```
52 Вызывает Nodes.Reset()
53 Вызывает NodeBoundingBoxes.Reset()
54 Вызывает CreateCommonInternal()
```

<a id="sym-1160819"></a>

## TBVTree::RecreateTree

Source/Runtime/AIModule/Public/BVTree.h, строка 57 · function

```
void TBVTree::RecreateTree(const TArray<FElement> & InElements)
```

AST · строки 57–61

```
59 Вызывает Reset()
60 Вызывает Create(InElements)
```

<a id="sym-1160820"></a>

## TBVTree::RecreateTree

Source/Runtime/AIModule/Public/BVTree.h, строка 63 · function

```
void TBVTree::RecreateTree(TArray<FElement> && InElements)
```

AST · строки 63–67

```
65 Вызывает Reset()
66 Вызывает Create(MoveTemp(InElements))
```

<a id="sym-1160821"></a>

## TBVTree::GetOverlapping

Source/Runtime/AIModule/Public/BVTree.h, строка 69 · function

```
void TBVTree::GetOverlapping(const FBox & Box,TArray<FElement> & OutOverlappingElements) const
```

AST · строки 69–87

```
71 Объявляет — const int LimitIndex = Nodes.Num();
72 Объявляет — int NodeIndex = 0;
74 Цикл с условием — while (NodeIndex < LimitIndex)
76   Объявляет — const bool bOverlap = Box.Intersect(NodeBoundingBoxes[NodeIndex]);
77   Объявляет — const int16 ElementIndex = Nodes[NodeIndex];
78   Объявляет — const bool bLeafNode = (ElementIndex >= 0);
80   Если (bLeafNode && bOverlap)
82     Вызывает OutOverlappingElements.Add(Elements[ElementIndex])
85   Обновляет NodeIndex операцией += с (bOverlap || bLeafNode) ? 1 : -ElementIndex
```

<a id="sym-1160822"></a>

## TBVTree::GetNodes

Source/Runtime/AIModule/Public/BVTree.h, строка 89 · function

```
const TArray<int16,InAllocator> & TBVTree::GetNodes() const
```

Границы Ctags · строки 89–89

```
89 Возвращает Nodes
```

<a id="sym-1160823"></a>

## TBVTree::GetBoundingBoxes

Source/Runtime/AIModule/Public/BVTree.h, строка 90 · function

```
const TArray<FBox,InAllocator> & TBVTree::GetBoundingBoxes() const
```

Границы Ctags · строки 90–90

```
90 Возвращает NodeBoundingBoxes
```

<a id="sym-1160824"></a>

## TBVTree::GetElements

Source/Runtime/AIModule/Public/BVTree.h, строка 91 · function

```
const TArray<FElement> & TBVTree::GetElements() const
```

Границы Ctags · строки 91–91

```
91 Возвращает Elements
```

<a id="sym-1160825"></a>

## TBVTree::GetElements

Source/Runtime/AIModule/Public/BVTree.h, строка 92 · function

```
TArray<FElement> & TBVTree::GetElements()
```

Границы Ctags · строки 92–92

```
92 Возвращает Elements
```

<a id="sym-1160826"></a>

## TBVTree::IsEmpty

Source/Runtime/AIModule/Public/BVTree.h, строка 94 · function

```
bool TBVTree::IsEmpty() const
```

AST · строки 94–94

```
94 Возвращает Nodes.Num() == 0
```

<a id="sym-1160827"></a>

## TBVTree::Subdivide

Source/Runtime/AIModule/Public/BVTree.h, строка 97 · function

```
void TBVTree::Subdivide(TArray<FElementBox> & ElementBBoxes,const int StartIndex,const int LimitIndex,int & CurrentNode)
```

AST · строки 97–145

```
99 Объявляет — const int Count = LimitIndex - StartIndex;
100 Объявляет — const int ThisCurrentNode = CurrentNode;
102 Объявляет — int16& NodeIndex = Nodes[CurrentNode];
103 Объявляет — FBox& NodeBounds = NodeBoundingBoxes[CurrentNode++];
105 Если (Count == 1)
108   Записывает в NodeBounds значение ElementBBoxes[StartIndex]
109   Записывает в NodeIndex значение ElementBBoxes[StartIndex].ElementIndex
111 Иначе
114   Объявляет — const FBox TempNodeBounds = CalcNodeBounds(ElementBBoxes, StartIndex, LimitIndex);
115   Записывает в NodeBounds значение TempNodeBounds
117   Объявляет — const int NumChildNodes = Count * 2 - 1;
121   Записывает в NodeIndex значение -NumChildNodes
123   Объявляет — const int Axis = GetLongestAxis(NodeBounds);
125   Операция — struct FAxisSort { const int Axis; FAxisSort(const int InAxis) : Axis(InAxis) {} bool operator()(const FElementBox& A, const FElementBox& B) const { return ((&A.Min.X)[Axis] < (&B.Min.X)[Axis]); } }
136   Вызывает Algo::Sort(MakeArrayView(ElementBBoxes.GetData() + StartIndex, Count), FAxisSort(Axis))
138   Объявляет — const int SplitIndex = StartIndex + Count / 2;
141   Вызывает Subdivide(ElementBBoxes, StartIndex, SplitIndex, CurrentNode)
143   Вызывает Subdivide(ElementBBoxes, SplitIndex, LimitIndex, CurrentNode)
```

<a id="sym-1160828"></a>

## TBVTree::Subdivide::FAxisSort::FAxisSort

Source/Runtime/AIModule/Public/BVTree.h, строка 128 · function

```
TBVTree::Subdivide::FAxisSort::FAxisSort(const int InAxis)
```

AST · строки 128–128

```
128 Инициализирует — : Axis(InAxis)
128 Пустое тело функции.
```

<a id="sym-1160829"></a>

## TBVTree::Subdivide::FAxisSort::operator ()

Source/Runtime/AIModule/Public/BVTree.h, строка 130 · function

```
bool TBVTree::Subdivide::FAxisSort::operator ()(const FElementBox & A,const FElementBox & B) const
```

AST · строки 130–133

```
132 Возвращает ((&A.Min.X)[Axis] < (&B.Min.X)[Axis])
```

<a id="sym-1160830"></a>

## TBVTree::Reset

Source/Runtime/AIModule/Public/BVTree.h, строка 147 · function

```
void TBVTree::Reset()
```

AST · строки 147–152

```
149 Вызывает Nodes.Reset()
150 Вызывает NodeBoundingBoxes.Reset()
151 Вызывает Elements.Reset()
```

<a id="sym-1160831"></a>

## TBVTree::Create

Source/Runtime/AIModule/Public/BVTree.h, строка 154 · function

```
void TBVTree::Create(const TArray<FElement> & InElements)
```

AST · строки 154–159

```
156 Записывает в Elements значение InElements
158 Вызывает CreateCommonInternal()
```

<a id="sym-1160832"></a>

## TBVTree::Create

Source/Runtime/AIModule/Public/BVTree.h, строка 162 · function

```
void TBVTree::Create(TArray<FElement> && InElements)
```

AST · строки 162–167

```
164 Записывает в Elements значение MoveTemp(InElements)
166 Вызывает CreateCommonInternal()
```

<a id="sym-1160833"></a>

## TBVTree::CreateCommonInternal

Source/Runtime/AIModule/Public/BVTree.h, строка 170 · function

```
void TBVTree::CreateCommonInternal()
```

AST · строки 170–192

```
172 Если (Elements.Num())
174   Объявляет — const int NodesCount = 2 * Elements.Num() - 1;
175   Вызывает Nodes.AddUninitialized(NodesCount)
176   Вызывает NodeBoundingBoxes.AddUninitialized(NodesCount)
178   Объявляет — TArray<FElementBox> ElementBBoxes;
179   Вызывает ElementBBoxes.AddUninitialized(Elements.Num())
181   Объявляет — int Index = 0;
182   Перебор — for (const FElement& Element : Elements)
184     Записывает в ElementBBoxes[Index] значение CalcElementBounds(Element)
185     Записывает в ElementBBoxes[Index].ElementIndex значение Index
186     Операция — ++Index
189   Объявляет — int CurrentNode = 0;
190   Вызывает Subdivide(ElementBBoxes, 0, Elements.Num(), CurrentNode)
```

<a id="sym-1160834"></a>

## TBVTree::CalcNodeBounds

Source/Runtime/AIModule/Public/BVTree.h, строка 194 · function

```
FBox TBVTree::CalcNodeBounds(const TArray<FElementBox> & ElementBBoxes,const int StartIndex,const int LimitIndex)
```

AST · строки 194–202

```
196 Объявляет — FBox Extends(ForceInit);
197 Цикл — for (int Index = StartIndex; Index < LimitIndex; ++Index)
199   Обновляет Extends операцией += с ElementBBoxes[Index]
201 Возвращает Extends
```

<a id="sym-1160835"></a>

## TBVTree::GetLongestAxis

Source/Runtime/AIModule/Public/BVTree.h, строка 204 · function

```
int TBVTree::GetLongestAxis(const FBox & NodeBounds)
```

AST · строки 204–213

```
206 Объявляет — const float MaxX = NodeBounds.Max.X - NodeBounds.Min.X;
207 Объявляет — const float MaxY = NodeBounds.Max.Y - NodeBounds.Min.Y;
208 Объявляет — const float MaxZ = NodeBounds.Max.Z - NodeBounds.Min.Z;
210 Возвращает (MaxX > MaxY && MaxX > MaxZ) ? 0 : ((MaxY > MaxZ) ? 1 : 2)
```

<a id="sym-1160836"></a>

## TBVTree::CalcElementBounds

Source/Runtime/AIModule/Public/BVTree.h, строка 216 · prototype

```
FBox TBVTree::CalcElementBounds(const FElement &)
```

Комментарий исходника

```
you have to supply this yourself
```

<a id="sym-1160837"></a>

## FBehaviorTreeDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Public/BehaviorTreeDelegates.h, строка 15 · prototype

```
FBehaviorTreeDelegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnTreeStarted,const UBehaviorTreeComponent &,const UBehaviorTree &)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTreeStarted,const UBehaviorTreeComponent &,const UBehaviorTree &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1160838"></a>

## FBehaviorTreeDelegates::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Public/BehaviorTreeDelegates.h, строка 18 · prototype

```
FBehaviorTreeDelegates::DECLARE_MULTICAST_DELEGATE_OneParam(FOnTreeDebugTool,const APawn *)
```

Явное объявление · строки 18–18

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTreeDebugTool,const APawn *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1160839"></a>

## FBehaviorTreeNodeInitializationData::FBehaviorTreeNodeInitializationData

Source/Runtime/AIModule/Public/BehaviorTreeNodeInitializationData.h, строка 18 · function

```
FBehaviorTreeNodeInitializationData::FBehaviorTreeNodeInitializationData()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1160840"></a>

## FBehaviorTreeNodeInitializationData::FBehaviorTreeNodeInitializationData

Source/Runtime/AIModule/Public/BehaviorTreeNodeInitializationData.h, строка 19 · function

```
FBehaviorTreeNodeInitializationData::FBehaviorTreeNodeInitializationData(UBTNode * InNode,UBTCompositeNode * InParentNode,uint16 InExecutionIndex,uint8 InTreeDepth,uint16 NodeMemory,uint16 SpecialNodeMemory=0)
```

AST · строки 19–27

```
21 Инициализирует — : Node(InNode), ParentNode(InParentNode), ExecutionIndex(InExecutionIndex), TreeDepth(InTreeDepth)
23 Записывает в SpecialDataSize значение UBehaviorTreeManager::GetAlignedDataSize(SpecialNodeMemory)
25 Объявляет — const uint16 NodeMemorySize = NodeMemory + SpecialDataSize;
26 Записывает в DataSize значение (NodeMemorySize <= 2) ? NodeMemorySize : UBehaviorTreeManager::GetAlignedDataSize(NodeMemorySize)
```

<a id="sym-1160841"></a>

## FBehaviorTreeNodeInitializationData::FMemorySort::operator ()

Source/Runtime/AIModule/Public/BehaviorTreeNodeInitializationData.h, строка 31 · function

```
bool FBehaviorTreeNodeInitializationData::FMemorySort::operator ()(const FBehaviorTreeNodeInitializationData & A,const FBehaviorTreeNodeInitializationData & B) const
```

Результат определяет оператор > для левого операнда A.DataSize и правого операнда B.DataSize.

AST · строки 31–34

```
33 Возвращает A.DataSize > B.DataSize
```

<a id="sym-1160842"></a>

## BlueprintNodeHelpers::CollectPropertyDescription

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 16 · prototype

```
FString BlueprintNodeHelpers::CollectPropertyDescription(const UObject * Ob,const UClass * StopAtClass,const TArray<FProperty * > & InPropertiesToSkip)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159061)

<a id="sym-1160843"></a>

## BlueprintNodeHelpers::CollectPropertyDescription

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 17 · prototype

```
FString BlueprintNodeHelpers::CollectPropertyDescription(const UObject * Ob,const UClass * StopAtClass,TFunctionRef<bool (FProperty *)> ShouldSkipProperty)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159063)

<a id="sym-1160844"></a>

## BlueprintNodeHelpers::CollectPropertyData

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 18 · prototype

```
void BlueprintNodeHelpers::CollectPropertyData(const UObject * Ob,const UClass * StopAtClass,TArray<FProperty * > & PropertyData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159056)

<a id="sym-1160845"></a>

## BlueprintNodeHelpers::GetPropertiesMemorySize

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 19 · prototype

```
uint16 BlueprintNodeHelpers::GetPropertiesMemorySize(const TArray<FProperty * > & PropertyData)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159054)

<a id="sym-1160846"></a>

## BlueprintNodeHelpers::CollectBlackboardSelectors

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 21 · prototype

```
void BlueprintNodeHelpers::CollectBlackboardSelectors(const UObject * Ob,const UClass * StopAtClass,TArray<FName> & KeyNames)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159058)

<a id="sym-1160847"></a>

## BlueprintNodeHelpers::ResolveBlackboardSelectors

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 22 · prototype

```
void BlueprintNodeHelpers::ResolveBlackboardSelectors(UObject & Ob,const UClass & StopAtClass,const UBlackboardData & BlackboardAsset)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159059)

<a id="sym-1160848"></a>

## BlueprintNodeHelpers::HasAnyBlackboardSelectors

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 23 · prototype

```
bool BlueprintNodeHelpers::HasAnyBlackboardSelectors(const UObject * Ob,const UClass * StopAtClass)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159060)

<a id="sym-1160849"></a>

## BlueprintNodeHelpers::DescribeProperty

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 25 · prototype

```
FString BlueprintNodeHelpers::DescribeProperty(const FProperty * Prop,const uint8 * PropertyAddr)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159057)

<a id="sym-1160850"></a>

## BlueprintNodeHelpers::DescribeRuntimeValues

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 26 · prototype

```
void BlueprintNodeHelpers::DescribeRuntimeValues(const UObject * Ob,const TArray<FProperty * > & PropertyData,TArray<FString> & RuntimeValues)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159064)

<a id="sym-1160851"></a>

## BlueprintNodeHelpers::CopyPropertiesToContext

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 28 · prototype

```
void BlueprintNodeHelpers::CopyPropertiesToContext(const TArray<FProperty * > & PropertyData,uint8 * ObjectMemory,uint8 * ContextMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1160852"></a>

## BlueprintNodeHelpers::CopyPropertiesFromContext

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 29 · prototype

```
void BlueprintNodeHelpers::CopyPropertiesFromContext(const TArray<FProperty * > & PropertyData,uint8 * ObjectMemory,uint8 * ContextMemory)
```

Реализация для этой записи пока не установлена.

<a id="sym-1160853"></a>

## BlueprintNodeHelpers::FindNodeOwner

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 31 · prototype

```
bool BlueprintNodeHelpers::FindNodeOwner(AActor * OwningActor,UBTNode * Node,UBehaviorTreeComponent * & OwningComp,int32 & OwningInstanceIdx)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159065)

<a id="sym-1160854"></a>

## BlueprintNodeHelpers::AbortLatentActions

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 33 · prototype

```
void BlueprintNodeHelpers::AbortLatentActions(UActorComponent & OwnerOb,const UObject & Ob)
```

[Разбор связанной реализации](symbols-1160.md#sym-1159066)

<a id="sym-1160855"></a>

## BlueprintNodeHelpers::HasBlueprintFunction

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 35 · function

```
bool BlueprintNodeHelpers::HasBlueprintFunction(FName FuncName,const UObject & Object,const UClass & StopAtClass)
```

AST · строки 35–40

```
37 Объявляет — const UFunction* Function = Object.GetClass()->FindFunctionByName(FuncName);
38 Вызывает ensure(Function)
39 Возвращает (Function != nullptr) && (Function->GetOuter() != &StopAtClass)
```

<a id="sym-1160856"></a>

## BlueprintNodeHelpers::GetNodeName

Source/Runtime/AIModule/Public/BlueprintNodeHelpers.h, строка 42 · function

```
FString BlueprintNodeHelpers::GetNodeName(const UObject & NodeObject)
```

AST · строки 42–45

```
44 Возвращает NodeObject.GetClass()->GetName().LeftChop(2)
```

<a id="sym-1160857"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Public/DefaultManagerInstanceTracker.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogManagerInstanceTracker,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1160858"></a>

## TDefaultManagerInstanceTracker::TDefaultManagerInstanceTracker

Source/Runtime/AIModule/Public/DefaultManagerInstanceTracker.h, строка 18 · function

```
TDefaultManagerInstanceTracker::TDefaultManagerInstanceTracker()
```

AST · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-1160859"></a>

## TDefaultManagerInstanceTracker::GetManagerInstance

Source/Runtime/AIModule/Public/DefaultManagerInstanceTracker.h, строка 23 · function

```
FManager * TDefaultManagerInstanceTracker::GetManagerInstance(UWorld & World)
```

AST · строки 23–54

```
25 Объявляет — FManager** FoundInstance = WorldToInstanceMap.Find(&World);
26 Если (FoundInstance)
28   Возвращает *FoundInstance
30 Иначе
30   Если (World.bIsTearingDown)
32     Возвращает nullptr
35 Объявляет — FManager* NewInstance = nullptr;
36 Если (bCreateIfMissing)
38   Записывает в NewInstance значение NewObject<FManager>(&World)
39   Вызывает NewInstance->AddToRoot()
40   Вызывает WorldToInstanceMap.Add(&World, NewInstance)
41   Если (!FWorldDelegates::OnPostWorldCleanup.IsBoundToObject(this))
43     Вызывает FWorldDelegates::OnPostWorldCleanup.AddRaw(this, &TDefaultManagerInstanceTracker::OnPostWorldCleanup)
46 Иначе
48   Вызывает UE_LOGF(LogManagerInstanceTracker, Warning , "Calling FManager::GetCurrent while no instance for world %ls has been created, and bCreateIfMissing == false" , *World.GetName())
53 Возвращает NewInstance
```

<a id="sym-1160860"></a>

## TDefaultManagerInstanceTracker::OnPostWorldCleanup

Source/Runtime/AIModule/Public/DefaultManagerInstanceTracker.h, строка 56 · function

```
void TDefaultManagerInstanceTracker::OnPostWorldCleanup(UWorld * World,bool,bool)
```

AST · строки 56–64

```
58 Объявляет — FManager** FoundInstance = WorldToInstanceMap.Find(World);
59 Если (FoundInstance)
61   Вызывает (*FoundInstance)->RemoveFromRoot()
62   Вызывает WorldToInstanceMap.Remove(World)
```

<a id="sym-1160861"></a>

## FGameplayDebuggerCategory_AI::FGameplayDebuggerCategory_AI

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 23 · prototype

```
FGameplayDebuggerCategory_AI::FGameplayDebuggerCategory_AI()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160089)

<a id="sym-1160862"></a>

## FGameplayDebuggerCategory_AI::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 25 · prototype

```
void FGameplayDebuggerCategory_AI::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160094)

<a id="sym-1160863"></a>

## FGameplayDebuggerCategory_AI::OnDataPackReplicated

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 26 · prototype

```
void FGameplayDebuggerCategory_AI::OnDataPackReplicated(int32 DataPackId)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160096)

<a id="sym-1160864"></a>

## FGameplayDebuggerCategory_AI::DrawData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 27 · prototype

```
void FGameplayDebuggerCategory_AI::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160097)

<a id="sym-1160865"></a>

## FGameplayDebuggerCategory_AI::CreateDebugSceneProxy

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 28 · prototype

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_AI::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160098)

<a id="sym-1160866"></a>

## FGameplayDebuggerCategory_AI::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 30 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_AI::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160090)

<a id="sym-1160867"></a>

## FGameplayDebuggerCategory_AI::CollectPathData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 33 · prototype

```
void FGameplayDebuggerCategory_AI::CollectPathData(AAIController * DebugAI)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160095)

<a id="sym-1160868"></a>

## FGameplayDebuggerCategory_AI::DrawPath

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 34 · prototype

```
void FGameplayDebuggerCategory_AI::DrawPath(UWorld * World)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160102)

<a id="sym-1160869"></a>

## FGameplayDebuggerCategory_AI::DrawPawnIcons

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 35 · prototype

```
void FGameplayDebuggerCategory_AI::DrawPawnIcons(UWorld * World,AActor * DebugActor,APawn * SkipPawn,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160104)

<a id="sym-1160870"></a>

## FGameplayDebuggerCategory_AI::DrawOverheadInfo

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 36 · prototype

```
void FGameplayDebuggerCategory_AI::DrawOverheadInfo(AActor & DebugActor,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160103)

<a id="sym-1160871"></a>

## FGameplayDebuggerCategory_AI::FRepData::FRepData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 63 · function

```
FGameplayDebuggerCategory_AI::FRepData::FRepData()
```

AST · строки 63–66

```
63 Инициализирует — : NextPathPointIndex(0), NumTasksInQueue(0), NumTickingTasks(0), bHasController(false), bPathHasGoalActor(false), bIsUsingPathFollowing(false), bIsUsingCharacter(false), bIsUsingBehaviorTree(false), bIsUsingGameplayTasks(false)
65 Пустое тело функции.
```

<a id="sym-1160872"></a>

## FGameplayDebuggerCategory_AI::FRepData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 68 · prototype

```
void FGameplayDebuggerCategory_AI::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160091)

<a id="sym-1160873"></a>

## FGameplayDebuggerCategory_AI::FRepDataPath::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_AI.h, строка 83 · prototype

```
void FGameplayDebuggerCategory_AI::FRepDataPath::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160092)

<a id="sym-1160874"></a>

## FGameplayDebuggerCategory_BehaviorTree::FGameplayDebuggerCategory_BehaviorTree

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 16 · prototype

```
FGameplayDebuggerCategory_BehaviorTree::FGameplayDebuggerCategory_BehaviorTree()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160105)

<a id="sym-1160875"></a>

## FGameplayDebuggerCategory_BehaviorTree::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 18 · prototype

```
void FGameplayDebuggerCategory_BehaviorTree::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160108)

<a id="sym-1160876"></a>

## FGameplayDebuggerCategory_BehaviorTree::DrawData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 19 · prototype

```
void FGameplayDebuggerCategory_BehaviorTree::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160109)

<a id="sym-1160877"></a>

## FGameplayDebuggerCategory_BehaviorTree::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 21 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_BehaviorTree::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160106)

<a id="sym-1160878"></a>

## FGameplayDebuggerCategory_BehaviorTree::FRepData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 30 · prototype

```
void FGameplayDebuggerCategory_BehaviorTree::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160107)

<a id="sym-1160879"></a>

## FGameplayDebuggerCategory_BehaviorTree::ScrollUp

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 37 · prototype

```
void FGameplayDebuggerCategory_BehaviorTree::ScrollUp()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160110)

Комментарий исходника

```
Bound on Shift- decrease the blackboard display starting index
```

<a id="sym-1160880"></a>

## FGameplayDebuggerCategory_BehaviorTree::ScrollDown

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_BehaviorTree.h, строка 40 · prototype

```
void FGameplayDebuggerCategory_BehaviorTree::ScrollDown()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160111)

Комментарий исходника

```
Bound on Shift+ increase the blackboard display starting index
```

<a id="sym-1160881"></a>

## FGameplayDebuggerCategory_EQS::FGameplayDebuggerCategory_EQS

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 18 · prototype

```
FGameplayDebuggerCategory_EQS::FGameplayDebuggerCategory_EQS()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160112)

<a id="sym-1160882"></a>

## FGameplayDebuggerCategory_EQS::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 20 · prototype

```
void FGameplayDebuggerCategory_EQS::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160115)

<a id="sym-1160883"></a>

## FGameplayDebuggerCategory_EQS::OnDataPackReplicated

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 21 · prototype

```
void FGameplayDebuggerCategory_EQS::OnDataPackReplicated(int32 DataPackId)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160117)

<a id="sym-1160884"></a>

## FGameplayDebuggerCategory_EQS::DrawData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 22 · prototype

```
void FGameplayDebuggerCategory_EQS::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160119)

<a id="sym-1160885"></a>

## FGameplayDebuggerCategory_EQS::CreateDebugSceneProxy

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 23 · prototype

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_EQS::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160118)

<a id="sym-1160886"></a>

## FGameplayDebuggerCategory_EQS::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 25 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_EQS::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160113)

<a id="sym-1160887"></a>

## FGameplayDebuggerCategory_EQS::FRepData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 33 · prototype

```
void FGameplayDebuggerCategory_EQS::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160114)

<a id="sym-1160888"></a>

## FGameplayDebuggerCategory_EQS::DrawLookedAtItem

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 37 · prototype

```
int32 FGameplayDebuggerCategory_EQS::DrawLookedAtItem(const EQSDebug::FQueryData & QueryData,APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160120)

<a id="sym-1160889"></a>

## FGameplayDebuggerCategory_EQS::DrawDetailedItemTable

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 38 · prototype

```
void FGameplayDebuggerCategory_EQS::DrawDetailedItemTable(const EQSDebug::FQueryData & QueryData,int32 LookedAtItemIndex,FGameplayDebuggerCanvasContext & CanvasContext) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160121)

<a id="sym-1160890"></a>

## FGameplayDebuggerCategory_EQS::DrawDetailedItemRow

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 39 · prototype

```
void FGameplayDebuggerCategory_EQS::DrawDetailedItemRow(const EQSDebug::FItemData & ItemData,const TArray<uint8> & TestRelevancy,float MaxScore,FGameplayDebuggerCanvasContext & CanvasContext) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160122)

<a id="sym-1160891"></a>

## FGameplayDebuggerCategory_EQS::CycleShownQueries

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 42 · prototype

```
void FGameplayDebuggerCategory_EQS::CycleShownQueries()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160123)

<a id="sym-1160892"></a>

## FGameplayDebuggerCategory_EQS::ToggleDetailView

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_EQS.h, строка 43 · prototype

```
void FGameplayDebuggerCategory_EQS::ToggleDetailView()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160124)

<a id="sym-1160893"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FGameplayDebuggerCategory_NavLocalGrid

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 15 · prototype

```
FGameplayDebuggerCategory_NavLocalGrid::FGameplayDebuggerCategory_NavLocalGrid()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160137)

<a id="sym-1160894"></a>

## FGameplayDebuggerCategory_NavLocalGrid::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 17 · prototype

```
void FGameplayDebuggerCategory_NavLocalGrid::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160141)

<a id="sym-1160895"></a>

## FGameplayDebuggerCategory_NavLocalGrid::DrawData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 18 · prototype

```
void FGameplayDebuggerCategory_NavLocalGrid::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160142)

<a id="sym-1160896"></a>

## FGameplayDebuggerCategory_NavLocalGrid::CreateDebugSceneProxy

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 19 · prototype

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_NavLocalGrid::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160143)

<a id="sym-1160897"></a>

## FGameplayDebuggerCategory_NavLocalGrid::OnDataPackReplicated

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 20 · prototype

```
void FGameplayDebuggerCategory_NavLocalGrid::OnDataPackReplicated(int32 DataPackId)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160144)

<a id="sym-1160898"></a>

## FGameplayDebuggerCategory_NavLocalGrid::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 22 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_NavLocalGrid::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160138)

<a id="sym-1160899"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FRepData::FRepData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 39 · function

```
FGameplayDebuggerCategory_NavLocalGrid::FRepData::FRepData()
```

AST · строки 39–39

```
39 Инициализирует — : NumSources(0), VersionNum(0)
39 Пустое тело функции.
```

<a id="sym-1160900"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FRepData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 40 · prototype

```
void FGameplayDebuggerCategory_NavLocalGrid::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160139)

<a id="sym-1160901"></a>

## FGameplayDebuggerCategory_NavLocalGrid::FRepAgentData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_NavLocalGrid.h, строка 48 · prototype

```
void FGameplayDebuggerCategory_NavLocalGrid::FRepAgentData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160140)

<a id="sym-1160902"></a>

## FGameplayDebuggerCategory_Navmesh::FGameplayDebuggerCategory_Navmesh

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 17 · prototype

```
FGameplayDebuggerCategory_Navmesh::FGameplayDebuggerCategory_Navmesh()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160145)

<a id="sym-1160903"></a>

## FGameplayDebuggerCategory_Navmesh::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 19 · prototype

```
void FGameplayDebuggerCategory_Navmesh::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160151)

<a id="sym-1160904"></a>

## FGameplayDebuggerCategory_Navmesh::DrawData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 20 · prototype

```
void FGameplayDebuggerCategory_Navmesh::DrawData(APlayerController * OwnerPC,FGameplayDebuggerCanvasContext & CanvasContext)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160155)

<a id="sym-1160905"></a>

## FGameplayDebuggerCategory_Navmesh::CreateDebugSceneProxy

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 21 · prototype

```
FDebugRenderSceneProxy * FGameplayDebuggerCategory_Navmesh::CreateDebugSceneProxy(const UPrimitiveComponent * InComponent,FDebugDrawDelegateHelper * & OutDelegateHelper)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160157)

<a id="sym-1160906"></a>

## FGameplayDebuggerCategory_Navmesh::OnDataPackReplicated

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 22 · prototype

```
void FGameplayDebuggerCategory_Navmesh::OnDataPackReplicated(int32 DataPackId)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160156)

<a id="sym-1160907"></a>

## FGameplayDebuggerCategory_Navmesh::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 24 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Navmesh::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160149)

<a id="sym-1160908"></a>

## FGameplayDebuggerCategory_Navmesh::CycleNavData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 28 · prototype

```
void FGameplayDebuggerCategory_Navmesh::CycleNavData()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160146)

<a id="sym-1160909"></a>

## FGameplayDebuggerCategory_Navmesh::CycleActorReference

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 29 · prototype

```
void FGameplayDebuggerCategory_Navmesh::CycleActorReference()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160147)

<a id="sym-1160910"></a>

## FGameplayDebuggerCategory_Navmesh::ToggleLockedReferenceLocation

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 30 · prototype

```
void FGameplayDebuggerCategory_Navmesh::ToggleLockedReferenceLocation()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160148)

<a id="sym-1160911"></a>

## FGameplayDebuggerCategory_Navmesh::CollectNavigationData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 34 · prototype

```
void FGameplayDebuggerCategory_Navmesh::CollectNavigationData(const UNavigationSystemV1 * NavSys,const ANavigationData * NavData,const APawn * RefPawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160152)

Комментарий исходника

```
Called on the server to collect data for the specified navigation data relative to RefPawn.
RefPawn will be used to define the location where we need to collect the data and then call CollectNavigationData's version that receive a location as parameter.
```

<a id="sym-1160912"></a>

## FGameplayDebuggerCategory_Navmesh::CollectNavigationData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 36 · prototype

```
void FGameplayDebuggerCategory_Navmesh::CollectNavigationData(const UNavigationSystemV1 * NavSys,const ANavigationData * NavData,const FVector & RefLocation)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160153)

Комментарий исходника

```
Called on the server to collect data for the specified navigation data around a location.
```

<a id="sym-1160913"></a>

## FGameplayDebuggerCategory_Navmesh::RetrieveRelativeTilesToDisplay

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 37 · prototype

```
void FGameplayDebuggerCategory_Navmesh::RetrieveRelativeTilesToDisplay(TArray<FIntPoint> & OutTileDelta)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160154)

<a id="sym-1160914"></a>

## FGameplayDebuggerCategory_Navmesh::FRepData::Serialize

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Navmesh.h, строка 41 · prototype

```
void FGameplayDebuggerCategory_Navmesh::FRepData::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160150)

<a id="sym-1160915"></a>

## FGameplayDebuggerCategory_Perception::FGameplayDebuggerCategory_Perception

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Perception.h, строка 16 · prototype

```
FGameplayDebuggerCategory_Perception::FGameplayDebuggerCategory_Perception()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160158)

<a id="sym-1160916"></a>

## FGameplayDebuggerCategory_Perception::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Perception.h, строка 18 · prototype

```
void FGameplayDebuggerCategory_Perception::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160160)

<a id="sym-1160917"></a>

## FGameplayDebuggerCategory_Perception::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_Perception.h, строка 20 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_Perception::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160159)

<a id="sym-1160918"></a>

## FGameplayDebuggerCategory_PerceptionSystem::FGameplayDebuggerCategory_PerceptionSystem

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.h, строка 14 · prototype

```
FGameplayDebuggerCategory_PerceptionSystem::FGameplayDebuggerCategory_PerceptionSystem()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160161)

<a id="sym-1160919"></a>

## FGameplayDebuggerCategory_PerceptionSystem::MakeInstance

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.h, строка 16 · prototype

```
TSharedRef<FGameplayDebuggerCategory> FGameplayDebuggerCategory_PerceptionSystem::MakeInstance()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160162)

<a id="sym-1160920"></a>

## FGameplayDebuggerCategory_PerceptionSystem::CollectData

Source/Runtime/AIModule/Public/GameplayDebugger/GameplayDebuggerCategory_PerceptionSystem.h, строка 19 · prototype

```
void FGameplayDebuggerCategory_PerceptionSystem::CollectData(APlayerController * OwnerPC,AActor * DebugActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160163)

<a id="sym-1160921"></a>

## UE::AI::Cross2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 13 · function

```
FVector::FReal UE::AI::Cross2D(const FVector & A,const FVector & B)
```

AST · строки 13–16

```
15 Возвращает A.X * B.Y - A.Y * B.X
```

<a id="sym-1160922"></a>

## UE::AI::Cross2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 19 · function

```
FVector2D::FReal UE::AI::Cross2D(const FVector2D & A,const FVector2D & B)
```

AST · строки 19–22

```
21 Возвращает A.X * B.Y - A.Y * B.X
```

<a id="sym-1160923"></a>

## UE::AI::TriArea2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 25 · function

```
FVector::FReal UE::AI::TriArea2D(const FVector & A,const FVector & B,const FVector & C)
```

AST · строки 25–30

```
27 Объявляет — const FVector AB = B - A;
28 Объявляет — const FVector AC = C - A;
29 Возвращает (AC.X * AB.Y - AB.X * AC.Y) * 0.5
```

<a id="sym-1160924"></a>

## UE::AI::TriArea2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 33 · function

```
FVector2D::FReal UE::AI::TriArea2D(const FVector2D & A,const FVector2D & B,const FVector2D & C)
```

AST · строки 33–38

```
35 Объявляет — const FVector2D AB = B - A;
36 Объявляет — const FVector2D AC = C - A;
37 Возвращает (AC.X * AB.Y - AB.X * AC.Y) * 0.5
```

<a id="sym-1160925"></a>

## UE::AI::ProjectPointOnSegment2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 41 · function

```
FVector2D::FReal UE::AI::ProjectPointOnSegment2D(const FVector Point,const FVector Start,const FVector End)
```

AST · строки 41–60

```
43 Операция — using FReal = FVector::FReal;
45 Объявляет — const FVector2D Seg(End - Start);
46 Объявляет — const FVector2D Dir(Point - Start);
47 Объявляет — const FReal D = Seg.SquaredLength();
48 Объявляет — const FReal T = FVector2D::DotProduct(Seg, Dir);
50 Если (T < 0.0)
52   Возвращает 0.0
54 Иначе
54   Если (T > D)
56     Возвращает 1.0
59 Возвращает D > UE_KINDA_SMALL_NUMBER ? (T / D) : 0.0
```

<a id="sym-1160926"></a>

## UE::AI::ProjectPointOnLine2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 63 · function

```
FVector::FReal UE::AI::ProjectPointOnLine2D(const FVector Point,const FVector Start,const FVector End)
```

AST · строки 63–72

```
65 Операция — using FReal = FVector::FReal;
67 Объявляет — const FVector2D Seg(End - Start);
68 Объявляет — const FVector2D Dir(Point - Start);
69 Объявляет — const FReal D = Seg.SquaredLength();
70 Объявляет — const FReal T = FVector2D::DotProduct(Seg, Dir);
71 Возвращает D > UE_KINDA_SMALL_NUMBER ? (T / D) : 0.0
```

<a id="sym-1160927"></a>

## UE::AI::SignedDistancePointLine2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 75 · function

```
FVector::FReal UE::AI::SignedDistancePointLine2D(const FVector Point,const FVector Start,const FVector End)
```

AST · строки 75–85

```
77 Операция — using FReal = FVector::FReal;
79 Объявляет — const FVector2D Seg(End - Start);
80 Объявляет — const FVector2D Dir(Point - Start);
81 Объявляет — const FReal Nom = Cross2D(Seg, Dir);
82 Объявляет — const FReal Den = Seg.SquaredLength();
83 Объявляет — const FReal Dist = Den > UE_KINDA_SMALL_NUMBER ? (Nom / FMath::Sqrt(Den)) : 0.0;
84 Возвращает Dist
```

<a id="sym-1160928"></a>

## UE::AI::IntersectLineLine2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 97 · function

```
bool UE::AI::IntersectLineLine2D(const FVector & StartA,const FVector & EndA,const FVector & StartB,const FVector & EndB,FVector2D::FReal & OutTA,FVector2D::FReal & OutTB)
```

AST · строки 97–117

```
99 Операция — using FReal = FVector::FReal;
101 Объявляет — const FVector U = EndA - StartA;
102 Объявляет — const FVector V = EndB - StartB;
103 Объявляет — const FVector W = StartA - StartB;
105 Объявляет — const FReal D = Cross2D(U, V);
106 Если (FMath::Abs(D) < UE_KINDA_SMALL_NUMBER)
108   Записывает в OutTA значение 0.0
109   Записывает в OutTB значение 0.0
110   Возвращает false
113 Записывает в OutTA значение Cross2D(V, W) / D
114 Записывает в OutTB значение Cross2D(U, W) / D
116 Возвращает true
```

<a id="sym-1160929"></a>

## UE::AI::IntersectSegmentPoly2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 130 · prototype

```
bool UE::AI::IntersectSegmentPoly2D(const FVector & Start,const FVector & End,TConstArrayView<FVector> Poly,FVector2D::FReal & OutTMin,FVector2D::FReal & OutTMax,int32 & OutSegMin,int32 & OutSegMax)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160164)

Комментарий исходника

```
Calculates intersection of segment Start-End with convex polygon Poly in 2D. Using X and Y components of 3D vectors.
@param Start start point of the segment
@param End end point of the segment
@param Poly convex polygon
@param OutTMin value along the segment of the first intersection point [0..1]
@param OutTMax value along the segment of the second intersection point [0..1]
@param OutSegMin index of the polygon segment of the first intersection point
@param OutSegMax index of the polygon segment of the second intersection point
@return true if the segment inside or intersects with the polygon.
```

<a id="sym-1160930"></a>

## UE::AI::Bilinear

Source/Runtime/AIModule/Public/GeomUtils.h, строка 142 · function

```
FVector UE::AI::Bilinear(const FVector2D UV,const FVector VertexA,const FVector VertexB,const FVector VertexC,const FVector VertexD)
```

AST · строки 142–147

```
144 Объявляет — const FVector AB = FMath::Lerp(VertexA, VertexB, UV.X);
145 Объявляет — const FVector CD = FMath::Lerp(VertexD, VertexC, UV.X);
146 Возвращает FMath::Lerp(AB, CD, UV.Y)
```

<a id="sym-1160931"></a>

## UE::AI::InvBilinear2D

Source/Runtime/AIModule/Public/GeomUtils.h, строка 158 · prototype

```
FVector2D UE::AI::InvBilinear2D(const FVector Point,const FVector VertexA,const FVector VertexB,const FVector VertexC,const FVector VertexD)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160165)

Комментарий исходника

```
Finds the UV coordinates of the 'Point' on bilinear patch A,B,C,D. U interpolates from A->B, and C->D, and V interpolates from AB->CD.
@param Point location inside or close to the bilinear patch
@param VertexA first corner
@param VertexB second corner
@param VertexC third corner
@param VertexD fourth corner
@return UV interpolation coordinates of the 'Point'.
```

<a id="sym-1160932"></a>

## UE::AI::InvBilinear2DClamped

Source/Runtime/AIModule/Public/GeomUtils.h, строка 170 · function

```
FVector2D UE::AI::InvBilinear2DClamped(const FVector Point,const FVector VertexA,const FVector VertexB,const FVector VertexC,const FVector VertexD)
```

AST · строки 170–173

```
172 Возвращает InvBilinear2D(Point, VertexA, VertexB, VertexC, VertexD).ClampAxes(0.0, 1.0)
```

<a id="sym-1160933"></a>

## FGraphAStarDefaultNode::FGraphAStarDefaultNode

Source/Runtime/AIModule/Public/GraphAStar.h, строка 51 · function

```
FGraphAStarDefaultNode::FGraphAStarDefaultNode(const FGraphNodeRef & InNodeRef)
```

AST · строки 51–60

```
52 Инициализирует — : NodeRef(InNodeRef) , ParentRef(TIsPointer<FGraphNodeRef>::Value ? (FGraphNodeRef)0 : (FGraphNodeRef)INDEX_NONE) , TraversalCost(TNumericLimits<FVector::FReal>::Max()) , TotalCost(TNumericLimits<FVector::FReal>::Max()) , SearchNodeIndex(INDEX_NONE) , ParentNodeIndex(INDEX_NONE) , bIsOpened(false) , bIsClosed(false)
60 Пустое тело функции.
```

<a id="sym-1160934"></a>

## FGraphAStarDefaultNode::MarkOpened

Source/Runtime/AIModule/Public/GraphAStar.h, строка 62 · function

```
void FGraphAStarDefaultNode::MarkOpened()
```

Выполняет присваивание bIsOpened из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–62

```
62 Записывает в bIsOpened значение true
```

<a id="sym-1160935"></a>

## FGraphAStarDefaultNode::MarkNotOpened

Source/Runtime/AIModule/Public/GraphAStar.h, строка 63 · function

```
void FGraphAStarDefaultNode::MarkNotOpened()
```

Выполняет присваивание bIsOpened из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 63–63

```
63 Записывает в bIsOpened значение false
```

<a id="sym-1160936"></a>

## FGraphAStarDefaultNode::MarkClosed

Source/Runtime/AIModule/Public/GraphAStar.h, строка 64 · function

```
void FGraphAStarDefaultNode::MarkClosed()
```

Выполняет присваивание bIsClosed из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в bIsClosed значение true
```

<a id="sym-1160937"></a>

## FGraphAStarDefaultNode::MarkNotClosed

Source/Runtime/AIModule/Public/GraphAStar.h, строка 65 · function

```
void FGraphAStarDefaultNode::MarkNotClosed()
```

Выполняет присваивание bIsClosed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–65

```
65 Записывает в bIsClosed значение false
```

<a id="sym-1160938"></a>

## FGraphAStarDefaultNode::IsOpened

Source/Runtime/AIModule/Public/GraphAStar.h, строка 66 · function

```
bool FGraphAStarDefaultNode::IsOpened() const
```

AST · строки 66–66

```
66 Возвращает bIsOpened
```

<a id="sym-1160939"></a>

## FGraphAStarDefaultNode::IsClosed

Source/Runtime/AIModule/Public/GraphAStar.h, строка 67 · function

```
bool FGraphAStarDefaultNode::IsClosed() const
```

AST · строки 67–67

```
67 Возвращает bIsClosed
```

<a id="sym-1160940"></a>

## FGraphAStar::FNodeSorter::FNodeSorter

Source/Runtime/AIModule/Public/GraphAStar.h, строка 204 · function

```
FGraphAStar::FNodeSorter::FNodeSorter(const FNodeArray & InNodePool)
```

AST · строки 204–206

```
205 Инициализирует — : NodePool(InNodePool)
206 Пустое тело функции.
```

<a id="sym-1160941"></a>

## FGraphAStar::FNodeSorter::operator ()

Source/Runtime/AIModule/Public/GraphAStar.h, строка 208 · function

```
bool FGraphAStar::FNodeSorter::operator ()(const int32 A,const int32 B) const
```

AST · строки 208–211

```
210 Возвращает NodePool[A].TotalCost < NodePool[B].TotalCost
```

<a id="sym-1160942"></a>

## FGraphAStar::FNodePool::FNodePool

Source/Runtime/AIModule/Public/GraphAStar.h, строка 219 · function

```
FGraphAStar::FNodePool::FNodePool()
```

AST · строки 219–223

```
221 Вызывает Super::Reserve(Policy::NodePoolSize)
222 Вызывает NodeMap.Reserve(FMath::RoundUpToPowerOfTwo(Policy::NodePoolSize / 4))
```

<a id="sym-1160943"></a>

## FGraphAStar::FNodePool::Add

Source/Runtime/AIModule/Public/GraphAStar.h, строка 225 · function

```
FSearchNode & FGraphAStar::FNodePool::Add(const FSearchNode & SearchNode)
```

Границы Ctags · строки 225–231

```
227 Объявляет — FSearchNode& NewNode = Super::Emplace_GetRef(SearchNode);
228 Записывает в NewNode.SearchNodeIndex значение UE_PTRDIFF_TO_INT32(&NewNode - Super::GetData())
229 Вызывает NodeMap.Add(SearchNode.NodeRef, NewNode.SearchNodeIndex)
230 Возвращает NewNode
```

<a id="sym-1160944"></a>

## FGraphAStar::FNodePool::FindOrAdd

Source/Runtime/AIModule/Public/GraphAStar.h, строка 233 · function

```
FSearchNode & FGraphAStar::FNodePool::FindOrAdd(const FGraphNodeRef NodeRef)
```

Границы Ctags · строки 233–249

```
236 Объявляет — const int32 NotInMapIndex = -1;
237 Объявляет — int32& Index = NodeMap.FindOrAdd(NodeRef, NotInMapIndex);
238 Если (Index != NotInMapIndex)
240   Возвращает (*this)[Index]
244 Объявляет — FSearchNode& NewNode = Super::Emplace_GetRef(NodeRef);
245 Записывает в NewNode.SearchNodeIndex значение UE_PTRDIFF_TO_INT32(&NewNode - Super::GetData())
246 Записывает в Index значение NewNode.SearchNodeIndex
248 Возвращает NewNode
```

<a id="sym-1160945"></a>

## FGraphAStar::FNodePool::Find

Source/Runtime/AIModule/Public/GraphAStar.h, строка 251 · function

```
FSearchNode * FGraphAStar::FNodePool::Find(const FGraphNodeRef NodeRef)
```

AST · строки 251–255

```
253 Объявляет — const int32* IndexPtr = NodeMap.Find(NodeRef);
254 Возвращает IndexPtr ? &(*this)[*IndexPtr] : nullptr
```

<a id="sym-1160946"></a>

## FGraphAStar::FNodePool::Reset

Source/Runtime/AIModule/Public/GraphAStar.h, строка 257 · function

```
void FGraphAStar::FNodePool::Reset()
```

AST · строки 257–261

```
259 Вызывает Super::Reset(Policy::NodePoolSize)
260 Вызывает NodeMap.Reset()
```

<a id="sym-1160947"></a>

## FGraphAStar::FNodePool::ReinitNodes

Source/Runtime/AIModule/Public/GraphAStar.h, строка 263 · function

```
void FGraphAStar::FNodePool::ReinitNodes()
```

AST · строки 263–269

```
265 Перебор — for (FSearchNode& Node : *this)
267   Операция — new (&Node) FSearchNode(Node.NodeRef)
```

<a id="sym-1160948"></a>

## FGraphAStar::FOpenList::FOpenList

Source/Runtime/AIModule/Public/GraphAStar.h, строка 278 · function

```
FGraphAStar::FOpenList::FOpenList(FNodeArray & InNodePool,const FNodeSorter & InNodeSorter)
```

AST · строки 278–282

```
279 Инициализирует — : NodePool{ InNodePool }, NodeSorter{ InNodeSorter }
281 Вызывает Super::Reserve(Policy::OpenSetSize)
```

<a id="sym-1160949"></a>

## FGraphAStar::FOpenList::Push

Source/Runtime/AIModule/Public/GraphAStar.h, строка 284 · function

```
void FGraphAStar::FOpenList::Push(FSearchNode & SearchNode)
```

AST · строки 284–288

```
286 Вызывает Super::HeapPush(SearchNode.SearchNodeIndex, NodeSorter)
287 Вызывает SearchNode.MarkOpened()
```

<a id="sym-1160950"></a>

## FGraphAStar::FOpenList::Modify

Source/Runtime/AIModule/Public/GraphAStar.h, строка 290 · function

```
void FGraphAStar::FOpenList::Modify(FSearchNode & SearchNode)
```

AST · строки 290–301

```
292 Перебор — for (int32& NodeIndex : *this)
294   Если (NodeIndex == SearchNode.SearchNodeIndex)
296     Вызывает AlgoImpl::HeapSiftUp(Super::GetData(), 0, UE_PTRDIFF_TO_INT32(&NodeIndex - Super::GetData()), FIdentityFunctor(), NodeSorter)
297     Завершает вызов без значения
300 Вызывает check(false)
```

<a id="sym-1160951"></a>

## FGraphAStar::FOpenList::PopIndex

Source/Runtime/AIModule/Public/GraphAStar.h, строка 303 · function

```
int32 FGraphAStar::FOpenList::PopIndex()
```

AST · строки 303–311

```
305 Объявляет — int32 SearchNodeIndex = INDEX_NONE;
308 Вызывает Super::HeapPop(SearchNodeIndex, NodeSorter, EAllowShrinking::No)
309 Вызывает NodePool[SearchNodeIndex].MarkNotOpened()
310 Возвращает SearchNodeIndex
```

<a id="sym-1160952"></a>

## FGraphAStar::FOpenList::PopIndex

Source/Runtime/AIModule/Public/GraphAStar.h, строка 314 · function

```
int32 FGraphAStar::FOpenList::PopIndex(bool bAllowShrinking)
```

Возвращает результат PopIndex без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает PopIndex()
```

<a id="sym-1160953"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_1PARAM_CONST

Source/Runtime/AIModule/Public/GraphAStar.h, строка 327 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_1PARAM_CONST(int32,GetNeighbourCount,const FGraphNodeRef,NO_COUNT)
```

[Одноимённые определения макроса](macros.md#macro-346)

Комментарий исходника

```
TGraph optionally implemented wrapper methods
```

<a id="sym-1160954"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST

Source/Runtime/AIModule/Public/GraphAStar.h, строка 334 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST(bool,ShouldIgnoreClosedNodes,false)
```

[Одноимённые определения макроса](macros.md#macro-348)

<a id="sym-1160955"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST

Source/Runtime/AIModule/Public/GraphAStar.h, строка 335 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST(bool,ShouldIncludeStartNodeInPath,false)
```

[Одноимённые определения макроса](macros.md#macro-348)

<a id="sym-1160956"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST

Source/Runtime/AIModule/Public/GraphAStar.h, строка 336 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST(bool,ShouldFailOnInvalidEndNode,true)
```

[Одноимённые определения макроса](macros.md#macro-348)

<a id="sym-1160957"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST

Source/Runtime/AIModule/Public/GraphAStar.h, строка 337 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_CONST(FVector::FReal,GetCostLimit,TNumericLimits<FVector::FReal>::Max ())
```

[Одноимённые определения макроса](macros.md#macro-348)

<a id="sym-1160958"></a>

## FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_2PARAMS

Source/Runtime/AIModule/Public/GraphAStar.h, строка 343 · prototype

```
FGraphAStar::DECLARE_OPTIONALLY_IMPLEMENTED_TEMPLATE_CLASS_FUNCTION_2PARAMS(FGraphNodeRef,SetPathInfo,const int32,const FSearchNode &,Obj[Param1]=Param2.NodeRef)
```

[Одноимённые определения макроса](macros.md#macro-347)

Комментарий исходника

```
TResultPathInfo optionally implemented wrapper methods
```

<a id="sym-1160959"></a>

## FGraphAStar::FGraphAStar

Source/Runtime/AIModule/Public/GraphAStar.h, строка 345 · function

```
FGraphAStar::FGraphAStar(const TGraph & InGraph)
```

AST · строки 345–349

```
346 Инициализирует — : Graph{ InGraph }, NodeSorter{ NodePool }, OpenList{ NodePool, NodeSorter }
348 Вызывает NodePool.Reserve(Policy::NodePoolSize)
```

<a id="sym-1160960"></a>

## FGraphAStar::ProcessSingleNode

Source/Runtime/AIModule/Public/GraphAStar.h, строка 357 · function

```
bool FGraphAStar::ProcessSingleNode(const FSearchNode & EndNode,const bool bIsBound,const TQueryFilter & Filter,int32 & OutBestNodeIndex,float & OutBestNodeCost)
```

AST · строки 357–364

```
359 Объявляет — double BestNodeCost;
361 Объявляет — const bool bSucess = ProcessSingleNode(EndNode, bIsBound, Filter, OutBestNodeIndex, BestNodeCost);
362 Записывает в OutBestNodeCost значение UE_REAL_TO_FLOAT_CLAMPED_MAX(BestNodeCost)
363 Возвращает bSucess
```

<a id="sym-1160961"></a>

## FGraphAStar::ProcessSingleNode

Source/Runtime/AIModule/Public/GraphAStar.h, строка 371 · function

```
bool FGraphAStar::ProcessSingleNode(const FSearchNode & EndNode,const bool bIsBound,const TQueryFilter & Filter,int32 & OutBestNodeIndex,FVector::FReal & OutBestNodeCost)
```

AST · строки 371–496

```
374 Объявляет — const int32 ConsideredNodeIndex = OpenList.PopIndex();
375 Объявляет — FSearchNode& ConsideredNodeUnsafe = NodePool[ConsideredNodeIndex];
376 Вызывает ConsideredNodeUnsafe.MarkClosed()
377 Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT(" Best node %i (end node %i)"), ConsideredNodeUnsafe.NodeRef, EndNode.NodeRef)
380 Если (bIsBound && (ConsideredNodeUnsafe.NodeRef == EndNode.NodeRef))
382   Записывает в OutBestNodeIndex значение ConsideredNodeUnsafe.SearchNodeIndex
383   Записывает в OutBestNodeCost значение 0.
384   Возвращает false
387 Объявляет — const FVector::FReal HeuristicScale = Filter.GetHeuristicScale();
390 Объявляет — const int32 NeighbourCount = GetNeighbourCountV2(Graph, ConsideredNodeUnsafe);
391 Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT(" Found %i neighbor"), NeighbourCount)
393 Цикл — for (int32 NeighbourNodeIndex = 0; NeighbourNodeIndex < NeighbourCount; ++NeighbourNodeIndex)
395   Объявляет — const auto& NeighbourRef = GetNeighbour(Graph, NodePool[ConsideredNodeIndex], NeighbourNodeIndex);
398   Если (Graph.IsValidRef(NeighbourRef) == false)
400     Если (NeighbourCount == NO_COUNT)
403       Выходит из ближайшего цикла или switch — break;
405     Иначе
408       Переходит к следующей итерации — continue;
413   Если (NeighbourRef == NodePool[ConsideredNodeIndex].ParentRef || NeighbourRef == NodePool[ConsideredNodeIndex].NodeRef || Filter.IsTraversalAllowed(NodePool[ConsideredNodeIndex].NodeRef, NeighbourRef) == false)
417     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Filtered %lld from %lld"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef)
418     Переходит к следующей итерации — continue;
422   Объявляет — FSearchNode* ExistingNeighbourNode = nullptr;
423   Если (HasReachMaxSearchNodes(Filter, (uint32)NodePool.Num()))
426     Записывает в ExistingNeighbourNode значение NodePool.Find(NeighbourRef)
427     Если (!ExistingNeighbourNode)
429       Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Reach Limit %lld from %lld"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef)
430       Переходит к следующей итерации — continue;
433   Объявляет — FSearchNode& NeighbourNode = ExistingNeighbourNode ? *ExistingNeighbourNode : NodePool.FindOrAdd(NeighbourRef);
436   Если (ShouldIgnoreClosedNodes(Filter) && NeighbourNode.IsClosed())
438     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Skipping closed %lld from %lld"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef)
439     Переходит к следующей итерации — continue;
443   Объявляет — const FVector::FReal NewTraversalCost = GetTraversalCost(Filter, NodePool[ConsideredNodeIndex], NeighbourNode) + NodePool[ConsideredNodeIndex].TraversalCost;
444   Объявляет — const FVector::FReal NewHeuristicCost = bIsBound && (NeighbourNode.NodeRef != EndNode.NodeRef) ? (GetHeuristicCost(Filter, NeighbourNode, EndNode) * HeuristicScale) : 0.;
447   Объявляет — const FVector::FReal NewTotalCost = NewTraversalCost + NewHeuristicCost;
450   Если (HasExceededCostLimit(Filter, NewTotalCost))
452     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Skipping reach cost limit %lld from %lld cost %f total %f prev cost %f limit %f"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef, NewTraversalCost, NewTotalCost, NeighbourNode.TotalCost, GetCostLimit(Filter))
453     Переходит к следующей итерации — continue;
457   Если (NewTotalCost >= NeighbourNode.TotalCost)
460     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Skipping new cost higher %lld from %lld cost %f total %f prev cost %f"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef, NewTraversalCost, NewTotalCost, NeighbourNode.TotalCost)
461     Переходит к следующей итерации — continue;
465   Записывает в NeighbourNode.TraversalCost значение NewTraversalCost
466   Записывает в NeighbourNode.TotalCost значение NewTotalCost
467   Записывает в NeighbourNode.ParentRef значение NodePool[ConsideredNodeIndex].NodeRef
468   Записывает в NeighbourNode.ParentNodeIndex значение NodePool[ConsideredNodeIndex].SearchNodeIndex
469   Вызывает NeighbourNode.MarkNotClosed()
471   Если (NeighbourNode.IsOpened() == false)
473     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Pushing %lld from %lld cost %f total %f"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef, NewTraversalCost, NewTotalCost)
474     Вызывает OpenList.Push(NeighbourNode)
476   Иначе
478     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    Modifying %lld from %lld cost %f total %f"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef, NewTraversalCost, NewTotalCost)
479     Вызывает OpenList.Modify(NeighbourNode)
487   Если (NewHeuristicCost < OutBestNodeCost)
489     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("    New best path %lld from %lld new best heuristic %f prev best heuristic %f"), (uint64)NeighbourRef, (uint64)NodePool[ConsideredNodeIndex].NodeRef, NewHeuristicCost, OutBestNodeCost)
490     Записывает в OutBestNodeCost значение NewHeuristicCost
491     Записывает в OutBestNodeIndex значение NeighbourNode.SearchNodeIndex
495 Возвращает true
```

<a id="sym-1160962"></a>

## FGraphAStar::FindPath

Source/Runtime/AIModule/Public/GraphAStar.h, строка 504 · function

```
EGraphAStarResult FGraphAStar::FindPath(const FSearchNode & StartNode,const FSearchNode & EndNode,const TQueryFilter & Filter,TResultPathInfo & OutPath)
```

AST · строки 504–605

```
506 Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT(""))
507 Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("Starting FindPath request..."))
509 Если (!Graph.IsValidRef(StartNode.NodeRef) || (ShouldFailOnInvalidEndNode(Filter) && !Graph.IsValidRef(EndNode.NodeRef)))
511   Возвращает SearchFail
514 Если (StartNode.NodeRef == EndNode.NodeRef)
516   Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("Storing path result (length=1)..."))
517   Вызывает OutPath.Reset(1)
518   Вызывает OutPath.AddZeroed(1)
520   Объявляет — FSearchNode InitialNode = StartNode;
521   Записывает в InitialNode.TraversalCost значение 0
522   Записывает в InitialNode.TotalCost значение 0
524   Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("  NodeRef %i"), InitialNode.NodeRef)
525   Вызывает SetPathInfo(OutPath, 0, InitialNode)
526   Возвращает SearchSuccess
529 Если (Policy::bReuseNodePoolInSubsequentSearches)
531   Вызывает NodePool.ReinitNodes()
533 Иначе
535   Вызывает NodePool.Reset()
537 Вызывает OpenList.Reset()
540 Объявляет — int32 BestNodeIndex = INDEX_NONE;
541 Объявляет — FVector::FReal BestNodeCost = TNumericLimits<FVector::FReal>::Max();
544 Объявляет — FSearchNode& StartPoolNode = NodePool.Add(StartNode);
545 Записывает в StartPoolNode.TraversalCost значение 0
546 Записывает в StartPoolNode.TotalCost значение GetHeuristicCost(Filter, StartNode, EndNode) * Filter.GetHeuristicScale()
548 Вызывает OpenList.Push(StartPoolNode)
550 Записывает в BestNodeIndex значение StartPoolNode.SearchNodeIndex
551 Записывает в BestNodeCost значение StartPoolNode.TotalCost
554 Объявляет — const int32 StartPoolSearchNodeIndex = NodePool[BestNodeIndex].SearchNodeIndex;
555 Объявляет — const FGraphNodeRef StartPoolNodeRef = NodePool[BestNodeIndex].NodeRef;
557 Объявляет — EGraphAStarResult Result = EGraphAStarResult::SearchSuccess;
558 Объявляет — const bool bIsBound = true;
560 Объявляет — bool bProcessNodes = true;
561 Цикл с условием — while (OpenList.Num() > 0 && bProcessNodes)
563   Записывает в bProcessNodes значение ProcessSingleNode(EndNode, bIsBound, Filter, BestNodeIndex, BestNodeCost)
567 Если (BestNodeCost != 0.)
569   Записывает в Result значение EGraphAStarResult::GoalUnreachable
573 Если (Result == EGraphAStarResult::SearchSuccess || Filter.WantsPartialSolution())
576   Объявляет — int32 SearchNodeIndex = BestNodeIndex;
577   Объявляет — int32 PathLength = ShouldIncludeStartNodeInPath(Filter) && BestNodeIndex != StartPoolSearchNodeIndex ? 1 : 0;
578   Тело цикла — do
580     Операция — PathLength++
581     Записывает в SearchNodeIndex значение NodePool[SearchNodeIndex].ParentNodeIndex
578   Условие продолжения — (NodePool.IsValidIndex(SearchNodeIndex) && NodePool[SearchNodeIndex].NodeRef != StartPoolNodeRef && ensure(PathLength < Policy::FatalPathLength))
584   Если (PathLength >= Policy::FatalPathLength)
586     Записывает в Result значение EGraphAStarResult::InfiniteLoop
589   Вызывает OutPath.Reset(PathLength)
590   Вызывает OutPath.AddZeroed(PathLength)
593   Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("Storing path result (length=%i)..."), PathLength)
594   Записывает в SearchNodeIndex значение BestNodeIndex
595   Объявляет — int32 ResultNodeIndex = PathLength - 1;
596   Тело цикла — do
598     Вызывает UE_GRAPH_ASTAR_LOG(Display, TEXT("  NodeRef %i"), NodePool[SearchNodeIndex].NodeRef)
599     Вызывает SetPathInfo(OutPath, ResultNodeIndex--, NodePool[SearchNodeIndex])
600     Записывает в SearchNodeIndex значение NodePool[SearchNodeIndex].ParentNodeIndex
596   Условие продолжения — (ResultNodeIndex >= 0)
604 Возвращает Result
```

<a id="sym-1160963"></a>

## FGraphAStar::FloodFrom

Source/Runtime/AIModule/Public/GraphAStar.h, строка 609 · function

```
EGraphAStarResult FGraphAStar::FloodFrom(const FSearchNode & StartNode,const TQueryFilter & Filter)
```

AST · строки 609–644

```
611 Если (!(Graph.IsValidRef(StartNode.NodeRef)))
613   Возвращает SearchFail
616 Вызывает NodePool.Reset()
617 Вызывает OpenList.Reset()
620 Объявляет — int32 BestNodeIndex = INDEX_NONE;
621 Объявляет — FVector::FReal BestNodeCost = TNumericLimits<FVector::FReal>::Max();
624 Объявляет — FSearchNode& StartPoolNode = NodePool.Add(StartNode);
625 Записывает в StartPoolNode.TraversalCost значение 0
626 Записывает в StartPoolNode.TotalCost значение 0
628 Вызывает OpenList.Push(StartPoolNode)
630 Записывает в BestNodeIndex значение StartPoolNode.SearchNodeIndex
631 Записывает в BestNodeCost значение StartPoolNode.TotalCost
634 Объявляет — const FSearchNode FakeEndNode = StartNode;
635 Объявляет — const bool bIsBound = false;
637 Объявляет — bool bProcessNodes = true;
638 Цикл с условием — while (OpenList.Num() > 0 && bProcessNodes)
640   Записывает в bProcessNodes значение ProcessSingleNode(FakeEndNode, bIsBound, Filter, BestNodeIndex, BestNodeCost)
643 Возвращает EGraphAStarResult::SearchSuccess
```

<a id="sym-1160964"></a>

## FGraphAStar::HasReachMaxSearchNodes

Source/Runtime/AIModule/Public/GraphAStar.h, строка 647 · function

```
bool FGraphAStar::HasReachMaxSearchNodes(const TQueryFilter & Filter) const
```

AST · строки 647–650

```
649 Возвращает HasReachMaxSearchNodes(Filter, (uint32)NodePool.Num())
```

<a id="sym-1160965"></a>

## THierarchicalHashGrid2D::FCell::FCell

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 48 · function

```
THierarchicalHashGrid2D::FCell::FCell()
```

AST · строки 48–48

```
48 Инициализирует — : X(0), Y(0), Level(0)
48 Пустое тело функции.
```

<a id="sym-1160966"></a>

## THierarchicalHashGrid2D::FCell::FCell

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 49 · function

```
THierarchicalHashGrid2D::FCell::FCell(const int32 InX,const int32 InY,const int32 InLevel)
```

AST · строки 49–49

```
49 Инициализирует — : X(InX), Y(InY), Level(InLevel)
49 Пустое тело функции.
```

<a id="sym-1160967"></a>

## THierarchicalHashGrid2D::GetTypeHash

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 56 · function

```
uint32 THierarchicalHashGrid2D::GetTypeHash(const FCell & Cell)
```

AST · строки 56–62

```
58 Объявляет — constexpr uint32 H1 = 0x8da6b343;
59 Объявляет — constexpr uint32 H2 = 0xd8163841;
60 Объявляет — constexpr uint32 H3 = 0xcb1ab31f;
61 Возвращает (H1 * uint32(Cell.X) + H2 * uint32(Cell.Y) + H3 * uint32(Cell.Level))
```

<a id="sym-1160968"></a>

## THierarchicalHashGrid2D::FCell::operator ==

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 65 · function

```
bool THierarchicalHashGrid2D::FCell::operator ==(const FCell & RHS) const
```

AST · строки 65–68

```
67 Возвращает X == RHS.X && Y == RHS.Y && Level == RHS.Level
```

<a id="sym-1160969"></a>

## THierarchicalHashGrid2D::FCellLocation::FCellLocation

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 74 · prototype

```
THierarchicalHashGrid2D::FCellLocation::FCellLocation()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1160970"></a>

## THierarchicalHashGrid2D::FCellLocation::FCellLocation

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 75 · function

```
THierarchicalHashGrid2D::FCellLocation::FCellLocation(const int32 InX,const int32 InY,const int32 InLevel)
```

AST · строки 75–75

```
75 Инициализирует — : X(InX), Y(InY), Level(InLevel)
75 Пустое тело функции.
```

<a id="sym-1160971"></a>

## THierarchicalHashGrid2D::FCellLocation::operator ==

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 77 · function

```
bool THierarchicalHashGrid2D::FCellLocation::operator ==(const FCellLocation & RHS) const
```

AST · строки 77–80

```
79 Возвращает X == RHS.X && Y == RHS.Y && Level == RHS.Level
```

<a id="sym-1160972"></a>

## THierarchicalHashGrid2D::FCellLocation::operator !=

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 82 · function

```
bool THierarchicalHashGrid2D::FCellLocation::operator !=(const FCellLocation & RHS) const
```

AST · строки 82–85

```
84 Возвращает !(*this == RHS)
```

<a id="sym-1160973"></a>

## THierarchicalHashGrid2D::FCellRect::FCellRect

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 102 · prototype

```
THierarchicalHashGrid2D::FCellRect::FCellRect()
```

Явное объявление · строки 102–102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1160974"></a>

## THierarchicalHashGrid2D::FCellRect::FCellRect

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 103 · function

```
THierarchicalHashGrid2D::FCellRect::FCellRect(const int32 InMinX,const int32 InMinY,const int32 InMaxX,const int32 InMaxY)
```

AST · строки 103–103

```
103 Инициализирует — : MinX(InMinX), MinY(InMinY), MaxX(InMaxX), MaxY(InMaxY)
103 Пустое тело функции.
```

<a id="sym-1160975"></a>

## THierarchicalHashGrid2D::THierarchicalHashGrid2D

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 125 · function

```
THierarchicalHashGrid2D::THierarchicalHashGrid2D(const float InCellSize=500.f)
```

AST · строки 125–142

```
126 Инициализирует — : SpillList(INDEX_NONE)
128 Вызывает check(InCellSize > 0.0f)
130 Объявляет — float CurrCellSize = InCellSize;
131 Цикл — for (int32 i = 0; i < NumLevels; i++)
133   Записывает в CellSize[i] значение CurrCellSize
134   Записывает в InvCellSize[i] значение 1.0f / CurrCellSize
135   Обновляет CurrCellSize операцией *= с (float)(LevelRatio)
138 Цикл — for (int32 i = 0; i < NumLevels; i++)
140   Записывает в LevelItemCount[i] значение 0
```

<a id="sym-1160976"></a>

## THierarchicalHashGrid2D::Initialize

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 147 · function

```
void THierarchicalHashGrid2D::Initialize(const float InCellSize)
```

AST · строки 147–160

```
149 Вызывает check(InCellSize > 0.0f)
151 Вызывает Reset()
153 Объявляет — float CurrCellSize = InCellSize;
154 Цикл — for (int32 i = 0; i < NumLevels; i++)
156   Записывает в CellSize[i] значение CurrCellSize
157   Записывает в InvCellSize[i] значение 1.0f / CurrCellSize
158   Обновляет CurrCellSize операцией *= с (float)(LevelRatio)
```

<a id="sym-1160977"></a>

## THierarchicalHashGrid2D::Reset

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 163 · function

```
void THierarchicalHashGrid2D::Reset()
```

AST · строки 163–173

```
165 Записывает в SpillList значение INDEX_NONE
166 Вызывает Cells.Reset()
167 Вызывает Items.Reset()
169 Цикл — for (int32 i = 0; i < NumLevels; i++)
171   Записывает в LevelItemCount[i] значение 0
```

<a id="sym-1160978"></a>

## THierarchicalHashGrid2D::Add

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 180 · function

```
FCellLocation THierarchicalHashGrid2D::Add(const ItemIDType ID,const FBox & Bounds)
```

AST · строки 180–185

```
182 Объявляет — const FCellLocation Location = CalcCellLocation(Bounds);
183 Вызывает Add(ID, Location)
184 Возвращает Location
```

<a id="sym-1160979"></a>

## THierarchicalHashGrid2D::Add

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 192 · function

```
void THierarchicalHashGrid2D::Add(const ItemIDType ID,const FCellLocation & Location)
```

AST · строки 192–225

```
194 Объявляет — const int32 Idx = Items.AddUninitialized().Index;
195 Объявляет — FItem& Item = Items[Idx];
196 Записывает в Item.ID значение ID
198 Если (Location.Level == INDEX_NONE)
201   Записывает в Item.Next значение SpillList
202   Записывает в SpillList значение Idx
204 Иначе
207   Объявляет — FCell& Cell = FindOrAddCell(Location.X, Location.Y, Location.Level);
208   Записывает в Item.Next значение Cell.First
209   Записывает в Cell.First значение Idx
212   Операция — LevelItemCount[Location.Level]++
215   Объявляет — FCellLocation ParentLocation = Location;
216   Цикл с условием — while (ParentLocation.Level < NumLevels - 1)
218     Записывает в ParentLocation.X значение LevelDown(ParentLocation.X)
219     Записывает в ParentLocation.Y значение LevelDown(ParentLocation.Y)
220     Операция — ParentLocation.Level++
221     Объявляет — FCell& ParentCell = FindOrAddCell(ParentLocation.X, ParentLocation.Y, ParentLocation.Level);
222     Операция — ParentCell.ChildItemCount++
```

<a id="sym-1160980"></a>

## THierarchicalHashGrid2D::Remove

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 231 · function

```
void THierarchicalHashGrid2D::Remove(const ItemIDType ID,const FBox & OldBounds)
```

AST · строки 231–235

```
233 Объявляет — const FCellLocation OldLocation = CalcCellLocation(OldBounds);
234 Вызывает Remove(ID, OldLocation)
```

<a id="sym-1160981"></a>

## THierarchicalHashGrid2D::Remove

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 241 · function

```
void THierarchicalHashGrid2D::Remove(const ItemIDType ID,const FCellLocation & OldLocation)
```

AST · строки 241–305

```
243 Если (OldLocation.Level == INDEX_NONE)
246   Объявляет — int32 PrevIdx = INDEX_NONE;
247   Цикл — for (int32 Idx = SpillList; Idx != INDEX_NONE; PrevIdx = Idx, Idx = Items[Idx].Next)
249     Если (Items[Idx].ID == ID)
251       Если (PrevIdx == INDEX_NONE)
253         Записывает в SpillList значение Items[Idx].Next
255       Иначе
257         Записывает в Items[PrevIdx].Next значение Items[Idx].Next
259       Вызывает Items.RemoveAtUninitialized(Idx)
260       Выходит из ближайшего цикла или switch — break;
264 Иначе
267   Если (FCell* Cell = FindCellMutable(OldLocation.X, OldLocation.Y, OldLocation.Level))
269     Объявляет — int32 PrevIdx = INDEX_NONE;
270     Цикл — for (int32 Idx = Cell->First; Idx != INDEX_NONE; PrevIdx = Idx, Idx = Items[Idx].Next)
272       Если (Items[Idx].ID == ID)
274         Если (PrevIdx == INDEX_NONE)
276           Записывает в Cell->First значение Items[Idx].Next
278         Иначе
280           Записывает в Items[PrevIdx].Next значение Items[Idx].Next
282         Вызывает Items.RemoveAtUninitialized(Idx)
283         Выходит из ближайшего цикла или switch — break;
288     Операция — LevelItemCount[OldLocation.Level]--
291     Объявляет — FCellLocation ParentLocation = OldLocation;
292     Цикл с условием — while (ParentLocation.Level < NumLevels - 1)
294       Записывает в ParentLocation.X значение LevelDown(ParentLocation.X)
295       Записывает в ParentLocation.Y значение LevelDown(ParentLocation.Y)
296       Операция — ParentLocation.Level++
297       Объявляет — FCell* ParentCell = FindCellMutable(ParentLocation.X, ParentLocation.Y, ParentLocation.Level);
298       Если (ParentCell)
300         Операция — ParentCell->ChildItemCount--
```

<a id="sym-1160982"></a>

## THierarchicalHashGrid2D::Move

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 313 · function

```
FCellLocation THierarchicalHashGrid2D::Move(const ItemIDType ID,const FBox & OldBounds,const FBox & NewBounds)
```

AST · строки 313–317

```
315 Объявляет — const FCellLocation OldLocation = CalcCellLocation(OldBounds);
316 Возвращает Move(ID, OldLocation, NewBounds)
```

<a id="sym-1160983"></a>

## THierarchicalHashGrid2D::Move

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 325 · function

```
FCellLocation THierarchicalHashGrid2D::Move(const ItemIDType ID,const FCellLocation & OldLocation,const FBox & NewBounds)
```

AST · строки 325–334

```
327 Объявляет — const FCellLocation NewLocation = CalcCellLocation(NewBounds);
328 Если (NewLocation != OldLocation)
330   Вызывает Remove(ID, OldLocation)
331   Вызывает Add(ID, NewLocation)
333 Возвращает NewLocation
```

<a id="sym-1160984"></a>

## THierarchicalHashGrid2D::QuerySmall

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 342 · function

```
void THierarchicalHashGrid2D::QuerySmall(const FBox & Bounds,OutT & OutResults) const
```

AST · строки 342–377

```
345 Цикл — for (int32 Level = 0; Level < NumLevels; Level++)
348   Если (LevelItemCount[Level] == 0)
350     Переходит к следующей итерации — continue;
354   Объявляет — FCellRect Rect = CalcQueryBounds(Bounds, Level);
357   Цикл — for (int64 Y = Rect.MinY; Y <= Rect.MaxY; Y++)
359     Цикл — for (int64 X = Rect.MinX; X <= Rect.MaxX; X++)
361       Если (const FCell* Cell = FindCell(IntCastChecked<int32>(X), IntCastChecked<int32>(Y), Level))
363         Цикл — for (int32 Idx = Cell->First; Idx != INDEX_NONE; Idx = Items[Idx].Next)
365           Вызывает OutResults.Add(Items[Idx].ID)
373 Цикл — for (int32 Idx = SpillList; Idx != INDEX_NONE; Idx = Items[Idx].Next)
375   Вызывает OutResults.Add(Items[Idx].ID)
```

<a id="sym-1160985"></a>

## THierarchicalHashGrid2D::Query

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 384 · function

```
void THierarchicalHashGrid2D::Query(const FBox & Bounds,OutT & OutResults) const
```

AST · строки 384–468

```
386 Объявляет — FCellRect Rects[NumLevels];
387 Объявляет — FCellRectIterator Iters[NumLevels];
388 Объявляет — int32 IterIdx = 0;
391 Цикл — for (int32 Level = 0; Level < NumLevels; Level++)
393   Записывает в Rects[Level] значение CalcQueryBounds(Bounds, Level)
403 Объявляет — const int32 StartLevel = NumLevels - 1;
404 Записывает в Iters[IterIdx].Level значение StartLevel
405 Записывает в Iters[IterIdx].Rect значение Rects[StartLevel]
406 Записывает в Iters[IterIdx].X значение Iters[IterIdx].Rect.MinX
407 Записывает в Iters[IterIdx].Y значение Iters[IterIdx].Rect.MinY
408 Операция — IterIdx++
410 Цикл с условием — while (IterIdx > 0)
412   Объявляет — FCellRectIterator& Iter = Iters[IterIdx - 1];
414   Если (Iter.X > Iter.Rect.MaxX)
416     Записывает в Iter.X значение Iter.Rect.MinX
417     Операция — Iter.Y++
418     Если (Iter.Y > Iter.Rect.MaxY)
420       Операция — IterIdx--
421       Переходит к следующей итерации — continue;
425   Если (const FCell* Cell = FindCell( IntCastChecked<int32>(Iter.X) , IntCastChecked<int32>(Iter.Y), Iter.Level))
428     Цикл — for (int32 Idx = Cell->First; Idx != INDEX_NONE; Idx = Items[Idx].Next)
430       Вызывает OutResults.Add(Items[Idx].ID)
434     Если (Cell->ChildItemCount > 0)
436       Вызывает check(Iter.Level > 0)
437       Объявляет — const int FinerLevel = Iter.Level - 1;
439       Объявляет — const FCellRect& FinerLevelRect = Rects[FinerLevel];
440       Объявляет — const int32 MinX = ClampInt32(Iter.X * LevelRatio);
441       Объявляет — const int32 MinY = ClampInt32(Iter.Y * LevelRatio);
442       Объявляет — const int32 MaxX = ClampInt32(Iter.X * LevelRatio + LevelRatio - 1);
443       Объявляет — const int32 MaxY = ClampInt32(Iter.Y * LevelRatio + LevelRatio - 1);
444       Объявляет — FCellRect CurrentRect(MinX, MinY, MaxX, MaxY);
445       Объявляет — FCellRect NewIterRect = IntersectRect(CurrentRect, FinerLevelRect);
447       Если (NewIterRect.MaxX >= NewIterRect.MinX && NewIterRect.MaxY >= NewIterRect.MinY)
449         Объявляет — FCellRectIterator& FinerIter = Iters[IterIdx];
450         Записывает в FinerIter.Rect значение NewIterRect
451         Записывает в FinerIter.X значение NewIterRect.MinX
452         Записывает в FinerIter.Y значение NewIterRect.MinY
453         Записывает в FinerIter.Level значение FinerLevel
454         Операция — IterIdx++
460   Операция — Iter.X++
464 Цикл — for (int32 Idx = SpillList; Idx != INDEX_NONE; Idx = Items[Idx].Next)
466   Вызывает OutResults.Add(Items[Idx].ID)
```

<a id="sym-1160986"></a>

## THierarchicalHashGrid2D::CalcQueryBounds

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 476 · function

```
FCellRect THierarchicalHashGrid2D::CalcQueryBounds(const FBox & Bounds,const int32 Level) const
```

AST · строки 476–484

```
478 Объявляет — FCellRect Result;
479 Записывает в Result.MinX значение ClampInt32(FMath::FloorToInt(Bounds.Min.X * InvCellSize[Level] - 0.5f))
480 Записывает в Result.MinY значение ClampInt32(FMath::FloorToInt(Bounds.Min.Y * InvCellSize[Level] - 0.5f))
481 Записывает в Result.MaxX значение ClampInt32(FMath::FloorToInt(Bounds.Max.X * InvCellSize[Level] + 0.5f))
482 Записывает в Result.MaxY значение ClampInt32(FMath::FloorToInt(Bounds.Max.Y * InvCellSize[Level] + 0.5f))
483 Возвращает Result
```

<a id="sym-1160987"></a>

## THierarchicalHashGrid2D::IntersectRect

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 491 · function

```
FCellRect THierarchicalHashGrid2D::IntersectRect(const FCellRect & Left,const FCellRect & Right) const
```

AST · строки 491–499

```
493 Объявляет — FCellRect Result;
494 Записывает в Result.MinX значение FMath::Max(Left.MinX, Right.MinX)
495 Записывает в Result.MinY значение FMath::Max(Left.MinY, Right.MinY)
496 Записывает в Result.MaxX значение FMath::Min(Left.MaxX, Right.MaxX)
497 Записывает в Result.MaxY значение FMath::Min(Left.MaxY, Right.MaxY)
498 Возвращает Result
```

<a id="sym-1160988"></a>

## THierarchicalHashGrid2D::LevelDown

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 505 · function

```
int32 THierarchicalHashGrid2D::LevelDown(int32 X)
```

AST · строки 505–509

```
507 Обновляет X операцией -= с X < 0 ? (LevelRatio - 1) : 0
508 Возвращает X / LevelRatio
```

<a id="sym-1160989"></a>

## THierarchicalHashGrid2D::CalcCellLocation

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 515 · function

```
FCellLocation THierarchicalHashGrid2D::CalcCellLocation(const FBox & Bounds) const
```

AST · строки 515–542

```
517 Объявляет — FCellLocation Location(0, 0, 0);
519 Объявляет — const FVector Center = Bounds.GetCenter();
520 Объявляет — const FVector::FReal Diameter = FMath::Max(Bounds.Max.X - Bounds.Min.X, Bounds.Max.Y - Bounds.Min.Y);
521 Цикл — for (Location.Level = 0; Location.Level < NumLevels; Location.Level++)
523   Объявляет — const int32 DiameterCells = ClampInt32(FMath::CeilToInt(Diameter * InvCellSize[Location.Level]));
525   Если (DiameterCells <= 1)
527     Записывает в Location.X значение ClampInt32(FMath::FloorToInt(Center.X * InvCellSize[Location.Level]))
528     Записывает в Location.Y значение ClampInt32(FMath::FloorToInt(Center.Y * InvCellSize[Location.Level]))
529     Выходит из ближайшего цикла или switch — break;
533 Если (Location.Level == NumLevels)
536   Записывает в Location.X значение 0
537   Записывает в Location.Y значение 0
538   Записывает в Location.Level значение INDEX_NONE
541 Возвращает Location
```

<a id="sym-1160990"></a>

## THierarchicalHashGrid2D::CalcCellBounds

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 548 · function

```
FBox THierarchicalHashGrid2D::CalcCellBounds(const FCellLocation & CellLocation) const
```

AST · строки 548–554

```
550 Объявляет — const FVector::FReal Size = CellSize[CellLocation.Level];
551 Объявляет — const FVector::FReal X = static_cast<FVector::FReal>(CellLocation.X) * Size;
552 Объявляет — const FVector::FReal Y = static_cast<FVector::FReal>(CellLocation.Y) * Size;
553 Возвращает FBox(FVector(X, Y, 0.0), FVector(X + Size, Y + Size, 0.0))
```

<a id="sym-1160991"></a>

## THierarchicalHashGrid2D::FindOrAddCell

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 562 · function

```
FCell & THierarchicalHashGrid2D::FindOrAddCell(const int X,const int Y,const int Level)
```

Границы Ctags · строки 562–573

```
564 Объявляет — FCell CellToFind(X, Y, Level);
565 Объявляет — const uint32 Hash = GetTypeHash(CellToFind);
566 Объявляет — FCell* Cell = Cells.FindByHash(Hash, CellToFind);
567 Если (Cell != nullptr)
569   Возвращает *Cell
571 Объявляет — FSetElementId Index = Cells.AddByHash(Hash, FCell(X, Y, Level));
572 Возвращает Cells[Index]
```

<a id="sym-1160992"></a>

## THierarchicalHashGrid2D::FindCellMutable

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 581 · function

```
FCell * THierarchicalHashGrid2D::FindCellMutable(const int X,const int Y,const int Level)
```

AST · строки 581–586

```
583 Объявляет — FCell CellToFind(X, Y, Level);
584 Объявляет — const uint32 Hash = GetTypeHash(CellToFind);
585 Возвращает Cells.FindByHash(Hash, CellToFind)
```

<a id="sym-1160993"></a>

## THierarchicalHashGrid2D::FindCell

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 594 · function

```
const FCell * THierarchicalHashGrid2D::FindCell(const int X,const int Y,const int Level) const
```

AST · строки 594–599

```
596 Объявляет — FCell CellToFind(X, Y, Level);
597 Объявляет — const uint32 Hash = GetTypeHash(CellToFind);
598 Возвращает Cells.FindByHash(Hash, CellToFind)
```

<a id="sym-1160994"></a>

## THierarchicalHashGrid2D::GetCellSize

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 602 · function

```
float THierarchicalHashGrid2D::GetCellSize(const int32 Level) const
```

Возвращает результат индексирования CellSize значением Level. Проверка допустимости индекса внутри оператора [] зависит от типа CellSize.

AST · строки 602–602

```
602 Возвращает CellSize[Level]
```

<a id="sym-1160995"></a>

## THierarchicalHashGrid2D::GetInvCellSize

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 605 · function

```
float THierarchicalHashGrid2D::GetInvCellSize(const int32 Level) const
```

Возвращает результат индексирования InvCellSize значением Level. Проверка допустимости индекса внутри оператора [] зависит от типа InvCellSize.

AST · строки 605–605

```
605 Возвращает InvCellSize[Level]
```

<a id="sym-1160996"></a>

## THierarchicalHashGrid2D::GetLevelItemCount

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 608 · function

```
int32 THierarchicalHashGrid2D::GetLevelItemCount(const int32 Level) const
```

Возвращает результат индексирования LevelItemCount значением Level. Проверка допустимости индекса внутри оператора [] зависит от типа LevelItemCount.

AST · строки 608–608

```
608 Возвращает LevelItemCount[Level]
```

<a id="sym-1160997"></a>

## THierarchicalHashGrid2D::GetCells

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 611 · function

```
const TSet<FCell> & THierarchicalHashGrid2D::GetCells() const
```

Границы Ctags · строки 611–611

```
611 Возвращает Cells
```

<a id="sym-1160998"></a>

## THierarchicalHashGrid2D::GetItems

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 614 · function

```
const TSparseArray<FItem> & THierarchicalHashGrid2D::GetItems() const
```

Границы Ctags · строки 614–614

```
614 Возвращает Items
```

<a id="sym-1160999"></a>

## THierarchicalHashGrid2D::GetFirstSpillListItem

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 617 · function

```
int32 THierarchicalHashGrid2D::GetFirstSpillListItem() const
```

AST · строки 617–617

```
617 Возвращает SpillList
```

<a id="sym-1161000"></a>

## THierarchicalHashGrid2D::ClampInt32

Source/Runtime/AIModule/Public/HierarchicalHashGrid2D.h, строка 622 · function

```
int32 THierarchicalHashGrid2D::ClampInt32(const int64 Value)
```

AST · строки 622–628

```
624 Возвращает static_cast<int32>(FMath::Clamp( Value, static_cast<int64>(std::numeric_limits<int32>::lowest()), static_cast<int64>(std::numeric_limits<int32>::max())))
```

