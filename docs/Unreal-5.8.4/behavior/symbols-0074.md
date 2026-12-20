# Записи 73001–74000

[По модулям](README.md) · [Предыдущий том](symbols-0073.md) · [Следующий том](symbols-0075.md)

<a id="sym-73001"></a>

## LiveLinkAnimationBlendingUtil::Blend

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 28 · function

```
void LiveLinkAnimationBlendingUtil::Blend(const TArray<Type> & A,const TArray<Type> & B,TArray<Type> & Output,float BlendWeight)
```

AST · строки 28–37

```
30 Вызывает check(A.Num() == B.Num())
31 Вызывает Output.SetNum(A.Num(), EAllowShrinking::No)
33 Цикл — for (int32 BlendIndex = 0; BlendIndex < A.Num(); ++BlendIndex)
35   Вызывает BlendItem(A[BlendIndex], B[BlendIndex], Output[BlendIndex], BlendWeight)
```

<a id="sym-73002"></a>

## LiveLinkAnimationBlendingUtil::CopyFrameDataBlended

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 39 · function

```
void LiveLinkAnimationBlendingUtil::CopyFrameDataBlended(const FLiveLinkAnimationFrameData & PreFrame,const FLiveLinkAnimationFrameData & PostFrame,float BlendWeight,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 39–47

```
41 Вызывает check(OutFrame.FrameData.IsValid())
43 Объявляет — FLiveLinkAnimationFrameData* BlendedFrame = OutFrame.FrameData.Cast<FLiveLinkAnimationFrameData>();
44 Вызывает check(BlendedFrame)
46 Вызывает Blend(PreFrame.Transforms, PostFrame.Transforms, BlendedFrame->Transforms, BlendWeight)
```

<a id="sym-73003"></a>

## LiveLinkAnimationBlendingUtil::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 50 · function

```
void LiveLinkAnimationBlendingUtil::Interpolate(TTimeType InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,bool bInInterpolatePropertyValues,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

AST · строки 50–101

```
53 Вызывает check(InStaticData.Cast<FLiveLinkSkeletonStaticData>())
55 Объявляет — int32 FrameDataIndexA = INDEX_NONE;
56 Объявляет — int32 FrameDataIndexB = INDEX_NONE;
57 Если (ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FindInterpolateIndex(InTime, InSourceFrames, FrameDataIndexA, FrameDataIndexB, OutInterpolationInfo))
59   Если (FrameDataIndexA == FrameDataIndexB)
62     Вызывает OutBlendedFrame.FrameData.InitializeWith(InSourceFrames[FrameDataIndexA])
64   Иначе
67     Вызывает OutBlendedFrame.FrameData.InitializeWith(FLiveLinkAnimationFrameData::StaticStruct(), nullptr)
69     Объявляет — const FLiveLinkFrameDataStruct& FrameDataA = InSourceFrames[FrameDataIndexA];
70     Объявляет — const FLiveLinkFrameDataStruct& FrameDataB = InSourceFrames[FrameDataIndexB];
72     Объявляет — const double BlendWeight = ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GetBlendFactor(InTime, FrameDataA, FrameDataB);
73     Если (FMath::IsNearlyZero(BlendWeight))
75       Вызывает OutBlendedFrame.FrameData.InitializeWith(FrameDataA)
77     Иначе
77       Если (FMath::IsNearlyEqual(1.0, BlendWeight))
79         Вызывает OutBlendedFrame.FrameData.InitializeWith(FrameDataB)
81       Иначе
83         Объявляет — const FLiveLinkAnimationFrameData* AnimationFrameDataPtrA = FrameDataA.Cast<FLiveLinkAnimationFrameData>();
84         Объявляет — const FLiveLinkAnimationFrameData* AnimationFrameDataPtrB = FrameDataB.Cast<FLiveLinkAnimationFrameData>();
85         Объявляет — const FLiveLinkAnimationFrameData* AnimationFrameDataPtrOutput = OutBlendedFrame.FrameData.Cast<FLiveLinkAnimationFrameData>();
86         Вызывает check(AnimationFrameDataPtrA && AnimationFrameDataPtrB && AnimationFrameDataPtrOutput)
88         Объявляет — ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FGenericInterpolateOptions InterpolationOptions;
89         Записывает в InterpolationOptions.bCopyClosestFrame значение false
90         Записывает в InterpolationOptions.bInterpolateInterpProperties значение bInInterpolatePropertyValues
91         Вызывает ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GenericInterpolate(BlendWeight, InterpolationOptions, FrameDataA, FrameDataB, OutBlendedFrame.FrameData)
92         Вызывает LiveLinkAnimationBlendingUtil::CopyFrameDataBlended(*AnimationFrameDataPtrA, *AnimationFrameDataPtrB, BlendWeight, OutBlendedFrame)
96 Иначе
99   Записывает в OutInterpolationInfo.bOverflowDetected значение true
```

<a id="sym-73004"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FLiveLinkAnimationFrameInterpolationProcessorWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 107 · function

```
ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FLiveLinkAnimationFrameInterpolationProcessorWorker(bool bInInterpolatePropertyValues)
```

Границы Ctags · строки 107–109

```
109 Пустое тело функции.
```

<a id="sym-73005"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 111 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 111–114

```
113 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73006"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 116 · function

```
void ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate(double InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Передаёт управление LiveLinkAnimationBlendingUtil::Interpolate с аргументами InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 116–119

```
118 Вызывает LiveLinkAnimationBlendingUtil::Interpolate(InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo)
```

<a id="sym-73007"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 121 · function

```
void ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate(const FQualifiedFrameTime & InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Передаёт управление LiveLinkAnimationBlendingUtil::Interpolate с аргументами InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 121–124

```
123 Вызывает LiveLinkAnimationBlendingUtil::Interpolate(InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo)
```

<a id="sym-73008"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 130 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationFrameInterpolationProcessor::GetRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73009"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.cpp, строка 135 · function

```
ULiveLinkFrameInterpolationProcessor::FWorkerSharedPtr ULiveLinkAnimationFrameInterpolationProcessor::FetchWorker()
```

AST · строки 135–143

```
137 Если (!Instance.IsValid())
139   Записывает в Instance значение MakeShared<FLiveLinkAnimationFrameInterpolationProcessorWorker, ESPMode::ThreadSafe>(bInterpolatePropertyValues)
142 Возвращает Instance
```

<a id="sym-73010"></a>

## ULiveLinkBasicFrameInterpolationProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 13 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkBasicFrameInterpolationProcessor::GetRole() const
```

Возвращает результат ULiveLinkBasicRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает ULiveLinkBasicRole::StaticClass()
```

<a id="sym-73011"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 18 · function

```
ULiveLinkFrameInterpolationProcessor::FWorkerSharedPtr ULiveLinkBasicFrameInterpolationProcessor::FetchWorker()
```

AST · строки 18–26

```
20 Если (!BaseInstance.IsValid())
22   Записывает в BaseInstance значение MakeShared<FLiveLinkBasicFrameInterpolationProcessorWorker, ESPMode::ThreadSafe>(bInterpolatePropertyValues)
25 Возвращает BaseInstance
```

<a id="sym-73012"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FLiveLinkBasicFrameInterpolationProcessorWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 28 · function

```
ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FLiveLinkBasicFrameInterpolationProcessorWorker(bool bInInterpolatePropertyValues)
```

Границы Ctags · строки 28–30

```
30 Пустое тело функции.
```

<a id="sym-73013"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 32 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkBasicRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 32–35

```
34 Возвращает ULiveLinkBasicRole::StaticClass()
```

<a id="sym-73014"></a>

## LiveLinkInterpolation::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 39 · prototype

```
void LiveLinkInterpolation::Interpolate(const UStruct * InStruct,bool bCheckForInterpFlag,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73019)

<a id="sym-73015"></a>

## LiveLinkInterpolation::InterpolateProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 40 · prototype

```
void LiveLinkInterpolation::InterpolateProperty(FProperty * Property,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73020)

<a id="sym-73016"></a>

## LiveLinkInterpolation::BlendValue

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 43 · function

```
T LiveLinkInterpolation::BlendValue(const T & A,const T & B,float InBlendWeight)
```

Возвращает результат FMath::Lerp с аргументами A, B, InBlendWeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FMath::Lerp(A, B, InBlendWeight)
```

<a id="sym-73017"></a>

## LiveLinkInterpolation::BlendValue

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 49 · function

```
FTransform LiveLinkInterpolation::BlendValue(const FTransform & A,const FTransform & B,float InBlendWeight)
```

AST · строки 49–58

```
51 Объявляет — const ScalarRegister ABlendWeight(1.0f - InBlendWeight);
52 Объявляет — const ScalarRegister BBlendWeight(InBlendWeight);
54 Объявляет — FTransform Output = A * ABlendWeight;
55 Вызывает Output.AccumulateWithShortestRotation(B, BBlendWeight)
56 Вызывает Output.NormalizeRotation()
57 Возвращает Output
```

<a id="sym-73018"></a>

## LiveLinkInterpolation::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 61 · function

```
void LiveLinkInterpolation::Interpolate(const FStructProperty * StructProperty,float InBlendWeight,const void * DataA,const void * DataB,void * DataResult)
```

AST · строки 61–72

```
63 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProperty->ArrayDim; ++ArrayIndex)
65   Объявляет — const T* ValuePtrA = StructProperty->ContainerPtrToValuePtr<T>(DataA, ArrayIndex);
66   Объявляет — const T* ValuePtrB = StructProperty->ContainerPtrToValuePtr<T>(DataB, ArrayIndex);
67   Объявляет — T* ValuePtrResult = StructProperty->ContainerPtrToValuePtr<T>(DataResult, ArrayIndex);
69   Объявляет — T ValueResult = BlendValue(*ValuePtrA, *ValuePtrB, InBlendWeight);
70   Вызывает StructProperty->CopySingleValue(ValuePtrResult, &ValueResult)
```

<a id="sym-73019"></a>

## LiveLinkInterpolation::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 74 · function

```
void LiveLinkInterpolation::Interpolate(const UStruct * InStruct,bool bCheckForInterpFlag,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

AST · строки 74–106

```
76 Цикл — for (TFieldIterator<FProperty> Itt(InStruct); Itt; ++Itt)
78   Объявляет — FProperty* Property = *Itt;
79   Если (!bCheckForInterpFlag || Property->HasAnyPropertyFlags(CPF_Interp))
81     Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
83       Цикл — for (int32 DimIndex = 0; DimIndex < ArrayProperty->ArrayDim; ++DimIndex)
85         Объявляет — const void* Data0 = ArrayProperty->ContainerPtrToValuePtr<const void>(InFrameDataA, DimIndex);
86         Объявляет — const void* Data1 = ArrayProperty->ContainerPtrToValuePtr<const void>(InFrameDataB, DimIndex);
87         Объявляет — void* DataResult = ArrayProperty->ContainerPtrToValuePtr<void>(OutFrameData, DimIndex);
89         Объявляет — FScriptArrayHelper ArrayHelperA(ArrayProperty, Data0);
90         Объявляет — FScriptArrayHelper ArrayHelperB(ArrayProperty, Data1);
91         Объявляет — FScriptArrayHelper ArrayHelperResult(ArrayProperty, DataResult);
93         Объявляет — int32 MinValue = FMath::Min(ArrayHelperA.Num(), FMath::Min(ArrayHelperB.Num(), ArrayHelperResult.Num()));
94         Цикл — for (int32 ArrayIndex = 0; ArrayIndex < MinValue; ++ArrayIndex)
96           Вызывает InterpolateProperty(ArrayProperty->Inner, InBlendWeight, ArrayHelperA.GetRawPtr(ArrayIndex), ArrayHelperB.GetRawPtr(ArrayIndex), ArrayHelperResult.GetRawPtr(ArrayIndex))
100     Иначе
102       Вызывает InterpolateProperty(Property, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
```

<a id="sym-73020"></a>

## LiveLinkInterpolation::InterpolateProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 108 · function

```
void LiveLinkInterpolation::InterpolateProperty(FProperty * Property,float InBlendWeight,const void * InFrameDataA,const void * InFrameDataB,void * OutFrameData)
```

AST · строки 108–180

```
110 Если (FStructProperty* StructProperty = CastField<FStructProperty>(Property))
112   Если (StructProperty->Struct->GetFName() == NAME_Vector)
114     Вызывает Interpolate<FVector>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
116   Иначе
116     Если (StructProperty->Struct->GetFName() == NAME_Vector4)
118       Вызывает Interpolate<FVector4>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
120     Иначе
120       Если (StructProperty->Struct->GetFName() == NAME_Rotator)
122         Вызывает Interpolate<FRotator>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
124       Иначе
124         Если (StructProperty->Struct->GetFName() == NAME_Quat)
126           Вызывает Interpolate<FQuat>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
128         Иначе
128           Если (StructProperty->Struct->GetFName() == NAME_Transform)
130             Вызывает Interpolate<FTransform>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
132           Иначе
132             Если (StructProperty->Struct->GetFName() == NAME_LinearColor)
134               Вызывает Interpolate<FLinearColor>(StructProperty, InBlendWeight, InFrameDataA, InFrameDataB, OutFrameData)
136             Иначе
138               Цикл — for (int32 ArrayIndex = 0; ArrayIndex < StructProperty->ArrayDim; ++ArrayIndex)
140                 Объявляет — const void* Data0 = StructProperty->ContainerPtrToValuePtr<const void>(InFrameDataA, ArrayIndex);
141                 Объявляет — const void* Data1 = StructProperty->ContainerPtrToValuePtr<const void>(InFrameDataB, ArrayIndex);
142                 Объявляет — void* DataResult = StructProperty->ContainerPtrToValuePtr<void>(OutFrameData, ArrayIndex);
143                 Вызывает Interpolate(StructProperty->Struct, false, InBlendWeight, Data0, Data1, DataResult)
147 Иначе
147   Если (FNumericProperty* NumericProperty = CastField<FNumericProperty>(Property))
149     Если (NumericProperty->IsFloatingPoint())
151       Цикл — for (int32 ArrayIndex = 0; ArrayIndex < NumericProperty->ArrayDim; ++ArrayIndex)
153         Объявляет — const void* Data0 = NumericProperty->ContainerPtrToValuePtr<const void>(InFrameDataA, ArrayIndex);
154         Объявляет — double Value0 = NumericProperty->GetFloatingPointPropertyValue(Data0);
155         Объявляет — const void* Data1 = NumericProperty->ContainerPtrToValuePtr<const void>(InFrameDataB, ArrayIndex);
156         Объявляет — double Value1 = NumericProperty->GetFloatingPointPropertyValue(Data1);
158         Объявляет — double ValueResult = FMath::Lerp(Value0, Value1, InBlendWeight);
160         Объявляет — void* DataResult = NumericProperty->ContainerPtrToValuePtr<void>(OutFrameData, ArrayIndex);
161         Вызывает NumericProperty->SetFloatingPointPropertyValue(DataResult, ValueResult)
164     Иначе
164       Если (NumericProperty->IsInteger() && !NumericProperty->IsEnum())
166         Цикл — for (int32 ArrayIndex = 0; ArrayIndex < NumericProperty->ArrayDim; ++ArrayIndex)
168           Объявляет — const void* Data0 = NumericProperty->ContainerPtrToValuePtr<const void>(InFrameDataA, ArrayIndex);
169           Объявляет — int64 Value0 = NumericProperty->GetSignedIntPropertyValue(Data0);
170           Объявляет — const void* Data1 = NumericProperty->ContainerPtrToValuePtr<const void>(InFrameDataB, ArrayIndex);
171           Объявляет — int64 Value1 = NumericProperty->GetSignedIntPropertyValue(Data1);
173           Объявляет — int64 ValueResult = FMath::Lerp(Value0, Value1, InBlendWeight);
175           Объявляет — void* DataResult = NumericProperty->ContainerPtrToValuePtr<void>(OutFrameData, ArrayIndex);
176           Вызывает NumericProperty->SetIntPropertyValue(DataResult, ValueResult)
```

<a id="sym-73021"></a>

## LiveLinkInterpolation::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 183 · function

```
void LiveLinkInterpolation::Interpolate(TTimeType InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,bool bInInterpolatePropertyValues,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

AST · строки 183–225

```
185 Объявляет — int32 FrameDataIndexA = INDEX_NONE;
186 Объявляет — int32 FrameDataIndexB = INDEX_NONE;
187 Если (ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex(InTime, InSourceFrames, FrameDataIndexA, FrameDataIndexB, OutInterpolationInfo))
189   Записывает в OutInterpolationInfo.FrameIndexA значение FrameDataIndexA
190   Записывает в OutInterpolationInfo.FrameIndexB значение FrameDataIndexB
192   Если (FrameDataIndexA == FrameDataIndexB)
195     Вызывает OutBlendedFrame.FrameData.InitializeWith(InSourceFrames[FrameDataIndexA])
197   Иначе
199     Объявляет — const FLiveLinkFrameDataStruct& FrameDataA = InSourceFrames[FrameDataIndexA];
200     Объявляет — const FLiveLinkFrameDataStruct& FrameDataB = InSourceFrames[FrameDataIndexB];
202     Объявляет — const double BlendFactor = ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor(InTime, FrameDataA, FrameDataB);
203     Если (FMath::IsNearlyZero(BlendFactor))
205       Вызывает OutBlendedFrame.FrameData.InitializeWith(FrameDataA)
207     Иначе
207       Если (FMath::IsNearlyEqual(1.0, BlendFactor))
209         Вызывает OutBlendedFrame.FrameData.InitializeWith(FrameDataB)
211       Иначе
213         Объявляет — ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FGenericInterpolateOptions InterpolationOptions;
214         Записывает в InterpolationOptions.bInterpolatePropertyValues значение bInInterpolatePropertyValues
216         Вызывает ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GenericInterpolate(BlendFactor, InterpolationOptions, FrameDataA, FrameDataB, OutBlendedFrame.FrameData)
220 Иначе
223   Записывает в OutInterpolationInfo.bOverflowDetected значение true
```

<a id="sym-73022"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 228 · function

```
void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate(double InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Передаёт управление LiveLinkInterpolation::Interpolate с аргументами InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 228–231

```
230 Вызывает LiveLinkInterpolation::Interpolate(InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo)
```

<a id="sym-73023"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 233 · function

```
void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate(const FQualifiedFrameTime & InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Передаёт управление LiveLinkInterpolation::Interpolate с аргументами InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 233–236

```
235 Вызывает LiveLinkInterpolation::Interpolate(InTime, InStaticData, InSourceFrames, OutBlendedFrame, bInterpolatePropertyValues, OutInterpolationInfo)
```

<a id="sym-73024"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GenericInterpolate

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 238 · function

```
void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GenericInterpolate(double InBlendWeight,const FGenericInterpolateOptions & Options,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB,FLiveLinkFrameDataStruct & OutBlendedFrameData)
```

Границы Ctags · строки 238–290

```
240 Вызывает check(FrameDataA.GetStruct() == FrameDataB.GetStruct())
242 Объявляет — const FLiveLinkFrameDataStruct& FrameWhenCanNotBlend = (InBlendWeight > 0.5f) ? FrameDataB : FrameDataA;
245 Если (Options.bCopyClosestFrame)
247   Вызывает OutBlendedFrameData.InitializeWith(FrameDataA.GetStruct(), FrameWhenCanNotBlend.GetBaseData())
249 Иначе
251   Вызывает OutBlendedFrameData.InitializeWith(FrameDataA.GetStruct(), nullptr)
252   Если (Options.bCopyClosestMetaData)
254     Записывает в OutBlendedFrameData.GetBaseData()->MetaData значение FrameWhenCanNotBlend.GetBaseData()->MetaData
259 Записывает в OutBlendedFrameData.GetBaseData()->WorldTime значение FLiveLinkWorldTime(FMath::Lerp(FrameDataA.GetBaseData()->WorldTime.GetSourceTime(), FrameDataB.GetBaseData()->WorldTime.GetSourceTime(), InBlendWeight), 0.0)
260 Записывает в OutBlendedFrameData.GetBaseData()->MetaData.SceneTime.Time значение FFrameTime(FMath::Lerp(FrameDataA.GetBaseData()->MetaData.SceneTime.Time, FrameDataB.GetBaseData()->MetaData.SceneTime.Time, InBlendWeight))
261 Записывает в OutBlendedFrameData.GetBaseData()->ArrivalTime.WorldTime значение FMath::Lerp(FrameDataA.GetBaseData()->ArrivalTime.WorldTime, FrameDataB.GetBaseData()->ArrivalTime.WorldTime, InBlendWeight)
262 Записывает в OutBlendedFrameData.GetBaseData()->ArrivalTime.SceneTime.Time значение FFrameTime(FMath::Lerp(FrameDataA.GetBaseData()->ArrivalTime.SceneTime.Time, FrameDataB.GetBaseData()->ArrivalTime.SceneTime.Time, InBlendWeight))
265 Если (Options.bInterpolatePropertyValues)
267   Объявляет — const TArray<float>& PropertiesA = FrameDataA.GetBaseData()->PropertyValues;
268   Объявляет — const TArray<float>& PropertiesB = FrameDataB.GetBaseData()->PropertyValues;
269   Объявляет — TArray<float>& PropertiesResult = OutBlendedFrameData.GetBaseData()->PropertyValues;
271   Объявляет — int32 NumOfProperties = FMath::Min(PropertiesA.Num(), PropertiesB.Num());
272   Вызывает PropertiesResult.SetNum(NumOfProperties)
274   Цикл — for (int32 PropertyIndex = 0; PropertyIndex < NumOfProperties; ++PropertyIndex)
276     Записывает в PropertiesResult[PropertyIndex] значение FMath::Lerp(PropertiesA[PropertyIndex], PropertiesB[PropertyIndex], InBlendWeight)
280 Иначе
280   Если (!Options.bCopyClosestFrame)
282     Записывает в OutBlendedFrameData.GetBaseData()->PropertyValues значение FrameWhenCanNotBlend.GetBaseData()->PropertyValues
286 Если (Options.bInterpolateInterpProperties)
288   Вызывает LiveLinkInterpolation::Interpolate(FrameDataA.GetStruct(), true, InBlendWeight, FrameDataA.GetBaseData(), FrameDataB.GetBaseData(), OutBlendedFrameData.GetBaseData())
```

<a id="sym-73025"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 292 · function

```
double ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor(double InTime,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB)
```

Границы Ctags · строки 292–306

```
294 Объявляет — const double FrameATime = FrameDataA.GetBaseData()->WorldTime.GetSourceTime();
295 Объявляет — const double FrameBTime = FrameDataB.GetBaseData()->WorldTime.GetSourceTime();
297 Объявляет — const double Divider = FrameBTime - FrameATime;
298 Если (!FMath::IsNearlyZero(Divider))
300   Возвращает (InTime - FrameATime) / Divider
302 Иначе
304   Возвращает 1.0
```

<a id="sym-73026"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 308 · function

```
double ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor(FQualifiedFrameTime InTime,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB)
```

Границы Ctags · строки 308–322

```
310 Объявляет — const double FrameASeconds = FrameDataA.GetBaseData()->MetaData.SceneTime.AsSeconds();
311 Объявляет — const double FrameBSeconds = FrameDataB.GetBaseData()->MetaData.SceneTime.AsSeconds();
313 Объявляет — const double Divider = FrameBSeconds - FrameASeconds;
314 Если (!FMath::IsNearlyZero(Divider))
316   Возвращает (InTime.AsSeconds() - FrameASeconds) / Divider
318 Иначе
320   Возвращает 1.0
```

<a id="sym-73027"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 324 · function

```
bool ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex(double InTime,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,int32 & OutFrameIndexA,int32 & OutFrameIndexB,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Границы Ctags · строки 324–359

```
326 Если (InSourceFrames.Num() == 0)
328   Возвращает false
331 Записывает в OutInterpolationInfo.ExpectedEvaluationDistanceFromNewestSeconds значение InSourceFrames.Last().GetBaseData()->WorldTime.GetSourceTime() - InTime
332 Записывает в OutInterpolationInfo.ExpectedEvaluationDistanceFromOldestSeconds значение InTime - InSourceFrames[0].GetBaseData()->WorldTime.GetSourceTime()
334 Цикл — for (int32 FrameIndex = InSourceFrames.Num() - 1; FrameIndex >= 0; --FrameIndex)
336   Объявляет — const FLiveLinkFrameDataStruct& SourceFrameData = InSourceFrames[FrameIndex];
337   Если (SourceFrameData.GetBaseData()->WorldTime.GetSourceTime() <= InTime)
339     Если (FrameIndex == InSourceFrames.Num() - 1)
341       Записывает в OutFrameIndexA значение FrameIndex
342       Записывает в OutFrameIndexB значение FrameIndex
343       Записывает в OutInterpolationInfo.bOverflowDetected значение !FMath::IsNearlyEqual(InTime, SourceFrameData.GetBaseData()->WorldTime.GetSourceTime())
344       Возвращает true
346     Иначе
348       Записывает в OutFrameIndexA значение FrameIndex
349       Записывает в OutFrameIndexB значение FrameIndex + 1
350       Возвращает true
355 Записывает в OutFrameIndexA значение 0
356 Записывает в OutFrameIndexB значение 0
357 Записывает в OutInterpolationInfo.bUnderflowDetected значение true
358 Возвращает true
```

<a id="sym-73028"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex

Plugins/Animation/LiveLink/Source/LiveLink/Private/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.cpp, строка 361 · function

```
bool ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex(FQualifiedFrameTime InTime,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,int32 & OutFrameIndexA,int32 & OutFrameIndexB,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

Границы Ctags · строки 361–398

```
363 Если (InSourceFrames.Num() == 0)
365   Возвращает false
368 Записывает в OutInterpolationInfo.ExpectedEvaluationDistanceFromNewestSeconds значение InSourceFrames.Last().GetBaseData()->MetaData.SceneTime.AsSeconds() - InTime.AsSeconds()
369 Записывает в OutInterpolationInfo.ExpectedEvaluationDistanceFromOldestSeconds значение InTime.AsSeconds() - InSourceFrames[0].GetBaseData()->MetaData.SceneTime.AsSeconds()
371 Объявляет — const double InTimeInSeconds = InTime.AsSeconds();
372 Цикл — for (int32 FrameIndex = InSourceFrames.Num() - 1; FrameIndex >= 0; --FrameIndex)
374   Объявляет — const FLiveLinkFrameDataStruct& SourceFrameData = InSourceFrames[FrameIndex];
375   Если (SourceFrameData.GetBaseData()->MetaData.SceneTime.AsSeconds() <= InTimeInSeconds)
377     Если (FrameIndex == InSourceFrames.Num() - 1)
379       Записывает в OutFrameIndexA значение FrameIndex
380       Записывает в OutFrameIndexB значение FrameIndex
382       Записывает в OutInterpolationInfo.bOverflowDetected значение !FMath::IsNearlyEqual(InTimeInSeconds, SourceFrameData.GetBaseData()->MetaData.SceneTime.AsSeconds())
383       Возвращает true
385     Иначе
387       Записывает в OutFrameIndexA значение FrameIndex
388       Записывает в OutFrameIndexB значение FrameIndex + 1
389       Возвращает true
394 Записывает в OutFrameIndexA значение 0
395 Записывает в OutFrameIndexB значение 0
396 Записывает в OutInterpolationInfo.bUnderflowDetected значение true
397 Возвращает true
```

<a id="sym-73029"></a>

## LiveLinkAnimationVirtualSubjectUtils::AddToBoneNames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 16 · function

```
void LiveLinkAnimationVirtualSubjectUtils::AddToBoneNames(TArray<FName> & BoneNames,const TArray<FName> & NewBoneNames,const FName Prefix,TMap<int32,FName> & NamesToOverride)
```

AST · строки 16–37

```
18 Объявляет — FString NameFormat;
19 Если (Prefix != NAME_None)
21   Записывает в NameFormat значение Prefix.ToString() + TEXT("_")
24 Вызывает BoneNames.Reserve(BoneNames.Num() + NewBoneNames.Num())
26 Перебор — for (const FName& NewBoneName : NewBoneNames)
28   Объявляет — int32 Index = BoneNames.IndexOfByKey(NewBoneName);
29   Если (Index != INDEX_NONE)
31     Объявляет — FString OverridenName = TEXT("__REPLACED_BONE_") + NewBoneName.ToString();
32     Вызывает NamesToOverride.Add(Index, *OverridenName)
35   Вызывает BoneNames.Add(*(NameFormat + NewBoneName.ToString()))
```

<a id="sym-73030"></a>

## LiveLinkAnimationVirtualSubjectUtils::AddToBoneParents

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 39 · function

```
void LiveLinkAnimationVirtualSubjectUtils::AddToBoneParents(TArray<int32> & BoneParents,const TArray<int32> & NewBoneParents)
```

AST · строки 39–67

```
41 Объявляет — const int32 Offset = BoneParents.Num();
43 Вызывает BoneParents.Reserve(BoneParents.Num() + NewBoneParents.Num())
45 Перебор — for (int32 BoneParent : NewBoneParents)
51   Если (BoneParent == INDEX_NONE)
53     Если (BoneParents.Num())
55       Вызывает BoneParents.Add(0)
57     Иначе
59       Вызывает BoneParents.Add(INDEX_NONE)
62   Иначе
64     Вызывает BoneParents.Add(BoneParent + Offset)
```

<a id="sym-73031"></a>

## ULiveLinkAnimationVirtualSubject::ULiveLinkAnimationVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 71 · function

```
ULiveLinkAnimationVirtualSubject::ULiveLinkAnimationVirtualSubject()
```

AST · строки 71–75

```
73 Записывает в Role значение ULiveLinkAnimationRole::StaticClass()
74 Записывает в bInvalidate значение true
```

<a id="sym-73032"></a>

## ULiveLinkAnimationVirtualSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 77 · function

```
void ULiveLinkAnimationVirtualSubject::Update()
```

AST · строки 77–119

```
79 Если (!IsPaused())
82   Вызывает InvalidateFrameData()
85 Вызывает UpdateTranslatorsForThisFrame()
87 Объявляет — TArray<FLiveLinkSubjectKey> ActiveSubjects = LiveLinkClient->GetSubjects(false, false);
89 Объявляет — TArray<FLiveLinkSubjectFrameData> SubjectSnapshot;
91 Если (bSubjectsNeedSorting)
93   Вызывает SortSubjects()
96 Если (!IsPaused())
98   Записывает в bLastSnapshotIsComplete значение BuildSubjectSnapshot(SubjectSnapshot)
102   Если (SubjectSnapshot.Num() == Subjects.Num())
104     Вызывает BuildSkeleton(SubjectSnapshot)
105     Вызывает BuildFrame(SubjectSnapshot)
107     Записывает в LastFrameSnapshots значение MoveTemp(SubjectSnapshot)
111 Если (!AreSubjectsValid(ActiveSubjects))
113   Перебор — for (const FLiveLinkVirtualSubjectBoneAttachment& Attachment : Attachments)
116     Вызывает Attachment.IsValid(Subjects)
```

<a id="sym-73033"></a>

## ULiveLinkAnimationVirtualSubject::AreSubjectsValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 121 · function

```
bool ULiveLinkAnimationVirtualSubject::AreSubjectsValid(const TArray<FLiveLinkSubjectKey> & InActiveSubjects) const
```

AST · строки 121–154

```
123 Если (Subjects.Num() <= 0)
125   Возвращает false
128 Объявляет — bool bValid = true;
130 Перебор — for (const FName& SubjectName : Subjects)
132   Объявляет — const FLiveLinkSubjectKey* FoundPtr = InActiveSubjects.FindByPredicate( [SubjectName](const FLiveLinkSubjectKey& SubjectData) { return (SubjectData.SubjectName == SubjectName); });
139   Записывает в bValid значение false
141   Если (FoundPtr)
143     Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient->GetSubjectRole_AnyThread(*FoundPtr);
144     Записывает в bValid значение SubjectRole && (SubjectRole->IsChildOf(ULiveLinkAnimationRole::StaticClass()) || SubjectRole->IsChildOf(ULiveLinkBasicRole::StaticClass()))
147   Если (!bValid)
149     Выходит из ближайшего цикла или switch — break;
153 Возвращает bValid
```

<a id="sym-73034"></a>

## ULiveLinkAnimationVirtualSubject::AreSubjectsValid::__anonea64666f0102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 134 · function

```
ULiveLinkAnimationVirtualSubject::AreSubjectsValid::__anonea64666f0102(const FLiveLinkSubjectKey& SubjectData)
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [SubjectName]
135 Возвращает (SubjectData.SubjectName == SubjectName)
```

<a id="sym-73035"></a>

## ULiveLinkAnimationVirtualSubject::BuildSubjectSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 156 · function

```
bool ULiveLinkAnimationVirtualSubject::BuildSubjectSnapshot(TArray<FLiveLinkSubjectFrameData> & OutSnapshot)
```

AST · строки 156–192

```
158 Вызывает OutSnapshot.Reset(Subjects.Num())
160 Объявляет — bool bAllSnapshotsSucceeded = true;
162 Объявляет — uint32 SubjectIndex = 0;
163 Перебор — for (const FName& SubjectName : Subjects)
165   Объявляет — FLiveLinkSubjectFrameData& NextSnapshot = OutSnapshot.AddDefaulted_GetRef();
166   Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient->GetSubjectRole_AnyThread(SubjectName);
169   Объявляет — TSubclassOf<ULiveLinkRole> DesiredRole = SubjectRole && SubjectRole->IsChildOf(ULiveLinkBasicRole::StaticClass()) ? SubjectRole : GetRole();
170   Если (!LiveLinkClient->EvaluateFrame_AnyThread(SubjectName, DesiredRole, NextSnapshot))
172     Записывает в bAllSnapshotsSucceeded значение false
173     Если (LastFrameSnapshots.IsValidIndex(SubjectIndex))
177       Записывает в NextSnapshot значение MoveTemp(LastFrameSnapshots[SubjectIndex])
179     Иначе
183       Вызывает OutSnapshot.Reset()
184       Возвращает false
188   Операция — SubjectIndex++
191 Возвращает bAllSnapshotsSucceeded
```

<a id="sym-73036"></a>

## ULiveLinkAnimationVirtualSubject::BuildSkeleton

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 194 · function

```
void ULiveLinkAnimationVirtualSubject::BuildSkeleton(const TArray<FLiveLinkSubjectFrameData> & InSubjectSnapshots)
```

AST · строки 194–258

```
196 Если (DoesSkeletonNeedRebuilding())
198   Вызывает ChildBonesInfo.Reset()
199   Вызывает BoneNameToIndex.Reset()
201   Объявляет — FLiveLinkStaticDataStruct StaticData(FLiveLinkSkeletonStaticData::StaticStruct());
202   Объявляет — FLiveLinkSkeletonStaticData* SkeletonData = StaticData.Cast<FLiveLinkSkeletonStaticData>();
204   Вызывает check(InSubjectSnapshots.Num() == Subjects.Num())
206   Объявляет — TArray<FName> BoneNames{ };
207   Объявляет — TArray<int32> BoneParents{ };
209   Объявляет — TMap<int32, FName> NamesToOverride;
211   Объявляет — TArray<FName> CombinedPropertyNames;
213   Цикл — for (int32 Index = 0; Index < InSubjectSnapshots.Num(); ++Index)
215     Объявляет — const FLiveLinkSubjectFrameData& SubjectSnapShotData = InSubjectSnapshots[Index];
216     Вызывает check(SubjectSnapShotData.StaticData.IsValid())
218     Если (const FLiveLinkSkeletonStaticData* SubjectSkeletonData = SubjectSnapShotData.StaticData.Cast<FLiveLinkSkeletonStaticData>())
220       Объявляет — const FName BonePrefix = bAppendSubjectNameToBones ? Subjects[Index] : NAME_None;
222       Вызывает LiveLinkAnimationVirtualSubjectUtils::AddToBoneNames(BoneNames, SubjectSkeletonData->GetBoneNames(), BonePrefix, NamesToOverride)
223       Вызывает LiveLinkAnimationVirtualSubjectUtils::AddToBoneParents(BoneParents, SubjectSkeletonData->GetBoneParents())
227       Цикл — for (int32 BoneIndex = 0; BoneIndex < BoneNames.Num(); BoneIndex++)
229         Записывает в BoneNameToIndex.FindOrAdd({ Subjects[Index], BoneNames[BoneIndex] }) значение BoneIndex
233     Вызывает CombinedPropertyNames.Append(SubjectSnapShotData.StaticData.GetBaseData()->PropertyNames)
236   Вызывает ProcessAttachmentsForStaticData(BoneParents)
238   Перебор — for (const TPair<int32, FName>& Names : NamesToOverride)
240     Записывает в BoneNames[Names.Key] значение Names.Value
243   Вызывает SkeletonData->SetBoneNames(BoneNames)
244   Вызывает SkeletonData->SetBoneParents(BoneParents)
245   Записывает в SkeletonData->PropertyNames значение MoveTemp(CombinedPropertyNames)
247   Вызывает UpdateStaticDataSnapshot(MoveTemp(StaticData))
249   Записывает в bInvalidate значение false
251   Вызывает PostSkeletonRebuild()
253 Иначе
255   Объявляет — TArray<int32> BoneParents;
256   Вызывает ProcessAttachmentsForStaticData(BoneParents)
```

<a id="sym-73037"></a>

## ULiveLinkAnimationVirtualSubject::BuildFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 260 · function

```
void ULiveLinkAnimationVirtualSubject::BuildFrame(const TArray<FLiveLinkSubjectFrameData> & InSubjectSnapshots)
```

AST с фрагментами · строки 260–309

```
262 Объявляет — const FLiveLinkSkeletonStaticData* SnapshotSkeletonData = GetFrameSnapshot().StaticData.Cast<FLiveLinkSkeletonStaticData>();
263 Объявляет — FLiveLinkFrameDataStruct NewFrameData(FLiveLinkAnimationFrameData::StaticStruct());
264 Объявляет — FLiveLinkAnimationFrameData* NewSnapshotFrameData = NewFrameData.Cast<FLiveLinkAnimationFrameData>();
266 Вызывает NewSnapshotFrameData->Transforms.Reset(SnapshotSkeletonData->GetBoneNames().Num())
267 Вызывает NewSnapshotFrameData->MetaData.StringMetaData.Empty()
268 Вызывает NewSnapshotFrameData->PropertyValues.Empty()
271 Вызывает check(InSubjectSnapshots.Num() == Subjects.Num())
272 Цикл — for (int32 Index = 0; Index < InSubjectSnapshots.Num(); ++Index)
274   Объявляет — const FLiveLinkSubjectFrameData& SubjectSnapShotData = InSubjectSnapshots[Index];
276   Вызывает check(SubjectSnapShotData.FrameData.IsValid())
277   Если (const FLiveLinkAnimationFrameData* SubjectAnimationData = SubjectSnapShotData.FrameData.Cast<FLiveLinkAnimationFrameData>())
279     Вызывает NewSnapshotFrameData->Transforms.Append(SubjectAnimationData->Transforms)
282   Вызывает NewSnapshotFrameData->PropertyValues.Append(SubjectSnapShotData.FrameData.GetBaseData()->PropertyValues)
283   Перебор — for (const auto& MetaDatum : SubjectSnapShotData.FrameData.GetBaseData()->MetaData.StringMetaData)
285     Вызывает NewSnapshotFrameData->MetaData.StringMetaData.Emplace(Subjects[Index], MetaDatum.Value)
288   Если (SyncSubject == Subjects[Index])
291     Записывает в NewSnapshotFrameData->MetaData.SceneTime значение SubjectSnapShotData.FrameData.GetBaseData()->MetaData.SceneTime
295 Если (NewSnapshotFrameData->MetaData.SceneTime.Time == 0)
297   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppTime AppTime = FAppTime::Get_UnsafeNoCheck();
299   Вложенное определение — PRAGMA_ENABLE_DEPRECATION_WARNINGS
306 Вызывает ProcessAttachmentsForFrameData(NewSnapshotFrameData)
308 Вызывает UpdateFrameDataSnapshot(MoveTemp(NewFrameData))
```

<a id="sym-73038"></a>

## ULiveLinkAnimationVirtualSubject::SortSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 312 · function

```
void ULiveLinkAnimationVirtualSubject::SortSubjects()
```

AST · строки 312–361

```
314 Если (Attachments.Num() == 0)
316   Завершает вызов без значения
319 Объявляет — bool bOneValidAttachment = false;
320 Перебор — for (const FLiveLinkVirtualSubjectBoneAttachment& Attachment : Attachments)
322   Если (Attachment.IsValid(Subjects))
324     Записывает в bOneValidAttachment значение true
325     Выходит из ближайшего цикла или switch — break;
329 Если (!bOneValidAttachment)
331   Завершает вызов без значения
334 Объявляет — TMap<FLiveLinkSubjectName, TArray<FLiveLinkSubjectName>> ParentToChildren;
335 Перебор — for (const FLiveLinkVirtualSubjectBoneAttachment& Attachment : Attachments)
337   Если (Attachment.ChildSubject != FName(NAME_None))
339     Вызывает ParentToChildren.FindOrAdd(Attachment.ParentSubject).Add(Attachment.ChildSubject)
343 Объявляет — auto FindDependencies = [&ParentToChildren](FLiveLinkSubjectName SubjectName) -> TArray<FLiveLinkSubjectName> { if (TArray<FLiveLinkSubjectName>* Children = ParentToChildren.Find(SubjectName)) { return *Children; } return {}; };
353 Если (!Algo::TopologicalSort(Subjects, FindDependencies))
355   Вызывает UE_LOGF(LogTemp, Warning, "Circular dependency present in attachments.")
358 Вызывает Algo::Reverse(Subjects)
360 Записывает в bSubjectsNeedSorting значение false
```

<a id="sym-73039"></a>

## ULiveLinkAnimationVirtualSubject::SortSubjects::__anonea64666f0202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 344 · function

```
TArray<FLiveLinkSubjectName> ULiveLinkAnimationVirtualSubject::SortSubjects::__anonea64666f0202(FLiveLinkSubjectName SubjectName)
```

Лямбда AST · строки 344–351

```
343 Захват лямбды — [&ParentToChildren]
345 Если (TArray<FLiveLinkSubjectName>* Children = ParentToChildren.Find(SubjectName))
347   Возвращает *Children
350 Возвращает {}
```

<a id="sym-73040"></a>

## ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 363 · function

```
void ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForStaticData(TArray<int32> & InOutBoneParents)
```

AST · строки 363–411

```
366 Объявляет — int32 GlobalParentIndex = INDEX_NONE;
367 Объявляет — int32 GlobalChildIndex = INDEX_NONE;
368 Объявляет — TSet<FLiveLinkSubjectName> SubjectsRequiredByAttachments;
369 Перебор — for (const FLiveLinkVirtualSubjectBoneAttachment& Attachment : Attachments)
371   Если (Attachment.IsValid(Subjects))
373     Вызывает SubjectsRequiredByAttachments.Add(Attachment.ChildSubject)
374     Вызывает SubjectsRequiredByAttachments.Add(Attachment.ParentSubject)
377     Если (int32* ParentIndex = BoneNameToIndex.Find({ Attachment.ParentSubject, Attachment.ParentBone }))
379       Записывает в GlobalParentIndex значение *ParentIndex
382     Если (int32* ChildIndex = BoneNameToIndex.Find({ Attachment.ChildSubject, Attachment.ChildBone }))
384       Записывает в GlobalChildIndex значение *ChildIndex
387     Если (GlobalParentIndex == INDEX_NONE || GlobalChildIndex == INDEX_NONE)
390       Переходит к следующей итерации — continue;
394     Если (InOutBoneParents.IsValidIndex(GlobalChildIndex))
396       Записывает в InOutBoneParents[GlobalChildIndex] значение GlobalParentIndex
400     Объявляет — FTransform Offset = FTransform::Identity;
401     Вызывает Offset.SetTranslation(Attachment.LocationOffset)
402     Вызывает Offset.SetRotation(Attachment.RotationOffset.Quaternion())
404     Объявляет — FChildBoneInfo ChildBoneInfo;
405     Записывает в ChildBoneInfo.Offset значение Offset
406     Записывает в ChildBoneInfo.ParentBone значение GlobalParentIndex
408     Вызывает ChildBonesInfo.Add(GlobalChildIndex, MoveTemp(ChildBoneInfo))
```

<a id="sym-73041"></a>

## ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 413 · function

```
void ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForFrameData(FLiveLinkAnimationFrameData * SnapshotFrameData)
```

AST · строки 413–461

```
416 Перебор — for (const TPair<int32, FChildBoneInfo>& ChildInfo : ChildBonesInfo)
419   Объявляет — FTransform Offset = ChildInfo.Value.Offset;
421   Объявляет — const FChildBoneInfo& ChildBoneInfo = ChildInfo.Value;
423   Объявляет — FTransform& ParentBoneTransform = SnapshotFrameData->Transforms[ChildInfo.Value.ParentBone];
424   Объявляет — FTransform& ChildBoneTransform = SnapshotFrameData->Transforms[ChildInfo.Key];
426   Объявляет — FTransform FinalBoneTransform;
427   Выбор ветви — switch(LocationBehavior)
429     Объявляет — using enum EBoneTransformResolution;
430     Ветка KeepParent
431       Вызывает FinalBoneTransform.SetLocation(ParentBoneTransform.GetLocation())
432       Выходит из ближайшего цикла или switch — break;
433     Ветка KeepChild
435       Вызывает FinalBoneTransform.SetLocation(ChildBoneTransform.GetLocation())
436       Выходит из ближайшего цикла или switch — break;
438     Ветка Combine
440       Вызывает FinalBoneTransform.SetLocation(ChildBoneTransform.TransformPosition(ParentBoneTransform.GetLocation()))
441       Выходит из ближайшего цикла или switch — break;
445   Выбор ветви — switch(RotationBehavior)
447     Объявляет — using enum EBoneTransformResolution;
448     Ветка KeepParent
449       Вызывает FinalBoneTransform.SetRotation(ParentBoneTransform.GetRotation())
450       Выходит из ближайшего цикла или switch — break;
451     Ветка KeepChild
452       Вызывает FinalBoneTransform.SetRotation(ChildBoneTransform.GetRotation())
453       Выходит из ближайшего цикла или switch — break;
454     Ветка Combine
455       Вызывает FinalBoneTransform.SetRotation(ChildBoneTransform.TransformRotation(ParentBoneTransform.GetRotation()))
456       Выходит из ближайшего цикла или switch — break;
459   Записывает в ChildBoneTransform значение FinalBoneTransform * Offset
```

<a id="sym-73042"></a>

## ULiveLinkAnimationVirtualSubject::DoesSkeletonNeedRebuilding

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 463 · function

```
bool ULiveLinkAnimationVirtualSubject::DoesSkeletonNeedRebuilding() const
```

AST · строки 463–466

```
465 Возвращает !HasValidStaticData() || bInvalidate
```

<a id="sym-73043"></a>

## ULiveLinkAnimationVirtualSubject::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkAnimationVirtualSubject.cpp, строка 469 · function

```
void ULiveLinkAnimationVirtualSubject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 469–491

```
471 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
474 Если (PropertyChangedEvent.GetMemberPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkAnimationVirtualSubject, Attachments))
476   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ParentBone) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ChildBone) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ParentSubject) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(FLiveLinkVirtualSubjectBoneAttachment, ChildSubject))
481     Записывает в bSubjectsNeedSorting значение true
482     Записывает в bInvalidate значение true
483     Вызывает InvalidateStaticData()
486 Иначе
488   Записывает в bInvalidate значение true
489   Вызывает InvalidateStaticData()
```

<a id="sym-73044"></a>

## ULiveLinkBlueprintLibrary::GetPropertyValue

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 15 · function

```
bool ULiveLinkBlueprintLibrary::GetPropertyValue(FLiveLinkBasicBlueprintData & BasicData,FName PropertyName,float & Value)
```

Возвращает результат BasicData.StaticData.FindPropertyValue с аргументами BasicData.FrameData, PropertyName, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает BasicData.StaticData.FindPropertyValue(BasicData.FrameData, PropertyName, Value)
```

<a id="sym-73045"></a>

## ULiveLinkBlueprintLibrary::GetCurves

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 20 · function

```
void ULiveLinkBlueprintLibrary::GetCurves(FSubjectFrameHandle & SubjectFrameHandle,TMap<FName,float> & Curves)
```

Передаёт управление SubjectFrameHandle.GetCurves с аргументами Curves. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает SubjectFrameHandle.GetCurves(Curves)
```

<a id="sym-73046"></a>

## ULiveLinkBlueprintLibrary::NumberOfTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 25 · function

```
int ULiveLinkBlueprintLibrary::NumberOfTransforms(FSubjectFrameHandle & SubjectFrameHandle)
```

Возвращает результат SubjectFrameHandle.GetNumberOfTransforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает SubjectFrameHandle.GetNumberOfTransforms()
```

<a id="sym-73047"></a>

## ULiveLinkBlueprintLibrary::TransformNames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 30 · function

```
void ULiveLinkBlueprintLibrary::TransformNames(FSubjectFrameHandle & SubjectFrameHandle,TArray<FName> & TransformNames)
```

Возвращает результат SubjectFrameHandle.GetTransformNames с аргументами TransformNames. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает SubjectFrameHandle.GetTransformNames(TransformNames)
```

<a id="sym-73048"></a>

## ULiveLinkBlueprintLibrary::GetRootTransform

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 35 · function

```
void ULiveLinkBlueprintLibrary::GetRootTransform(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkTransform & LiveLinkTransform)
```

Передаёт управление SubjectFrameHandle.GetRootTransform с аргументами LiveLinkTransform. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает SubjectFrameHandle.GetRootTransform(LiveLinkTransform)
```

<a id="sym-73049"></a>

## ULiveLinkBlueprintLibrary::GetTransformByIndex

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 40 · function

```
void ULiveLinkBlueprintLibrary::GetTransformByIndex(FSubjectFrameHandle & SubjectFrameHandle,int TransformIndex,FLiveLinkTransform & LiveLinkTransform)
```

Передаёт управление SubjectFrameHandle.GetTransformByIndex с аргументами TransformIndex, LiveLinkTransform. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает SubjectFrameHandle.GetTransformByIndex(TransformIndex, LiveLinkTransform)
```

<a id="sym-73050"></a>

## ULiveLinkBlueprintLibrary::GetTransformByName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 45 · function

```
void ULiveLinkBlueprintLibrary::GetTransformByName(FSubjectFrameHandle & SubjectFrameHandle,FName TransformName,FLiveLinkTransform & LiveLinkTransform)
```

Передаёт управление SubjectFrameHandle.GetTransformByName с аргументами TransformName, LiveLinkTransform. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает SubjectFrameHandle.GetTransformByName(TransformName, LiveLinkTransform)
```

<a id="sym-73051"></a>

## ULiveLinkBlueprintLibrary::GetMetadata

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 50 · function

```
void ULiveLinkBlueprintLibrary::GetMetadata(FSubjectFrameHandle & SubjectFrameHandle,FSubjectMetadata & Metadata)
```

Передаёт управление SubjectFrameHandle.GetSubjectMetadata с аргументами Metadata. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает SubjectFrameHandle.GetSubjectMetadata(Metadata)
```

<a id="sym-73052"></a>

## ULiveLinkBlueprintLibrary::GetBasicData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 55 · function

```
void ULiveLinkBlueprintLibrary::GetBasicData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkBasicBlueprintData & BasicBlueprintData)
```

AST · строки 55–65

```
57 Если (const FLiveLinkSkeletonStaticData* StaticData = SubjectFrameHandle.GetSourceSkeletonStaticData())
59   Записывает в BasicBlueprintData.StaticData значение *StaticData
61 Если (const FLiveLinkAnimationFrameData* FrameData = SubjectFrameHandle.GetSourceAnimationFrameData())
63   Записывает в BasicBlueprintData.FrameData значение *FrameData
```

<a id="sym-73053"></a>

## ULiveLinkBlueprintLibrary::GetAnimationStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 67 · function

```
bool ULiveLinkBlueprintLibrary::GetAnimationStaticData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkSkeletonStaticData & AnimationStaticData)
```

AST · строки 67–76

```
69 Если (const FLiveLinkSkeletonStaticData* StaticData = SubjectFrameHandle.GetSourceSkeletonStaticData())
71   Записывает в AnimationStaticData значение *StaticData
72   Возвращает true
75 Возвращает false
```

<a id="sym-73054"></a>

## ULiveLinkBlueprintLibrary::GetAnimationFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 78 · function

```
bool ULiveLinkBlueprintLibrary::GetAnimationFrameData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkAnimationFrameData & AnimationFrameData)
```

AST · строки 78–87

```
80 Если (const FLiveLinkAnimationFrameData* FrameData = SubjectFrameHandle.GetSourceAnimationFrameData())
82   Записывает в AnimationFrameData значение *FrameData
83   Возвращает true
86 Возвращает false
```

<a id="sym-73055"></a>

## ULiveLinkBlueprintLibrary::TransformName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 89 · function

```
void ULiveLinkBlueprintLibrary::TransformName(FLiveLinkTransform & LiveLinkTransform,FName & Name)
```

Возвращает результат LiveLinkTransform.GetName с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает LiveLinkTransform.GetName(Name)
```

<a id="sym-73056"></a>

## ULiveLinkBlueprintLibrary::ParentBoneSpaceTransform

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 94 · function

```
void ULiveLinkBlueprintLibrary::ParentBoneSpaceTransform(FLiveLinkTransform & LiveLinkTransform,FTransform & Transform)
```

Передаёт управление LiveLinkTransform.GetTransformParentSpace с аргументами Transform. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает LiveLinkTransform.GetTransformParentSpace(Transform)
```

<a id="sym-73057"></a>

## ULiveLinkBlueprintLibrary::ComponentSpaceTransform

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 99 · function

```
void ULiveLinkBlueprintLibrary::ComponentSpaceTransform(FLiveLinkTransform & LiveLinkTransform,FTransform & Transform)
```

Передаёт управление LiveLinkTransform.GetTransformRootSpace с аргументами Transform. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает LiveLinkTransform.GetTransformRootSpace(Transform)
```

<a id="sym-73058"></a>

## ULiveLinkBlueprintLibrary::HasParent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 104 · function

```
bool ULiveLinkBlueprintLibrary::HasParent(FLiveLinkTransform & LiveLinkTransform)
```

Возвращает результат LiveLinkTransform.HasParent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает LiveLinkTransform.HasParent()
```

<a id="sym-73059"></a>

## ULiveLinkBlueprintLibrary::GetParent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 109 · function

```
void ULiveLinkBlueprintLibrary::GetParent(FLiveLinkTransform & LiveLinkTransform,FLiveLinkTransform & Parent)
```

Передаёт управление LiveLinkTransform.GetParent с аргументами Parent. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает LiveLinkTransform.GetParent(Parent)
```

<a id="sym-73060"></a>

## ULiveLinkBlueprintLibrary::ChildCount

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 114 · function

```
int ULiveLinkBlueprintLibrary::ChildCount(FLiveLinkTransform & LiveLinkTransform)
```

Возвращает результат LiveLinkTransform.GetChildCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает LiveLinkTransform.GetChildCount()
```

<a id="sym-73061"></a>

## ULiveLinkBlueprintLibrary::GetChildren

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 119 · function

```
void ULiveLinkBlueprintLibrary::GetChildren(FLiveLinkTransform & LiveLinkTransform,TArray<FLiveLinkTransform> & Children)
```

Передаёт управление LiveLinkTransform.GetChildren с аргументами Children. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает LiveLinkTransform.GetChildren(Children)
```

<a id="sym-73062"></a>

## ULiveLinkBlueprintLibrary::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 124 · function

```
bool ULiveLinkBlueprintLibrary::IsSourceStillValid(FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 124–127

```
126 Возвращает SourceHandle.SourcePointer.IsValid() && SourceHandle.SourcePointer->IsSourceStillValid()
```

<a id="sym-73063"></a>

## ULiveLinkBlueprintLibrary::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 129 · function

```
bool ULiveLinkBlueprintLibrary::RemoveSource(FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 129–144

```
131 Если (SourceHandle.SourcePointer.IsValid())
133   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
135   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
137     Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
138     Вызывает LiveLinkClient->RemoveSource(SourceHandle.SourcePointer)
139     Возвращает true
143 Возвращает false
```

<a id="sym-73064"></a>

## ULiveLinkBlueprintLibrary::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 146 · function

```
FText ULiveLinkBlueprintLibrary::GetSourceStatus(FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 146–156

```
148 Если (SourceHandle.SourcePointer.IsValid())
150   Возвращает SourceHandle.SourcePointer->GetSourceStatus()
152 Иначе
154   Возвращает FText::GetEmpty()
```

<a id="sym-73065"></a>

## ULiveLinkBlueprintLibrary::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 158 · function

```
FText ULiveLinkBlueprintLibrary::GetSourceType(FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 158–168

```
160 Если (SourceHandle.SourcePointer.IsValid())
162   Возвращает SourceHandle.SourcePointer->GetSourceType()
164 Иначе
166   Возвращает FText::GetEmpty()
```

<a id="sym-73066"></a>

## ULiveLinkBlueprintLibrary::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 170 · function

```
FText ULiveLinkBlueprintLibrary::GetSourceMachineName(FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 170–180

```
172 Если (SourceHandle.SourcePointer.IsValid())
174   Возвращает SourceHandle.SourcePointer->GetSourceMachineName()
176 Иначе
178   Возвращает FText::GetEmpty()
```

<a id="sym-73067"></a>

## ULiveLinkBlueprintLibrary::GetSourceTypeFromGuid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 182 · function

```
FText ULiveLinkBlueprintLibrary::GetSourceTypeFromGuid(FGuid SourceGuid)
```

AST · строки 182–192

```
184 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
185 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
187   Объявляет — const ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
189   Возвращает LiveLinkClient.GetSourceType(SourceGuid)
191 Возвращает FText::GetEmpty()
```

<a id="sym-73068"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkEnabledSubjectNames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 194 · function

```
TArray<FLiveLinkSubjectName> ULiveLinkBlueprintLibrary::GetLiveLinkEnabledSubjectNames(bool bIncludeVirtualSubject)
```

AST · строки 194–210

```
196 Объявляет — TArray<FLiveLinkSubjectName> Result;
197 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
198 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
200   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
202   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = LiveLinkClient.GetSubjects(false, bIncludeVirtualSubject);
203   Вызывает Result.Reset(SubjectKeys.Num())
204   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : SubjectKeys)
206     Вызывает Result.Add(SubjectKey.SubjectName)
209 Возвращает Result
```

<a id="sym-73069"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 212 · function

```
TArray<FLiveLinkSubjectKey> ULiveLinkBlueprintLibrary::GetLiveLinkSubjects(bool bIncludeDisabledSubject,bool bIncludeVirtualSubject)
```

AST · строки 212–222

```
214 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
215 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
217   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
219   Возвращает LiveLinkClient.GetSubjects(bIncludeDisabledSubject, bIncludeVirtualSubject)
221 Возвращает TArray<FLiveLinkSubjectKey>()
```

<a id="sym-73070"></a>

## ULiveLinkBlueprintLibrary::IsSpecificLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 224 · function

```
bool ULiveLinkBlueprintLibrary::IsSpecificLiveLinkSubjectEnabled(const FLiveLinkSubjectKey SubjectKey,bool bForThisFrame)
```

AST · строки 224–233

```
226 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
227 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
229   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
230   Возвращает LiveLinkClient.IsSubjectEnabled(SubjectKey, bForThisFrame)
232 Возвращает false
```

<a id="sym-73071"></a>

## ULiveLinkBlueprintLibrary::IsLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 235 · function

```
bool ULiveLinkBlueprintLibrary::IsLiveLinkSubjectEnabled(const FLiveLinkSubjectName SubjectName)
```

AST · строки 235–244

```
237 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
238 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
240   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
241   Возвращает LiveLinkClient.IsSubjectEnabled(SubjectName)
243 Возвращает false
```

<a id="sym-73072"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjectState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 246 · function

```
ELiveLinkSubjectState ULiveLinkBlueprintLibrary::GetLiveLinkSubjectState(const FLiveLinkSubjectName SubjectName)
```

AST · строки 246–258

```
248 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
250 Если (!ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
252   Возвращает ELiveLinkSubjectState::Unknown
255 Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
257 Возвращает LiveLinkClient.GetSubjectState(SubjectName)
```

<a id="sym-73073"></a>

## ULiveLinkBlueprintLibrary::SetLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 260 · function

```
void ULiveLinkBlueprintLibrary::SetLiveLinkSubjectEnabled(const FLiveLinkSubjectKey SubjectKey,bool bEnabled)
```

AST · строки 260–268

```
262 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
263 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
265   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
266   Вызывает LiveLinkClient.SetSubjectEnabled(SubjectKey, bEnabled)
```

<a id="sym-73074"></a>

## ULiveLinkBlueprintLibrary::GetSpecificLiveLinkSubjectRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 270 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkBlueprintLibrary::GetSpecificLiveLinkSubjectRole(const FLiveLinkSubjectKey SubjectKey)
```

AST · строки 270–279

```
272 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
273 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
275   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
276   Возвращает LiveLinkClient.GetSubjectRole_AnyThread(SubjectKey)
278 Возвращает TSubclassOf<ULiveLinkRole>()
```

<a id="sym-73075"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjectRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 281 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkBlueprintLibrary::GetLiveLinkSubjectRole(const FLiveLinkSubjectName SubjectName)
```

AST · строки 281–290

```
283 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
284 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
286   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
287   Возвращает LiveLinkClient.GetSubjectRole_AnyThread(SubjectName)
289 Возвращает TSubclassOf<ULiveLinkRole>()
```

<a id="sym-73076"></a>

## ULiveLinkBlueprintLibrary::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 292 · function

```
void ULiveLinkBlueprintLibrary::PauseSubject(const FLiveLinkSubjectName SubjectName)
```

AST · строки 292–300

```
294 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
295 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
297   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
298   Вызывает LiveLinkClient.PauseSubject_AnyThread(SubjectName)
```

<a id="sym-73077"></a>

## ULiveLinkBlueprintLibrary::UnpauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 302 · function

```
void ULiveLinkBlueprintLibrary::UnpauseSubject(const FLiveLinkSubjectName SubjectName)
```

AST · строки 302–310

```
304 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
305 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
307   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
308   Вызывает LiveLinkClient.UnpauseSubject_AnyThread(SubjectName)
```

<a id="sym-73078"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 312 · function

```
bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrame(FLiveLinkSubjectRepresentation InSubjectRepresentation,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

AST · строки 312–317

```
315 Вызывает check(0)
316 Возвращает false
```

<a id="sym-73079"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameWithSpecificRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 319 · function

```
bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameWithSpecificRole(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

AST · строки 319–324

```
322 Вызывает check(0)
323 Возвращает false
```

<a id="sym-73080"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtWorldTimeOffset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 326 · function

```
bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtWorldTimeOffset(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,float WorldTimeOffset,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

AST · строки 326–331

```
329 Вызывает check(0)
330 Возвращает false
```

<a id="sym-73081"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 333 · function

```
bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtSceneTime(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FTimecode SceneTime,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

AST · строки 333–338

```
336 Вызывает check(0)
337 Возвращает false
```

<a id="sym-73082"></a>

## EvaluateLiveLinkFrame::Generic_Evaluate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 349 · function

```
bool EvaluateLiveLinkFrame::Generic_Evaluate(const ULiveLinkBlueprintLibrary * InSelf,struct FFrame & InStack,FStructProperty * InBlueprintDataStructProp,FLiveLinkSubjectRepresentation InSubjectRepresentation,EEvaluateType InEvaluationType,double InWorldTime,const FQualifiedFrameTime & InQualifiedFrameTime,void * OutBlueprintDataPtr)
```

AST · строки 349–423

```
352 Объявляет — bool bSuccess = false;
354 Если (!InSubjectRepresentation.Role || InSubjectRepresentation.Subject.IsNone())
356   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("EvaluateLiveLinkFrame", "MissingRoleInput", "Failed to resolve the subject. Be sure the subject name and role are valid.") );
360   Вызывает FBlueprintCoreDelegates::ThrowScriptException(InSelf, InStack, ExceptionInfo)
362 Иначе
362   Если (InBlueprintDataStructProp && OutBlueprintDataPtr)
364     Если (ULiveLinkRole* LiveLinkRole = Cast<ULiveLinkRole>(InSubjectRepresentation.Role->GetDefaultObject()))
366       Объявляет — UScriptStruct* BlueprintDataType = InBlueprintDataStructProp->Struct;
367       Объявляет — const UScriptStruct* RoleBlueprintDataType = LiveLinkRole->GetBlueprintDataStruct();
369       Объявляет — const bool bBlueprintDataCompatible = (BlueprintDataType == RoleBlueprintDataType) || (BlueprintDataType->IsChildOf(RoleBlueprintDataType) && FStructUtils::TheSameLayout(BlueprintDataType, RoleBlueprintDataType));
371       Если (bBlueprintDataCompatible)
373         Операция — P_NATIVE_BEGIN
375         Объявляет — FLiveLinkBlueprintDataStruct BlueprintDataWrapper(BlueprintDataType, StaticCast<FLiveLinkBaseBlueprintData*>(OutBlueprintDataPtr));
376         Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
377         Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
379           Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
380           Объявляет — FLiveLinkSubjectFrameData FrameData;
381           Выбор ветви — switch(InEvaluationType)
383             Ветка EEvaluateType::WorldTime
384               Записывает в bSuccess значение LiveLinkClient.EvaluateFrameAtWorldTime_AnyThread(InSubjectRepresentation.Subject, InWorldTime, InSubjectRepresentation.Role, FrameData)
385               Выходит из ближайшего цикла или switch — break;
386             Ветка EEvaluateType::SceneTime
387               Записывает в bSuccess значение LiveLinkClient.EvaluateFrameAtSceneTime_AnyThread(InSubjectRepresentation.Subject, InQualifiedFrameTime, InSubjectRepresentation.Role, FrameData)
388               Выходит из ближайшего цикла или switch — break;
389             Ветка EEvaluateType::Snapshot
390             Ветка default
391               Записывает в bSuccess значение LiveLinkClient.EvaluateFrame_AnyThread(InSubjectRepresentation.Subject, InSubjectRepresentation.Role, FrameData)
392               Выходит из ближайшего цикла или switch — break;
395           Если (bSuccess)
398             Записывает в bSuccess значение InSubjectRepresentation.Role.GetDefaultObject()->InitializeBlueprintData(FrameData, BlueprintDataWrapper)
401         Операция — P_NATIVE_END
403       Иначе
405         Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("EvaluateLiveLinkFrame", "IncompatibleProperty", "Incompatible output blueprint data; the role blueprint's data type is not the same as the return type.") );
409         Вызывает FBlueprintCoreDelegates::ThrowScriptException(InSelf, InStack, ExceptionInfo)
413   Иначе
415     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AccessViolation, NSLOCTEXT("EvaluateLiveLinkFrame", "MissingOutputProperty", "Failed to resolve the output parameter for EvaluateLiveLinkFrame.") );
419     Вызывает FBlueprintCoreDelegates::ThrowScriptException(InSelf, InStack, ExceptionInfo)
422 Возвращает bSuccess
```

<a id="sym-73083"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 426 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintLibrary::execEvaluateLiveLinkFrame)
```

AST · строки 426–441

```
428 Вызывает P_GET_STRUCT(FLiveLinkSubjectRepresentation, SubjectRepresentation)
430 Записывает в Stack.MostRecentPropertyAddress значение nullptr
431 Записывает в Stack.MostRecentPropertyContainer значение nullptr
432 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
433 Объявляет — void* OutBlueprintDataPtr = Stack.MostRecentPropertyAddress;
434 Объявляет — FStructProperty* BlueprintDataStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
435 Операция — P_FINISH
437 Объявляет — double WorldTime = 0.0;
438 Объявляет — FQualifiedFrameTime SceneTime;
439 Объявляет — bool bSuccess = EvaluateLiveLinkFrame::Generic_Evaluate(P_THIS, Stack, BlueprintDataStructProp, SubjectRepresentation, EvaluateLiveLinkFrame::EEvaluateType::Snapshot, WorldTime, SceneTime, OutBlueprintDataPtr);
440 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-73084"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 443 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintLibrary::execEvaluateLiveLinkFrameWithSpecificRole)
```

AST · строки 443–461

```
445 Вызывает P_GET_STRUCT(FLiveLinkSubjectName, SubjectName)
446 Объявляет — UClass* RoleClass;
447 Вызывает Stack.StepCompiledIn<FClassProperty>(&RoleClass)
449 Записывает в Stack.MostRecentPropertyAddress значение nullptr
450 Записывает в Stack.MostRecentPropertyContainer значение nullptr
451 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
452 Объявляет — void* OutBlueprintDataPtr = Stack.MostRecentPropertyAddress;
453 Объявляет — FStructProperty* BlueprintDataStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
454 Операция — P_FINISH
457 Объявляет — double WorldTime = 0.0;
458 Объявляет — FQualifiedFrameTime SceneTime;
459 Объявляет — bool bSuccess = EvaluateLiveLinkFrame::Generic_Evaluate(P_THIS, Stack, BlueprintDataStructProp, {SubjectName, RoleClass}, EvaluateLiveLinkFrame::EEvaluateType::Snapshot, WorldTime, SceneTime, OutBlueprintDataPtr);
460 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-73085"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 463 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintLibrary::execEvaluateLiveLinkFrameAtWorldTimeOffset)
```

AST · строки 463–483

```
466 Вызывает P_GET_STRUCT(FLiveLinkSubjectName, SubjectName)
467 Объявляет — UClass* RoleClass;
468 Вызывает Stack.StepCompiledIn<FClassProperty>(&RoleClass)
469 Объявляет — float WorldTimeOffset = 0.f;
470 Вызывает Stack.StepCompiledIn<FFloatProperty>(&WorldTimeOffset)
472 Записывает в Stack.MostRecentPropertyAddress значение nullptr
473 Записывает в Stack.MostRecentPropertyContainer значение nullptr
474 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
475 Объявляет — void* OutBlueprintDataPtr = Stack.MostRecentPropertyAddress;
476 Объявляет — FStructProperty* BlueprintDataStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
477 Операция — P_FINISH
479 Объявляет — double WorldTime = FApp::GetCurrentTime() + WorldTimeOffset;
480 Объявляет — FQualifiedFrameTime SceneTime;
481 Объявляет — bool bSuccess = EvaluateLiveLinkFrame::Generic_Evaluate(P_THIS, Stack, BlueprintDataStructProp, {SubjectName, RoleClass}, EvaluateLiveLinkFrame::EEvaluateType::WorldTime, WorldTime, SceneTime, OutBlueprintDataPtr);
482 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-73086"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBlueprintLibrary.cpp, строка 485 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintLibrary::execEvaluateLiveLinkFrameAtSceneTime)
```

AST · строки 485–502

```
487 Вызывает P_GET_STRUCT(FLiveLinkSubjectName, SubjectName)
488 Объявляет — UClass* RoleClass;
489 Вызывает Stack.StepCompiledIn<FClassProperty>(&RoleClass)
490 Вызывает P_GET_STRUCT(FTimecode, SceneTime)
492 Записывает в Stack.MostRecentPropertyAddress значение nullptr
493 Записывает в Stack.MostRecentPropertyContainer значение nullptr
494 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
495 Объявляет — void* OutBlueprintDataPtr = Stack.MostRecentPropertyAddress;
496 Объявляет — FStructProperty* BlueprintDataStructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
497 Операция — P_FINISH
499 Объявляет — double WorldTime = 0.0;
500 Объявляет — bool bSuccess = EvaluateLiveLinkFrame::Generic_Evaluate(P_THIS, Stack, BlueprintDataStructProp, {SubjectName, RoleClass}, EvaluateLiveLinkFrame::EEvaluateType::SceneTime, WorldTime, FQualifiedFrameTime(SceneTime, FApp::GetTimecodeFrameRate()), OutBlueprintDataPtr);
501 Записывает в *(bool*)RESULT_PARAM значение bSuccess
```

<a id="sym-73087"></a>

## ULiveLinkBroadcastComponent::ULiveLinkBroadcastComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 26 · function

```
ULiveLinkBroadcastComponent::ULiveLinkBroadcastComponent()
```

AST · строки 26–32

```
28 Записывает в PrimaryComponentTick.bCanEverTick значение true
29 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
30 Записывает в bTickInEditor значение true
31 Записывает в bIsDirty значение true
```

<a id="sym-73088"></a>

## ULiveLinkBroadcastComponent::OnComponentDestroyed

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 34 · function

```
void ULiveLinkBroadcastComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 34–45

```
36 Объявляет — ULiveLinkBroadcastSubsystem* BroadcastSubsystem = GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>();
38 Вызывает BroadcastSubsystem->RemoveSubject(SubjectKey)
40 Ветка препроцессора — #if WITH_EDITOR
41   Вызывает FCoreUObjectDelegates::OnObjectModified.RemoveAll(this)
44 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-73089"></a>

## ULiveLinkBroadcastComponent::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 48 · function

```
void ULiveLinkBroadcastComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 48–71

```
50 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
52 Записывает в bIsDirty значение PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, SubjectName) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, Role) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, AllowedCurveNames) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, AllowedBoneNames)
57 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkBroadcastComponent, bEnable))
59   Если (!bEnable && bRemoveSubjectWhenDisabled)
61     Если (ULiveLinkBroadcastSubsystem* BroadcastSubsystem = GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>())
63       Вызывает BroadcastSubsystem->RemoveSubject(SubjectKey)
66   Иначе
68     Вызывает MarkDirty()
```

<a id="sym-73090"></a>

## ULiveLinkBroadcastComponent::OnObjectModified

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 73 · function

```
void ULiveLinkBroadcastComponent::OnObjectModified(UObject * ModifiedObject)
```

AST · строки 73–79

```
75 Если (ModifiedObject == CachedResolvedObject)
77   Записывает в bIsDirty значение true
```

<a id="sym-73091"></a>

## ULiveLinkBroadcastComponent::OnComponentCreated

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 82 · function

```
void ULiveLinkBroadcastComponent::OnComponentCreated()
```

AST · строки 82–126

```
84 Вызывает Super::OnComponentCreated()
86 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = GetOwner()->GetComponentByClass<USkeletalMeshComponent>();
88 Ветка препроцессора — #if WITH_EDITOR
89   Вызывает FCoreUObjectDelegates::OnObjectModified.AddUObject(this, &ULiveLinkBroadcastComponent::OnObjectModified)
92 Если (!Role)
95   Если (SkeletalMeshComponent)
97     Записывает в Role значение ULiveLinkAnimationRole::StaticClass()
100     Если (SourceMesh.PathToComponent.IsEmpty())
102       Записывает в SourceMesh.PathToComponent значение SkeletalMeshComponent->GetPathName(GetOwner())
105     Вызывает SkeletalMeshComponent->SetUpdateAnimationInEditor(true)
107   Иначе
107     Если (UCameraComponent* CameraComponent = GetOwner()->GetComponentByClass<UCameraComponent>())
109       Записывает в Role значение ULiveLinkCameraRole::StaticClass()
111       Если (SourceMesh.PathToComponent.IsEmpty())
113         Записывает в SourceMesh.PathToComponent значение CameraComponent->GetPathName(GetOwner())
116     Иначе
118       Записывает в Role значение ULiveLinkTransformRole::StaticClass()
120       Если (SourceMesh.PathToComponent.IsEmpty())
122         Записывает в SourceMesh.PathToComponent значение GetOwner()->GetRootComponent()->GetPathName(GetOwner())
```

<a id="sym-73092"></a>

## ULiveLinkBroadcastComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 128 · function

```
void ULiveLinkBroadcastComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 128–154

```
130 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
132 Если (!bEnable)
134   Завершает вызов без значения
137 Если (bIsDirty)
139   Если (SubjectName == NAME_None)
141     Записывает в SubjectName значение *GetTypedOuter<AActor>()->GetActorNameOrLabel()
144   Записывает в CachedResolvedObject значение SourceMesh.GetComponent(GetOwner())
146   Вызывает InitiateLiveLink()
148   Вызывает BroadcastStaticData()
150   Записывает в bIsDirty значение false
153 Вызывает BroadcastFrameData()
```

<a id="sym-73093"></a>

## ULiveLinkBroadcastComponent::SetEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 156 · function

```
void ULiveLinkBroadcastComponent::SetEnabled(bool bInEnabled)
```

AST · строки 156–169

```
158 Записывает в bEnable значение bInEnabled
160 Если (bRemoveSubjectWhenDisabled && !bEnable)
162   Объявляет — ULiveLinkBroadcastSubsystem* BroadcastSubsystem = GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>();
163   Вызывает BroadcastSubsystem->RemoveSubject(SubjectKey)
165 Иначе
167   Вызывает MarkDirty()
```

<a id="sym-73094"></a>

## ULiveLinkBroadcastComponent::InitiateLiveLink

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 171 · function

```
void ULiveLinkBroadcastComponent::InitiateLiveLink()
```

AST · строки 171–181

```
173 Если (Role && (!SourceMesh.PathToComponent.IsEmpty() || !SourceMesh.ComponentProperty.IsNone()))
175   Записывает в SubjectKey значение GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>()->CreateSubject(SubjectName, Role)
177 Иначе
179   Вызывает UE_LOGF(LogTemp, Warning, "LiveLinkBroadcastComponent role or source mesh isn't set on %ls", *GetOwner()->GetName())
```

<a id="sym-73095"></a>

## ULiveLinkBroadcastComponent::GetSkeletalBoneNames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 183 · function

```
TArray<FName> ULiveLinkBroadcastComponent::GetSkeletalBoneNames() const
```

AST · строки 183–205

```
185 Объявляет — TArray<FName> BoneNames;
187 Если (USkeletalMeshComponent* SourceSkelMesh = Cast<USkeletalMeshComponent>(SourceMesh.GetComponent(GetOwner())))
190   Если (AllowedBoneNames.Num() > 0)
192     Записывает в BoneNames значение AllowedBoneNames
194   Иначе
196     Цикл — for (int32 Index = 0; Index < SourceSkelMesh->GetNumBones(); Index++)
198       Объявляет — FName BoneName = SourceSkelMesh->GetBoneName(Index);
199       Вызывает BoneNames.Emplace(BoneName)
204 Возвращает BoneNames
```

<a id="sym-73096"></a>

## ULiveLinkBroadcastComponent::GetSkeletalBoneParents

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 207 · function

```
TArray<int32> ULiveLinkBroadcastComponent::GetSkeletalBoneParents() const
```

AST · строки 207–236

```
209 Объявляет — TArray<int32> BoneParents;
210 Объявляет — TArray<FName> BoneNames;
212 Если (USkeletalMeshComponent* SourceSkelMesh = Cast<USkeletalMeshComponent>(SourceMesh.GetComponent(GetOwner())))
214   Если (AllowedBoneNames.Num() > 0)
216     Перебор — for (FName BoneName : AllowedBoneNames)
218       Объявляет — FName ParentBoneName = SourceSkelMesh->GetParentBone(BoneName);
219       Объявляет — int32 BoneParentIdx = AllowedBoneNames.Find(ParentBoneName);
220       Вызывает BoneParents.Add(BoneParentIdx)
223   Иначе
225     Цикл — for (int32 Index = 0; Index < SourceSkelMesh->GetNumBones(); Index++)
227       Объявляет — FName BoneName = SourceSkelMesh->GetBoneName(Index);
228       Объявляет — FName ParentBoneName = SourceSkelMesh->GetParentBone(BoneName);
229       Объявляет — int32 BoneParentIndex = SourceSkelMesh->GetBoneIndex(ParentBoneName);
230       Вызывает BoneParents.Add(BoneParentIndex)
235 Возвращает BoneParents
```

<a id="sym-73097"></a>

## ULiveLinkBroadcastComponent::GetBoneTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 238 · function

```
TArray<FTransform> ULiveLinkBroadcastComponent::GetBoneTransforms() const
```

AST с фрагментами · строки 238–290

```
240 Объявляет — TArray<FTransform> BoneTransforms;
242 Если (USkeletalMeshComponent* SourceSkelMesh = Cast<USkeletalMeshComponent>(SourceMesh.GetComponent(GetOwner())))
244   Объявляет — auto GetBoneTransform = [SourceSkelMesh](int32 BoneIndex, TOptional<FName> BoneName = {}) { if (!BoneName) { check(BoneIndex != INDEX_NONE); BoneName = SourceSkelMesh->GetBoneName(BoneIndex); } else { check(BoneName); BoneIndex = SourceSkelMesh->GetBoneIndex(*BoneName); } // Note: we purposefully don't call the SourceSkelMesh::GetBoneTransform override that takes a bone name, since it calls down into GetSocketTransform, // which is problematic when a socket has the same name as a bone. FTransform BoneTransform = SourceSkelMesh->GetBoneTransform(BoneIndex); FName ParentBone = SourceSkelMesh->GetParentBone(*BoneName); int32 ParentIndex = SourceSkelMesh->GetBoneIndex(ParentBone); if (ParentIndex != INDEX_NONE) { return BoneTransform.GetRelativeTransform(SourceSkelMesh->GetBoneTransform(ParentIndex)); } else { return BoneTransform.GetRelativeTransform(SourceSkelMesh->GetComponentTransform()); } };
273   Если (AllowedBoneNames.Num() > 0)
275     Перебор — for (FName BoneName : AllowedBoneNames)
277       Вызывает BoneTransforms.Add(GetBoneTransform(INDEX_NONE, BoneName))
280   Иначе
282     Цикл — for (int32 BoneIndex = 0; BoneIndex < SourceSkelMesh->GetNumBones(); BoneIndex++)
284       Вызывает BoneTransforms.Add(GetBoneTransform(BoneIndex))
289 Возвращает BoneTransforms
```

<a id="sym-73098"></a>

## ULiveLinkBroadcastComponent::GetBoneTransforms::__anonecf223be0102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 245 · function

```
ULiveLinkBroadcastComponent::GetBoneTransforms::__anonecf223be0102(int32 BoneIndex, TOptional<FName> BoneName = {})
```

Лямбда AST · строки 245–271

```
244 Захват лямбды — [SourceSkelMesh]
246 Если (!BoneName)
248   Вызывает check(BoneIndex != INDEX_NONE)
249   Записывает в BoneName значение SourceSkelMesh->GetBoneName(BoneIndex)
251 Иначе
253   Вызывает check(BoneName)
254   Записывает в BoneIndex значение SourceSkelMesh->GetBoneIndex(*BoneName)
259 Объявляет — FTransform BoneTransform = SourceSkelMesh->GetBoneTransform(BoneIndex);
261 Объявляет — FName ParentBone = SourceSkelMesh->GetParentBone(*BoneName);
262 Объявляет — int32 ParentIndex = SourceSkelMesh->GetBoneIndex(ParentBone);
263 Если (ParentIndex != INDEX_NONE)
265   Возвращает BoneTransform.GetRelativeTransform(SourceSkelMesh->GetBoneTransform(ParentIndex))
267 Иначе
269   Возвращает BoneTransform.GetRelativeTransform(SourceSkelMesh->GetComponentTransform())
```

<a id="sym-73099"></a>

## ULiveLinkBroadcastComponent::GetCurveNames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 292 · function

```
TArray<FName> ULiveLinkBroadcastComponent::GetCurveNames() const
```

AST · строки 292–304

```
294 Объявляет — TArray<FName> CurveNames;
296 Объявляет — USkeletalMeshComponent* SourceSkelMesh = Cast<USkeletalMeshComponent>(SourceMesh.GetComponent(GetOwner()));
298 Если (AllowedCurveNames.Num() > 0)
300   Записывает в CurveNames значение AllowedCurveNames
303 Возвращает CurveNames
```

<a id="sym-73100"></a>

## ULiveLinkBroadcastComponent::GetCurveValues

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 306 · function

```
TArray<float> ULiveLinkBroadcastComponent::GetCurveValues() const
```

AST · строки 306–324

```
308 Объявляет — TArray<float> Curves;
310 Объявляет — USkeletalMeshComponent* SourceSkelMesh = Cast<USkeletalMeshComponent>(SourceMesh.GetComponent(GetOwner()));
312 Объявляет — TArray<FName> CurveNames = GetCurveNames();
315 Перебор — for (FName Curve : CurveNames)
317   Если (SourceSkelMesh->GetAnimInstance())
319     Вызывает Curves.Add(SourceSkelMesh->GetAnimInstance()->GetCurveValue(Curve))
323 Возвращает Curves
```

<a id="sym-73101"></a>

## ULiveLinkBroadcastComponent::BroadcastStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 326 · function

```
void ULiveLinkBroadcastComponent::BroadcastStaticData() const
```

AST · строки 326–354

```
328 Если (!Role)
330   Завершает вызов без значения
333 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct;
335 Если (Role->IsChildOf<ULiveLinkCharacterRole>())
337   Записывает в StaticDataStruct значение GetCharacterStaticData()
339 Иначе
339   Если (Role->IsChildOf<ULiveLinkAnimationRole>())
341     Записывает в StaticDataStruct значение GetSkeletonStaticData()
343   Иначе
343     Если (Role->IsChildOf<ULiveLinkCameraRole>())
345       Записывает в StaticDataStruct значение GetCameraStaticData()
347     Иначе
347       Если (Role->IsChildOf<ULiveLinkTransformRole>())
349         Записывает в StaticDataStruct значение GetTransformStaticData()
352 Объявляет — ULiveLinkBroadcastSubsystem* BroadcastSubsystem = GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>();
353 Вызывает BroadcastSubsystem->BroadcastStaticData(SubjectKey, Role, MoveTemp(StaticDataStruct))
```

<a id="sym-73102"></a>

## ULiveLinkBroadcastComponent::GetSkeletonStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 356 · function

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetSkeletonStaticData() const
```

AST · строки 356–366

```
358 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkSkeletonStaticData::StaticStruct());
359 Объявляет — FLiveLinkSkeletonStaticData& StaticData = *StaticDataStruct.Cast<FLiveLinkSkeletonStaticData>();
361 Записывает в StaticData.BoneNames значение GetSkeletalBoneNames()
362 Записывает в StaticData.BoneParents значение GetSkeletalBoneParents()
363 Записывает в StaticData.PropertyNames значение GetCurveNames()
365 Возвращает StaticDataStruct
```

<a id="sym-73103"></a>

## ULiveLinkBroadcastComponent::GetSkeletonFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 368 · function

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetSkeletonFrameData() const
```

AST · строки 368–376

```
370 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct(FLiveLinkAnimationFrameData::StaticStruct());
371 Объявляет — FLiveLinkAnimationFrameData& FrameData = *FrameDataStruct.Cast<FLiveLinkAnimationFrameData>();
372 Записывает в FrameData.Transforms значение GetBoneTransforms()
373 Записывает в FrameData.PropertyValues значение GetCurveValues()
375 Возвращает FrameDataStruct
```

<a id="sym-73104"></a>

## ULiveLinkBroadcastComponent::GetCharacterStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 379 · function

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetCharacterStaticData() const
```

AST · строки 379–393

```
381 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkCharacterStaticData::StaticStruct());
382 Объявляет — FLiveLinkCharacterStaticData& StaticData = *StaticDataStruct.Cast<FLiveLinkCharacterStaticData>();
384 Записывает в StaticData.BoneNames значение GetSkeletalBoneNames()
385 Записывает в StaticData.BoneParents значение GetSkeletalBoneParents()
386 Записывает в StaticData.PropertyNames значение GetCurveNames()
388 Записывает в StaticData.bIsLocationSupported значение true
389 Записывает в StaticData.bIsRotationSupported значение true
390 Записывает в StaticData.bIsScaleSupported значение true
392 Возвращает StaticDataStruct
```

<a id="sym-73105"></a>

## ULiveLinkBroadcastComponent::GetCharacterFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 395 · function

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetCharacterFrameData() const
```

AST · строки 395–410

```
398 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct(FLiveLinkCharacterFrameData::StaticStruct());
399 Объявляет — FLiveLinkCharacterFrameData& FrameData = *FrameDataStruct.Cast<FLiveLinkCharacterFrameData>();
401 Записывает в FrameData.Transforms значение GetBoneTransforms()
402 Записывает в FrameData.PropertyValues значение GetCurveValues()
404 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(SourceMesh.GetComponent(GetOwner())))
406   Записывает в FrameData.Transform значение SceneComponent->GetComponentTransform()
409 Возвращает FrameDataStruct
```

<a id="sym-73106"></a>

## ULiveLinkBroadcastComponent::GetCameraStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 412 · function

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetCameraStaticData() const
```

AST · строки 412–442

```
414 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkCameraStaticData::StaticStruct());
415 Объявляет — FLiveLinkCameraStaticData& StaticData = *StaticDataStruct.Cast<FLiveLinkCameraStaticData>();
417 Записывает в StaticData.bIsLocationSupported значение true
418 Записывает в StaticData.bIsRotationSupported значение true
419 Записывает в StaticData.bIsScaleSupported значение true
421 Если (UCameraComponent* CameraComponent = Cast<UCameraComponent>(SourceMesh.GetComponent(GetOwner())))
423   Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CameraComponent))
426     Записывает в StaticData.FilmBackWidth значение CineCameraComponent->Filmback.SensorWidth
427     Записывает в StaticData.FilmBackHeight значение CineCameraComponent->Filmback.SensorHeight
429     Записывает в StaticData.bIsFocalLengthSupported значение true
430     Записывает в StaticData.bIsDepthOfFieldSupported значение true
431     Записывает в StaticData.bIsApertureSupported значение true
432     Записывает в StaticData.bIsFocusDistanceSupported значение true
433     Записывает в StaticData.bIsDynamicFilmbackSupported значение true
436   Записывает в StaticData.bIsFieldOfViewSupported значение true
437   Записывает в StaticData.bIsAspectRatioSupported значение true
438   Записывает в StaticData.bIsProjectionModeSupported значение true
441 Возвращает StaticDataStruct
```

<a id="sym-73107"></a>

## ULiveLinkBroadcastComponent::GetCameraFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 444 · function

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetCameraFrameData() const
```

AST · строки 444–466

```
446 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct(FLiveLinkCameraFrameData::StaticStruct());
447 Объявляет — FLiveLinkCameraFrameData& FrameData = *FrameDataStruct.Cast<FLiveLinkCameraFrameData>();
449 Если (UCameraComponent* CameraComponent = Cast<UCameraComponent>(SourceMesh.GetComponent(GetOwner())))
451   Записывает в FrameData.Transform значение CameraComponent->GetComponentTransform()
453   Записывает в FrameData.FieldOfView значение CameraComponent->FieldOfView
454   Записывает в FrameData.AspectRatio значение CameraComponent->AspectRatio
455   Записывает в FrameData.ProjectionMode значение CameraComponent->ProjectionMode == ECameraProjectionMode::Perspective ? ELiveLinkCameraProjectionMode::Perspective : ELiveLinkCameraProjectionMode::Orthographic
457   Если (UCineCameraComponent* CineCameraComponent = Cast<UCineCameraComponent>(CameraComponent))
459     Записывает в FrameData.FocalLength значение CineCameraComponent->CurrentFocalLength
460     Записывает в FrameData.Aperture значение CineCameraComponent->CurrentAperture
461     Записывает в FrameData.FocusDistance значение CineCameraComponent->CurrentFocusDistance
465 Возвращает FrameDataStruct
```

<a id="sym-73108"></a>

## ULiveLinkBroadcastComponent::GetTransformStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 468 · function

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetTransformStaticData() const
```

AST · строки 468–478

```
470 Объявляет — FLiveLinkStaticDataStruct StaticDataStruct(FLiveLinkTransformStaticData::StaticStruct());
471 Объявляет — FLiveLinkTransformStaticData& StaticData = *StaticDataStruct.Cast<FLiveLinkTransformStaticData>();
473 Записывает в StaticData.bIsLocationSupported значение true
474 Записывает в StaticData.bIsRotationSupported значение true
475 Записывает в StaticData.bIsScaleSupported значение true
477 Возвращает StaticDataStruct
```

<a id="sym-73109"></a>

## ULiveLinkBroadcastComponent::GetTransformFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 480 · function

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetTransformFrameData() const
```

AST · строки 480–492

```
482 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct(FLiveLinkTransformFrameData::StaticStruct());
483 Объявляет — FLiveLinkTransformFrameData& FrameData = *FrameDataStruct.Cast<FLiveLinkTransformFrameData>();
485 Если (USceneComponent* SceneComponent = Cast<USceneComponent>(SourceMesh.GetComponent(GetOwner())))
488   Записывает в FrameData.Transform значение SceneComponent->GetComponentTransform()
491 Возвращает FrameDataStruct
```

<a id="sym-73110"></a>

## ULiveLinkBroadcastComponent::BroadcastFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastComponent.cpp, строка 494 · function

```
void ULiveLinkBroadcastComponent::BroadcastFrameData() const
```

AST · строки 494–522

```
496 Если (!Role)
498   Завершает вызов без значения
501 Объявляет — FLiveLinkFrameDataStruct FrameDataStruct;
503 Если (Role->IsChildOf<ULiveLinkCharacterRole>())
505   Записывает в FrameDataStruct значение GetCharacterFrameData()
507 Иначе
507   Если (Role->IsChildOf<ULiveLinkAnimationRole>())
509     Записывает в FrameDataStruct значение GetSkeletonFrameData()
511   Иначе
511     Если (Role->IsChildOf<ULiveLinkCameraRole>())
513       Записывает в FrameDataStruct значение GetCameraFrameData()
515     Иначе
515       Если (Role->IsChildOf<ULiveLinkTransformRole>())
517         Записывает в FrameDataStruct значение GetTransformFrameData()
520 Объявляет — ULiveLinkBroadcastSubsystem* BroadcastSubsystem = GEngine->GetEngineSubsystem<ULiveLinkBroadcastSubsystem>();
521 Вызывает BroadcastSubsystem->BroadcastFrameData(SubjectKey, MoveTemp(FrameDataStruct))
```

<a id="sym-73111"></a>

## FLiveLinkBroadcastSource::FLiveLinkBroadcastSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 18 · function

```
FLiveLinkBroadcastSource::FLiveLinkBroadcastSource(const FString & SubjectName)
```

AST · строки 18–21

```
20 Записывает в SourceName значение *FString::Printf(TEXT("%s"), *SubjectName)
```

<a id="sym-73112"></a>

## FLiveLinkBroadcastSource::~FLiveLinkBroadcastSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 23 · prototype

```
FLiveLinkBroadcastSource::~FLiveLinkBroadcastSource()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73113"></a>

## FLiveLinkBroadcastSource::CanBeDisplayedInUI

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 26 · function

```
bool FLiveLinkBroadcastSource::CanBeDisplayedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-73114"></a>

## FLiveLinkBroadcastSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 31 · function

```
bool FLiveLinkBroadcastSource::IsSourceStillValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–34

```
33 Возвращает true
```

<a id="sym-73115"></a>

## FLiveLinkBroadcastSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 36 · function

```
bool FLiveLinkBroadcastSource::RequestSourceShutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-73116"></a>

## FLiveLinkBroadcastSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 41 · function

```
FText FLiveLinkBroadcastSource::GetSourceType() const
```

Возвращает результат FText::FromName с аргументами SourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает FText::FromName(SourceName)
```

<a id="sym-73117"></a>

## FLiveLinkBroadcastSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 46 · function

```
FText FLiveLinkBroadcastSource::GetSourceMachineName() const
```

AST · строки 46–49

```
48 Возвращает FText().FromString(FPlatformProcess::ComputerName())
```

<a id="sym-73118"></a>

## FLiveLinkBroadcastSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 51 · function

```
FText FLiveLinkBroadcastSource::GetSourceStatus() const
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkBroadcastSource", "BroadcastSourceStatus", "Active". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает NSLOCTEXT("LiveLinkBroadcastSource", "BroadcastSourceStatus", "Active")
```

<a id="sym-73119"></a>

## FLiveLinkBroadcastSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 56 · function

```
void FLiveLinkBroadcastSource::ReceiveClient(ILiveLinkClient *,FGuid)
```

AST · строки 56–58

```
57 Пустое тело функции.
```

<a id="sym-73120"></a>

## ULiveLinkBroadcastSubsystem::CreateSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 65 · function

```
FLiveLinkSubjectKey ULiveLinkBroadcastSubsystem::CreateSubject(FName SubjectName,TSubclassOf<ULiveLinkRole> Role)
```

AST · строки 65–96

```
67 Объявляет — FLiveLinkSubjectKey SubjectKey;
69 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
71   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
73   Если (!LiveLinkClient->IsSourceStillValid(VirtualSourceGUID))
75     Объявляет — TSharedRef<FLiveLinkBroadcastSource> NewSource = MakeShared<FLiveLinkBroadcastSource>(TEXT("Live Link Actor Broadcast"));
76     Записывает в VirtualSourceGUID значение LiveLinkClient->AddSource(NewSource)
79   Записывает в SubjectKey значение FLiveLinkSubjectKey{ VirtualSourceGUID, SubjectName }
81   Объявляет — FLiveLinkSubjectPreset Preset;
82   Записывает в Preset.bEnabled значение true
83   Записывает в Preset.Key значение SubjectKey
84   Записывает в Preset.Role значение Role
88   Если (LiveLinkClient->CreateSubject(Preset))
90     Объявляет — ULiveLinkSubjectSettings* Settings = CastChecked<ULiveLinkSubjectSettings>(LiveLinkClient->GetSubjectSettings(SubjectKey));
91     Записывает в Settings->bRebroadcastSubject значение true
95 Возвращает SubjectKey
```

<a id="sym-73121"></a>

## ULiveLinkBroadcastSubsystem::RemoveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 98 · function

```
void ULiveLinkBroadcastSubsystem::RemoveSubject(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 98–105

```
100 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
102   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
103   Вызывает LiveLinkClient->RemoveSubject_AnyThread(SubjectKey)
```

<a id="sym-73122"></a>

## ULiveLinkBroadcastSubsystem::BroadcastStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 107 · function

```
void ULiveLinkBroadcastSubsystem::BroadcastStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData) const
```

AST · строки 107–119

```
109 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
111   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
114   Если (LiveLinkClient->IsSourceStillValid(VirtualSourceGUID))
116     Вызывает LiveLinkClient->PushSubjectStaticData_AnyThread(SubjectKey, Role, MoveTemp(StaticData))
```

<a id="sym-73123"></a>

## ULiveLinkBroadcastSubsystem::BroadcastFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.cpp, строка 121 · function

```
void ULiveLinkBroadcastSubsystem::BroadcastFrameData(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData) const
```

AST · строки 121–132

```
123 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
125   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
127   Если (LiveLinkClient->IsSourceStillValid(VirtualSourceGUID))
129     Вызывает LiveLinkClient->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(FrameData))
```

<a id="sym-73124"></a>

## ULiveLinkBroadcastSubsystem::CreateSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.h, строка 23 · prototype

```
FLiveLinkSubjectKey ULiveLinkBroadcastSubsystem::CreateSubject(FName SubjectName,TSubclassOf<ULiveLinkRole> Role)
```

[Разбор связанной реализации](symbols-0074.md#sym-73120)

Комментарий исходника

```
Create a broadcast subject with a given subject name.
```

<a id="sym-73125"></a>

## ULiveLinkBroadcastSubsystem::RemoveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.h, строка 26 · prototype

```
void ULiveLinkBroadcastSubsystem::RemoveSubject(const FLiveLinkSubjectKey & SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73121)

Комментарий исходника

```
Remove a LiveLink s
```

<a id="sym-73126"></a>

## ULiveLinkBroadcastSubsystem::BroadcastStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.h, строка 29 · prototype

```
void ULiveLinkBroadcastSubsystem::BroadcastStaticData(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73122)

Комментарий исходника

```
Broadcast static data for a subject.
```

<a id="sym-73127"></a>

## ULiveLinkBroadcastSubsystem::BroadcastFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkBroadcastSubsystem.h, строка 32 · prototype

```
void ULiveLinkBroadcastSubsystem::BroadcastFrameData(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73123)

Комментарий исходника

```
Broadcast frame data for a subject.
```

<a id="sym-73128"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 33 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkClient)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-73129"></a>

## DEFINE_LOG_CATEGORY

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogLiveLink)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-73130"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 57 · function

```
FLiveLinkClient::FLiveLinkClient()
```

AST · строки 57–63

```
58 Инициализирует — : FLiveLinkClient(FCoreDelegates::OnSamplingInput)
59 Пустое тело функции.
```

<a id="sym-73131"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 66 · function

```
FLiveLinkClient::FLiveLinkClient(FSimpleMulticastDelegate & InTickingDelegate)
```

AST · строки 66–71

```
67 Инициализирует — : Collection(MakeUnique<FLiveLinkSourceCollection>())
69 Вызывает InTickingDelegate.AddRaw(this, &FLiveLinkClient::Tick, ELiveLinkTickType::Default)
70 Вызывает Initialize()
```

<a id="sym-73132"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 73 · function

```
FLiveLinkClient::FLiveLinkClient(FTSSimpleMulticastDelegate & InTickingDelegate)
```

AST · строки 73–78

```
74 Инициализирует — : Collection(MakeUnique<FLiveLinkSourceCollection>())
76 Вызывает InTickingDelegate.AddRaw(this, &FLiveLinkClient::Tick, ELiveLinkTickType::Default)
77 Вызывает Initialize()
```

<a id="sym-73133"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 80 · function

```
FLiveLinkClient::FLiveLinkClient(FLiveLinkTickDelegate & InTickingDelegate)
```

AST · строки 80–85

```
81 Инициализирует — : Collection(MakeUnique<FLiveLinkSourceCollection>())
83 Вызывает InTickingDelegate.AddRaw(this, &FLiveLinkClient::Tick)
84 Вызывает Initialize()
```

<a id="sym-73134"></a>

## FLiveLinkClient::~FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 87 · function

```
FLiveLinkClient::~FLiveLinkClient()
```

AST · строки 87–91

```
89 Вызывает FCoreDelegates::OnPreExit.RemoveAll(this)
90 Вызывает Shutdown()
```

<a id="sym-73135"></a>

## FLiveLinkClient::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 93 · function

```
void FLiveLinkClient::Tick(ELiveLinkTickType TickType)
```

AST · строки 93–111

```
95 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_Client_Tick)
97 Объявляет — TSet<FLiveLinkSubjectKey> ReceivedSubjects;
99 Вызывает DoPendingWork(ReceivedSubjects)
101 Если (TickType == ELiveLinkTickType::Scheduled || TickType == ELiveLinkTickType::Default)
103   Вызывает CacheValues()
104   Вызывает UpdateSources()
107 Объявляет — TSet<FLiveLinkSubjectKey> UpdatedSubjects = BuildThisTicksSubjectSnapshot(ReceivedSubjects);
108 Вызывает RebroadcastSubjects(UpdatedSubjects)
110 Вызывает OnLiveLinkTickedDelegate.Broadcast()
```

<a id="sym-73136"></a>

## FLiveLinkClient::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 113 · function

```
void FLiveLinkClient::Initialize()
```

AST · строки 113–126

```
115 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkClient)
117 Вызывает OnLiveLinkSubjectRemoved().AddRaw(this, &FLiveLinkClient::OnSubjectRemovedCallback)
118 Вызывает FCoreDelegates::OnPreExit.AddRaw(this, &FLiveLinkClient::Shutdown)
121 Записывает в RebroadcastLiveLinkProviderName значение TEXT("LiveLink Rebroadcast")
123 Записывает в bPreProcessRebroadcastFrames значение GetDefault<ULiveLinkSettings>()->bPreProcessRebroadcastFrames
124 Записывает в bTranslateRebroadcastFrames значение GetDefault<ULiveLinkSettings>()->bTranslateRebroadcastFrames
125 Записывает в bEnableParentSubjects значение GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bEnableParentSubjects"), false, GEngineIni)
```

<a id="sym-73137"></a>

## FLiveLinkClient::DoPendingWork

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 128 · function

```
void FLiveLinkClient::DoPendingWork(TSet<FLiveLinkSubjectKey> & OutUpdatedSubjects)
```

AST · строки 128–156

```
130 Вызывает check(Collection)
135 Вызывает Collection->RemovePendingKill()
137 Объявляет — FScopeLock PendingFramesLock(&PendingFramesCriticalSection);
141 Перебор — for (FPendingSubjectStatic& SubjectStatic : SubjectStaticToPush)
143   Вызывает OutUpdatedSubjects.Add(SubjectStatic.SubjectKey)
144   Вызывает PushSubjectStaticData_Internal(MoveTemp(SubjectStatic))
146 Вызывает SubjectStaticToPush.Reset()
149 Перебор — for (FPendingSubjectFrame& SubjectFrame : SubjectFrameToPush)
151   Вызывает OutUpdatedSubjects.Add(SubjectFrame.SubjectKey)
152   Вызывает PushSubjectFrameData_Internal(MoveTemp(SubjectFrame))
154 Вызывает SubjectFrameToPush.Reset()
```

<a id="sym-73138"></a>

## FLiveLinkClient::UpdateSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 158 · function

```
void FLiveLinkClient::UpdateSources()
```

AST · строки 158–164

```
160 Вызывает Collection->ForEachSource([](const FLiveLinkCollectionSourceItem& SourceItem) { SourceItem.Source->Update(); })
```

<a id="sym-73139"></a>

## FLiveLinkClient::UpdateSources::__anone955e6b70102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 161 · function

```
FLiveLinkClient::UpdateSources::__anone955e6b70102(const FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Вызывает SourceItem.Source->Update()
```

<a id="sym-73140"></a>

## FLiveLinkClient::HandleSubjectRebroadcast

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 166 · function

```
bool FLiveLinkClient::HandleSubjectRebroadcast(ILiveLinkSubject * InSubject,FLiveLinkSubjectFrameData && SubjectFrameData)
```

AST · строки 166–214

```
169 Если (InSubject->IsRebroadcasted())
171   Если (InSubject->GetStaticData().IsValid() && SubjectFrameData.FrameData.IsValid())
174     Если (!RebroadcastLiveLinkProvider.IsValid())
176       Записывает в RebroadcastLiveLinkProvider значение GetRebroadcastLiveLinkProvider()
179     Если (RebroadcastLiveLinkProvider.IsValid())
181       Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = InSubject->GetRole();
183       Объявляет — const FName RebroadcastName = GetRebroadcastName(InSubject->GetSubjectKey());
185       Объявляет — const FText OriginalSourceType = GetSourceType(InSubject->GetSubjectKey().Source);
187       Объявляет — TMap<FName, FString> ExtraAnnotations;
188       Вызывает ExtraAnnotations.Add(FLiveLinkMessageAnnotation::OriginalSourceAnnotation, OriginalSourceType.ToString())
190       Если (!InSubject->HasStaticDataBeenRebroadcasted())
192         Вызывает RebroadcastLiveLinkProvider->UpdateSubjectStaticData(RebroadcastName, SubjectRole, MoveTemp(SubjectFrameData.StaticData), ExtraAnnotations)
193         Вызывает InSubject->SetStaticDataAsRebroadcasted(true)
194         Вызывает RebroadcastedSubjects.Add(InSubject->GetSubjectKey())
197       Вызывает RebroadcastLiveLinkProvider->UpdateSubjectFrameData(RebroadcastName, MoveTemp(SubjectFrameData.FrameData), ExtraAnnotations)
199       Возвращает true
201     Иначе
203       Вызывает UE_LOGF(LogLiveLink, Warning, "Rebroadcaster doesn't exist, but was requested and failed")
207 Иначе
207   Если (InSubject->HasStaticDataBeenRebroadcasted())
209     Вызывает RemoveRebroadcastedSubject(InSubject->GetSubjectKey())
210     Вызывает InSubject->SetStaticDataAsRebroadcasted(false)
213 Возвращает false
```

<a id="sym-73141"></a>

## FLiveLinkClient::BuildThisTicksSubjectSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 216 · function

```
TSet<FLiveLinkSubjectKey> FLiveLinkClient::BuildThisTicksSubjectSnapshot(const TSet<FLiveLinkSubjectKey> & ReceivedSubjects)
```

AST · строки 216–304

```
218 Вызывает EnabledSubjects.Reset()
220 Объявляет — TSet<FGuid> TaggedSources;
221 Объявляет — TSet<FLiveLinkSubjectKey> UpdatedSubjects;
224 Вызывает ForEachLiveSubject([this, &TaggedSources, &UpdatedSubjects](FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.bEnabled) { ULiveLinkSourceSettings* SourceSettings = SourceItem.Setting.Get(); ULiveLinkSubjectSettings* SubjectSettings = SubjectItem.GetLinkSettings(); LiveSubject->CacheSettings(SourceSettings, SubjectSettings); LiveSubject->Update(); UpdatedSubjects.Add(SubjectItem.Key); EnabledSubjects.Add(SubjectItem.Key.SubjectName, SubjectItem.Key); // Update Source FrameRate from first enabled subject with valid data. if (LiveSubject->HasValidFrameSnapshot() && SubjectSettings->FrameRate.IsValid() && !TaggedSources.Contains(SubjectItem.Key.Source)) { SourceSettings->BufferSettings.DetectedFrameRate = SubjectSettings->FrameRate; TaggedSources.Add(SubjectItem.Key.Source); } } else { if (!LiveSubject->IsPaused()) { LiveSubject->ClearFrames(); } } })
253 Вызывает ForEachVirtualSubject([this, &ReceivedSubjects, &UpdatedSubjects](ULiveLinkVirtualSubject* VSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.bEnabled) { const bool bSubjectIsSynchronized = SourceItem.Setting->ParentSubject != FLiveLinkSubjectName() || VSubject->SyncSubject != FLiveLinkSubjectName(); bool bSubjectNeedsUpdate = false; if (bSubjectIsSynchronized) { if (SubjectItem.bEnabled && !VSubject->IsPaused()) { for (const FLiveLinkSubjectKey& ReceivedSubject : ReceivedSubjects) { // We can either synchronize at the source or subject level to another subject. if (SourceItem.Setting->ParentSubject == ReceivedSubject.SubjectName || VSubject->SyncSubject == ReceivedSubject.SubjectName) { bSubjectNeedsUpdate = true; break; } } } } else { bSubjectNeedsUpdate = true; } if (bSubjectNeedsUpdate) { VSubject->Update(); UpdatedSubjects.Add(SubjectItem.Key); // If we want the LiveLinkTimecodeProvider to pick up on the timecode from the Virtual Subject, then we // need to broadcast this delegate as if it were any other subject that received data. if (VSubject->HasValidFrameSnapshot()) { BroadcastFrameDataUpdate(VSubject->GetSubjectKey(), VSubject->GetFrameData()); } } EnabledSubjects.Add(SubjectItem.Key.SubjectName, SubjectItem.Key); } else { VSubject->ClearFrames(); } })
303 Возвращает UpdatedSubjects
```

<a id="sym-73142"></a>

## FLiveLinkClient::BuildThisTicksSubjectSnapshot::__anone955e6b70202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 225 · function

```
FLiveLinkClient::BuildThisTicksSubjectSnapshot::__anone955e6b70202(FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 225–250

```
224 Захват лямбды — [this, &TaggedSources, &UpdatedSubjects]
226 Если (SubjectItem.bEnabled)
228   Объявляет — ULiveLinkSourceSettings* SourceSettings = SourceItem.Setting.Get();
229   Объявляет — ULiveLinkSubjectSettings* SubjectSettings = SubjectItem.GetLinkSettings();
231   Вызывает LiveSubject->CacheSettings(SourceSettings, SubjectSettings)
232   Вызывает LiveSubject->Update()
233   Вызывает UpdatedSubjects.Add(SubjectItem.Key)
234   Вызывает EnabledSubjects.Add(SubjectItem.Key.SubjectName, SubjectItem.Key)
237   Если (LiveSubject->HasValidFrameSnapshot() && SubjectSettings->FrameRate.IsValid() && !TaggedSources.Contains(SubjectItem.Key.Source))
239     Записывает в SourceSettings->BufferSettings.DetectedFrameRate значение SubjectSettings->FrameRate
240     Вызывает TaggedSources.Add(SubjectItem.Key.Source)
243 Иначе
245   Если (!LiveSubject->IsPaused())
247     Вызывает LiveSubject->ClearFrames()
```

<a id="sym-73143"></a>

## FLiveLinkClient::BuildThisTicksSubjectSnapshot::__anone955e6b70302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 254 · function

```
FLiveLinkClient::BuildThisTicksSubjectSnapshot::__anone955e6b70302(ULiveLinkVirtualSubject* VSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 254–301

```
253 Захват лямбды — [this, &ReceivedSubjects, &UpdatedSubjects]
255 Если (SubjectItem.bEnabled)
257   Объявляет — const bool bSubjectIsSynchronized = SourceItem.Setting->ParentSubject != FLiveLinkSubjectName() || VSubject->SyncSubject != FLiveLinkSubjectName();
259   Объявляет — bool bSubjectNeedsUpdate = false;
261   Если (bSubjectIsSynchronized)
263     Если (SubjectItem.bEnabled && !VSubject->IsPaused())
265       Перебор — for (const FLiveLinkSubjectKey& ReceivedSubject : ReceivedSubjects)
268         Если (SourceItem.Setting->ParentSubject == ReceivedSubject.SubjectName || VSubject->SyncSubject == ReceivedSubject.SubjectName)
271           Записывает в bSubjectNeedsUpdate значение true
272           Выходит из ближайшего цикла или switch — break;
277   Иначе
279     Записывает в bSubjectNeedsUpdate значение true
282   Если (bSubjectNeedsUpdate)
284     Вызывает VSubject->Update()
285     Вызывает UpdatedSubjects.Add(SubjectItem.Key)
289     Если (VSubject->HasValidFrameSnapshot())
291       Вызывает BroadcastFrameDataUpdate(VSubject->GetSubjectKey(), VSubject->GetFrameData())
295   Вызывает EnabledSubjects.Add(SubjectItem.Key.SubjectName, SubjectItem.Key)
297 Иначе
299   Вызывает VSubject->ClearFrames()
```

<a id="sym-73144"></a>

## FLiveLinkClient::RebroadcastSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 306 · function

```
void FLiveLinkClient::RebroadcastSubjects(const TSet<FLiveLinkSubjectKey> & UpdatedSubjects)
```

AST · строки 306–355

```
309 Вызывает ForEachLiveSubject([this](FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.bEnabled && LiveSubject->IsPaused()) { HandleSubjectRebroadcast(LiveSubject, LiveSubject->GetFrameSnapshot().FrameData); } })
318 Вызывает ForEachLiveSubject([this, UpdatedSubjects](FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SourceItem.Setting->bTransmitEvaluatedData) { // Evaluated path acts like a VSubject with a single dependant as far as rebroadcast goes. // So make sure to only rebroadcast it when we received an update for it. if (SubjectItem.bEnabled && !LiveSubject->IsPaused() && UpdatedSubjects.Contains(SubjectItem.Key)) { FLiveLinkFrameIdentifier SnapshotFrameId = LiveSubject->GetSnapshotFrameId(); if (LiveSubject->GetSnapshotFrameId() != LiveSubject->GetLastRebroadcastedFrameId() || SnapshotFrameId == -1) { FLiveLinkSubjectFrameData FrameData; // todo: Evaluate at time if (LiveSubject->EvaluateFrame(LiveSubject->GetRole(), FrameData)) { if (HandleSubjectRebroadcast(SubjectItem.GetLiveSubject(), MoveTemp(FrameData))) { LiveSubject->SetLastRebroadcastedFrameId(SnapshotFrameId); } } } } } })
348 Вызывает ForEachVirtualSubject([this, UpdatedSubjects](ULiveLinkVirtualSubject* VSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (UpdatedSubjects.Contains(SubjectItem.Key)) { HandleSubjectRebroadcast(VSubject, VSubject->GetFrameData()); } })
```

<a id="sym-73145"></a>

## FLiveLinkClient::RebroadcastSubjects::__anone955e6b70402

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 310 · function

```
FLiveLinkClient::RebroadcastSubjects::__anone955e6b70402(FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 310–315

```
309 Захват лямбды — [this]
311 Если (SubjectItem.bEnabled && LiveSubject->IsPaused())
313   Вызывает HandleSubjectRebroadcast(LiveSubject, LiveSubject->GetFrameSnapshot().FrameData)
```

<a id="sym-73146"></a>

## FLiveLinkClient::RebroadcastSubjects::__anone955e6b70502

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 319 · function

```
FLiveLinkClient::RebroadcastSubjects::__anone955e6b70502(FLiveLinkSubject* LiveSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 319–345

```
318 Захват лямбды — [this, UpdatedSubjects]
320 Если (SourceItem.Setting->bTransmitEvaluatedData)
324   Если (SubjectItem.bEnabled && !LiveSubject->IsPaused() && UpdatedSubjects.Contains(SubjectItem.Key))
328     Объявляет — FLiveLinkFrameIdentifier SnapshotFrameId = LiveSubject->GetSnapshotFrameId();
330     Если (LiveSubject->GetSnapshotFrameId() != LiveSubject->GetLastRebroadcastedFrameId() || SnapshotFrameId == -1)
332       Объявляет — FLiveLinkSubjectFrameData FrameData;
335       Если (LiveSubject->EvaluateFrame(LiveSubject->GetRole(), FrameData))
337         Если (HandleSubjectRebroadcast(SubjectItem.GetLiveSubject(), MoveTemp(FrameData)))
339           Вызывает LiveSubject->SetLastRebroadcastedFrameId(SnapshotFrameId)
```

<a id="sym-73147"></a>

## FLiveLinkClient::RebroadcastSubjects::__anone955e6b70602

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 349 · function

```
FLiveLinkClient::RebroadcastSubjects::__anone955e6b70602(ULiveLinkVirtualSubject* VSubject, FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 349–354

```
348 Захват лямбды — [this, UpdatedSubjects]
350 Если (UpdatedSubjects.Contains(SubjectItem.Key))
352   Вызывает HandleSubjectRebroadcast(VSubject, VSubject->GetFrameData())
```

<a id="sym-73148"></a>

## FLiveLinkClient::CacheValues

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 357 · function

```
void FLiveLinkClient::CacheValues()
```

AST с фрагментами · строки 357–370

```
359 Ветка препроцессора — #if WITH_EDITOR
361   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppTime Time = FAppTime::Get_UnsafeNoCheck();
363   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS if (Time.CurrentFrameTime.IsSet())
367   Записывает в CachedEngineFrameTime значение Time.CurrentFrameTime
```

<a id="sym-73149"></a>

## FLiveLinkClient::SetLastSavedPreset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 372 · function

```
void FLiveLinkClient::SetLastSavedPreset(ULiveLinkPreset * InPreset)
```

Выполняет присваивание LastSavedPreset из InPreset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–375

```
374 Записывает в LastSavedPreset значение InPreset
```

<a id="sym-73150"></a>

## FLiveLinkClient::GetLastSavedPreset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 377 · function

```
ULiveLinkPreset * FLiveLinkClient::GetLastSavedPreset() const
```

Возвращает результат LastSavedPreset.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает LastSavedPreset.Get()
```

<a id="sym-73151"></a>

## FLiveLinkClient::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 382 · function

```
void FLiveLinkClient::Shutdown()
```

AST · строки 382–414

```
384 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkClient)
386 Вызывает FCoreDelegates::OnSamplingInput.RemoveAll(this)
389 Если (RebroadcastLiveLinkProvider.IsValid())
391   Вызывает RebroadcastLiveLinkProvider.Reset()
394 Если (Collection)
396   Вызывает OnLiveLinkSubjectRemoved().RemoveAll(this)
398   Объявляет — double Timeout = 2.0;
399   Вызывает GConfig->GetDouble(TEXT("LiveLink"), TEXT("ClientShutdownTimeout"), Timeout, GGameIni)
401   Объявляет — const double StartShutdownSeconds = FPlatformTime::Seconds();
402   Объявляет — bool bContinue = true;
403   Цикл с условием — while(bContinue)
405     Записывает в bContinue значение !Collection->RequestShutdown()
407     Если (FPlatformTime::Seconds() - StartShutdownSeconds > Timeout)
409       Записывает в bContinue значение false
410       Вызывает UE_LOGF(LogLiveLink, Warning, "Force shutdown LiveLink after %f seconds. One or more sources refused to shutdown.", Timeout)
```

<a id="sym-73152"></a>

## FLiveLinkClient::HandleSubjectRebroadcast

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 416 · function

```
bool FLiveLinkClient::HandleSubjectRebroadcast(ILiveLinkSubject * InSubject,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 416–494

```
418 Вызывает check(InSubject)
421 Если (InSubject->IsRebroadcasted())
423   Если (InSubject->GetStaticData().IsValid() && InFrameData.IsValid())
426     Если (!RebroadcastLiveLinkProvider.IsValid())
428       Записывает в RebroadcastLiveLinkProvider значение GetRebroadcastLiveLinkProvider()
431     Если (RebroadcastLiveLinkProvider.IsValid())
434       Объявляет — FLiveLinkFrameDataStruct FrameDataCopy;
435       Вызывает FrameDataCopy.InitializeWith(InFrameData)
437       Объявляет — FLiveLinkStaticDataStruct StaticDataCopy;
438       Вызывает StaticDataCopy.InitializeWith(InSubject->GetStaticData())
440       Если (bPreProcessRebroadcastFrames)
442         Вызывает InSubject->PreprocessFrame(StaticDataCopy, FrameDataCopy)
445       Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = InSubject->GetRole();
447       Если (bTranslateRebroadcastFrames)
449         Объявляет — TArray<ULiveLinkFrameTranslator::FWorkerSharedPtr> Translators = InSubject->GetFrameTranslators();
450         Если (Translators.Num() && Translators[0].IsValid())
452           Объявляет — FLiveLinkSubjectFrameData TranslatedFrameData;
453           Если (Translators[0]->Translate(InSubject->GetStaticData(), FrameDataCopy, TranslatedFrameData))
455             Записывает в SubjectRole значение Translators[0]->GetToRole()
456             Записывает в StaticDataCopy значение MoveTemp(TranslatedFrameData.StaticData)
457             Записывает в FrameDataCopy значение MoveTemp(TranslatedFrameData.FrameData)
462       Объявляет — const FName RebroadcastName = GetRebroadcastName(InSubject->GetSubjectKey());
464       Объявляет — const FText OriginalSourceType = GetSourceType(InSubject->GetSubjectKey().Source);
466       Объявляет — TMap<FName, FString> ExtraAnnotations;
467       Вызывает ExtraAnnotations.Add(FLiveLinkMessageAnnotation::OriginalSourceAnnotation, OriginalSourceType.ToString())
469       Если (!InSubject->HasStaticDataBeenRebroadcasted())
471         Вызывает RebroadcastLiveLinkProvider->UpdateSubjectStaticData(RebroadcastName, SubjectRole, MoveTemp(StaticDataCopy), ExtraAnnotations)
472         Вызывает InSubject->SetStaticDataAsRebroadcasted(true)
473         Вызывает RebroadcastedSubjects.Add(InSubject->GetSubjectKey())
476       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FLiveLinkClient::HandleSubjectRebroadcast %s"), *InSubject->GetSubjectKey().SubjectName.Name.ToString()))
477       Вызывает RebroadcastLiveLinkProvider->UpdateSubjectFrameData(RebroadcastName, MoveTemp(FrameDataCopy), ExtraAnnotations)
479       Возвращает true
481     Иначе
483       Вызывает UE_LOGF(LogLiveLink, Warning, "Rebroadcaster doesn't exist, but was requested and failed")
487 Иначе
487   Если (InSubject->HasStaticDataBeenRebroadcasted())
489     Вызывает RemoveRebroadcastedSubject(InSubject->GetSubjectKey())
490     Вызывает InSubject->SetStaticDataAsRebroadcasted(false)
493 Возвращает false
```

<a id="sym-73153"></a>

## FLiveLinkClient::OnSubjectRemovedCallback

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 496 · function

```
void FLiveLinkClient::OnSubjectRemovedCallback(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 496–504

```
498 Вызывает RemoveRebroadcastedSubject(InSubjectKey)
501 Объявляет — FScopeLock Lock(&SubjectFrameCountersLock);
502 Вызывает SubjectFrameCounters.Remove(InSubjectKey)
```

<a id="sym-73154"></a>

## FLiveLinkClient::RemoveRebroadcastedSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 506 · function

```
void FLiveLinkClient::RemoveRebroadcastedSubject(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 506–523

```
508 Если (RebroadcastLiveLinkProvider.IsValid())
510   Объявляет — const FName SubjectName = GetRebroadcastName(InSubjectKey);
512   Если (RebroadcastedSubjects.Contains(InSubjectKey))
514     Вызывает RebroadcastLiveLinkProvider->RemoveSubject(SubjectName)
515     Вызывает RebroadcastedSubjects.Remove(InSubjectKey)
517     Если (RebroadcastedSubjects.Num() <= 0)
519       Вызывает RebroadcastLiveLinkProvider.Reset()
```

<a id="sym-73155"></a>

## FLiveLinkClient::ForEachLiveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 525 · function

```
void FLiveLinkClient::ForEachLiveSubject(TFunctionRef<void (FLiveLinkSubject *,FLiveLinkCollectionSourceItem &,FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

AST · строки 525–536

```
527 Вызывает check(Collection)
529 Вызывает Collection->ForEachSubject([VisitorFunc](FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.GetLiveSubject()) { VisitorFunc(SubjectItem.GetLiveSubject(), SourceItem, SubjectItem); } })
```

<a id="sym-73156"></a>

## FLiveLinkClient::ForEachLiveSubject::__anone955e6b70702

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 530 · function

```
FLiveLinkClient::ForEachLiveSubject::__anone955e6b70702(FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 530–535

```
529 Захват лямбды — [VisitorFunc]
531 Если (SubjectItem.GetLiveSubject())
533   Вызывает VisitorFunc(SubjectItem.GetLiveSubject(), SourceItem, SubjectItem)
```

<a id="sym-73157"></a>

## FLiveLinkClient::ForEachVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 538 · function

```
void FLiveLinkClient::ForEachVirtualSubject(TFunctionRef<void (ULiveLinkVirtualSubject *,FLiveLinkCollectionSourceItem &,FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

AST · строки 538–549

```
540 Вызывает check(Collection)
542 Вызывает Collection->ForEachSubject([VisitorFunc](FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.GetVirtualSubject()) { VisitorFunc(SubjectItem.GetVirtualSubject(), SourceItem, SubjectItem); } })
```

<a id="sym-73158"></a>

## FLiveLinkClient::ForEachVirtualSubject::__anone955e6b70802

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 543 · function

```
FLiveLinkClient::ForEachVirtualSubject::__anone955e6b70802(FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 543–548

```
542 Захват лямбды — [VisitorFunc]
544 Если (SubjectItem.GetVirtualSubject())
546   Вызывает VisitorFunc(SubjectItem.GetVirtualSubject(), SourceItem, SubjectItem)
```

<a id="sym-73159"></a>

## FLiveLinkClient::GetSubjectState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 551 · function

```
ELiveLinkSubjectState FLiveLinkClient::GetSubjectState(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 551–602

```
553 Объявляет — const FLiveLinkSubjectKey* SubjectKey = EnabledSubjects.Find(InSubjectName);
555 Если (!SubjectKey)
557   Возвращает ELiveLinkSubjectState::InvalidOrDisabled
560 Объявляет — const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(*SubjectKey);
562 Если (!SubjectItem)
564   Возвращает ELiveLinkSubjectState::InvalidOrDisabled
567 Объявляет — const FLiveLinkSubject* LiveSubject = SubjectItem->GetLiveSubject();
569 Если (!LiveSubject)
571   Если (ULiveLinkVirtualSubject* VirtualSubject = SubjectItem->GetVirtualSubject())
573     Если (!SubjectItem->bEnabled)
575       Возвращает ELiveLinkSubjectState::InvalidOrDisabled
577     Иначе
579       Возвращает VirtualSubject->GetState()
582   Иначе
584     Возвращает ELiveLinkSubjectState::InvalidOrDisabled
588 Если (LiveSubject->IsPaused())
590   Возвращает ELiveLinkSubjectState::Paused
593 Выбор ветви — switch (const ETimedDataInputState InputState = LiveSubject->GetState())
595   Ветка ETimedDataInputState::Connected
595     Возвращает ELiveLinkSubjectState::Connected
596   Ветка ETimedDataInputState::Unresponsive
596     Возвращает ELiveLinkSubjectState::Unresponsive
597   Ветка ETimedDataInputState::Disconnected
597     Возвращает ELiveLinkSubjectState::Disconnected
598   Ветка default
599     Вызывает ensureMsgf(false, TEXT("Unhandled ETimedDataInputState::%d"), EnumToUnderlyingType(InputState))
600     Возвращает ELiveLinkSubjectState::Unknown
```

<a id="sym-73160"></a>

## FLiveLinkClient::AddSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 604 · function

```
FGuid FLiveLinkClient::AddSource(TSharedPtr<ILiveLinkSource> InSource)
```

AST · строки 604–636

```
606 Вызывает check(Collection)
608 Объявляет — FGuid Guid;
609 Если (FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InSource))
611   Записывает в SourceItem->bPendingKill значение false
612   Записывает в Guid значение SourceItem->Guid
614 Иначе
616   Объявляет — ULiveLinkSourceSettings* Settings = nullptr;
617   Записывает в Guid значение FGuid::NewGuid()
619   Объявляет — FLiveLinkCollectionSourceItem Data;
620   Записывает в Data.Guid значение Guid
621   Записывает в Data.Source значение InSource
622   Записывает в Data.TimedData значение MakeShared<FLiveLinkTimedDataInput>(this, Guid)
624   Объявляет — UClass* SourceSettingsClass = InSource->GetSettingsClass().Get();
625   Объявляет — UClass* SettingsClass = SourceSettingsClass ? SourceSettingsClass : ULiveLinkSourceSettings::StaticClass();
626   Записывает в Data.Setting значение TStrongObjectPtr(NewObject<ULiveLinkSourceSettings>(GetTransientPackage(), SettingsClass))
627   Записывает в Settings значение Data.Setting.Get()
629   Вызывает Collection->AddSource(MoveTemp(Data))
631   Вызывает InSource->ReceiveClient(this, Guid)
632   Вызывает InSource->InitializeSettings(Settings)
635 Возвращает Guid
```

<a id="sym-73161"></a>

## FLiveLinkClient::AddVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 638 · function

```
FGuid FLiveLinkClient::AddVirtualSubjectSource(FName SourceName)
```

AST · строки 638–669

```
640 Вызывает check(Collection)
642 Объявляет — FGuid Guid;
644 Если (Collection->FindVirtualSource(SourceName) == nullptr)
646   Объявляет — TSharedPtr<FLiveLinkVirtualSubjectSource> Source = MakeShared<FLiveLinkVirtualSubjectSource>();
647   Записывает в Guid значение FGuid::NewGuid()
649   Объявляет — FLiveLinkCollectionSourceItem Data;
650   Записывает в Data.Guid значение Guid
651   Записывает в Data.Source значение Source
653   Объявляет — ULiveLinkVirtualSubjectSourceSettings* NewSettings = NewObject<ULiveLinkVirtualSubjectSourceSettings>(GetTransientPackage(), ULiveLinkVirtualSubjectSourceSettings::StaticClass());
654   Записывает в NewSettings->SourceName значение SourceName
655   Записывает в Data.Setting значение TStrongObjectPtr(NewSettings)
656   Записывает в Data.bIsVirtualSource значение true
657   Записывает в Data.TimedData значение MakeShared<FLiveLinkTimedDataInput>(this, Guid)
658   Вызывает Collection->AddSource(MoveTemp(Data))
660   Вызывает Source->ReceiveClient(this, Guid)
661   Вызывает Source->InitializeSettings(NewSettings)
663 Иначе
665   Вызывает FLiveLinkLog::Warning(TEXT("The virtual subject Source '%s' could not be created. It already exists."), *SourceName.ToString())
668 Возвращает Guid
```

<a id="sym-73162"></a>

## FLiveLinkClient::CreateSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 671 · function

```
bool FLiveLinkClient::CreateSource(const FLiveLinkSourcePreset & InSourcePreset)
```

AST · строки 671–750

```
673 Вызывает check(Collection)
675 Если (InSourcePreset.Settings == nullptr)
677   Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: The settings are not defined."))
678   Возвращает false
681 Если (InSourcePreset.Guid == FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
683   Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: Can't create default virtual subject source. It will be created automatically."))
684   Возвращает false
687 Если (!InSourcePreset.Guid.IsValid())
689   Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: The guid is invalid."))
690   Возвращает false
693 Если (Collection->FindSource(InSourcePreset.Guid) != nullptr)
695   Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: The guid already exist."))
696   Возвращает false
699 Объявляет — ULiveLinkSourceSettings* Setting = nullptr;
700 Объявляет — TSharedPtr<ILiveLinkSource> Source;
701 Объявляет — FLiveLinkCollectionSourceItem Data;
702 Записывает в Data.Guid значение InSourcePreset.Guid
705 Если (InSourcePreset.Settings->GetClass() == ULiveLinkVirtualSubjectSourceSettings::StaticClass())
707   Записывает в Source значение MakeShared<FLiveLinkVirtualSubjectSource>()
708   Записывает в Data.bIsVirtualSource значение true
710 Иначе
712   Если (InSourcePreset.Settings->Factory.Get() == nullptr || InSourcePreset.Settings->Factory.Get() == ULiveLinkSourceFactory::StaticClass())
714     Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: The factory is not defined."))
715     Возвращает false
718   Записывает в Source значение InSourcePreset.Settings->Factory.Get()->GetDefaultObject<ULiveLinkSourceFactory>()->CreateSource(InSourcePreset)
719   Если (!Source.IsValid())
721     Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: The source couldn't be created by the factory."))
722     Возвращает false
725   Записывает в Data.TimedData значение MakeShared<FLiveLinkTimedDataInput>(this, InSourcePreset.Guid)
728 Записывает в Data.Source значение Source
731 Объявляет — UClass* SourceSettingsClass = Source->GetSettingsClass().Get();
732 Если (SourceSettingsClass && SourceSettingsClass != InSourcePreset.Settings->GetClass())
734   Вызывает FLiveLinkLog::Info(TEXT("Creating Source '%s' from Preset: Settings class '%s' is not what is expected ('%s'). Updating to new class."), *InSourcePreset.SourceType.ToString(), *InSourcePreset.Settings->GetClass()->GetName(), *SourceSettingsClass->GetName())
735   Записывает в Setting значение NewObject<ULiveLinkSourceSettings>(GetTransientPackage(), SourceSettingsClass)
736   Вызывает UEngine::CopyPropertiesForUnrelatedObjects(InSourcePreset.Settings, Setting)
737   Записывает в Data.Setting значение TStrongObjectPtr(Setting)
739 Иначе
741   Записывает в Data.Setting значение TStrongObjectPtr(DuplicateObject<ULiveLinkSourceSettings>(InSourcePreset.Settings, GetTransientPackage()))
742   Записывает в Setting значение Data.Setting.Get()
745 Вызывает Collection->AddSource(MoveTemp(Data))
746 Вызывает Source->ReceiveClient(this, InSourcePreset.Guid)
747 Вызывает Source->InitializeSettings(Setting)
749 Возвращает true
```

<a id="sym-73163"></a>

## FLiveLinkClient::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 752 · function

```
void FLiveLinkClient::RemoveSource(TSharedPtr<ILiveLinkSource> InSource)
```

AST · строки 752–759

```
754 Вызывает check(Collection)
755 Если (FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InSource))
757   Записывает в SourceItem->bPendingKill значение true
```

<a id="sym-73164"></a>

## FLiveLinkClient::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 761 · function

```
void FLiveLinkClient::RemoveSource(FGuid InEntryGuid)
```

AST · строки 761–768

```
763 Вызывает check(Collection)
764 Если (FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
766   Записывает в SourceItem->bPendingKill значение true
```

<a id="sym-73165"></a>

## FLiveLinkClient::RemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 770 · function

```
void FLiveLinkClient::RemoveAllSources()
```

AST · строки 770–784

```
772 Вызывает CachedPresetSubjectSettings.Reset()
774 Вызывает check(Collection)
776 Вызывает Collection->ForEachSource([](FLiveLinkCollectionSourceItem& SourceItem) { // Don't remove virtual subject sources, or restoring Virtual Subjects will fail because their source doesn't exist anymore. if (!SourceItem.bIsVirtualSource) { SourceItem.bPendingKill = true; } })
```

<a id="sym-73166"></a>

## FLiveLinkClient::RemoveAllSources::__anone955e6b70902

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 777 · function

```
FLiveLinkClient::RemoveAllSources::__anone955e6b70902(FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 777–783

```
776 Захват лямбды — []
779 Если (!SourceItem.bIsVirtualSource)
781   Записывает в SourceItem.bPendingKill значение true
```

<a id="sym-73167"></a>

## FLiveLinkClient::RemoveAllSourcesWithTimeout

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 786 · function

```
bool FLiveLinkClient::RemoveAllSourcesWithTimeout(float InTimeout)
```

AST · строки 786–818

```
788 Вызывает RemoveAllSources()
790 Объявляет — const double MaxTime = FPlatformTime::Seconds() + InTimeout;
792 Объявляет — auto GetNumNonDefaultSources = [this]() { int32 NumNonDefaultSources = 0; Collection->ForEachSource([&NumNonDefaultSources] (const FLiveLinkCollectionSourceItem& SourceItem) { if (SourceItem.Guid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid) { NumNonDefaultSources++; } }); return NumNonDefaultSources; };
806 Цикл с условием — while (GetNumNonDefaultSources() > 0)
808   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
809   Если (CurrentTime >= MaxTime)
811     Возвращает false
814   Вызывает FPlatformProcess::Sleep(0.002f)
817 Возвращает true
```

<a id="sym-73168"></a>

## FLiveLinkClient::RemoveAllSourcesWithTimeout::__anone955e6b70a02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 793 · function

```
FLiveLinkClient::RemoveAllSourcesWithTimeout::__anone955e6b70a02()
```

Лямбда AST · строки 793–804

```
792 Захват лямбды — [this]
794 Объявляет — int32 NumNonDefaultSources = 0;
795 Вызывает Collection->ForEachSource([&NumNonDefaultSources] (const FLiveLinkCollectionSourceItem& SourceItem) { if (SourceItem.Guid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid) { NumNonDefaultSources++; } })
803 Возвращает NumNonDefaultSources
```

<a id="sym-73169"></a>

## FLiveLinkClient::RemoveAllSourcesWithTimeout::__anone955e6b70a02::__anone955e6b70b02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 796 · function

```
FLiveLinkClient::RemoveAllSourcesWithTimeout::__anone955e6b70a02::__anone955e6b70b02(const FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 796–801

```
795 Захват лямбды — [&NumNonDefaultSources]
797 Если (SourceItem.Guid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
799   Операция — NumNonDefaultSources++
```

<a id="sym-73170"></a>

## FLiveLinkClient::HasSourceBeenAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 820 · function

```
bool FLiveLinkClient::HasSourceBeenAdded(TSharedPtr<ILiveLinkSource> InSource) const
```

AST · строки 820–828

```
822 Вызывает check(Collection)
823 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InSource))
825   Возвращает !SourceItem->bPendingKill
827 Возвращает false
```

<a id="sym-73171"></a>

## FLiveLinkClient::GetSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 830 · function

```
TArray<FGuid> FLiveLinkClient::GetSources(bool bEvenIfPendingKill) const
```

AST · строки 830–844

```
832 Вызывает check(Collection)
834 Объявляет — TArray<FGuid> Result;
835 Вызывает Collection->ForEachSource([&Result, bEvenIfPendingKill](const FLiveLinkCollectionSourceItem& SourceItem) { if ((!SourceItem.bPendingKill || bEvenIfPendingKill) && !SourceItem.IsVirtualSource()) { Result.Add(SourceItem.Guid); } })
843 Возвращает Result
```

<a id="sym-73172"></a>

## FLiveLinkClient::GetSources::__anone955e6b70c02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 836 · function

```
FLiveLinkClient::GetSources::__anone955e6b70c02(const FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 836–841

```
835 Захват лямбды — [&Result, bEvenIfPendingKill]
837 Если ((!SourceItem.bPendingKill || bEvenIfPendingKill) && !SourceItem.IsVirtualSource())
839   Вызывает Result.Add(SourceItem.Guid)
```

<a id="sym-73173"></a>

## FLiveLinkClient::GetVirtualSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 846 · function

```
TArray<FGuid> FLiveLinkClient::GetVirtualSources(bool bEvenIfPendingKill) const
```

AST · строки 846–861

```
848 Вызывает check(Collection)
850 Объявляет — TArray<FGuid> Result;
852 Вызывает Collection->ForEachSource([&Result, bEvenIfPendingKill](const FLiveLinkCollectionSourceItem& SourceItem) { if ((!SourceItem.bPendingKill || bEvenIfPendingKill) && SourceItem.IsVirtualSource()) { Result.Add(SourceItem.Guid); } })
860 Возвращает Result
```

<a id="sym-73174"></a>

## FLiveLinkClient::GetVirtualSources::__anone955e6b70d02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 853 · function

```
FLiveLinkClient::GetVirtualSources::__anone955e6b70d02(const FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 853–858

```
852 Захват лямбды — [&Result, bEvenIfPendingKill]
854 Если ((!SourceItem.bPendingKill || bEvenIfPendingKill) && SourceItem.IsVirtualSource())
856   Вызывает Result.Add(SourceItem.Guid)
```

<a id="sym-73175"></a>

## FLiveLinkClient::GetSourcePreset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 863 · function

```
FLiveLinkSourcePreset FLiveLinkClient::GetSourcePreset(FGuid InSourceGuid,UObject * InDuplicatedObjectOuter) const
```

AST · строки 863–880

```
865 Вызывает check(Collection)
867 Объявляет — UObject* DuplicatedObjectOuter = InDuplicatedObjectOuter ? InDuplicatedObjectOuter : GetTransientPackage();
869 Объявляет — FLiveLinkSourcePreset SourcePreset;
870 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InSourceGuid))
872   Если (SourceItem->Guid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid && SourceItem->Setting && SourceItem->Source)
874     Записывает в SourcePreset.Guid значение SourceItem->Guid
875     Записывает в SourcePreset.SourceType значение SourceItem->Source->CanBeDisplayedInUI() ? SourceItem->Source->GetSourceType() : FText::GetEmpty()
876     Записывает в SourcePreset.Settings значение DuplicateObject<ULiveLinkSourceSettings>(SourceItem->Setting.Get(), DuplicatedObjectOuter)
879 Возвращает SourcePreset
```

<a id="sym-73176"></a>

## FLiveLinkClient::PushSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 882 · function

```
void FLiveLinkClient::PushSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,FLiveLinkStaticDataStruct && InStaticData)
```

AST · строки 882–886

```
884 Объявляет — FPendingSubjectStatic SubjectStatic{ InSubjectKey, InRole, MoveTemp(InStaticData) };
885 Вызывает PushPendingSubject_AnyThread(MoveTemp(SubjectStatic))
```

<a id="sym-73177"></a>

## FLiveLinkClient::PushSubjectStaticData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 888 · function

```
void FLiveLinkClient::PushSubjectStaticData_Internal(FPendingSubjectStatic && SubjectStaticData)
```

AST · строки 888–1109

```
890 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_PushStaticData)
892 Вызывает check(Collection)
894 Если (!FLiveLinkRoleTrait::Validate(SubjectStaticData.Role, SubjectStaticData.StaticData))
896   Если (SubjectStaticData.Role == nullptr)
898     Вызывает FLiveLinkLog::Error(TEXT("Trying to add unsupported static data type with subject '%s'."), *SubjectStaticData.SubjectKey.SubjectName.ToString())
900   Иначе
902     Вызывает FLiveLinkLog::Error(TEXT("Trying to add unsupported static data type to role '%s' with subject '%s'."), *SubjectStaticData.Role->GetName(), *SubjectStaticData.SubjectKey.SubjectName.ToString())
904   Завершает вызов без значения
907 Объявляет — bool bShouldLogIfInvalidStaticData = true;
908 Если (!SubjectStaticData.Role.GetDefaultObject()->IsStaticDataValid(SubjectStaticData.StaticData, bShouldLogIfInvalidStaticData))
910   Если (bShouldLogIfInvalidStaticData)
912     Вызывает FLiveLinkLog::Error(TEXT("Trying to add static data that is not formatted properly to role '%s' with subject '%s'."), *SubjectStaticData.Role->GetName(), *SubjectStaticData.SubjectKey.SubjectName.ToString())
914   Завершает вызов без значения
917 Объявляет — const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(SubjectStaticData.SubjectKey.Source);
918 Если (SourceItem == nullptr || SourceItem->bPendingKill)
920   Завершает вызов без значения
924 Объявляет — TStrongObjectPtr<ULiveLinkSubjectSettings> SubjectSettings;
926 Объявляет — FLiveLinkSubject* LiveLinkSubject = nullptr;
928 Если (FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectStaticData.SubjectKey))
930   Если (!SubjectItem->bPendingKill)
932     Записывает в LiveLinkSubject значение SubjectItem->GetLiveSubject()
934     Если (LiveLinkSubject->GetRole() != SubjectStaticData.Role)
936       Вызывает FLiveLinkLog::Warning(TEXT("Subject '%s' of role '%s' is changing its role to '%s'. Current subject will be removed and a new one will be created"), *SubjectStaticData.SubjectKey.SubjectName.ToString(), *LiveLinkSubject->GetRole().GetDefaultObject()->GetDisplayName().ToString(), *SubjectStaticData.Role.GetDefaultObject()->GetDisplayName().ToString())
939       Записывает в SubjectSettings значение TStrongObjectPtr{ Cast<ULiveLinkSubjectSettings>(GetSubjectSettings(SubjectItem->Key)) }
940       Вызывает Collection->RemoveSubject(SubjectStaticData.SubjectKey)
941       Записывает в LiveLinkSubject значение nullptr
943     Иначе
945       Вызывает LiveLinkSubject->ClearFrames()
953 Объявляет — FGCScopeGuard Guard;
955 Если (LiveLinkSubject)
958   Вызывает LiveLinkSubject->SetStaticDataAsRebroadcasted(false)
960 Иначе
962   Объявляет — const ULiveLinkSettings* LiveLinkSettings = GetDefault<ULiveLinkSettings>();
963   Объявляет — const FLiveLinkRoleProjectSetting DefaultSetting = LiveLinkSettings->GetDefaultSettingForRole(SubjectStaticData.Role.Get());
967   Объявляет — bool bRestoredFromPresetCache = false;
968   Если (!SubjectSettings)
972     Если (TStrongObjectPtr<ULiveLinkSubjectSettings>* CachedSettings = CachedPresetSubjectSettings.Find(SubjectStaticData.SubjectKey.SubjectName))
974       Объявляет — FObjectDuplicationParameters Parameters = InitStaticDuplicateObjectParams(CachedSettings->Get(), GetTransientPackage());
975       Записывает в Parameters.bSkipPostLoad значение true
979       Записывает в SubjectSettings значение TStrongObjectPtr{ Cast<ULiveLinkSubjectSettings>(StaticDuplicateObjectEx(Parameters)) }
982       Вызывает SubjectSettings->ClearFlags(EObjectFlags::RF_NeedPostLoad | EObjectFlags::RF_NeedPostLoadSubobjects)
984       Записывает в bRestoredFromPresetCache значение true
986     Иначе
990       Объявляет — UClass* SettingClass = DefaultSetting.SettingClass.Get();
992       Если (SettingClass == nullptr)
994         Записывает в SettingClass значение ULiveLinkSubjectSettings::StaticClass()
997       Записывает в SubjectSettings значение TStrongObjectPtr{ NewObject<ULiveLinkSubjectSettings>(GetTransientPackage(), SettingClass) }
1001   Вызывает SubjectSettings->Initialize(SubjectStaticData.SubjectKey)
1003   Записывает в SubjectSettings->Role значение SubjectStaticData.Role
1005   Если (FString* OriginalSourceName = SubjectStaticData.ExtraMetadata.Find(FLiveLinkMessageAnnotation::OriginalSourceAnnotation))
1007     Записывает в SubjectSettings->OriginalSourceName значение **OriginalSourceName
1012   Если (!bRestoredFromPresetCache)
1014     Объявляет — UClass* FrameInterpolationProcessorClass = DefaultSetting.FrameInterpolationProcessor.Get();
1015     Если (FrameInterpolationProcessorClass != nullptr)
1017       Объявляет — UClass* InterpolationRole = FrameInterpolationProcessorClass->GetDefaultObject<ULiveLinkFrameInterpolationProcessor>()->GetRole();
1018       Если (SubjectStaticData.Role->IsChildOf(InterpolationRole))
1020         Записывает в SubjectSettings->InterpolationProcessor значение NewObject<ULiveLinkFrameInterpolationProcessor>(SubjectSettings.Get(), FrameInterpolationProcessorClass)
1022         Вызывает SubjectSettings->InterpolationProcessor->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
1024       Иначе
1026         Вызывает FLiveLinkLog::Warning(TEXT("The interpolator '%s' is not valid for the Role '%s'"), *FrameInterpolationProcessorClass->GetName(), *SubjectStaticData.Role->GetName())
1029     Иначе
1032       Объявляет — UClass* FallbackInterpolationProcessorClass = LiveLinkSettings->FrameInterpolationProcessor.Get();
1033       Если (FallbackInterpolationProcessorClass != nullptr)
1035         Объявляет — UClass* InterpolationRole = FallbackInterpolationProcessorClass->GetDefaultObject<ULiveLinkFrameInterpolationProcessor>()->GetRole();
1036         Если (SubjectStaticData.Role->IsChildOf(InterpolationRole))
1038           Записывает в SubjectSettings->InterpolationProcessor значение NewObject<ULiveLinkFrameInterpolationProcessor>(SubjectSettings.Get(), FallbackInterpolationProcessorClass)
1040           Вызывает SubjectSettings->InterpolationProcessor->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
1045     Перебор — for (TSubclassOf<ULiveLinkFramePreProcessor> PreProcessor : DefaultSetting.FramePreProcessors)
1047       Если (PreProcessor != nullptr)
1049         Объявляет — UClass* PreProcessorRole = PreProcessor->GetDefaultObject<ULiveLinkFramePreProcessor>()->GetRole();
1050         Если (SubjectStaticData.Role->IsChildOf(PreProcessorRole))
1052           Объявляет — TObjectPtr<ULiveLinkFramePreProcessor>& FramePreprocessor = SubjectSettings->PreProcessors.Add_GetRef(NewObject<ULiveLinkFramePreProcessor>(SubjectSettings.Get(), PreProcessor.Get()));
1054           Вызывает FramePreprocessor->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
1056         Иначе
1058           Вызывает FLiveLinkLog::Warning(TEXT("The pre processor '%s' is not valid for the Role '%s'"), *PreProcessor->GetName(), *SubjectStaticData.Role->GetName())
1065   Объявляет — bool bEnabled = Collection->FindEnabledSubject(SubjectStaticData.SubjectKey.SubjectName) == nullptr;
1066   Объявляет — FLiveLinkCollectionSubjectItem CollectionSubjectItem(SubjectStaticData.SubjectKey, MakeUnique<FLiveLinkSubject>(SourceItem->TimedData), SubjectSettings.Get(), bEnabled);
1067   Вызывает CollectionSubjectItem.GetLiveSubject()->Initialize(SubjectStaticData.SubjectKey, SubjectStaticData.Role.Get(), this)
1070   Вызывает SubjectSettings->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
1072   Записывает в LiveLinkSubject значение CollectionSubjectItem.GetLiveSubject()
1074   Вызывает Collection->AddSubject(MoveTemp(CollectionSubjectItem))
1077 Объявляет — const FLiveLinkStaticDataStruct* UnmappedStaticData = &SubjectStaticData.StaticData;
1079 Если (LiveLinkSubject)
1081   Если (ULiveLinkSubjectRemapper::FWorkerSharedPtr Remapper = LiveLinkSubject->GetFrameRemapper())
1084     Если (ULiveLinkSubjectSettings* Settings = Cast<ULiveLinkSubjectSettings>(GetSubjectSettings(SubjectStaticData.SubjectKey)))
1087       Если (Settings->Remapper)
1090         Вызывает LiveLinkSubject->SetStaticDataAsRebroadcasted(false)
1093     Записывает в UnmappedStaticData значение &LiveLinkSubject->GetStaticData(/*bGetOverrideData*/ false)
1096   Если (const FSubjectFramesAddedHandles* Handles = SubjectFrameAddedHandles.Find(SubjectStaticData.SubjectKey.SubjectName))
1098     Вызывает Handles->OnStaticDataAdded.Broadcast(SubjectStaticData.SubjectKey, SubjectStaticData.Role, SubjectStaticData.StaticData)
1099     Вызывает Handles->OnUnmappedStaticDataAdded.Broadcast(SubjectStaticData.SubjectKey, SubjectStaticData.Role, *UnmappedStaticData)
1101   Иначе
1101     Если (const FSubjectFramesAddedHandles* AllSubjectsHandler = SubjectFrameAddedHandles.Find(UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN))
1103       Вызывает AllSubjectsHandler->OnStaticDataAdded.Broadcast(SubjectStaticData.SubjectKey, SubjectStaticData.Role, SubjectStaticData.StaticData)
1104       Вызывает AllSubjectsHandler->OnUnmappedStaticDataAdded.Broadcast(SubjectStaticData.SubjectKey, SubjectStaticData.Role, *UnmappedStaticData)
1107   Вызывает LiveLinkSubject->SetStaticData(SubjectStaticData.Role, MoveTemp(SubjectStaticData.StaticData))
```

<a id="sym-73178"></a>

## FLiveLinkClient::BroadcastFrameDataUpdate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1112 · function

```
void FLiveLinkClient::BroadcastFrameDataUpdate(const FLiveLinkSubjectKey & InSubjectKey,const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 1112–1124

```
1114 Объявляет — FScopeLock BroadcastLock(&SubjectFrameReceivedHandleseCriticalSection);
1115 Если (const FSubjectFramesReceivedHandles* Handles = SubjectFrameReceivedHandles.Find(InSubjectKey))
1117   Вызывает Handles->OnFrameDataReceived.Broadcast(InFrameData)
1120 Если (const FSubjectFramesReceivedHandles* Handles = SubjectFrameReceivedHandles.Find(FLiveLinkSubjectKey{ FGuid(), UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN}))
1122   Вызывает Handles->OnFrameDataReceived.Broadcast(InFrameData)
```

<a id="sym-73179"></a>

## FLiveLinkClient::GetRebroadcastLiveLinkProvider

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1126 · function

```
TSharedPtr<ILiveLinkProvider> FLiveLinkClient::GetRebroadcastLiveLinkProvider() const
```

Возвращает результат ILiveLinkProvider::CreateLiveLinkProvider с аргументами RebroadcastLiveLinkProviderName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1129

```
1128 Возвращает ILiveLinkProvider::CreateLiveLinkProvider(RebroadcastLiveLinkProviderName)
```

<a id="sym-73180"></a>

## FLiveLinkClient::PushSubjectFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1131 · function

```
void FLiveLinkClient::PushSubjectFrameData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,FLiveLinkFrameDataStruct && InFrameData)
```

AST · строки 1131–1182

```
1133 Объявляет — FPendingSubjectFrame SubjectFrame{ InSubjectKey, MoveTemp(InFrameData) };
1134 Объявляет — const int32 MaxNumBufferToCached = CVarMaxNewFrameDataPerUpdate.GetValueOnAnyThread();
1135 Объявляет — bool bLogError = false;
1137 Объявляет — bool bCanPushFrame = true;
1139 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("FLiveLinkClient::PushSubjectFrameData_AnyThread %s"), *InSubjectKey.SubjectName.Name.ToString()))
1142 Если (FLiveLinkBaseFrameData* BaseData = SubjectFrame.FrameData.GetBaseData())
1144   Если (BaseData->FrameId == INDEX_NONE)
1146     Объявляет — FScopeLock Lock(&SubjectFrameCountersLock);
1147     Объявляет — FLiveLinkFrameIdentifier& Counter = SubjectFrameCounters.FindOrAdd(InSubjectKey, 0);
1148     Записывает в BaseData->FrameId значение Counter
1149     Записывает в Counter значение int32(uint32(Counter) + 1u)
1154 Объявляет — FScopeLock Lock(&PendingFramesCriticalSection);
1156 Если (SubjectFrameToPush.Num() > MaxNumBufferToCached)
1158   Записывает в bLogError значение true
1159   Вызывает SubjectFrameToPush.RemoveAt(0, SubjectFrameToPush.Num() - MaxNumBufferToCached, EAllowShrinking::No)
1160   Записывает в bCanPushFrame значение false
1164 Если (bCanPushFrame)
1166   Вызывает BroadcastFrameDataUpdate(InSubjectKey, SubjectFrame.FrameData)
1173   Объявляет — FScopeLock Lock(&PendingFramesCriticalSection);
1174   Вызывает SubjectFrameToPush.Add(MoveTemp(SubjectFrame))
1177 Если (bLogError)
1179   Объявляет — static const FName NAME_TooManyFrame = "LiveLinkClient_TooManyFrame";
1180   Вызывает FLiveLinkLog::InfoOnce(NAME_TooManyFrame, FLiveLinkSubjectKey(), TEXT("Trying to add more than %d frames in the same frame. Oldest frames will be discarded."), MaxNumBufferToCached)
```

<a id="sym-73181"></a>

## FLiveLinkClient::PushSubjectFrameData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1184 · function

```
void FLiveLinkClient::PushSubjectFrameData_Internal(FPendingSubjectFrame && SubjectFrameData)
```

AST с фрагментами · строки 1184–1346

```
1186 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_PushFrameData)
1188 Вызывает check(Collection)
1190 Объявляет — FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(SubjectFrameData.SubjectKey.Source);
1191 Если (SourceItem == nullptr || SourceItem->bPendingKill)
1193   Завершает вызов без значения
1198 Объявляет — FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectFrameData.SubjectKey);
1199 Если (SubjectItem == nullptr)
1201   Завершает вызов без значения
1204 Если (!SubjectItem->bEnabled || SubjectItem->bPendingKill)
1206   Завершает вызов без значения
1209 Объявляет — FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject();
1210 Если (LinkSubject == nullptr)
1212   Вызывает FLiveLinkLog::Error(TEXT("The Subject is not allowed to push to a virtual subject."))
1213   Завершает вызов без значения
1217 Если (!LinkSubject->HasStaticData())
1219   Завершает вызов без значения
1222 Объявляет — const TSubclassOf<ULiveLinkRole> Role = LinkSubject->GetRole();
1223 Если (Role == nullptr)
1225   Завершает вызов без значения
1228 Объявляет — FLiveLinkFrameDataStruct UnmappedFrameData;
1230 Если (ULiveLinkSubjectRemapper::FWorkerSharedPtr Remapper = LinkSubject->GetFrameRemapper())
1232   Вызывает UnmappedFrameData.InitializeWith(SubjectFrameData.FrameData)
1233   Вызывает Remapper->RemapFrameData(LinkSubject->GetStaticData(), SubjectFrameData.FrameData)
1236 Объявляет — bool bShouldLogWarning = true;
1237 Если (!Role.GetDefaultObject()->IsFrameDataValid(LinkSubject->GetStaticData(), SubjectFrameData.FrameData, bShouldLogWarning))
1239   Если (bShouldLogWarning)
1241     Объявляет — static const FName NAME_InvalidFrameData = "LiveLinkClient_InvalidFrameData";
1242     Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidFrameData, SubjectFrameData.SubjectKey, TEXT("Trying to add frame data that is not formatted properly to role '%s' with subject '%s'."), *Role->GetName(), *SubjectFrameData.SubjectKey.SubjectName.ToString())
1244   Завершает вызов без значения
1247 Если (UnmappedFrameData.IsValid() && !Role.GetDefaultObject()->IsFrameDataValid(LinkSubject->GetStaticData(/*bGetOverrideData*/ false), UnmappedFrameData, bShouldLogWarning))
1249   Если (bShouldLogWarning)
1251     Объявляет — static const FName NAME_InvalidFrameData = "LiveLinkClient_InvalidUnmappedFrameData";
1252     Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidFrameData, SubjectFrameData.SubjectKey, TEXT("Trying to add unmapped frame data that is not formatted properly to role '%s' with subject '%s'."), *Role->GetName(), *SubjectFrameData.SubjectKey.SubjectName.ToString())
1254   Завершает вызов без значения
1260 Если (SubjectFrameData.FrameData.GetBaseData())
1262   Записывает в SubjectFrameData.FrameData.GetBaseData()->ArrivalTime.WorldTime значение FPlatformTime::Seconds()
1264   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Have to use the unsafe method since we're calling this outside the game thread. FAppTime Time = FAppTime::Get_UnsafeNoCheck();
1267   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const TOptional<FQualifiedFrameTime>& CurrentTime = Time.CurrentFrameTime;
1270   Если (CurrentTime.IsSet())
1272     Записывает в SubjectFrameData.FrameData.GetBaseData()->ArrivalTime.SceneTime значение *CurrentTime
1273     Если (UnmappedFrameData.IsValid() && UnmappedFrameData.GetBaseData())
1275       Записывает в UnmappedFrameData.GetBaseData()->ArrivalTime.SceneTime значение *CurrentTime
1281 Вызывает SourceItem->TimedData->ProcessNewFrameTimingInfo(*SubjectFrameData.FrameData.GetBaseData())
1283 Если (const FSubjectFramesAddedHandles* Handles = SubjectFrameAddedHandles.Find(SubjectFrameData.SubjectKey.SubjectName))
1285   Вызывает Handles->OnFrameDataAdded.Broadcast(SubjectItem->Key, Role, SubjectFrameData.FrameData)
1286   Вызывает Handles->OnUnmappedFrameDataAdded.Broadcast(SubjectItem->Key, Role, UnmappedFrameData.IsValid() ? UnmappedFrameData : SubjectFrameData.FrameData)
1288 Иначе
1288   Если (const FSubjectFramesAddedHandles* AllSubjectsHandler = SubjectFrameAddedHandles.Find(UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN))
1291     Вызывает AllSubjectsHandler->OnFrameDataAdded.Broadcast(SubjectItem->Key, Role, SubjectFrameData.FrameData)
1292     Вызывает AllSubjectsHandler->OnUnmappedFrameDataAdded.Broadcast(SubjectItem->Key, Role, UnmappedFrameData.IsValid() ? UnmappedFrameData : SubjectFrameData.FrameData)
1295 Объявляет — const bool bHasParentSubject = SourceItem->Setting->ParentSubject != FLiveLinkSubjectName();
1296 Если (!bHasParentSubject)
1299   Если (!LinkSubject->IsPaused())
1302     Если (!SourceItem->Setting->bTransmitEvaluatedData)
1304       Вызывает HandleSubjectRebroadcast(LinkSubject, SubjectFrameData.FrameData)
1308   Если (bEnableParentSubjects)
1310     Вызывает Collection->ForEachSubject([this, &SubjectFrameData](const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem) { const FLiveLinkSubjectKey SubjectKey = SubjectFrameData.SubjectKey; // Handle virtual subjects synchronized rebroadcast. if (SourceItem.Setting->ParentSubject.Name == SubjectKey.SubjectName) { const FLiveLinkFrameDataStruct& FrameData = SubjectFrameData.FrameData; // todo: Time offset evaluation if (ILiveLinkSubject* LiveSubject = SubjectItem.GetLiveSubject()) { FLiveLinkSubjectFrameData ChildData; if (SubjectItem.GetLiveSubject()->EvaluateFrameAtWorldTime(SubjectFrameData.FrameData.GetBaseData()->WorldTime.GetSourceTime(), SubjectItem.GetLinkSettings()->Role, ChildData)) { const FTimecode FrameTC = FTimecode::FromFrameNumber(FrameData.GetBaseData()->MetaData.SceneTime.Time.GetFrame(), FrameData.GetBaseData()->MetaData.SceneTime.Rate); UE_LOGF(LogLiveLink, Verbose, "LiveLinkHub Parent (%ls) - Child '%ls' adding frame with Timecode:[%ls.%0.3f] - SourceTime: %0.4f, Offset: %0.6f, CorrectedTime: %0.4f", *SubjectKey.SubjectName.ToString(), *SubjectItem.Key.SubjectName.ToString(), *FrameTC.ToString(), FrameData.GetBaseData()->MetaData.SceneTime.Time.GetSubFrame(), FrameData.GetBaseData()->WorldTime.GetSourceTime(), FrameData.GetBaseData()->WorldTime.GetOffset(), FrameData.GetBaseData()->WorldTime.GetOffsettedTime()); ChildData.FrameData.GetBaseData()->MetaData.SceneTime = FrameData.GetBaseData()->MetaData.SceneTime; ChildData.FrameData.GetBaseData()->MetaData.SceneTime.Rate = FrameData.GetBaseData()->MetaData.SceneTime.Rate; HandleSubjectRebroadcast(LiveSubject, ChildData.FrameData); } else { FLiveLinkLog::Warning(TEXT("Child subjects %s could not be evaluated for data resampling."), *SubjectKey.SubjectName.Name.ToString()); } } } })
1345 Вызывает LinkSubject->AddFrameData(MoveTemp(SubjectFrameData.FrameData))
```

<a id="sym-73182"></a>

## FLiveLinkClient::PushSubjectFrameData_Internal::__anone955e6b70e02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1311 · function

```
FLiveLinkClient::PushSubjectFrameData_Internal::__anone955e6b70e02(const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 1311–1340

```
1310 Захват лямбды — [this, &SubjectFrameData]
1312 Объявляет — const FLiveLinkSubjectKey SubjectKey = SubjectFrameData.SubjectKey;
1315 Если (SourceItem.Setting->ParentSubject.Name == SubjectKey.SubjectName)
1317   Объявляет — const FLiveLinkFrameDataStruct& FrameData = SubjectFrameData.FrameData;
1320   Если (ILiveLinkSubject* LiveSubject = SubjectItem.GetLiveSubject())
1322     Объявляет — FLiveLinkSubjectFrameData ChildData;
1324     Если (SubjectItem.GetLiveSubject()->EvaluateFrameAtWorldTime(SubjectFrameData.FrameData.GetBaseData()->WorldTime.GetSourceTime(), SubjectItem.GetLinkSettings()->Role, ChildData))
1326       Объявляет — const FTimecode FrameTC = FTimecode::FromFrameNumber(FrameData.GetBaseData()->MetaData.SceneTime.Time.GetFrame(), FrameData.GetBaseData()->MetaData.SceneTime.Rate);
1327       Вызывает UE_LOGF(LogLiveLink, Verbose, "LiveLinkHub Parent (%ls) - Child '%ls' adding frame with Timecode:[%ls.%0.3f] - SourceTime: %0.4f, Offset: %0.6f, CorrectedTime: %0.4f", *SubjectKey.SubjectName.ToString(), *SubjectItem.Key.SubjectName.ToString(), *FrameTC.ToString(), FrameData.GetBaseData()->MetaData.SceneTime.Time.GetSubFrame(), FrameData.GetBaseData()->WorldTime.GetSourceTime(), FrameData.GetBaseData()->WorldTime.GetOffset(), FrameData.GetBaseData()->WorldTime.GetOffsettedTime())
1329       Записывает в ChildData.FrameData.GetBaseData()->MetaData.SceneTime значение FrameData.GetBaseData()->MetaData.SceneTime
1330       Записывает в ChildData.FrameData.GetBaseData()->MetaData.SceneTime.Rate значение FrameData.GetBaseData()->MetaData.SceneTime.Rate
1332       Вызывает HandleSubjectRebroadcast(LiveSubject, ChildData.FrameData)
1334     Иначе
1336       Вызывает FLiveLinkLog::Warning(TEXT("Child subjects %s could not be evaluated for data resampling."), *SubjectKey.SubjectName.Name.ToString())
```

<a id="sym-73183"></a>

## FLiveLinkClient::CreateSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1348 · function

```
bool FLiveLinkClient::CreateSubject(const FLiveLinkSubjectPreset & InSubjectPreset)
```

AST · строки 1348–1432

```
1350 Вызывает check(Collection)
1352 Если (InSubjectPreset.Role.Get() == nullptr || InSubjectPreset.Role.Get() == ULiveLinkRole::StaticClass())
1354   Вызывает FLiveLinkLog::Warning(TEXT("Create Subject Failure: The role is not defined."))
1355   Возвращает false
1358 Если (InSubjectPreset.Key.Source == FLiveLinkSourceCollection::DefaultVirtualSubjectGuid && InSubjectPreset.VirtualSubject == nullptr)
1360   Вызывает FLiveLinkLog::Warning(TEXT("Create Source Failure: Can't create an empty virtual subject."))
1361   Возвращает false
1364 Если (InSubjectPreset.Key.SubjectName.IsNone())
1366   Вызывает FLiveLinkLog::Warning(TEXT("Create Subject Failure: The subject name is invalid."))
1367   Возвращает false
1372 Если (InSubjectPreset.Settings)
1374   Вызывает CachedPresetSubjectSettings.Add(InSubjectPreset.Key.SubjectName, TStrongObjectPtr{DuplicateObject<ULiveLinkSubjectSettings>(InSubjectPreset.Settings, GetTransientPackage())})
1378 Объявляет — FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InSubjectPreset.Key.Source);
1379 Если (SourceItem == nullptr || SourceItem->bPendingKill)
1381   Вызывает FLiveLinkLog::Warning(TEXT("Create Subject Failure: The source doesn't exist."))
1382   Возвращает false
1385 Объявляет — FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectPreset.Key);
1386 Если (SubjectItem != nullptr)
1388   Если (SubjectItem->bPendingKill)
1390     Вызывает Collection->RemoveSubject(InSubjectPreset.Key)
1392   Иначе
1394     Вызывает FLiveLinkLog::Warning(TEXT("Create Subject Failure: The subject already exist."))
1395     Возвращает false
1399 Если (InSubjectPreset.VirtualSubject)
1401   Объявляет — bool bEnabled = false;
1402   Объявляет — ULiveLinkVirtualSubject* VSubject = DuplicateObject<ULiveLinkVirtualSubject>(InSubjectPreset.VirtualSubject, GetTransientPackage());
1403   Объявляет — FLiveLinkCollectionSubjectItem VSubjectData(InSubjectPreset.Key, VSubject, bEnabled);
1404   Вызывает VSubject->Initialize(VSubjectData.Key, VSubject->GetRole(), this)
1406   Вызывает Collection->AddSubject(MoveTemp(VSubjectData))
1407   Вызывает Collection->SetSubjectEnabled(InSubjectPreset.Key, InSubjectPreset.bEnabled)
1409 Иначе
1411   Объявляет — ULiveLinkSubjectSettings* SubjectSettings = nullptr;
1412   Если (InSubjectPreset.Settings)
1414     Записывает в SubjectSettings значение DuplicateObject<ULiveLinkSubjectSettings>(InSubjectPreset.Settings, GetTransientPackage())
1416   Иначе
1418     Записывает в SubjectSettings значение NewObject<ULiveLinkSubjectSettings>()
1421   Вызывает SubjectSettings->Initialize(InSubjectPreset.Key)
1423   Объявляет — bool bEnabled = false;
1425   Объявляет — FLiveLinkCollectionSubjectItem CollectionSubjectItem(InSubjectPreset.Key, MakeUnique<FLiveLinkSubject>(SourceItem->TimedData), SubjectSettings, bEnabled);
1426   Вызывает CollectionSubjectItem.GetLiveSubject()->Initialize(InSubjectPreset.Key, InSubjectPreset.Role.Get(), this)
1428   Вызывает Collection->AddSubject(MoveTemp(CollectionSubjectItem))
1429   Вызывает Collection->SetSubjectEnabled(InSubjectPreset.Key, InSubjectPreset.bEnabled)
1431 Возвращает true
```

<a id="sym-73184"></a>

## FLiveLinkClient::RemoveSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1434 · function

```
void FLiveLinkClient::RemoveSubject_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 1434–1443

```
1436 Если (Collection)
1438   Если (FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1440     Записывает в SubjectItem->bPendingKill значение true
```

<a id="sym-73185"></a>

## FLiveLinkClient::PauseSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1445 · function

```
void FLiveLinkClient::PauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

AST · строки 1445–1471

```
1447 Если (Collection)
1449   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectName))
1451     Объявляет — bool bPauseResult = false;
1453     Если (!IsSubjectValid(SubjectName))
1455       Вызывает UE_LOGF(LogLiveLink, Warning, "Could not pause subject %ls since it's not in a valid state.", *SubjectName.ToString())
1456       Завершает вызов без значения
1459     Если (FLiveLinkSubject* LiveSubject = SubjectItem->GetLiveSubject())
1461       Вызывает LiveSubject->PauseSubject()
1463     Иначе
1463       Если (ULiveLinkVirtualSubject* VirtualSubject = SubjectItem->GetVirtualSubject())
1465         Вызывает VirtualSubject->PauseSubject()
1468     Вызывает OnLiveLinkSubjectStateChanged().Broadcast(SubjectItem->Key, ELiveLinkSubjectState::Paused)
```

<a id="sym-73186"></a>

## FLiveLinkClient::UnpauseSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1473 · function

```
void FLiveLinkClient::UnpauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

AST · строки 1473–1497

```
1475 Если (Collection)
1477   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectName))
1479     Если (FLiveLinkSubject* LiveSubject = SubjectItem->GetLiveSubject())
1481       Вызывает LiveSubject->UnpauseSubject()
1482       Вызывает OnLiveLinkSubjectStateChanged().Broadcast(SubjectItem->Key, LiveSubject->State)
1484     Иначе
1484       Если (ULiveLinkVirtualSubject* VirtualSubject = SubjectItem->GetVirtualSubject())
1486         Вызывает VirtualSubject->UnpauseSubject()
1487         Объявляет — ELiveLinkSubjectState State = ELiveLinkSubjectState::Connected;
1488         Если (!VirtualSubject->HasValidFrameSnapshot())
1490           Записывает в State значение ELiveLinkSubjectState::InvalidOrDisabled
1493         Вызывает OnLiveLinkSubjectStateChanged().Broadcast(SubjectItem->Key, State)
```

<a id="sym-73187"></a>

## FLiveLinkClient::AddVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1499 · function

```
bool FLiveLinkClient::AddVirtualSubject(const FLiveLinkSubjectKey & InVirtualSubjectKey,TSubclassOf<ULiveLinkVirtualSubject> InVirtualSubjectClass)
```

AST · строки 1499–1550

```
1501 Объявляет — bool bResult = false;
1503 Если (Collection && !InVirtualSubjectKey.SubjectName.IsNone() && InVirtualSubjectClass != nullptr)
1505   Объявляет — FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InVirtualSubjectKey.Source);
1506   Если (SourceItem == nullptr || SourceItem->bPendingKill)
1508     Вызывает FLiveLinkLog::Warning(TEXT("Create Virtual Subject Failure: The source doesn't exist."))
1510   Иначе
1513     Объявляет — const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InVirtualSubjectKey);
1514     Объявляет — const bool bFoundVirtualSubject = SubjectItem && SubjectItem->GetVirtualSubject();
1516     Если (!bFoundVirtualSubject)
1518       Объявляет — ULiveLinkVirtualSubject* VSubject = NewObject<ULiveLinkVirtualSubject>(GetTransientPackage(), InVirtualSubjectClass.Get());
1519       Объявляет — const bool bDoEnableSubject = Collection->FindEnabledSubject(InVirtualSubjectKey.SubjectName) == nullptr;
1520       Объявляет — FLiveLinkCollectionSubjectItem VSubjectData(InVirtualSubjectKey, VSubject, bDoEnableSubject);
1522       Вызывает VSubject->Initialize(VSubjectData.Key, VSubject->GetRole(), this)
1524       Ветка препроцессора — #if WITH_EDITOR
1526         Если (ULiveLinkBlueprintVirtualSubject* BlueprintVirtualSubject = Cast<ULiveLinkBlueprintVirtualSubject>(VSubject))
1528           Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(BlueprintVirtualSubject->GetClass()->ClassGeneratedBy);
1529           Если (Blueprint)
1531             Вызывает Blueprint->OnCompiled().AddLambda([this, SubjectKey = VSubjectData.Key](UBlueprint* BP) { this->ReinitializeVirtualSubject(SubjectKey); })
1538       Вызывает Collection->AddSubject(MoveTemp(VSubjectData))
1540       Записывает в bResult значение true
1542     Иначе
1544       Вызывает FLiveLinkLog::Warning(TEXT("The virtual subject '%s' could not be created."), *InVirtualSubjectKey.SubjectName.Name.ToString())
1549 Возвращает bResult
```

<a id="sym-73188"></a>

## FLiveLinkClient::AddVirtualSubject::__anone955e6b70f02

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1531 · function

```
FLiveLinkClient::AddVirtualSubject::__anone955e6b70f02(UBlueprint* BP)
```

Лямбда AST · строки 1531–1533

```
1531 Захват лямбды — [this, SubjectKey = VSubjectData.Key]
1532 Вызывает this->ReinitializeVirtualSubject(SubjectKey)
```

<a id="sym-73189"></a>

## FLiveLinkClient::RemoveVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1552 · function

```
void FLiveLinkClient::RemoveVirtualSubject(const FLiveLinkSubjectKey & InVirtualSubjectKey)
```

AST · строки 1552–1558

```
1554 Если (Collection)
1556   Вызывает Collection->RemoveSubject(InVirtualSubjectKey)
```

<a id="sym-73190"></a>

## FLiveLinkClient::ClearSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1560 · function

```
void FLiveLinkClient::ClearSubjectsFrames_AnyThread(FLiveLinkSubjectName InSubjectName)
```

AST · строки 1560–1567

```
1563 Если (FLiveLinkSubjectKey* SubjectKey = EnabledSubjects.Find(InSubjectName))
1565   Вызывает ClearSubjectsFrames_AnyThread(*SubjectKey)
```

<a id="sym-73191"></a>

## FLiveLinkClient::ClearSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1569 · function

```
void FLiveLinkClient::ClearSubjectsFrames_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 1569–1578

```
1571 Если (Collection)
1573   Вызывает Collection->ApplyToSubject(InSubjectKey, [](FLiveLinkCollectionSubjectItem& SubjectItem) { SubjectItem.GetSubject()->ClearFrames(); })
```

<a id="sym-73192"></a>

## FLiveLinkClient::ClearSubjectsFrames_AnyThread::__anone955e6b71002

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1574 · function

```
FLiveLinkClient::ClearSubjectsFrames_AnyThread::__anone955e6b71002(FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 1574–1576

```
1573 Захват лямбды — []
1575 Вызывает SubjectItem.GetSubject()->ClearFrames()
```

<a id="sym-73193"></a>

## FLiveLinkClient::ClearAllSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1580 · function

```
void FLiveLinkClient::ClearAllSubjectsFrames_AnyThread()
```

AST · строки 1580–1589

```
1582 Если (Collection)
1584   Вызывает Collection->ForEachSubject([](FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem) { SubjectItem.GetSubject()->ClearFrames(); })
```

<a id="sym-73194"></a>

## FLiveLinkClient::ClearAllSubjectsFrames_AnyThread::__anone955e6b71102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1585 · function

```
FLiveLinkClient::ClearAllSubjectsFrames_AnyThread::__anone955e6b71102(FLiveLinkCollectionSourceItem& SourceItem, FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 1585–1587

```
1584 Захват лямбды — []
1586 Вызывает SubjectItem.GetSubject()->ClearFrames()
```

<a id="sym-73195"></a>

## FLiveLinkClient::ReinitializeVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1592 · function

```
void FLiveLinkClient::ReinitializeVirtualSubject(const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 1592–1604

```
1594 Если (Collection)
1596   Если (FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(SubjectKey))
1598     Если (ULiveLinkVirtualSubject* VSubject = SubjectItem->GetVirtualSubject())
1600       Вызывает VSubject->Initialize(SubjectKey, VSubject->GetRole(), this)
```

<a id="sym-73196"></a>

## FLiveLinkClient::GetSubjectPreset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1607 · function

```
FLiveLinkSubjectPreset FLiveLinkClient::GetSubjectPreset(const FLiveLinkSubjectKey & InSubjectKey,UObject * InDuplicatedObjectOuter) const
```

AST · строки 1607–1630

```
1609 Объявляет — UObject* DuplicatedObjectOuter = InDuplicatedObjectOuter ? InDuplicatedObjectOuter : GetTransientPackage();
1611 Объявляет — FLiveLinkSubjectPreset SubjectPreset;
1613 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1615   Записывает в SubjectPreset.Key значение SubjectItem->Key
1616   Записывает в SubjectPreset.Role значение SubjectItem->GetSubject()->GetRole()
1617   Записывает в SubjectPreset.bEnabled значение SubjectItem->bEnabled
1618   Если (SubjectItem->GetVirtualSubject() != nullptr)
1620     Записывает в SubjectPreset.VirtualSubject значение DuplicateObject<ULiveLinkVirtualSubject>(SubjectItem->GetVirtualSubject(), DuplicatedObjectOuter)
1622   Иначе
1624     Записывает в SubjectPreset.Settings значение DuplicateObject<ULiveLinkSubjectSettings>(SubjectItem->GetLinkSettings(), DuplicatedObjectOuter)
1629 Возвращает SubjectPreset
```

<a id="sym-73197"></a>

## FLiveLinkClient::GetSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1632 · function

```
TArray<FLiveLinkSubjectKey> FLiveLinkClient::GetSubjects(bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

AST · строки 1632–1647

```
1634 Объявляет — TArray<FLiveLinkSubjectKey> SubjectEntries;
1636 Вызывает SubjectEntries.Reserve(Collection->NumSubjects())
1638 Вызывает Collection->ForEachSubject([this, bIncludeDisabledSubject, bIncludeVirtualSubject, &SubjectEntries](const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem) { if ((SubjectItem.bEnabled || bIncludeDisabledSubject) && (bIncludeVirtualSubject || SubjectItem.GetVirtualSubject() == nullptr)) { SubjectEntries.Add(SubjectItem.Key); } })
1646 Возвращает SubjectEntries
```

<a id="sym-73198"></a>

## FLiveLinkClient::GetSubjects::__anone955e6b71202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1639 · function

```
FLiveLinkClient::GetSubjects::__anone955e6b71202(const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 1639–1644

```
1638 Захват лямбды — [this, bIncludeDisabledSubject, bIncludeVirtualSubject, &SubjectEntries]
1640 Если ((SubjectItem.bEnabled || bIncludeDisabledSubject) && (bIncludeVirtualSubject || SubjectItem.GetVirtualSubject() == nullptr))
1642   Вызывает SubjectEntries.Add(SubjectItem.Key)
```

<a id="sym-73199"></a>

## FLiveLinkClient::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1649 · function

```
bool FLiveLinkClient::IsSubjectValid(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1649–1667

```
1651 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1653   Если (SubjectItem->GetSubject()->HasValidFrameSnapshot())
1655     Если (ULiveLinkVirtualSubject* VSubject = SubjectItem->GetVirtualSubject())
1657       Возвращает VSubject->GetState() == ELiveLinkSubjectState::Connected
1660     Если (FLiveLinkSubject* LiveSubject = SubjectItem->GetLiveSubject())
1662       Возвращает LiveSubject->GetState() == ETimedDataInputState::Connected
1666 Возвращает false
```

<a id="sym-73200"></a>

## FLiveLinkClient::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1669 · function

```
bool FLiveLinkClient::IsSubjectValid(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 1669–1676

```
1671 Если (const FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(InSubjectName))
1673   Возвращает IsSubjectValid(*FoundSubjectKey)
1675 Возвращает false
```

<a id="sym-73201"></a>

## FLiveLinkClient::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1678 · function

```
bool FLiveLinkClient::IsSubjectEnabled(const FLiveLinkSubjectKey & InSubjectKey,bool bForThisFrame) const
```

AST · строки 1678–1690

```
1680 Если (bForThisFrame)
1682   Если (const FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(InSubjectKey.SubjectName))
1684     Возвращает *FoundSubjectKey == InSubjectKey
1686   Возвращает false
1689 Возвращает Collection->IsSubjectEnabled(InSubjectKey)
```

<a id="sym-73202"></a>

## FLiveLinkClient::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1692 · function

```
bool FLiveLinkClient::IsSubjectEnabled(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 1692–1695

```
1694 Возвращает EnabledSubjects.Find(InSubjectName) != nullptr
```

<a id="sym-73203"></a>

## FLiveLinkClient::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1697 · function

```
void FLiveLinkClient::SetSubjectEnabled(const FLiveLinkSubjectKey & InSubjectKey,bool bInEnabled)
```

Передаёт управление Collection->SetSubjectEnabled с аргументами InSubjectKey, bInEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 1697–1700

```
1699 Вызывает Collection->SetSubjectEnabled(InSubjectKey, bInEnabled)
```

<a id="sym-73204"></a>

## FLiveLinkClient::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1702 · function

```
void FLiveLinkClient::SetSubjectEnabled(FLiveLinkSubjectName SubjectName,bool bInEnabled)
```

AST · строки 1702–1708

```
1704 Если (const FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(SubjectName))
1706   Вызывает Collection->SetSubjectEnabled(*FoundSubjectKey, bInEnabled)
```

<a id="sym-73205"></a>

## FLiveLinkClient::IsSubjectTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1710 · function

```
bool FLiveLinkClient::IsSubjectTimeSynchronized(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1710–1720

```
1712 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1714   Если (FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject())
1716     Возвращает LinkSubject->IsTimeSynchronized()
1719 Возвращает false
```

<a id="sym-73206"></a>

## FLiveLinkClient::IsSubjectTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1722 · function

```
bool FLiveLinkClient::IsSubjectTimeSynchronized(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 1722–1732

```
1724 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
1726   Если (FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject())
1728     Возвращает LinkSubject->IsTimeSynchronized()
1731 Возвращает false
```

<a id="sym-73207"></a>

## FLiveLinkClient::GetSubjectRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1734 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectRole_AnyThread(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1734–1742

```
1736 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1738   Возвращает SubjectItem->GetSubject()->GetRole()
1741 Возвращает TSubclassOf<ULiveLinkRole>()
```

<a id="sym-73208"></a>

## FLiveLinkClient::GetSubjectRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1744 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectRole_AnyThread(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 1744–1752

```
1746 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
1748   Возвращает SubjectItem->GetSubject()->GetRole()
1751 Возвращает TSubclassOf<ULiveLinkRole>()
```

<a id="sym-73209"></a>

## FLiveLinkClient::GetSubjectTranslatedRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1754 · function

```
TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectTranslatedRole_AnyThread(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1754–1772

```
1756 Если (GetDefault<ULiveLinkSettings>()->bTranslateRebroadcastFrames)
1758   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1760     Если (FLiveLinkSubject* Subject = SubjectItem->GetLiveSubject())
1762       Объявляет — TArray<ULiveLinkFrameTranslator::FWorkerSharedPtr> Translators = Subject->GetFrameTranslators();
1763       Если (Translators.Num() && Translators[0])
1765         Возвращает Translators[0]->GetToRole()
1771 Возвращает nullptr
```

<a id="sym-73210"></a>

## FLiveLinkClient::DoesSubjectSupportsRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1774 · function

```
bool FLiveLinkClient::DoesSubjectSupportsRole_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InSupportedRole) const
```

AST · строки 1774–1782

```
1776 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1778   Возвращает SubjectItem->GetSubject()->SupportsRole(InSupportedRole)
1781 Возвращает false
```

<a id="sym-73211"></a>

## FLiveLinkClient::DoesSubjectSupportsRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1784 · function

```
bool FLiveLinkClient::DoesSubjectSupportsRole_AnyThread(FLiveLinkSubjectName InSubjectName,TSubclassOf<ULiveLinkRole> InSupportedRole) const
```

AST · строки 1784–1792

```
1786 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
1788   Возвращает SubjectItem->GetSubject()->SupportsRole(InSupportedRole)
1791 Возвращает false
```

<a id="sym-73212"></a>

## FLiveLinkClient::GetSubjectFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1794 · function

```
TArray<FLiveLinkTime> FLiveLinkClient::GetSubjectFrameTimes(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1794–1801

```
1796 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1798   Возвращает SubjectItem->GetSubject()->GetFrameTimes()
1800 Возвращает TArray<FLiveLinkTime>()
```

<a id="sym-73213"></a>

## FLiveLinkClient::GetSubjectFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1803 · function

```
TArray<FLiveLinkTime> FLiveLinkClient::GetSubjectFrameTimes(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 1803–1811

```
1805 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
1807   Возвращает SubjectItem->GetSubject()->GetFrameTimes()
1810 Возвращает TArray<FLiveLinkTime>()
```

<a id="sym-73214"></a>

## FLiveLinkClient::GetSourceNameOverride

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1813 · function

```
FText FLiveLinkClient::GetSourceNameOverride(const FLiveLinkSubjectKey & SubjectKey) const
```

AST · строки 1813–1827

```
1815 Объявляет — FText SourceType = GetSourceType(SubjectKey.Source);
1816 Объявляет — FText SourceNameOverride = SourceType;
1818 Объявляет — ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(GetSubjectSettings(SubjectKey));
1819 Объявляет — ULiveLinkSourceSettings* SourceSettings = GetSourceSettings(SubjectKey.Source);
1821 Если (SubjectSettings && SourceSettings)
1823   Записывает в SourceNameOverride значение SourceSettings->GetSourceNameOverride(SubjectSettings, SourceType)
1826 Возвращает SourceNameOverride
```

<a id="sym-73215"></a>

## FLiveLinkClient::GetSubjectDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1829 · function

```
FText FLiveLinkClient::GetSubjectDisplayName(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 1829–1846

```
1831 Объявляет — FText DisplayName;
1832 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1834   Объявляет — UObject* Settings = SubjectItem->GetSettings();
1835   Если (ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(Settings))
1837     Записывает в DisplayName значение SubjectSettings->GetDisplayName()
1839   Иначе
1839     Если (ULiveLinkVirtualSubject* VirtualSubject = Cast<ULiveLinkVirtualSubject>(Settings))
1841       Записывает в DisplayName значение VirtualSubject->GetDisplayName()
1845 Возвращает DisplayName
```

<a id="sym-73216"></a>

## FLiveLinkClient::GetSubjectsSupportingRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1848 · function

```
TArray<FLiveLinkSubjectKey> FLiveLinkClient::GetSubjectsSupportingRole(TSubclassOf<ULiveLinkRole> InSupportedRole,bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

AST · строки 1848–1864

```
1850 Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys;
1852 Вызывает Collection->ForEachSubject([this, &SubjectKeys, InSupportedRole, bIncludeDisabledSubject, bIncludeVirtualSubject](const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem) { if (SubjectItem.GetSubject()->SupportsRole(InSupportedRole)) { if ((SubjectItem.bEnabled || bIncludeDisabledSubject) && (bIncludeVirtualSubject || SubjectItem.GetVirtualSubject() == nullptr)) { SubjectKeys.Add(SubjectItem.Key); } } })
1863 Возвращает SubjectKeys
```

<a id="sym-73217"></a>

## FLiveLinkClient::GetSubjectsSupportingRole::__anone955e6b71302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1853 · function

```
FLiveLinkClient::GetSubjectsSupportingRole::__anone955e6b71302(const FLiveLinkCollectionSourceItem& SourceItem, const FLiveLinkCollectionSubjectItem& SubjectItem)
```

Лямбда AST · строки 1853–1861

```
1852 Захват лямбды — [this, &SubjectKeys, InSupportedRole, bIncludeDisabledSubject, bIncludeVirtualSubject]
1854 Если (SubjectItem.GetSubject()->SupportsRole(InSupportedRole))
1856   Если ((SubjectItem.bEnabled || bIncludeDisabledSubject) && (bIncludeVirtualSubject || SubjectItem.GetVirtualSubject() == nullptr))
1858     Вызывает SubjectKeys.Add(SubjectItem.Key)
```

<a id="sym-73218"></a>

## FLiveLinkClient::EvaluateFrameFromSource_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1866 · function

```
bool FLiveLinkClient::EvaluateFrameFromSource_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 1866–1876

```
1868 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_EvaluateFrame)
1870 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1872   Возвращает SubjectItem->GetSubject()->EvaluateFrame(InDesiredRole, OutFrame)
1875 Возвращает false
```

<a id="sym-73219"></a>

## FLiveLinkClient::ForceTick

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1879 · function

```
void FLiveLinkClient::ForceTick()
```

Передаёт управление Tick без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1879–1882

```
1881 Вызывает Tick()
```

<a id="sym-73220"></a>

## FLiveLinkClient::HasPendingSubjectFrames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1884 · function

```
bool FLiveLinkClient::HasPendingSubjectFrames()
```

AST · строки 1884–1888

```
1886 Объявляет — FScopeLock PendingFramesLock(&PendingFramesCriticalSection);
1887 Возвращает !SubjectFrameToPush.IsEmpty()
```

<a id="sym-73221"></a>

## FLiveLinkClient::ClearOverrideStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1890 · function

```
void FLiveLinkClient::ClearOverrideStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

AST · строки 1890–1896

```
1892 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
1894   Вызывает SubjectItem->GetLiveSubject()->ClearOverrideStaticData_AnyThread()
```

<a id="sym-73222"></a>

## FLiveLinkClient::EvaluateFrame_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1898 · function

```
bool FLiveLinkClient::EvaluateFrame_AnyThread(FLiveLinkSubjectName InSubjectName,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 1898–1931

```
1900 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_EvaluateFrame)
1902 Объявляет — bool bResult = false;
1905 Если (FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(InSubjectName))
1907   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(*FoundSubjectKey))
1909     Записывает в bResult значение SubjectItem->GetSubject()->EvaluateFrame(InDesiredRole, OutFrame)
1912   Ветка препроцессора — #if WITH_EDITOR
1913     Если (OnLiveLinkSubjectEvaluated().IsBound())
1915       Объявляет — FLiveLinkTime RequestedTime = FLiveLinkTime(FPlatformTime::Seconds(), CachedEngineFrameTime.Get(FQualifiedFrameTime()));
1916       Объявляет — FLiveLinkTime ResultTime;
1917       Если (bResult)
1919         Записывает в ResultTime значение OutFrame.FrameData.GetBaseData()->GetLiveLinkTime()
1921       Вызывает OnLiveLinkSubjectEvaluated().Broadcast(*FoundSubjectKey, InDesiredRole, RequestedTime, bResult, ResultTime)
1925 Иначе
1927   Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' is not enabled or doesn't exist", *InSubjectName.ToString())
1930 Возвращает bResult
```

<a id="sym-73223"></a>

## FLiveLinkClient::EvaluateFrameAtWorldTime_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1933 · function

```
bool FLiveLinkClient::EvaluateFrameAtWorldTime_AnyThread(FLiveLinkSubjectName InSubjectName,double InWorldTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 1933–1973

```
1935 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_EvaluateFrame)
1937 Объявляет — bool bResult = false;
1940 Если (FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(InSubjectName))
1942   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(*FoundSubjectKey))
1944     Если (FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject())
1946       Записывает в bResult значение LinkSubject->EvaluateFrameAtWorldTime(InWorldTime, InDesiredRole, OutFrame)
1948     Иначе
1950       Записывает в bResult значение SubjectItem->GetSubject()->EvaluateFrame(InDesiredRole, OutFrame)
1953     Ветка препроцессора — #if WITH_EDITOR
1954       Если (OnLiveLinkSubjectEvaluated().IsBound())
1956         Объявляет — FLiveLinkTime RequestedTime = FLiveLinkTime(InWorldTime, FQualifiedFrameTime());
1957         Объявляет — FLiveLinkTime ResultTime;
1958         Если (bResult)
1960           Записывает в ResultTime значение OutFrame.FrameData.GetBaseData()->GetLiveLinkTime()
1962         Вызывает OnLiveLinkSubjectEvaluated().Broadcast(*FoundSubjectKey, InDesiredRole, RequestedTime, bResult, ResultTime)
1967 Иначе
1969   Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' is not enabled or doesn't exist", *InSubjectName.ToString())
1972 Возвращает bResult
```

<a id="sym-73224"></a>

## FLiveLinkClient::EvaluateFrameAtSceneTime_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 1975 · function

```
bool FLiveLinkClient::EvaluateFrameAtSceneTime_AnyThread(FLiveLinkSubjectName InSubjectName,const FQualifiedFrameTime & InSceneTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 1975–2017

```
1977 Вызывает SCOPE_CYCLE_COUNTER(STAT_LiveLink_EvaluateFrame)
1981 Объявляет — bool bResult = false;
1984 Если (FLiveLinkSubjectKey* FoundSubjectKey = EnabledSubjects.Find(InSubjectName))
1986   Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(*FoundSubjectKey))
1988     Если (FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject())
1990       Записывает в bResult значение LinkSubject->EvaluateFrameAtSceneTime(InSceneTime, InDesiredRole, OutFrame)
1992     Иначе
1994       Записывает в bResult значение SubjectItem->GetSubject()->EvaluateFrame(InDesiredRole, OutFrame)
1997     Ветка препроцессора — #if WITH_EDITOR
1998       Если (OnLiveLinkSubjectEvaluated().IsBound())
2000         Объявляет — FLiveLinkTime RequestedTime = FLiveLinkTime(0.0, InSceneTime);
2001         Объявляет — FLiveLinkTime ResultTime;
2002         Если (bResult)
2004           Записывает в ResultTime значение OutFrame.FrameData.GetBaseData()->GetLiveLinkTime()
2006         Вызывает OnLiveLinkSubjectEvaluated().Broadcast(*FoundSubjectKey, InDesiredRole, RequestedTime, bResult, ResultTime)
2011 Иначе
2013   Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' is not enabled or doesn't exist", *InSubjectName.ToString())
2016 Возвращает bResult
```

<a id="sym-73225"></a>

## FLiveLinkClient::OnLiveLinkTicked

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2019 · function

```
FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkTicked()
```

Границы Ctags · строки 2019–2022

```
2021 Возвращает OnLiveLinkTickedDelegate
```

<a id="sym-73226"></a>

## FLiveLinkClient::GetDisplayableSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2024 · function

```
TArray<FGuid> FLiveLinkClient::GetDisplayableSources(bool bIncludeVirtualSources) const
```

AST · строки 2024–2037

```
2026 Объявляет — TArray<FGuid> Results;
2028 Вызывает Collection->ForEachSource([&Results, bIncludeVirtualSources](const FLiveLinkCollectionSourceItem& SourceItem) { if (SourceItem.Source->CanBeDisplayedInUI() || (bIncludeVirtualSources && SourceItem.IsVirtualSource())) { Results.Add(SourceItem.Guid); } })
2036 Возвращает Results
```

<a id="sym-73227"></a>

## FLiveLinkClient::GetDisplayableSources::__anone955e6b71402

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2029 · function

```
FLiveLinkClient::GetDisplayableSources::__anone955e6b71402(const FLiveLinkCollectionSourceItem& SourceItem)
```

Лямбда AST · строки 2029–2034

```
2028 Захват лямбды — [&Results, bIncludeVirtualSources]
2030 Если (SourceItem.Source->CanBeDisplayedInUI() || (bIncludeVirtualSources && SourceItem.IsVirtualSource()))
2032   Вызывает Results.Add(SourceItem.Guid)
```

<a id="sym-73228"></a>

## FLiveLinkClient::GetTimeSyncData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2039 · function

```
FLiveLinkSubjectTimeSyncData FLiveLinkClient::GetTimeSyncData(FLiveLinkSubjectName InSubjectName)
```

AST · строки 2039–2050

```
2041 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
2043   Если (FLiveLinkSubject* LinkSubject = SubjectItem->GetLiveSubject())
2045     Возвращает LinkSubject->GetTimeSyncData()
2049 Возвращает FLiveLinkSubjectTimeSyncData()
```

<a id="sym-73229"></a>

## FLiveLinkClient::GetRebroadcastName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2052 · function

```
FName FLiveLinkClient::GetRebroadcastName(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 2052–2069

```
2054 Объявляет — FName RebroadcastName = InSubjectKey.SubjectName.Name;
2056 Если (UObject* Settings = GetSubjectSettings(InSubjectKey))
2058   Если (ULiveLinkSubjectSettings* SubjectSettings = Cast<ULiveLinkSubjectSettings>(Settings))
2060     Записывает в RebroadcastName значение SubjectSettings->GetRebroadcastName()
2062   Иначе
2062     Если (ULiveLinkVirtualSubject* VSubject = Cast<ULiveLinkVirtualSubject>(Settings))
2064       Записывает в RebroadcastName значение VSubject->GetRebroadcastName()
2068 Возвращает RebroadcastName
```

<a id="sym-73230"></a>

## FLiveLinkClient::PushPendingSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2071 · function

```
void FLiveLinkClient::PushPendingSubject_AnyThread(FPendingSubjectStatic && PendingSubject)
```

AST · строки 2071–2098

```
2073 Объявляет — const int32 MaxNumBufferToCached = CVarMaxNewStaticDataPerUpdate.GetValueOnAnyThread();
2074 Объявляет — bool bLogError = true;
2076 Объявляет — FScopeLock Lock(&PendingFramesCriticalSection);
2077 Если (SubjectStaticToPush.Num() <= MaxNumBufferToCached)
2079   Записывает в bLogError значение false
2082   Объявляет — FScopeLock BroadcastLock(&SubjectFrameReceivedHandleseCriticalSection);
2083   Если (const FSubjectFramesReceivedHandles* Handles = SubjectFrameReceivedHandles.Find(PendingSubject.SubjectKey))
2085     Вызывает Handles->OnStaticDataReceived.Broadcast(PendingSubject.StaticData)
2088   Вызывает SubjectStaticToPush.Add(MoveTemp(PendingSubject))
2092 Если (bLogError)
2095   Объявляет — static const FName NAME_TooManyStatic = "LiveLinkClient_TooManyStatic";
2096   Вызывает FLiveLinkLog::ErrorOnce(NAME_TooManyStatic, FLiveLinkSubjectKey(), TEXT("Trying to add more than %d static subjects in the same frame. New Subjects will be discarded."), MaxNumBufferToCached)
```

<a id="sym-73231"></a>

## FLiveLinkClient::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2100 · function

```
FText FLiveLinkClient::GetSourceType(FGuid InEntryGuid) const
```

AST · строки 2100–2107

```
2102 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2104   Возвращает SourceItem->Source->GetSourceType()
2106 Возвращает FText(NSLOCTEXT("TempLocTextLiveLink", "InvalidSourceType", "Invalid Source Type"))
```

<a id="sym-73232"></a>

## FLiveLinkClient::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2109 · function

```
FText FLiveLinkClient::GetSourceMachineName(FGuid InEntryGuid) const
```

AST · строки 2109–2116

```
2111 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2113   Возвращает SourceItem->Source->GetSourceMachineName()
2115 Возвращает FText(NSLOCTEXT("TempLocTextLiveLink", "InvalidSourceMachineName", "Invalid Source Machine Name"))
```

<a id="sym-73233"></a>

## FLiveLinkClient::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2118 · function

```
FText FLiveLinkClient::GetSourceStatus(FGuid InEntryGuid) const
```

AST · строки 2118–2125

```
2120 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2122   Возвращает SourceItem->Source->GetSourceStatus()
2124 Возвращает FText(NSLOCTEXT("TempLocTextLiveLink", "InvalidSourceStatus", "Invalid Source Status"))
```

<a id="sym-73234"></a>

## FLiveLinkClient::GetSourceToolTip

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2127 · function

```
FText FLiveLinkClient::GetSourceToolTip(FGuid InEntryGuid) const
```

AST · строки 2127–2134

```
2129 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2131   Возвращает SourceItem->Source->GetSourceToolTip()
2133 Возвращает FText(NSLOCTEXT("TempLocTextLiveLink", "InvalidSourceToolTip", "Invalid Source ToolTip"))
```

<a id="sym-73235"></a>

## FLiveLinkClient::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2136 · function

```
bool FLiveLinkClient::IsSourceStillValid(FGuid InEntryGuid) const
```

AST · строки 2136–2143

```
2138 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2140   Возвращает SourceItem->Source->IsSourceStillValid()
2142 Возвращает false
```

<a id="sym-73236"></a>

## FLiveLinkClient::IsVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2145 · function

```
bool FLiveLinkClient::IsVirtualSubject(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 2145–2152

```
2147 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
2149   Возвращает SubjectItem->GetVirtualSubject() != nullptr
2151 Возвращает false
```

<a id="sym-73237"></a>

## FLiveLinkClient::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2154 · function

```
void FLiveLinkClient::OnPropertyChanged(FGuid InEntryGuid,const FPropertyChangedEvent & InPropertyChangedEvent)
```

AST · строки 2154–2161

```
2157 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2159   Вызывает SourceItem->Source->OnSettingsChanged(SourceItem->Setting.Get(), InPropertyChangedEvent)
```

<a id="sym-73238"></a>

## FLiveLinkClient::GetSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2163 · function

```
ULiveLinkSourceSettings * FLiveLinkClient::GetSourceSettings(const FGuid & InEntryGuid) const
```

AST · строки 2163–2170

```
2165 Если (const FLiveLinkCollectionSourceItem* SourceItem = Collection->FindSource(InEntryGuid))
2167   Возвращает SourceItem->Setting.Get()
2169 Возвращает nullptr
```

<a id="sym-73239"></a>

## FLiveLinkClient::GetSubjectSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2172 · function

```
UObject * FLiveLinkClient::GetSubjectSettings(const FLiveLinkSubjectKey & InSubjectKey) const
```

AST · строки 2172–2179

```
2174 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
2176   Возвращает SubjectItem->GetSettings()
2178 Возвращает nullptr
```

<a id="sym-73240"></a>

## FLiveLinkClient::GetSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2181 · function

```
const FLiveLinkStaticDataStruct * FLiveLinkClient::GetSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,bool bGetOverrideData) const
```

AST · строки 2181–2192

```
2183 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindSubject(InSubjectKey))
2185   Если (FLiveLinkSubject* LiveLinkSubject = SubjectItem->GetLiveSubject())
2187     Возвращает &LiveLinkSubject->GetStaticData(bGetOverrideData)
2191 Возвращает nullptr
```

<a id="sym-73241"></a>

## FLiveLinkClient::RegisterForFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2194 · function

```
void FLiveLinkClient::RegisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,const FOnLiveLinkSubjectStaticDataReceived::FDelegate & OnStaticDataReceived_AnyThread,const FOnLiveLinkSubjectFrameDataReceived::FDelegate & OnFrameDataReceived_AnyThread,FDelegateHandle & OutStaticDataReceivedHandle,FDelegateHandle & OutFrameDataReceivedHandle)
```

AST · строки 2194–2210

```
2196 Вызывает OutStaticDataReceivedHandle.Reset()
2197 Вызывает OutFrameDataReceivedHandle.Reset()
2199 Объявляет — FScopeLock Lock(&SubjectFrameReceivedHandleseCriticalSection);
2201 Объявляет — FSubjectFramesReceivedHandles& Handles = SubjectFrameReceivedHandles.FindOrAdd(InSubjectKey);
2202 Если (OnStaticDataReceived_AnyThread.IsBound())
2204   Записывает в OutStaticDataReceivedHandle значение Handles.OnStaticDataReceived.Add(OnStaticDataReceived_AnyThread)
2206 Если (OnFrameDataReceived_AnyThread.IsBound())
2208   Записывает в OutFrameDataReceivedHandle значение Handles.OnFrameDataReceived.Add(OnFrameDataReceived_AnyThread)
```

<a id="sym-73242"></a>

## FLiveLinkClient::UnregisterForFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2212 · function

```
void FLiveLinkClient::UnregisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,FDelegateHandle InStaticDataReceivedHandle,FDelegateHandle InFrameDataReceivedHandle)
```

AST · строки 2212–2221

```
2214 Объявляет — FScopeLock Lock(&SubjectFrameReceivedHandleseCriticalSection);
2216 Если (FSubjectFramesReceivedHandles* Handles = SubjectFrameReceivedHandles.Find(InSubjectKey))
2218   Вызывает Handles->OnStaticDataReceived.Remove(InStaticDataReceivedHandle)
2219   Вызывает Handles->OnFrameDataReceived.Remove(InFrameDataReceivedHandle)
```

<a id="sym-73243"></a>

## FLiveLinkClient::RegisterForSubjectFrames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2223 · function

```
bool FLiveLinkClient::RegisterForSubjectFrames(FLiveLinkSubjectName InSubjectName,const FOnLiveLinkSubjectStaticDataAdded::FDelegate & InOnStaticDataAdded,const FOnLiveLinkSubjectFrameDataAdded::FDelegate & InOnFrameDataAdded,FDelegateHandle & OutStaticDataAddedHandle,FDelegateHandle & OutFrameDataAddedHandle,TSubclassOf<ULiveLinkRole> & OutSubjectRole,FLiveLinkStaticDataStruct * OutStaticData)
```

AST · строки 2223–2253

```
2225 Если (const FLiveLinkCollectionSubjectItem* SubjectItem = Collection->FindEnabledSubject(InSubjectName))
2228   Объявляет — FSubjectFramesAddedHandles& Handles = SubjectFrameAddedHandles.FindOrAdd(InSubjectName);
2229   Записывает в OutStaticDataAddedHandle значение Handles.OnStaticDataAdded.Add(InOnStaticDataAdded)
2230   Записывает в OutFrameDataAddedHandle значение Handles.OnFrameDataAdded.Add(InOnFrameDataAdded)
2233   Записывает в OutSubjectRole значение SubjectItem->GetSubject()->GetRole()
2236   Если (OutStaticData)
2238     Объявляет — const FLiveLinkStaticDataStruct& CurrentStaticData = SubjectItem->GetSubject()->GetStaticData();
2239     Если (CurrentStaticData.IsValid())
2241       Вызывает OutStaticData->InitializeWith(CurrentStaticData)
2243     Иначе
2245       Вызывает OutStaticData->Reset()
2249   Возвращает true
2252 Возвращает false
```

<a id="sym-73244"></a>

## FLiveLinkClient::UnregisterSubjectFramesHandle

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2255 · function

```
void FLiveLinkClient::UnregisterSubjectFramesHandle(FLiveLinkSubjectName InSubjectName,FDelegateHandle InStaticDataReceivedHandle,FDelegateHandle InFrameDataReceivedHandle)
```

AST · строки 2255–2262

```
2257 Если (FSubjectFramesAddedHandles* Handles = SubjectFrameAddedHandles.Find(InSubjectName))
2259   Вызывает Handles->OnStaticDataAdded.Remove(InStaticDataReceivedHandle)
2260   Вызывает Handles->OnFrameDataAdded.Remove(InFrameDataReceivedHandle)
```

<a id="sym-73245"></a>

## FLiveLinkClient::OnLiveLinkSourcesChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2264 · function

```
FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkSourcesChanged()
```

Возвращает результат Collection->OnLiveLinkSourcesChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2264–2267

```
2266 Возвращает Collection->OnLiveLinkSourcesChanged()
```

<a id="sym-73246"></a>

## FLiveLinkClient::OnLiveLinkSubjectsChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2269 · function

```
FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkSubjectsChanged()
```

Возвращает результат Collection->OnLiveLinkSubjectsChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2269–2272

```
2271 Возвращает Collection->OnLiveLinkSubjectsChanged()
```

<a id="sym-73247"></a>

## FLiveLinkClient::OnLiveLinkSourceAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2274 · function

```
FOnLiveLinkSourceChangedDelegate & FLiveLinkClient::OnLiveLinkSourceAdded()
```

Возвращает результат Collection->OnLiveLinkSourceAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2274–2277

```
2276 Возвращает Collection->OnLiveLinkSourceAdded()
```

<a id="sym-73248"></a>

## FLiveLinkClient::OnLiveLinkSourceRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2279 · function

```
FOnLiveLinkSourceChangedDelegate & FLiveLinkClient::OnLiveLinkSourceRemoved()
```

Возвращает результат Collection->OnLiveLinkSourceRemoved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2279–2282

```
2281 Возвращает Collection->OnLiveLinkSourceRemoved()
```

<a id="sym-73249"></a>

## FLiveLinkClient::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2284 · function

```
FOnLiveLinkSubjectChangedDelegate & FLiveLinkClient::OnLiveLinkSubjectRemoved()
```

Возвращает результат Collection->OnLiveLinkSubjectRemoved без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2284–2287

```
2286 Возвращает Collection->OnLiveLinkSubjectRemoved()
```

<a id="sym-73250"></a>

## FLiveLinkClient::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2289 · function

```
FOnLiveLinkSubjectChangedDelegate & FLiveLinkClient::OnLiveLinkSubjectAdded()
```

Возвращает результат Collection->OnLiveLinkSubjectAdded без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2289–2292

```
2291 Возвращает Collection->OnLiveLinkSubjectAdded()
```

<a id="sym-73251"></a>

## FLiveLinkClient::OnLiveLinkSubjectStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2294 · function

```
FOnLiveLinkSubjectStateChanged & FLiveLinkClient::OnLiveLinkSubjectStateChanged()
```

Возвращает результат Collection->OnLiveLinkSubjectStateChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2294–2297

```
2296 Возвращает Collection->OnLiveLinkSubjectStateChanged()
```

<a id="sym-73252"></a>

## FLiveLinkClient::OnLiveLinkSubjectEnabledChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2299 · function

```
FOnLiveLinkSubjectEnabledDelegate & FLiveLinkClient::OnLiveLinkSubjectEnabledChanged()
```

Возвращает результат Collection->OnLiveLinkSubjectEnabledChanged без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2299–2302

```
2301 Возвращает Collection->OnLiveLinkSubjectEnabledChanged()
```

<a id="sym-73253"></a>

## FLiveLinkClient::OnLiveLinkSubjectEvaluated

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2305 · function

```
FOnLiveLinkSubjectEvaluated & FLiveLinkClient::OnLiveLinkSubjectEvaluated()
```

Границы Ctags · строки 2305–2308

```
2307 Возвращает OnLiveLinkSubjectEvaluatedDelegate
```

<a id="sym-73254"></a>

## FLiveLinkClient::UnregisterGlobalSubjectFramesDelegate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2311 · function

```
void FLiveLinkClient::UnregisterGlobalSubjectFramesDelegate(FDelegateHandle & InStaticDataAddedHandle,FDelegateHandle & InFrameDataAddedHandle,bool bUseUnmappedData)
```

AST · строки 2311–2326

```
2313 Если (FSubjectFramesAddedHandles* Handles = SubjectFrameAddedHandles.Find(UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN))
2315   Если (bUseUnmappedData)
2317     Вызывает Handles->OnUnmappedStaticDataAdded.Remove(InStaticDataAddedHandle)
2318     Вызывает Handles->OnUnmappedFrameDataAdded.Remove(InFrameDataAddedHandle)
2320   Иначе
2322     Вызывает Handles->OnStaticDataAdded.Remove(InStaticDataAddedHandle)
2323     Вызывает Handles->OnFrameDataAdded.Remove(InFrameDataAddedHandle)
```

<a id="sym-73255"></a>

## FLiveLinkClient::RegisterGlobalSubjectFramesDelegate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClient.cpp, строка 2328 · function

```
bool FLiveLinkClient::RegisterGlobalSubjectFramesDelegate(const FOnLiveLinkSubjectStaticDataAdded::FDelegate & InOnStaticDataAdded,const FOnLiveLinkSubjectFrameDataAdded::FDelegate & InOnFrameDataAdded,FDelegateHandle & OutStaticDataAddedHandle,FDelegateHandle & OutFrameDataAddedHandle,bool bUseUnmappedData)
```

AST · строки 2328–2337

```
2332 Объявляет — FSubjectFramesAddedHandles& Handles = SubjectFrameAddedHandles.FindOrAdd(UE::LiveLink::Private::ALL_SUBJECTS_DELEGATE_TOKEN);
2333 Записывает в OutStaticDataAddedHandle значение bUseUnmappedData ? Handles.OnUnmappedStaticDataAdded.Add(InOnStaticDataAdded) : Handles.OnStaticDataAdded.Add(InOnStaticDataAdded)
2334 Записывает в OutFrameDataAddedHandle значение bUseUnmappedData ? Handles.OnUnmappedFrameDataAdded.Add(InOnFrameDataAdded) : Handles.OnFrameDataAdded.Add(InOnFrameDataAdded)
2336 Возвращает true
```

<a id="sym-73256"></a>

## FLiveLinkClientReference::GetClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkClientReference.cpp, строка 10 · function

```
ILiveLinkClient * FLiveLinkClientReference::GetClient() const
```

AST · строки 10–24

```
13 Объявляет — static const bool bUseModularClientReference = GConfig->GetBoolOrDefault( TEXT("LiveLink"), TEXT("bUseModularClientReference"), false, GEngineIni);
16 Если (bUseModularClientReference)
18   Возвращает &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
20 Иначе
22   Возвращает FLiveLinkModule::LiveLinkClient_AnyThread
```

<a id="sym-73257"></a>

## ULiveLinkComponent::ULiveLinkComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkComponent.cpp, строка 12 · function

```
ULiveLinkComponent::ULiveLinkComponent()
```

AST · строки 12–19

```
13 Инициализирует — : bIsDirty(false)
15 Записывает в PrimaryComponentTick.bCanEverTick значение true
16 Записывает в PrimaryComponentTick.bStartWithTickEnabled значение true
17 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PrePhysics
18 Записывает в bTickInEditor значение true
```

<a id="sym-73258"></a>

## ULiveLinkComponent::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkComponent.cpp, строка 21 · function

```
void ULiveLinkComponent::OnRegister()
```

AST · строки 21–25

```
23 Записывает в bIsDirty значение true
24 Вызывает Super::OnRegister()
```

<a id="sym-73259"></a>

## ULiveLinkComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkComponent.cpp, строка 29 · function

```
void ULiveLinkComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 29–51

```
32 Если (bIsDirty)
34   Объявляет — TArray<USkeletalMeshComponent*> SkeletalMeshComponents;
35   Вызывает GetOwner()->GetComponents(SkeletalMeshComponents)
36   Перебор — for (USkeletalMeshComponent* SkeletalMeshComponent : SkeletalMeshComponents)
38     Вызывает SkeletalMeshComponent->SetUpdateAnimationInEditor(true)
40   Записывает в bIsDirty значение false
43 Если (OnLiveLinkUpdated.IsBound())
45   Объявляет — FEditorScriptExecutionGuard ScriptGuard;
47   Вызывает OnLiveLinkUpdated.Broadcast(DeltaTime)
50 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
```

<a id="sym-73260"></a>

## ULiveLinkComponent::HasLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkComponent.cpp, строка 53 · function

```
bool ULiveLinkComponent::HasLiveLinkClient()
```

AST · строки 53–65

```
55 Если (LiveLinkClient == nullptr)
57   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
58   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
60     Записывает в LiveLinkClient значение &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
64 Возвращает (LiveLinkClient != nullptr)
```

<a id="sym-73261"></a>

## ULiveLinkCustomTimeStep::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 19 · function

```
bool ULiveLinkCustomTimeStep::Initialize(UEngine * InEngine)
```

AST · строки 19–31

```
21 Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
22 Вызывает EventLiveLink->Reset()
24 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
25 Вызывает ModularFeatures.OnModularFeatureRegistered().AddUObject(this, &ULiveLinkCustomTimeStep::OnLiveLinkClientRegistered)
26 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddUObject(this, &ULiveLinkCustomTimeStep::OnLiveLinkClientUnregistered)
28 Вызывает InitLiveLinkClient()
30 Возвращает true
```

<a id="sym-73262"></a>

## ULiveLinkCustomTimeStep::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 33 · function

```
void ULiveLinkCustomTimeStep::Shutdown(UEngine * InEngine)
```

Передаёт управление UninitLiveLinkClient без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UninitLiveLinkClient()
```

<a id="sym-73263"></a>

## ULiveLinkCustomTimeStep::UpdateTimeStep

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 38 · function

```
bool ULiveLinkCustomTimeStep::UpdateTimeStep(UEngine * InEngine)
```

AST · строки 38–93

```
40 Объявляет — const bool bIsSequencer = bIsSequencerSourceAnyThread.load(std::memory_order_relaxed);
41 Объявляет — const bool bSynchronized = (State == ECustomTimeStepSynchronizationState::Synchronized);
44 Если (!bSynchronized || bIsSequencer)
46   Вызывает EventWaitForSync->Trigger()
48   Возвращает true
53 Записывает в bLockStepModeAnyThread значение bLockStepMode
54 Записывает в FrameRateDividerAnyThread значение FrameRateDivider
55 Записывает в TimeoutInSecondsAnyThread значение TimeoutInSeconds
58 Вызывает UpdateApplicationLastTime()
60 Объявляет — const double StartPlatformTime = FPlatformTime::Seconds();
62 Если (!WaitForSync())
64   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
65   Возвращает true
68 Объявляет — const double EndPlatformTime = FPlatformTime::Seconds();
70 Объявляет — const double ElapsedTimeWaitingForSync = EndPlatformTime - StartPlatformTime;
76 Записывает в LastSyncCountDelta значение SyncCount
78 Если (FrameRateDivider > 1)
80   Обновляет LastSyncCountDelta операцией -= с (LastSyncCountDelta % FrameRateDivider)
83 Обновляет SyncCount операцией -= с LastSyncCountDelta
87 Объявляет — const double TimeAfterSync = FApp::GetLastTime() + GetLastSyncCountDelta() * GetSyncRate().AsInterval();
88 Объявляет — const double TimeBeforeSync = TimeAfterSync - ElapsedTimeWaitingForSync;
90 Вызывает UpdateAppTimes(TimeBeforeSync, TimeAfterSync)
92 Возвращает false
```

<a id="sym-73264"></a>

## ULiveLinkCustomTimeStep::GetSynchronizationState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 95 · function

```
ECustomTimeStepSynchronizationState ULiveLinkCustomTimeStep::GetSynchronizationState() const
```

AST · строки 95–98

```
97 Возвращает State
```

<a id="sym-73265"></a>

## ULiveLinkCustomTimeStep::GetFixedFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 100 · function

```
FFrameRate ULiveLinkCustomTimeStep::GetFixedFrameRate() const
```

AST · строки 100–110

```
102 Объявляет — FFrameRate Rate = LiveLinkDataRate;
104 Если (FrameRateDivider > 1)
106   Обновляет Rate.Denominator операцией *= с FrameRateDivider
109 Возвращает Rate
```

<a id="sym-73266"></a>

## ULiveLinkCustomTimeStep::GetSyncRate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 112 · function

```
FFrameRate ULiveLinkCustomTimeStep::GetSyncRate() const
```

AST · строки 112–115

```
114 Возвращает LiveLinkDataRate
```

<a id="sym-73267"></a>

## ULiveLinkCustomTimeStep::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 117 · function

```
FString ULiveLinkCustomTimeStep::GetDisplayName() const
```

AST · строки 117–125

```
119 Объявляет — const FString PlainName = GetFName().GetPlainNameString();
120 Объявляет — const FText FrameRate = GetFixedFrameRate().ToPrettyText();
121 Объявляет — const int32 NameIndex = GetFName().GetNumber();
122 Объявляет — const FString& SubjectName = !SubjectKey.SubjectName.IsNone() ? SubjectKey.SubjectName.ToString() : LiveLinkCustomTimeStepUtils::NoSubjectSelected;
124 Возвращает FString::Printf(TEXT("%s %s - %s (%d)"), *PlainName, *FrameRate.ToString(), *SubjectName, NameIndex)
```

<a id="sym-73268"></a>

## ULiveLinkCustomTimeStep::GetLastSyncCountDelta

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 127 · function

```
uint32 ULiveLinkCustomTimeStep::GetLastSyncCountDelta() const
```

AST · строки 127–130

```
129 Возвращает LastSyncCountDelta
```

<a id="sym-73269"></a>

## ULiveLinkCustomTimeStep::IsLastSyncDataValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 132 · function

```
bool ULiveLinkCustomTimeStep::IsLastSyncDataValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–135

```
134 Возвращает true
```

<a id="sym-73270"></a>

## ULiveLinkCustomTimeStep::GetExpectedSyncCountDelta

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 137 · function

```
uint32 ULiveLinkCustomTimeStep::GetExpectedSyncCountDelta() const
```

Возвращает результат UGenlockedCustomTimeStep::GetExpectedSyncCountDelta без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–140

```
139 Возвращает UGenlockedCustomTimeStep::GetExpectedSyncCountDelta()
```

<a id="sym-73271"></a>

## ULiveLinkCustomTimeStep::WaitForSync

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 142 · function

```
bool ULiveLinkCustomTimeStep::WaitForSync()
```

AST · строки 142–148

```
144 Вызывает EventWaitForSync->Trigger()
146 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkCustomTimeStep::EventLiveLink->Wait)
147 Возвращает EventLiveLink->Wait(FTimespan(TimeoutInSeconds * ETimespan::TicksPerSecond))
```

<a id="sym-73272"></a>

## ULiveLinkCustomTimeStep::GetGenlockTriggerSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 150 · function

```
FQualifiedFrameTime ULiveLinkCustomTimeStep::GetGenlockTriggerSceneTime() const
```

AST · строки 150–154

```
152 Объявляет — FScopeLock Lock(&GenlockSceneTimeLock);
153 Возвращает GenlockTriggerSceneTime
```

<a id="sym-73273"></a>

## ULiveLinkCustomTimeStep::BeginDestroy

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 157 · function

```
void ULiveLinkCustomTimeStep::BeginDestroy()
```

AST · строки 157–161

```
159 Вызывает UninitLiveLinkClient()
160 Вызывает Super::BeginDestroy()
```

<a id="sym-73274"></a>

## ULiveLinkCustomTimeStep::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 164 · function

```
void ULiveLinkCustomTimeStep::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 164–182

```
166 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
168 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkCustomTimeStep, SubjectKey))
171   Если (RegisterForFrameDataReceivedHandle.IsValid() && RegisteredSubjectKey != SubjectKey)
173     Вызывает UnregisterLiveLinkSubject()
174     Вызывает RegisterLiveLinkSubject()
177   Иначе
177     Если (LiveLinkClient && LiveLinkClient->GetSubjectSettings(SubjectKey))
179       Вызывает OnLiveLinkSubjectAdded(SubjectKey)
```

<a id="sym-73275"></a>

## ULiveLinkCustomTimeStep::InitLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 185 · function

```
void ULiveLinkCustomTimeStep::InitLiveLinkClient()
```

AST · строки 185–202

```
187 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
189 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
191   Записывает в LiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
193   Вызывает LiveLinkClient->OnLiveLinkSubjectAdded().AddUObject(this, &ULiveLinkCustomTimeStep::OnLiveLinkSubjectAdded)
194   Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().AddUObject(this, &ULiveLinkCustomTimeStep::OnLiveLinkSubjectRemoved)
197   Если (LiveLinkClient->GetSubjectSettings(SubjectKey))
199     Вызывает OnLiveLinkSubjectAdded(SubjectKey)
```

<a id="sym-73276"></a>

## ULiveLinkCustomTimeStep::UninitLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 205 · function

```
void ULiveLinkCustomTimeStep::UninitLiveLinkClient()
```

AST · строки 205–216

```
207 Если (LiveLinkClient)
209   Вызывает UnregisterLiveLinkSubject()
211   Вызывает LiveLinkClient->OnLiveLinkSubjectAdded().RemoveAll(this)
212   Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().RemoveAll(this)
213   Записывает в LiveLinkClient значение nullptr
214   Записывает в State значение ECustomTimeStepSynchronizationState::Closed
```

<a id="sym-73277"></a>

## ULiveLinkCustomTimeStep::RegisterLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 219 · function

```
void ULiveLinkCustomTimeStep::RegisterLiveLinkSubject()
```

AST · строки 219–249

```
221 Записывает в RegisteredSubjectKey значение SubjectKey
223 Если (!LiveLinkClient)
225   Завершает вызов без значения
230 Объявляет — FText SourceType = LiveLinkClient->GetSourceType(SubjectKey.Source);
231 Объявляет — FString SourceTypeStr = SourceType.ToString();
232 Объявляет — bool bIsSequencer = SourceTypeStr.Contains(UE::LiveLink::SourceTypes::SequencerSourcePrefix, ESearchCase::IgnoreCase);
233 Вызывает bIsSequencerSourceAnyThread.store(bIsSequencer, std::memory_order_relaxed)
235 Если (bIsSequencer)
237   Вызывает UE_LOGF(LogLiveLink, Log, "Sequencer source registered for '%ls', so genlock will be bypassed to avoid deadlocks", *SubjectKey.SubjectName.ToString())
241 Объявляет — FDelegateHandle DummyStaticDelegateHandle;
243 Вызывает LiveLinkClient->RegisterForFrameDataReceived( RegisteredSubjectKey , FOnLiveLinkSubjectStaticDataReceived::FDelegate() , FOnLiveLinkSubjectFrameDataReceived::FDelegate::CreateUObject(this, &ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread) , DummyStaticDelegateHandle , RegisterForFrameDataReceivedHandle)
```

<a id="sym-73278"></a>

## ULiveLinkCustomTimeStep::UnregisterLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 252 · function

```
void ULiveLinkCustomTimeStep::UnregisterLiveLinkSubject()
```

AST · строки 252–273

```
254 Если (RegisterForFrameDataReceivedHandle.IsValid())
259   Вызывает bSkipLockStepWait.store(true, std::memory_order_release)
260   Вызывает SyncCount.store(0, std::memory_order_release)
261   Вызывает EventWaitForSync->Trigger()
263   Вызывает LiveLinkClient->UnregisterForFrameDataReceived(RegisteredSubjectKey, FDelegateHandle(), RegisterForFrameDataReceivedHandle)
264   Вызывает RegisterForFrameDataReceivedHandle.Reset()
266   Вызывает bSkipLockStepWait.store(false, std::memory_order_release)
270 Вызывает bIsSequencerSourceAnyThread.store(false, std::memory_order_relaxed)
272 Записывает в RegisteredSubjectKey значение FLiveLinkSubjectKey()
```

<a id="sym-73279"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkClientRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 276 · function

```
void ULiveLinkCustomTimeStep::OnLiveLinkClientRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 276–282

```
278 Если (Type == ILiveLinkClient::ModularFeatureName && !LiveLinkClient)
280   Вызывает InitLiveLinkClient()
```

<a id="sym-73280"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkClientUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 285 · function

```
void ULiveLinkCustomTimeStep::OnLiveLinkClientUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 285–292

```
287 Если (Type == ILiveLinkClient::ModularFeatureName && ModularFeature == LiveLinkClient)
289   Вызывает UninitLiveLinkClient()
290   Вызывает InitLiveLinkClient()
```

<a id="sym-73281"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 295 · function

```
void ULiveLinkCustomTimeStep::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 295–324

```
297 Если (InSubjectKey.SubjectName == SubjectKey.SubjectName)
300   Если (RegisteredSubjectKey.SubjectName == InSubjectKey.SubjectName && RegisteredSubjectKey.Source.IsValid())
302     Вызывает UnregisterLiveLinkSubject()
306   Объявляет — FLiveLinkSubjectKey OriginalConfiguredKey = SubjectKey;
309   Записывает в SubjectKey значение InSubjectKey
310   Вызывает RegisterLiveLinkSubject()
313   Если (State == ECustomTimeStepSynchronizationState::Error)
315     Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
319   Если (bIsSequencerSourceAnyThread.load(std::memory_order_relaxed))
321     Записывает в SubjectKey значение OriginalConfiguredKey
```

<a id="sym-73282"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 327 · function

```
void ULiveLinkCustomTimeStep::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 327–368

```
329 Если (InSubjectKey.SubjectName == RegisteredSubjectKey.SubjectName)
332   Объявляет — const bool bWasSequencerSource = bIsSequencerSourceAnyThread.load(std::memory_order_relaxed);
335   Вызывает UnregisterLiveLinkSubject()
338   Если (bWasSequencerSource && LiveLinkClient)
341     Если (LiveLinkClient->GetSubjectSettings(SubjectKey))
343       Вызывает UE_LOGF(LogLiveLink, Warning, "OnLiveLinkSubjectRemoved: Original external subject '%ls' found, re-registering", *SubjectKey.SubjectName.ToString())
347       Вызывает RegisterLiveLinkSubject()
350       Если (State == ECustomTimeStepSynchronizationState::Error)
352         Записывает в State значение ECustomTimeStepSynchronizationState::Synchronizing
355     Иначе
357       Вызывает UE_LOGF(LogLiveLink, Log, "OnLiveLinkSubjectRemoved: Original subject not found, entering Error state")
358       Записывает в State значение ECustomTimeStepSynchronizationState::Error
361   Иначе
364     Вызывает UE_LOGF(LogLiveLink, Log, "OnLiveLinkSubjectRemoved: External subject removed, entering Error state")
365     Записывает в State значение ECustomTimeStepSynchronizationState::Error
```

<a id="sym-73283"></a>

## ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkCustomTimeStep.cpp, строка 371 · function

```
void ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread(const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 371–507

```
373 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread)
379 Объявляет — const FLiveLinkFrameIdentifier FrameId = InFrameData.GetBaseData()->FrameId;
380 Объявляет — const FQualifiedFrameTime CurrentSceneTime = InFrameData.GetBaseData()->MetaData.SceneTime;
383 Если (State != ECustomTimeStepSynchronizationState::Synchronized)
385   Записывает в State значение ECustomTimeStepSynchronizationState::Synchronized
388   Записывает в LastFrameId значение FrameId - 1
391   Вызывает LastCapturedTimecodeFrameNumber.store(INDEX_NONE, std::memory_order_release)
392   Вызывает ReferenceFrameId.store(INDEX_NONE, std::memory_order_release)
396   Объявляет — const double SourceFPS = LiveLinkDataRate.AsDecimal();
397   Объявляет — const double TimecodeFPS = CurrentSceneTime.Rate.AsDecimal();
399   Если (SourceFPS > 0.0 && TimecodeFPS > 0.0)
401     Объявляет — const int32 FramesPerTC = FMath::Max(1, FMath::RoundToInt(SourceFPS / TimecodeFPS));
402     Вызывает FramesPerTimecodeAnyThread.store(FramesPerTC, std::memory_order_release)
404   Иначе
406     Вызывает UE_LOGF(LogLiveLink, Error, "LiveLinkCustomTimeStep: Invalid frame rates - SourceFPS=%.2f, TimecodeFPS=%.2f", SourceFPS, TimecodeFPS)
414 Если (LastFrameId >= FrameId)
416   Операция — SyncCount++
418 Иначе
420   Обновляет SyncCount операцией += с FrameId - LastFrameId
425 Объявляет — const FLiveLinkFrameIdentifier PrevFrameId = LastFrameId.load(std::memory_order_acquire);
426 Записывает в LastFrameId значение FrameId
430 Объявляет — const int32 CurrentTimecodeFrame = CurrentSceneTime.Time.FloorToFrame().Value;
431 Объявляет — const int32 PreviousTimecodeFrame = LastCapturedTimecodeFrameNumber.load(std::memory_order_acquire);
433 Объявляет — int32 RefFrameId = ReferenceFrameId.load(std::memory_order_acquire);
435 Объявляет — const int32 FramesPerTC = FramesPerTimecodeAnyThread.load(std::memory_order_acquire);
436 Объявляет — const int32 Divider = static_cast<int32>(FrameRateDividerAnyThread.load(std::memory_order_relaxed));
440 Если (RefFrameId == INDEX_NONE || CurrentTimecodeFrame != PreviousTimecodeFrame)
444   Объявляет — const bool bIsFirstFrame = (PrevFrameId == FrameId - 1) || (PrevFrameId == 0);
447   Если (CurrentTimecodeFrame != PreviousTimecodeFrame && bIsFirstFrame)
449     Вызывает ReferenceFrameId.store(FrameId, std::memory_order_release)
450     Вызывает LastCapturedTimecodeFrameNumber.store(CurrentTimecodeFrame, std::memory_order_release)
451     Записывает в RefFrameId значение FrameId
455     Объявляет — FScopeLock Lock(&GenlockSceneTimeLock);
456     Записывает в GenlockTriggerSceneTime значение CurrentSceneTime
459     Вызывает UE_LOGF(LogLiveLink, Verbose, "LiveLinkCustomTimeStep::OnLiveLinkFrameDataReceived_AnyThread FrameId=%d, TimecodeFrame=%d, SceneTimeFrame=%d", FrameId, CurrentTimecodeFrame, CurrentSceneTime.Time.FloorToFrame().Value)
466 Если (RefFrameId != INDEX_NONE && FramesPerTC > 0 && Divider > 0)
468   Объявляет — const int32 FrameOffset = static_cast<int32>(FrameId - RefFrameId);
471   Объявляет — const int32 CaptureStride = FMath::GreatestCommonDivisor(Divider, FramesPerTC);
473   Если (FrameOffset % CaptureStride == 0 && FrameOffset > 0)
477     Объявляет — FScopeLock Lock(&GenlockSceneTimeLock);
478     Записывает в GenlockTriggerSceneTime значение CurrentSceneTime
484 Если (SyncCount >= FrameRateDividerAnyThread)
486   Вызывает EventLiveLink->Trigger()
490   Если (bLockStepModeAnyThread && !IsInGameThread() && !bSkipLockStepWait.load(std::memory_order_acquire))
492     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(ULiveLinkCustomTimeStep::EventWaitForSync->Wait)
496     Объявляет — const FTimespan LockStepTimeout((TimeoutInSecondsAnyThread / 2) * ETimespan::TicksPerSecond);
498     Цикл с условием — while (SyncCount.load(std::memory_order_acquire) >= FrameRateDividerAnyThread.load(std::memory_order_relaxed))
500       Если (!EventWaitForSync->Wait(LockStepTimeout) || bSkipLockStepWait.load(std::memory_order_acquire))
502         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-73284"></a>

## FLiveLinkDebugCommand::FLiveLinkDebugCommand

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.cpp, строка 18 · function

```
FLiveLinkDebugCommand::FLiveLinkDebugCommand(FLiveLinkClient & InClient)
```

Границы Ctags · строки 18–28

```
27 Пустое тело функции.
```

<a id="sym-73285"></a>

## FLiveLinkDebugCommand::ShowDebugInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.cpp, строка 30 · function

```
void FLiveLinkDebugCommand::ShowDebugInfo()
```

AST · строки 30–59

```
32 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
33   Если (bRenderDebugInfo)
34     Завершает вызов без значения
36   Записывает в bRenderDebugInfo значение true
38   Ветка препроцессора — #if WITH_EDITOR
39     Если (FModuleManager::Get().IsModuleLoaded(LevelEditorName))
41       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorName);
42       Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveViewport();
43       Если (ActiveLevelViewport.IsValid())
45         Объявляет — TSharedRef<SLiveLinkDebugView> DebugView = SNew(SLiveLinkDebugView, &Client);
46         Записывает в DebugViewEditor значение DebugView
47         Вызывает ActiveLevelViewport->AddOverlayWidget(DebugView)
52   Если (GEngine && GEngine->GameViewport)
54     Объявляет — TSharedRef<SLiveLinkDebugView> DebugView = SNew(SLiveLinkDebugView, &Client);
55     Записывает в DebugViewGame значение DebugView
56     Вызывает GEngine->GameViewport->AddViewportWidgetContent(DebugView)
```

<a id="sym-73286"></a>

## FLiveLinkDebugCommand::HideDebugInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.cpp, строка 61 · function

```
void FLiveLinkDebugCommand::HideDebugInfo()
```

AST · строки 61–95

```
63 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
64   Если (!bRenderDebugInfo)
65     Завершает вызов без значения
67   Записывает в bRenderDebugInfo значение false
69   Ветка препроцессора — #if WITH_EDITOR
70     Если (FModuleManager::Get().IsModuleLoaded(LevelEditorName))
72       Объявляет — FLevelEditorModule& LevelEditorModule = FModuleManager::GetModuleChecked<FLevelEditorModule>(LevelEditorName);
73       Объявляет — TSharedPtr<IAssetViewport> ActiveLevelViewport = LevelEditorModule.GetFirstActiveViewport();
74       Если (ActiveLevelViewport.IsValid() && DebugViewEditor.IsValid())
76         Если (TSharedPtr<SLiveLinkDebugView> Pinned = DebugViewEditor.Pin())
78           Вызывает ActiveLevelViewport->RemoveOverlayWidget(Pinned->AsShared())
84   Если (GEngine && GEngine->GameViewport && DebugViewGame.IsValid())
86     Если (TSharedPtr<SLiveLinkDebugView> Pinned = DebugViewGame.Pin())
88       Вызывает GEngine->GameViewport->RemoveViewportWidgetContent(Pinned->AsShared())
92   Вызывает DebugViewEditor.Reset()
93   Вызывает DebugViewGame.Reset()
```

<a id="sym-73287"></a>

## FLiveLinkDebugCommand::FLiveLinkDebugCommand

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.h, строка 14 · prototype

```
FLiveLinkDebugCommand::FLiveLinkDebugCommand(FLiveLinkClient & InClient)
```

[Разбор связанной реализации](symbols-0074.md#sym-73284)

<a id="sym-73288"></a>

## FLiveLinkDebugCommand::ShowDebugInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.h, строка 17 · prototype

```
void FLiveLinkDebugCommand::ShowDebugInfo()
```

[Разбор связанной реализации](symbols-0074.md#sym-73285)

<a id="sym-73289"></a>

## FLiveLinkDebugCommand::HideDebugInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugCommand.h, строка 18 · prototype

```
void FLiveLinkDebugCommand::HideDebugInfo()
```

[Разбор связанной реализации](symbols-0074.md#sym-73286)

<a id="sym-73290"></a>

## FLiveLinkDebugUIEntry::FLiveLinkDebugUIEntry

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 27 · function

```
FLiveLinkDebugUIEntry::FLiveLinkDebugUIEntry(FLiveLinkSubjectKey InSubjectKey,FLiveLinkClient * InClient)
```

AST · строки 27–30

```
28 Инициализирует — : SubjectKey(InSubjectKey) , Client(InClient)
30 Пустое тело функции.
```

<a id="sym-73291"></a>

## FLiveLinkDebugUIEntry::IsSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 32 · function

```
bool FLiveLinkDebugUIEntry::IsSubject() const
```

AST · строки 32–32

```
32 Возвращает !SubjectKey.SubjectName.IsNone()
```

<a id="sym-73292"></a>

## FLiveLinkDebugUIEntry::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 33 · function

```
bool FLiveLinkDebugUIEntry::IsSubjectEnabled() const
```

Возвращает результат Client->IsSubjectEnabled с аргументами SubjectKey, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает Client->IsSubjectEnabled(SubjectKey, true)
```

<a id="sym-73293"></a>

## FLiveLinkDebugUIEntry::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 34 · function

```
bool FLiveLinkDebugUIEntry::IsSubjectValid() const
```

Возвращает результат Client->IsSubjectValid с аргументами SubjectKey.SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает Client->IsSubjectValid(SubjectKey.SubjectName)
```

<a id="sym-73294"></a>

## FLiveLinkDebugUIEntry::IsSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 35 · function

```
bool FLiveLinkDebugUIEntry::IsSource() const
```

Возвращает результат SubjectKey.SubjectName.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает SubjectKey.SubjectName.IsNone()
```

<a id="sym-73295"></a>

## FLiveLinkDebugUIEntry::IsSourceValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 36 · function

```
bool FLiveLinkDebugUIEntry::IsSourceValid() const
```

Возвращает результат Client->IsSourceStillValid с аргументами SubjectKey.Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–36

```
36 Возвращает Client->IsSourceStillValid(SubjectKey.Source)
```

<a id="sym-73296"></a>

## FLiveLinkDebugUIEntry::IsPaused

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 37 · function

```
bool FLiveLinkDebugUIEntry::IsPaused() const
```

AST · строки 37–37

```
37 Возвращает Client->GetSubjectState(SubjectKey.SubjectName) == ELiveLinkSubjectState::Paused
```

<a id="sym-73297"></a>

## FLiveLinkDebugUIEntry::GetItemText

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 39 · function

```
FText FLiveLinkDebugUIEntry::GetItemText() const
```

AST · строки 39–49

```
41 Если (IsSource())
43   Возвращает Client->GetSourceType(SubjectKey.Source)
45 Иначе
47   Возвращает FText::FromName(SubjectKey.SubjectName)
```

<a id="sym-73298"></a>

## SLiveLinkDebugView::Construct

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 57 · function

```
void SLiveLinkDebugView::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

AST · строки 57–95

```
59 Вызывает check(InClient)
60 Записывает в Client значение InClient
63 Вызывает SetVisibility(EVisibility::HitTestInvisible)
65 Записывает в BackgroundBrushSource значение MakeShared<FSlateColorBrush>(BackgroundColorSource)
66 Записывает в BackgroundBrushSubject значение MakeShared<FSlateColorBrush>(BackgroundColorSubject)
68 Вызывает RefreshSourceItems()
70 Вызывает Client->OnLiveLinkSourcesChanged().AddSP(this, &SLiveLinkDebugView::HandleSourcesChanged)
71 Вызывает Client->OnLiveLinkSubjectsChanged().AddSP(this, &SLiveLinkDebugView::HandleSourcesChanged)
73 Вызывает SAssignNew(DebugItemView, SListView<FLiveLinkDebugUIEntryPtr>) .ListItemsSource(&DebugItemData) .SelectionMode(ESelectionMode::None) .OnGenerateRow(this, &SLiveLinkDebugView::GenerateRow)
78 Если (TSharedPtr<FSlateStyleSet> Style = ILiveLinkModule::Get().GetStyle())
80   Записывает в ValidBrush значение Style->GetBrush("LiveLink.Subject.Okay")
81   Записывает в InvalidBrush значение Style->GetBrush("LiveLink.Subject.Warning")
82   Записывает в PausedBrush значение Style->GetBrush("LiveLink.Subject.Paused")
85 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ DebugItemView.ToSharedRef() ] ]
```

<a id="sym-73299"></a>

## SLiveLinkDebugView::~SLiveLinkDebugView

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 97 · function

```
SLiveLinkDebugView::~SLiveLinkDebugView()
```

AST · строки 97–103

```
99 Если (Client)
101   Вызывает Client->OnLiveLinkSourcesChanged().RemoveAll(this)
```

<a id="sym-73300"></a>

## SLiveLinkDebugView::GenerateRow

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 105 · function

```
TSharedRef<ITableRow> SLiveLinkDebugView::GenerateRow(FLiveLinkDebugUIEntryPtr Data,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 105–138

```
107 Объявляет — const int Indentation = Data->IsSource() ? IndentationSource : IndentationSubject;
108 Объявляет — const int TextSize = Data->IsSource() ? GetDefault<ULiveLinkSettings>()->TextSizeSource : GetDefault<ULiveLinkSettings>()->TextSizeSubject;
109 Объявляет — FSlateColorBrush* BgBrush = Data->IsSource() ? BackgroundBrushSource.Get() : BackgroundBrushSubject.Get();
111 Возвращает SNew(STableRow<FLiveLinkDebugUIEntryPtr>, OwnerTable) [ SNew(SBorder) .BorderImage(BgBrush) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .MaxWidth(20.0f) .Padding(4, 0, 6, 0) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SImage) .Image(this, &SLiveLinkDebugView::GetSubjectIcon, Data) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(Indentation, 0, 0, 0) [ SNew(STextBlock) .Font(FCoreStyle::GetDefaultFontStyle("Regular", TextSize)) .Text(Data.Get(), &FLiveLinkDebugUIEntry::GetItemText) ] ] ]
```

<a id="sym-73301"></a>

## SLiveLinkDebugView::HandleSourcesChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 140 · function

```
void SLiveLinkDebugView::HandleSourcesChanged()
```

AST · строки 140–144

```
142 Вызывает RefreshSourceItems()
143 Вызывает DebugItemView->RebuildList()
```

<a id="sym-73302"></a>

## SLiveLinkDebugView::RefreshSourceItems

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 146 · function

```
void SLiveLinkDebugView::RefreshSourceItems()
```

AST · строки 146–163

```
148 Вызывает DebugItemData.Reset()
150 Перебор — for (FGuid SourceGuid : Client->GetDisplayableSources())
152   Вызывает DebugItemData.Add(MakeShared<FLiveLinkDebugUIEntry>(FLiveLinkSubjectKey(SourceGuid, FName()), Client))
154   Объявляет — const TArray<FLiveLinkSubjectKey> Subjects = Client->GetSubjects(true, true);
155   Перебор — for (const FLiveLinkSubjectKey& SubjectKey : Subjects)
157     Если (SubjectKey.Source == SourceGuid)
159       Вызывает DebugItemData.Add(MakeShared<FLiveLinkDebugUIEntry>(SubjectKey, Client))
```

<a id="sym-73303"></a>

## SLiveLinkDebugView::GetSubjectIcon

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.cpp, строка 165 · function

```
const FSlateBrush * SLiveLinkDebugView::GetSubjectIcon(FLiveLinkDebugUIEntryPtr SubjectEntry) const
```

AST · строки 165–186

```
167 Объявляет — const FSlateBrush* IconBrush = nullptr;
169 Если (SubjectEntry->IsSubjectEnabled())
171   Если (!SubjectEntry->IsPaused())
173     Записывает в IconBrush значение SubjectEntry->IsSubjectValid() ? ValidBrush : InvalidBrush
175   Иначе
177     Записывает в IconBrush значение PausedBrush
180 Иначе
182   Записывает в IconBrush значение DisabledBrush
185 Возвращает IconBrush
```

<a id="sym-73304"></a>

## SLiveLinkDebugView::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 20 · function

```
SLiveLinkDebugView::SLATE_BEGIN_ARGS(SLiveLinkDebugView)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-73305"></a>

## SLiveLinkDebugView::~SLiveLinkDebugView

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 23 · prototype

```
SLATE_END_ARGS () SLiveLinkDebugView::~SLiveLinkDebugView()
```

Реализация для этой записи пока не установлена.

<a id="sym-73306"></a>

## SLiveLinkDebugView::Construct

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 25 · prototype

```
void SLiveLinkDebugView::Construct(const FArguments & Args,FLiveLinkClient * InClient)
```

[Разбор связанной реализации](symbols-0074.md#sym-73298)

<a id="sym-73307"></a>

## SLiveLinkDebugView::GenerateRow

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 28 · prototype

```
TSharedRef<ITableRow> SLiveLinkDebugView::GenerateRow(FLiveLinkDebugUIEntryPtr Data,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0074.md#sym-73300)

<a id="sym-73308"></a>

## SLiveLinkDebugView::HandleSourcesChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 29 · prototype

```
void SLiveLinkDebugView::HandleSourcesChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73301)

<a id="sym-73309"></a>

## SLiveLinkDebugView::RefreshSourceItems

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 30 · prototype

```
void SLiveLinkDebugView::RefreshSourceItems()
```

[Разбор связанной реализации](symbols-0074.md#sym-73302)

<a id="sym-73310"></a>

## SLiveLinkDebugView::GetSubjectIcon

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkDebugView.h, строка 32 · prototype

```
const FSlateBrush * SLiveLinkDebugView::GetSubjectIcon(FLiveLinkDebugUIEntryPtr SubjectEntry) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73303)

Комментарий исходника

```
Get the subject icon according to the subject's status.
```

<a id="sym-73311"></a>

## FLiveLinkHeartbeatEmitter::FHeartbeatRecipient::operator ==

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 12 · function

```
bool FLiveLinkHeartbeatEmitter::FHeartbeatRecipient::operator ==(const FLiveLinkHeartbeatEmitter::FHeartbeatRecipient & other) const
```

Границы Ctags · строки 12–15

```
14 Возвращает other.MessageEndpoint == this->MessageEndpoint && other.ConnectionAddress == this->ConnectionAddress
```

<a id="sym-73312"></a>

## FLiveLinkHeartbeatEmitter::FLiveLinkHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 18 · function

```
FLiveLinkHeartbeatEmitter::FLiveLinkHeartbeatEmitter()
```

AST · строки 18–24

```
19 Инициализирует — : bIsRunning(false) , HeartbeatFrequencyInMs(GetDefault<ULiveLinkSettings>()->GetMessageBusHeartbeatFrequency() * 1000.0f) , HeartbeatEvent(nullptr)
22 Пустое тело функции.
```

<a id="sym-73313"></a>

## FLiveLinkHeartbeatEmitter::~FLiveLinkHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 26 · prototype

```
FLiveLinkHeartbeatEmitter::~FLiveLinkHeartbeatEmitter()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73314"></a>

## FLiveLinkHeartbeatEmitter::StartHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 28 · function

```
void FLiveLinkHeartbeatEmitter::StartHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

AST · строки 28–40

```
30 Если (!bIsRunning)
32   Записывает в bIsRunning значение true
33   Записывает в HeartbeatEvent значение FGenericPlatformProcess::GetSynchEventFromPool()
34   Вызывает check(HeartbeatEvent)
35   Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("LiveLinkHeartbeatEmitter")))
38 Объявляет — FScopeLock Lock(&CriticalSection);
39 Вызывает HeartbeatRecipients.Add({ MessageEndpoint, RecipientAddress })
```

<a id="sym-73315"></a>

## FLiveLinkHeartbeatEmitter::StopHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 42 · function

```
void FLiveLinkHeartbeatEmitter::StopHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

AST · строки 42–46

```
44 Объявляет — FScopeLock Lock(&CriticalSection);
45 Вызывает HeartbeatRecipients.Remove({ MessageEndpoint, RecipientAddress })
```

<a id="sym-73316"></a>

## FLiveLinkHeartbeatEmitter::Run

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 48 · function

```
uint32 FLiveLinkHeartbeatEmitter::Run()
```

AST · строки 48–69

```
50 Цикл с условием — while (bIsRunning)
52   Вызывает check(HeartbeatEvent)
53   Вызывает HeartbeatEvent->Wait(HeartbeatFrequencyInMs)
55   Объявляет — FScopeLock Lock(&CriticalSection);
56   Если (bIsRunning)
58     Перебор — for (const FHeartbeatRecipient& Recipient : HeartbeatRecipients)
60       Если (TSharedPtr<FMessageEndpoint, ESPMode::ThreadSafe> MessageEndpoint = Recipient.MessageEndpoint.Pin())
62         Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FLiveLinkHeartbeatMessage>(), Recipient.ConnectionAddress)
68 Возвращает 0
```

<a id="sym-73317"></a>

## FLiveLinkHeartbeatEmitter::Exit

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.cpp, строка 71 · function

```
void FLiveLinkHeartbeatEmitter::Exit()
```

AST · строки 71–96

```
73 Если (!bIsRunning)
75   Завершает вызов без значения
78 Записывает в bIsRunning значение false
80 Объявляет — FScopeLock Lock(&CriticalSection);
81 Вызывает HeartbeatRecipients.Empty()
84 Если (HeartbeatEvent)
86   Вызывает HeartbeatEvent->Trigger()
89 Вызывает Thread->WaitForCompletion()
91 Если (HeartbeatEvent)
93   Вызывает FGenericPlatformProcess::ReturnSynchEventToPool(HeartbeatEvent)
94   Записывает в HeartbeatEvent значение nullptr
```

<a id="sym-73318"></a>

## FLiveLinkHeartbeatEmitter::FLiveLinkHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 25 · prototype

```
FLiveLinkHeartbeatEmitter::FLiveLinkHeartbeatEmitter()
```

[Разбор связанной реализации](symbols-0074.md#sym-73312)

<a id="sym-73319"></a>

## FLiveLinkHeartbeatEmitter::~FLiveLinkHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 26 · prototype

```
FLiveLinkHeartbeatEmitter::~FLiveLinkHeartbeatEmitter()
```

[Разбор связанной реализации](symbols-0074.md#sym-73313)

<a id="sym-73320"></a>

## FLiveLinkHeartbeatEmitter::StartHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 33 · prototype

```
void FLiveLinkHeartbeatEmitter::StartHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

[Разбор связанной реализации](symbols-0074.md#sym-73314)

Комментарий исходника

```
Start sending a heartbeat to the specified Recipient by using the given MessageEndpoint.
@note This will spawn a new thread when first called.
@note It is assumed that each source that sends out heartbeats has its own MessageEndpoint.
```

<a id="sym-73321"></a>

## FLiveLinkHeartbeatEmitter::StopHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 38 · prototype

```
void FLiveLinkHeartbeatEmitter::StopHeartbeat(const FMessageAddress & RecipientAddress,const TSharedPtr<FMessageEndpoint,ESPMode::ThreadSafe> & MessageEndpoint)
```

[Разбор связанной реализации](symbols-0074.md#sym-73315)

Комментарий исходника

```
Stop sending a heartbeat to the specified Recipient.
```

<a id="sym-73322"></a>

## FLiveLinkHeartbeatEmitter::Run

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 44 · prototype

```
uint32 FLiveLinkHeartbeatEmitter::Run()
```

[Разбор связанной реализации](symbols-0074.md#sym-73316)

Комментарий исходника

```
FRunnable Interface
```

<a id="sym-73323"></a>

## FLiveLinkHeartbeatEmitter::Exit

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 45 · prototype

```
void FLiveLinkHeartbeatEmitter::Exit()
```

[Разбор связанной реализации](symbols-0074.md#sym-73317)

<a id="sym-73324"></a>

## FLiveLinkHeartbeatEmitter::FHeartbeatRecipient::operator ==

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHeartbeatEmitter.h, строка 53 · prototype

```
bool FLiveLinkHeartbeatEmitter::FHeartbeatRecipient::operator ==(const FHeartbeatRecipient & other) const
```

Реализация для этой записи пока не установлена.

<a id="sym-73325"></a>

## UE::Private::Utils::ValidateOutboundName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHubSubjectSettings.cpp, строка 16 · function

```
bool UE::Private::Utils::ValidateOutboundName(const FString & SubjectName,FName PreviousOutboundName,const FString & InOutboundNameCandidate)
```

AST · строки 16–32

```
18 Если (InOutboundNameCandidate.IsEmpty() || FName(InOutboundNameCandidate) == NAME_None)
20   Возвращает false
23 Если (InOutboundNameCandidate == SubjectName)
25   Возвращает true
28 Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
31 Возвращает LiveLinkClient->GetSubjectRole_AnyThread(FLiveLinkSubjectName(*InOutboundNameCandidate)).Get() == nullptr
```

<a id="sym-73326"></a>

## ULiveLinkHubSubjectSettings::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHubSubjectSettings.cpp, строка 35 · function

```
void ULiveLinkHubSubjectSettings::Initialize(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 35–47

```
37 Если (Key != InSubjectKey)
39   Объявляет — ILiveLinkClient* LiveLinkClient = &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
40   Записывает в SubjectName значение InSubjectKey.SubjectName.ToString()
41   Записывает в Key значение InSubjectKey
43   Записывает в OutboundName значение SubjectName
45   Записывает в Source значение LiveLinkClient->GetSourceType(InSubjectKey.Source).ToString()
```

<a id="sym-73327"></a>

## ULiveLinkHubSubjectSettings::PreEditChange

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHubSubjectSettings.cpp, строка 50 · function

```
void ULiveLinkHubSubjectSettings::PreEditChange(FProperty * PropertyAboutToChange)
```

AST · строки 50–58

```
52 Вызывает Super::PreEditChange(PropertyAboutToChange)
54 Если (PropertyAboutToChange && PropertyAboutToChange->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, OutboundName))
56   Записывает в PreviousOutboundName значение *OutboundName
```

<a id="sym-73328"></a>

## ULiveLinkHubSubjectSettings::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkHubSubjectSettings.cpp, строка 60 · function

```
void ULiveLinkHubSubjectSettings::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 60–119

```
62 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
64 Объявляет — const bool bIsInLiveLinkHubApp = GConfig->GetBoolOrDefault(TEXT("LiveLink"), TEXT("bCreateLiveLinkHubInstance"), false, GEngineIni);
66 Если (!bIsInLiveLinkHubApp)
69   Завершает вызов без значения
72 Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, OutboundName))
74   Если (PreviousOutboundName != *OutboundName)
76     Если (UE::Private::Utils::ValidateOutboundName(SubjectName, PreviousOutboundName, OutboundName))
79       Объявляет — FLiveLinkModule& LiveLinkModule = FModuleManager::Get().GetModuleChecked<FLiveLinkModule>("LiveLink");
80       Вызывает LiveLinkModule.OnSubjectOutboundNameModified().Broadcast(Key, PreviousOutboundName.ToString(), OutboundName)
82     Иначе
84       Записывает в OutboundName значение PreviousOutboundName.ToString()
88 Иначе
88   Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, Translators) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, PreProcessors) || PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, Remapper))
92     Объявляет — FLiveLinkClient* LiveLinkClient = static_cast<FLiveLinkClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
93     Вызывает LiveLinkClient->CacheSubjectSettings(Key, this)
95   Иначе
95     Если (PropertyChangedEvent.GetPropertyName() == GET_MEMBER_NAME_CHECKED(ULiveLinkHubSubjectSettings, TranslatorsProxy))
97       Вызывает Translators.Reset(1)
98       Если (TranslatorsProxy)
100         Вызывает Translators.Add(TranslatorsProxy)
103       Вызывает ValidateProcessors()
106       Если (Translators.Num())
108         Записывает в TranslatorsProxy значение Translators[0]
110       Иначе
112         Записывает в TranslatorsProxy значение nullptr
116       Объявляет — FLiveLinkClient* LiveLinkClient = static_cast<FLiveLinkClient*>(&IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName));
117       Вызывает LiveLinkClient->CacheSubjectSettings(Key, this)
```

<a id="sym-73329"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 14 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkLogInstance)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-73330"></a>

## LiveLinkLogDetail::__anonf62caa2f0102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 27 · function

```
LiveLinkLogDetail::__anonf62caa2f0102(const TArray<FString>& Args)
```

Лямбда AST · строки 27–32

```
26 Захват лямбды — []
28 Если (Args.Num() > 0)
30   Вызывает FLiveLinkLogInstance::SetEnableMessage(*(Args[0]), true)
```

<a id="sym-73331"></a>

## LiveLinkLogDetail::__anonf62caa2f0202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 40 · function

```
LiveLinkLogDetail::__anonf62caa2f0202(const TArray<FString>& Args)
```

Лямбда AST · строки 40–45

```
39 Захват лямбды — []
41 Если (Args.Num() > 0)
43   Вызывает FLiveLinkLogInstance::SetEnableMessage(*(Args[0]), false)
```

<a id="sym-73332"></a>

## LiveLinkLogDetail::__anonf62caa2f0302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 54 · function

```
LiveLinkLogDetail::__anonf62caa2f0302(const TArray<FString>& Args)
```

Лямбда AST · строки 54–63

```
53 Захват лямбды — []
55 Если (Args.Num() > 0)
57   Вызывает FLiveLinkLogInstance::SetSilent(Args[0].ToBool())
59 Иначе
61   Вызывает FLiveLinkLogInstance::SetSilent(true)
```

<a id="sym-73333"></a>

## LiveLinkLogDetail::__anonf62caa2f0402

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 72 · function

```
LiveLinkLogDetail::__anonf62caa2f0402(const TArray<FString>& Args)
```

Лямбда AST · строки 72–81

```
71 Захват лямбды — []
73 Если (Args.Num() > 0)
75   Вызывает FLiveLinkLogInstance::SetLogRepeatedMessage(Args[0].ToBool())
77 Иначе
79   Вызывает FLiveLinkLogInstance::SetLogRepeatedMessage(true)
```

<a id="sym-73334"></a>

## FLiveLinkLogInstance::CreateInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 87 · function

```
void FLiveLinkLogInstance::CreateInstance()
```

AST · строки 87–97

```
89 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkLogInstance)
90 Вызывает ensure(FLiveLinkLog::Instance == nullptr)
91 Если (FLiveLinkLog::Instance)
93   Вызывает DestroyInstance()
95 Записывает в LiveLinkLogDetail::PrivateInstance значение new FLiveLinkLogInstance
96 Вызывает FLiveLinkLog::Instance.Reset(LiveLinkLogDetail::PrivateInstance)
```

<a id="sym-73335"></a>

## FLiveLinkLogInstance::DestroyInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 100 · function

```
void FLiveLinkLogInstance::DestroyInstance()
```

AST · строки 100–107

```
102 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkLogInstance)
103 Вызывает ensure(FLiveLinkLog::Instance)
104 Вызывает FLiveLinkLog::Instance.Reset()
105 Записывает в FLiveLinkLog::Instance значение nullptr
106 Записывает в LiveLinkLogDetail::PrivateInstance значение nullptr
```

<a id="sym-73336"></a>

## FLiveLinkLogInstance::IsMessageEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 110 · function

```
bool FLiveLinkLogInstance::IsMessageEnabled(FName MessageID)
```

AST · строки 110–117

```
112 Если (FLiveLinkLog::Instance && FLiveLinkLog::Instance.Get() == LiveLinkLogDetail::PrivateInstance)
114   Возвращает LiveLinkLogDetail::PrivateInstance->IsMessageEnabled_Internal(MessageID)
116 Возвращает false
```

<a id="sym-73337"></a>

## FLiveLinkLogInstance::SetEnableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 120 · function

```
void FLiveLinkLogInstance::SetEnableMessage(FName MessageID,bool bEnabled)
```

AST · строки 120–126

```
122 Если (FLiveLinkLog::Instance && FLiveLinkLog::Instance.Get() == LiveLinkLogDetail::PrivateInstance)
124   Возвращает LiveLinkLogDetail::PrivateInstance->SetEnableMessage_Internal(MessageID, bEnabled)
```

<a id="sym-73338"></a>

## FLiveLinkLogInstance::SetSilent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 129 · function

```
void FLiveLinkLogInstance::SetSilent(bool bInSilentMode)
```

AST · строки 129–135

```
131 Если (FLiveLinkLog::Instance && FLiveLinkLog::Instance.Get() == LiveLinkLogDetail::PrivateInstance)
133   Записывает в LiveLinkLogDetail::PrivateInstance->bSilentMode значение bInSilentMode
```

<a id="sym-73339"></a>

## FLiveLinkLogInstance::SetLogRepeatedMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 138 · function

```
void FLiveLinkLogInstance::SetLogRepeatedMessage(bool bInLog)
```

AST · строки 138–144

```
140 Если (FLiveLinkLog::Instance && FLiveLinkLog::Instance.Get() == LiveLinkLogDetail::PrivateInstance)
142   Записывает в LiveLinkLogDetail::PrivateInstance->bLogAllRepeatableMessage значение bInLog
```

<a id="sym-73340"></a>

## FLiveLinkLogInstance::FLiveLinkLogInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 147 · function

```
FLiveLinkLogInstance::FLiveLinkLogInstance()
```

AST · строки 147–168

```
148 Инициализирует — : ErrorCount(0) , WarningCount(0) , InfoCount(0)
152 Объявляет — const FDateTime DateTime = FDateTime::Now();
153 Объявляет — double HighPerformanceClock = FPlatformTime::Seconds();
154 Объявляет — const FTimespan Timespan = DateTime.GetTimeOfDay();
155 Записывает в HighPerformanceClockDelta значение Timespan.GetTotalSeconds() - HighPerformanceClock
157 Ветка препроцессора — #if WITH_EDITOR
158   Объявляет — const FName LogName = "Live Link";
159   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
160   Объявляет — FMessageLogInitializationOptions LogInitOptions;
161   Вызывает MessageLogModule.RegisterLogListing(LogName, LOCTEXT("LogLiveLink", "LiveLink"), LogInitOptions)
162   Записывает в LogListing значение MessageLogModule.GetLogListing(LogName)
163   Вызывает LogListing->OnSelectionChanged().AddRaw(this, &FLiveLinkLogInstance::OnSelectionChanged)
164   Вызывает LogListing->OnDataChanged().AddRaw(this, &FLiveLinkLogInstance::OnDataChanged)
166   Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FLiveLinkLogInstance::Update)
```

<a id="sym-73341"></a>

## FLiveLinkLogInstance::~FLiveLinkLogInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 171 · function

```
FLiveLinkLogInstance::~FLiveLinkLogInstance()
```

AST · строки 171–178

```
173 Ветка препроцессора — #if WITH_EDITOR
174   Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
175   Вызывает LogListing->OnDataChanged().RemoveAll(this)
176   Вызывает LogListing->OnSelectionChanged().RemoveAll(this)
```

<a id="sym-73342"></a>

## FLiveLinkLogInstance::SetEnableMessage_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 181 · function

```
void FLiveLinkLogInstance::SetEnableMessage_Internal(FName MessageID,bool bEnabled)
```

AST · строки 181–194

```
183 Если (!MessageID.IsNone())
185   Если (bEnabled)
187     Вызывает DisabledMessages.RemoveSingleSwap(MessageID)
189   Иначе
191     Вызывает DisabledMessages.AddUnique(MessageID)
```

<a id="sym-73343"></a>

## FLiveLinkLogInstance::GetOccurrence

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 197 · function

```
TPair<int32,FTimespan> FLiveLinkLogInstance::GetOccurrence(FName MessageID,FLiveLinkSubjectKey SubjectKey) const
```

AST · строки 197–206

```
199 Объявляет — FScopeLock Lock(&CriticalSection);
200 Объявляет — const FRepeatableMessage* FoundRepeatableMessage = FindRepeatableMessage(MessageID, SubjectKey);
201 Если (FoundRepeatableMessage)
203   Возвращает TPair<int32, FTimespan>(FoundRepeatableMessage->Data->Occurrence.Load(), FoundRepeatableMessage->Data->LastTimeOccured.Load())
205 Возвращает TPair<int32, FTimespan>(0, FTimespan(0))
```

<a id="sym-73344"></a>

## FLiveLinkLogInstance::GetSelectedOccurrence

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 209 · function

```
TPair<int32,FTimespan> FLiveLinkLogInstance::GetSelectedOccurrence() const
```

AST · строки 209–216

```
211 Ветка препроцессора — #if WITH_EDITOR
212   Возвращает SelectedMessageOccurrence
213   Ветка препроцессора — #else
214     Возвращает TPair<int32, FTimespan>(0, FTimespan(0))
```

<a id="sym-73345"></a>

## FLiveLinkLogInstance::GetLogCount

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 219 · function

```
void FLiveLinkLogInstance::GetLogCount(int32 & OutErrorCount,int32 & OutWarningCount,int32 & OutInfoCount) const
```

AST · строки 219–224

```
221 Записывает в OutErrorCount значение ErrorCount
222 Записывает в OutWarningCount значение WarningCount
223 Записывает в OutInfoCount значение InfoCount
```

<a id="sym-73346"></a>

## FLiveLinkLogInstance::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 227 · function

```
void FLiveLinkLogInstance::Update()
```

AST · строки 227–237

```
229 Ветка препроцессора — #if WITH_EDITOR
230   Объявляет — FScopeLock Lock(&CriticalSection);
231   Перебор — for (TSharedRef<FTokenizedMessage>& TokenizedMessage : ToUpdateMessages)
233     Вызывает LogListing->AddMessage(TokenizedMessage)
236 Вызывает ToUpdateMessages.Reset()
```

<a id="sym-73347"></a>

## FLiveLinkLogInstance::LogMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 240 · function

```
void FLiveLinkLogInstance::LogMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

AST · строки 240–305

```
242 Ветка препроцессора — #if WITH_EDITOR
243   Если (GIsEditor)
245     Вызывает CreateTokenizedMessage(Severity, MessageID, SubjectKey, MoveTemp(Message))
246     Завершает вызов без значения
250 Если (!IsMessageEnabled_Internal(MessageID))
252   Завершает вызов без значения
255 Вызывает IncrementLogCount(Severity)
256 Если (!SubjectKey.SubjectName.IsNone())
258   Вызывает Message.ReplaceInline(TEXT("@@"), *SubjectKey.SubjectName.ToString())
261 Если (MessageID.IsNone())
263   Если (!bSilentMode)
265     Вызывает LogMessage(Severity, Message)
268 Иначе
270   Объявляет — bool bLog = !bSilentMode;
272   Объявляет — FScopeLock Lock(&CriticalSection);
273   Объявляет — FRepeatableMessage* FoundRepeatableMessage = FindRepeatableMessage(MessageID, SubjectKey);
276   Если (FoundRepeatableMessage == nullptr)
278     Записывает в FoundRepeatableMessage значение &RepeatableMessages[RepeatableMessages.AddZeroed()]
279     Записывает в FoundRepeatableMessage->MessageID значение MessageID
280     Записывает в FoundRepeatableMessage->SubjectKey значение SubjectKey
281     Записывает в FoundRepeatableMessage->Data значение MakeShared<FRepeatableMessageData>()
283   Иначе
285     Записывает в bLog значение bLog && bLogAllRepeatableMessage
288   Операция — ++FoundRepeatableMessage->Data->Occurrence
289   Записывает в FoundRepeatableMessage->Data->LastTimeOccured значение FTimespan::FromSeconds(FPlatformTime::Seconds() + HighPerformanceClockDelta)
291   Если (bLog)
293     Записывает в Message значение FString::Printf(TEXT("Occurred %d time. Last occurrence %s. %s") , FoundRepeatableMessage->Data->Occurrence.Load() , *(FoundRepeatableMessage->Data->LastTimeOccured.Load().ToString()) , *Message)
300   Если (bLog)
302     Вызывает LogMessage(Severity, Message)
```

<a id="sym-73348"></a>

## FLiveLinkLogInstance::CreateTokenizedMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 308 · function

```
TSharedPtr<FTokenizedMessage> FLiveLinkLogInstance::CreateTokenizedMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

AST · строки 308–423

```
310 Если (!IsMessageEnabled_Internal(MessageID))
312   Возвращает TSharedPtr<FTokenizedMessage>()
315 Вызывает IncrementLogCount(Severity)
318 Если (MessageID.IsNone())
320   Объявляет — TSharedRef<FTokenizedMessage> Token = FTokenizedMessage::Create(Severity);
321   Вызывает Token->AddToken(FTextToken::Create(FText::FromString(Message)))
322   Вызывает Token->SetIdentifier(MessageID)
324   Ветка препроцессора — #if WITH_EDITOR
326     Объявляет — FScopeLock Lock(&CriticalSection);
327     Вызывает ToUpdateMessages.Add(Token)
331   Если (!bSilentMode)
333     Вызывает LogMessage(Severity, Message)
336   Возвращает Token
338 Иначе
340   Объявляет — TSharedPtr<FTokenizedMessage> Token;
341   Объявляет — bool bIsNewToken = false;
342   Объявляет — bool bLog = !bSilentMode;
344   Объявляет — FScopeLock Lock(&CriticalSection);
345   Объявляет — FRepeatableMessage* FoundRepeatableMessage = FindRepeatableMessage(MessageID, SubjectKey);
347   Если (FoundRepeatableMessage != nullptr)
349     Записывает в Token значение FoundRepeatableMessage->Token.Pin()
353   Если (FoundRepeatableMessage == nullptr)
355     Записывает в FoundRepeatableMessage значение &RepeatableMessages[RepeatableMessages.AddZeroed()]
356     Записывает в FoundRepeatableMessage->MessageID значение MessageID
357     Записывает в FoundRepeatableMessage->SubjectKey значение SubjectKey
358     Записывает в FoundRepeatableMessage->Data значение MakeShared<FRepeatableMessageData>()
361   Иначе
361     Если (!Token.IsValid())
363       Записывает в FoundRepeatableMessage->Data->Occurrence значение 0
366   Операция — ++FoundRepeatableMessage->Data->Occurrence
367   Записывает в FoundRepeatableMessage->Data->LastTimeOccured значение FTimespan::FromSeconds(FPlatformTime::Seconds() + HighPerformanceClockDelta)
370   Если (!Token.IsValid())
372     Объявляет — TSharedRef<FRepeatableMessageData> Data = FoundRepeatableMessage->Data;
373     Объявляет — TSharedRef<FDynamicTextToken> OccurenceToken = FDynamicTextToken::Create(MakeAttributeLambda([Data]() -> FText { FNumberFormattingOptions Options; Options.MinimumIntegralDigits = 2; return FText::Format(LOCTEXT("OccuredFrequency", "({0})"), FText::AsNumber(Data->Occurrence, &Options)); }));
380     Записывает в Token значение FTokenizedMessage::Create(Severity)
381     Вызывает Token->AddToken(OccurenceToken)
383     Объявляет — int32 SubjectIndex = Message.Find(TEXT("@@"));
384     Цикл с условием — while (SubjectIndex != INDEX_NONE)
386       Вызывает Token->AddToken(FTextToken::Create(FText::FromString(Message.Left(SubjectIndex))))
387       Вызывает Token->AddToken(FTextToken::Create(FText::FromString(SubjectKey.SubjectName.ToString())))
388       Вызывает Message.RemoveAt(0, SubjectIndex+2, EAllowShrinking::No)
389       Записывает в SubjectIndex значение Message.Find(TEXT("@@"))
391     Если (Message.Len() > 0)
393       Вызывает Token->AddToken(FTextToken::Create(FText::FromString(Message)))
395     Вызывает Token->SetIdentifier(MessageID)
397     Записывает в FoundRepeatableMessage->Token значение Token
398     Вызывает ToUpdateMessages.Add(Token.ToSharedRef())
399     Записывает в bIsNewToken значение true
401   Иначе
403     Записывает в bLog значение bLog && bLogAllRepeatableMessage
406   Ветка препроцессора — #if WITH_EDITOR
407     Если (SelectedToken == Token)
409       Записывает в SelectedMessageOccurrence.Get<0>() значение FoundRepeatableMessage->Data->Occurrence
410       Записывает в SelectedMessageOccurrence.Get<1>() значение FoundRepeatableMessage->Data->LastTimeOccured
415   Если (bLog)
417     Вызывает check(Token.IsValid())
418     Вызывает LogMessage(Severity, Token->ToText().ToString())
421   Возвращает bIsNewToken ? Token : TSharedPtr<FTokenizedMessage>()
```

<a id="sym-73349"></a>

## FLiveLinkLogInstance::CreateTokenizedMessage::__anonf62caa2f0502

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 374 · function

```
FText FLiveLinkLogInstance::CreateTokenizedMessage::__anonf62caa2f0502()
```

Лямбда AST · строки 374–378

```
373 Захват лямбды — [Data]
375 Объявляет — FNumberFormattingOptions Options;
376 Записывает в Options.MinimumIntegralDigits значение 2
377 Возвращает FText::Format(LOCTEXT("OccuredFrequency", "({0})"), FText::AsNumber(Data->Occurrence, &Options))
```

<a id="sym-73350"></a>

## FLiveLinkLogInstance::LogMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 426 · function

```
void FLiveLinkLogInstance::LogMessage(EMessageSeverity::Type Severity,const FString & Message)
```

AST · строки 426–450

```
430 Ветка препроцессора — #if WITH_EDITOR
431   Если (GIsEditor)
433     Завершает вызов без значения
437 Выбор ветви — switch (Severity)
439   Ветка EMessageSeverity::Error
440     Вызывает UE_LOGF(LogLiveLink, Error, "%ls", *Message)
441     Выходит из ближайшего цикла или switch — break;
442   Ветка EMessageSeverity::PerformanceWarning
443   Ветка EMessageSeverity::Warning
444     Вызывает UE_LOGF(LogLiveLink, Warning, "%ls", *Message)
445     Выходит из ближайшего цикла или switch — break;
446   Ветка default
447     Вызывает UE_LOGF(LogLiveLink, Log, "%ls", *Message)
448     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-73351"></a>

## FLiveLinkLogInstance::IncrementLogCount

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 453 · function

```
void FLiveLinkLogInstance::IncrementLogCount(EMessageSeverity::Type Severity)
```

AST · строки 453–468

```
455 Выбор ветви — switch (Severity)
457   Ветка EMessageSeverity::Error
458     Операция — ++ErrorCount
459     Выходит из ближайшего цикла или switch — break;
460   Ветка EMessageSeverity::PerformanceWarning
461   Ветка EMessageSeverity::Warning
462     Операция — ++WarningCount
463     Выходит из ближайшего цикла или switch — break;
464   Ветка default
465     Операция — ++InfoCount
466     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-73352"></a>

## FLiveLinkLogInstance::FindRepeatableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 471 · function

```
FLiveLinkLogInstance::FRepeatableMessage * FLiveLinkLogInstance::FindRepeatableMessage(FName MessageID,const FLiveLinkSubjectKey & SubjectKey)
```

AST · строки 471–477

```
473 Возвращает RepeatableMessages.FindByPredicate([MessageID, &SubjectKey](const FRepeatableMessage& Msg) { return Msg.MessageID == MessageID && Msg.SubjectKey == SubjectKey; })
```

<a id="sym-73353"></a>

## FLiveLinkLogInstance::FindRepeatableMessage::__anonf62caa2f0602

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 474 · function

```
FLiveLinkLogInstance::FindRepeatableMessage::__anonf62caa2f0602(const FRepeatableMessage& Msg)
```

Лямбда AST · строки 474–476

```
473 Захват лямбды — [MessageID, &SubjectKey]
475 Возвращает Msg.MessageID == MessageID && Msg.SubjectKey == SubjectKey
```

<a id="sym-73354"></a>

## FLiveLinkLogInstance::FindRepeatableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 480 · function

```
const FLiveLinkLogInstance::FRepeatableMessage * FLiveLinkLogInstance::FindRepeatableMessage(FName MessageID,const FLiveLinkSubjectKey & SubjectKey) const
```

AST · строки 480–486

```
482 Возвращает RepeatableMessages.FindByPredicate([MessageID, &SubjectKey](const FRepeatableMessage& Msg) { return Msg.MessageID == MessageID && Msg.SubjectKey == SubjectKey; })
```

<a id="sym-73355"></a>

## FLiveLinkLogInstance::FindRepeatableMessage::__anonf62caa2f0702

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 483 · function

```
FLiveLinkLogInstance::FindRepeatableMessage::__anonf62caa2f0702(const FRepeatableMessage& Msg)
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — [MessageID, &SubjectKey]
484 Возвращает Msg.MessageID == MessageID && Msg.SubjectKey == SubjectKey
```

<a id="sym-73356"></a>

## FLiveLinkLogInstance::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 490 · function

```
void FLiveLinkLogInstance::OnSelectionChanged()
```

AST · строки 490–513

```
492 Объявляет — FScopeLock Lock(&CriticalSection);
493 Вызывает check(LogListing)
494 Объявляет — const TArray<TSharedRef<FTokenizedMessage>>& SelectedMessages = LogListing->GetSelectedMessages();
496 Записывает в SelectedMessageOccurrence.Get<0>() значение 0
497 Записывает в SelectedMessageOccurrence.Get<1>() значение FTimespan(0)
499 Если (SelectedMessages.Num() > 0)
501   Объявляет — TSharedRef<FTokenizedMessage> SelectedMessage = SelectedMessages[0];
502   Записывает в SelectedToken значение SelectedMessage
503   Объявляет — const FRepeatableMessage* RepeatableMessage = RepeatableMessages.FindByPredicate([&SelectedMessage](const FRepeatableMessage& Msg) { return Msg.Token == SelectedMessage; });
507   Если (RepeatableMessage)
509     Записывает в SelectedMessageOccurrence.Get<0>() значение RepeatableMessage->Data->Occurrence
510     Записывает в SelectedMessageOccurrence.Get<1>() значение RepeatableMessage->Data->LastTimeOccured
```

<a id="sym-73357"></a>

## FLiveLinkLogInstance::OnSelectionChanged::__anonf62caa2f0802

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 504 · function

```
FLiveLinkLogInstance::OnSelectionChanged::__anonf62caa2f0802(const FRepeatableMessage& Msg)
```

Лямбда AST · строки 504–506

```
503 Захват лямбды — [&SelectedMessage]
505 Возвращает Msg.Token == SelectedMessage
```

<a id="sym-73358"></a>

## FLiveLinkLogInstance::OnDataChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.cpp, строка 516 · function

```
void FLiveLinkLogInstance::OnDataChanged()
```

AST · строки 516–532

```
518 Объявляет — FScopeLock Lock(&CriticalSection);
519 Вызывает check(LogListing)
521 Объявляет — int32 NumberOfMessages = LogListing->NumMessages(EMessageSeverity::Info);
522 Если (NumberOfMessages == 0)
524   Вызывает RepeatableMessages.Reset()
525   Записывает в SelectedMessageOccurrence.Get<0>() значение 0
526   Записывает в SelectedMessageOccurrence.Get<1>() значение FTimespan(0)
527   Вызывает SelectedToken.Reset()
528   Записывает в ErrorCount значение 0
529   Записывает в WarningCount значение 0
530   Записывает в InfoCount значение 0
```

<a id="sym-73359"></a>

## FLiveLinkLogInstance::CreateInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 19 · prototype

```
void FLiveLinkLogInstance::CreateInstance()
```

[Разбор связанной реализации](symbols-0074.md#sym-73334)

<a id="sym-73360"></a>

## FLiveLinkLogInstance::DestroyInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 20 · prototype

```
void FLiveLinkLogInstance::DestroyInstance()
```

[Разбор связанной реализации](symbols-0074.md#sym-73335)

<a id="sym-73361"></a>

## FLiveLinkLogInstance::IsMessageEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 24 · prototype

```
bool FLiveLinkLogInstance::IsMessageEnabled(FName MessageID)
```

[Разбор связанной реализации](symbols-0074.md#sym-73336)

Комментарий исходника

```
Is the message ID is enabled.
```

<a id="sym-73362"></a>

## FLiveLinkLogInstance::SetEnableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 27 · prototype

```
void FLiveLinkLogInstance::SetEnableMessage(FName MessageID,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73337)

Комментарий исходника

```
Set if a Message ID is enabled.
```

<a id="sym-73363"></a>

## FLiveLinkLogInstance::SetSilent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 30 · prototype

```
void FLiveLinkLogInstance::SetSilent(bool bSilentMode)
```

[Разбор связанной реализации](symbols-0074.md#sym-73338)

Комментарий исходника

```
Set if we should log the message.
```

<a id="sym-73364"></a>

## FLiveLinkLogInstance::SetLogRepeatedMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 33 · prototype

```
void FLiveLinkLogInstance::SetLogRepeatedMessage(bool bLog)
```

[Разбор связанной реализации](symbols-0074.md#sym-73339)

Комментарий исходника

```
Set if we should log all the message even if they are not the log for the first time.
```

<a id="sym-73365"></a>

## FLiveLinkLogInstance::GetOccurrence

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 35 · prototype

```
TPair<int32,FTimespan> FLiveLinkLogInstance::GetOccurrence(FName MessageID,FLiveLinkSubjectKey SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73343)

<a id="sym-73366"></a>

## FLiveLinkLogInstance::GetSelectedOccurrence

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 36 · prototype

```
TPair<int32,FTimespan> FLiveLinkLogInstance::GetSelectedOccurrence() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73344)

<a id="sym-73367"></a>

## FLiveLinkLogInstance::GetLogCount

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 37 · prototype

```
void FLiveLinkLogInstance::GetLogCount(int32 & OutErrorCount,int32 & OutWarningCount,int32 & OutInfoCount) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73345)

<a id="sym-73368"></a>

## FLiveLinkLogInstance::FLiveLinkLogInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 40 · prototype

```
FLiveLinkLogInstance::FLiveLinkLogInstance()
```

[Разбор связанной реализации](symbols-0074.md#sym-73340)

<a id="sym-73369"></a>

## FLiveLinkLogInstance::~FLiveLinkLogInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 41 · prototype

```
FLiveLinkLogInstance::~FLiveLinkLogInstance()
```

[Разбор связанной реализации](symbols-0074.md#sym-73341)

<a id="sym-73370"></a>

## FLiveLinkLogInstance::FLiveLinkLogInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 42 · prototype

```
FLiveLinkLogInstance::FLiveLinkLogInstance(const FLiveLinkLogInstance &)
```

Явное объявление · строки 42–42

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-73371"></a>

## FLiveLinkLogInstance::operator =

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 43 · prototype

```
FLiveLinkLogInstance & FLiveLinkLogInstance::operator =(const FLiveLinkLogInstance &)
```

Явное объявление · строки 43–43

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-73372"></a>

## FLiveLinkLogInstance::LogMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 46 · prototype

```
void FLiveLinkLogInstance::LogMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

[Разбор связанной реализации](symbols-0074.md#sym-73347)

<a id="sym-73373"></a>

## FLiveLinkLogInstance::CreateTokenizedMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 47 · prototype

```
TSharedPtr<FTokenizedMessage> FLiveLinkLogInstance::CreateTokenizedMessage(EMessageSeverity::Type Severity,FName MessageID,const FLiveLinkSubjectKey & SubjectKey,FString && Message)
```

[Разбор связанной реализации](symbols-0074.md#sym-73348)

<a id="sym-73374"></a>

## FLiveLinkLogInstance::FRepeatableMessageData::FRepeatableMessageData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 55 · function

```
FLiveLinkLogInstance::FRepeatableMessageData::FRepeatableMessageData()
```

AST · строки 55–57

```
56 Инициализирует — : Occurrence(0)
57 Пустое тело функции.
```

<a id="sym-73375"></a>

## FLiveLinkLogInstance::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 69 · prototype

```
void FLiveLinkLogInstance::Update()
```

[Разбор связанной реализации](symbols-0074.md#sym-73346)

<a id="sym-73376"></a>

## FLiveLinkLogInstance::FindRepeatableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 70 · prototype

```
FRepeatableMessage * FLiveLinkLogInstance::FindRepeatableMessage(FName MessageID,const FLiveLinkSubjectKey & SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73352)

<a id="sym-73377"></a>

## FLiveLinkLogInstance::FindRepeatableMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 71 · prototype

```
const FRepeatableMessage * FLiveLinkLogInstance::FindRepeatableMessage(FName MessageID,const FLiveLinkSubjectKey & SubjectKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-73378"></a>

## FLiveLinkLogInstance::LogMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 73 · prototype

```
void FLiveLinkLogInstance::LogMessage(EMessageSeverity::Type Severity,const FString & Message)
```

[Разбор связанной реализации](symbols-0074.md#sym-73350)

<a id="sym-73379"></a>

## FLiveLinkLogInstance::IncrementLogCount

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 74 · prototype

```
void FLiveLinkLogInstance::IncrementLogCount(EMessageSeverity::Type Severity)
```

[Разбор связанной реализации](symbols-0074.md#sym-73351)

<a id="sym-73380"></a>

## FLiveLinkLogInstance::IsMessageEnabled_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 76 · function

```
bool FLiveLinkLogInstance::IsMessageEnabled_Internal(FName MessageID)
```

AST · строки 76–79

```
78 Возвращает MessageID.IsNone() || !DisabledMessages.Contains(MessageID)
```

<a id="sym-73381"></a>

## FLiveLinkLogInstance::SetEnableMessage_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 81 · prototype

```
void FLiveLinkLogInstance::SetEnableMessage_Internal(FName MessageID,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73342)

<a id="sym-73382"></a>

## FLiveLinkLogInstance::OnSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 84 · prototype

```
void FLiveLinkLogInstance::OnSelectionChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73356)

<a id="sym-73383"></a>

## FLiveLinkLogInstance::OnDataChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkLogInstance.h, строка 85 · prototype

```
void FLiveLinkLogInstance::OnDataChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73358)

<a id="sym-73384"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 12 · prototype

```
LLM_DEFINE_TAG(LiveLink_LiveLinkMessageBusDiscoveryManager)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-73385"></a>

## FLiveLinkMessageBusDiscoveryManager::FLiveLinkMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 14 · function

```
FLiveLinkMessageBusDiscoveryManager::FLiveLinkMessageBusDiscoveryManager()
```

AST · строки 14–33

```
15 Инициализирует — : bRunning(true) , Thread(nullptr)
18 Вызывает LLM_SCOPE_BYTAG(LiveLink_LiveLinkMessageBusDiscoveryManager)
20 Записывает в PingRequestCounter значение 0
21 Записывает в PingRequestFrequency значение FTimespan::FromSeconds(GetDefault<ULiveLinkSettings>()->GetMessageBusPingRequestFrequency())
23 Записывает в PollEvent значение FPlatformProcess::GetSynchEventFromPool()
25 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(TEXT("LiveLinkMessageHeartbeatManager")) .Handling<FLiveLinkPongMessage>(this, &FLiveLinkMessageBusDiscoveryManager::HandlePongMessage)
28 Записывает в bRunning значение MessageEndpoint.IsValid()
29 Если (bRunning)
31   Записывает в Thread значение FRunnableThread::Create(this, TEXT("LiveLinkMessageBusDiscoveryManager"))
```

<a id="sym-73386"></a>

## FLiveLinkMessageBusDiscoveryManager::~FLiveLinkMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 35 · function

```
FLiveLinkMessageBusDiscoveryManager::~FLiveLinkMessageBusDiscoveryManager()
```

AST · строки 35–56

```
38 Объявляет — FScopeLock Lock(&SourcesCriticalSection);
41 Если (MessageEndpoint)
43   Вызывает MessageEndpoint->Disable()
44   Вызывает MessageEndpoint.Reset()
48 Если (Thread)
50   Вызывает Thread->Kill(true)
51   Записывает в Thread значение nullptr
54 Вызывает FPlatformProcess::ReturnSynchEventToPool(PollEvent)
55 Записывает в PollEvent значение nullptr
```

<a id="sym-73387"></a>

## FLiveLinkMessageBusDiscoveryManager::Run

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 58 · function

```
uint32 FLiveLinkMessageBusDiscoveryManager::Run()
```

AST · строки 58–76

```
60 Цикл с условием — while (bRunning)
63   Объявляет — FScopeLock Lock(&SourcesCriticalSection);
65   Если (PingRequestCounter > 0)
67     Вызывает LastProviderPoolResults.Reset()
68     Записывает в LastPingRequest значение FGuid::NewGuid()
69     Объявляет — const int32 Version = ILiveLinkClient::LIVELINK_VERSION;
70     Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FLiveLinkPingMessage>(LastPingRequest, Version))
73   Вызывает PollEvent->Wait(PingRequestFrequency.GetTotalMilliseconds())
75 Возвращает 0
```

<a id="sym-73388"></a>

## FLiveLinkMessageBusDiscoveryManager::Stop

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 78 · function

```
void FLiveLinkMessageBusDiscoveryManager::Stop()
```

AST · строки 78–82

```
80 Записывает в bRunning значение false
81 Вызывает PollEvent->Trigger()
```

<a id="sym-73389"></a>

## FLiveLinkMessageBusDiscoveryManager::AddDiscoveryMessageRequest

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 84 · function

```
void FLiveLinkMessageBusDiscoveryManager::AddDiscoveryMessageRequest()
```

AST · строки 84–91

```
86 Объявляет — FScopeLock Lock(&SourcesCriticalSection);
87 Если (++PingRequestCounter == 1)
89   Вызывает LastProviderPoolResults.Reset()
```

<a id="sym-73390"></a>

## FLiveLinkMessageBusDiscoveryManager::RemoveDiscoveryMessageRequest

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 93 · function

```
void FLiveLinkMessageBusDiscoveryManager::RemoveDiscoveryMessageRequest()
```

AST · строки 93–96

```
95 Операция — --PingRequestCounter
```

<a id="sym-73391"></a>

## FLiveLinkMessageBusDiscoveryManager::GetDiscoveryResults

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 98 · function

```
TArray<FProviderPollResultPtr> FLiveLinkMessageBusDiscoveryManager::GetDiscoveryResults() const
```

AST · строки 98–103

```
100 Объявляет — FScopeLock Lock(&SourcesCriticalSection);
102 Возвращает LastProviderPoolResults
```

<a id="sym-73392"></a>

## FLiveLinkMessageBusDiscoveryManager::IsRunning

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 105 · function

```
bool FLiveLinkMessageBusDiscoveryManager::IsRunning() const
```

AST · строки 105–108

```
107 Возвращает bRunning
```

<a id="sym-73393"></a>

## FLiveLinkMessageBusDiscoveryManager::GetEndpointAddress

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 110 · function

```
FMessageAddress FLiveLinkMessageBusDiscoveryManager::GetEndpointAddress() const
```

Возвращает результат MessageEndpoint->GetAddress без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает MessageEndpoint->GetAddress()
```

<a id="sym-73394"></a>

## FLiveLinkMessageBusDiscoveryManager::HandlePongMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusDiscoveryManager.cpp, строка 115 · function

```
void FLiveLinkMessageBusDiscoveryManager::HandlePongMessage(const FLiveLinkPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 115–130

```
117 Объявляет — FScopeLock Lock(&SourcesCriticalSection);
119 Если (Message.PollRequest == LastPingRequest)
122   Объявляет — constexpr bool bIsValidProvider = true;
123   Объявляет — const double MachineTimeOffset = LiveLinkMessageBusHelper::CalculateProviderMachineOffset(Message.CreationPlatformTime, Context);
125   Объявляет — FProviderPollResult PollResult = { Context->GetSender(), Message.ProviderName, Message.MachineName, MachineTimeOffset, bIsValidProvider, Context->GetAnnotations() };
126   Записывает в PollResult.DiscoveryProtocolVersion значение Message.DiscoveryProtocolVersion
128   Вызывает LastProviderPoolResults.Emplace(MakeShared<FProviderPollResult, ESPMode::ThreadSafe>(MoveTemp(PollResult)))
```

<a id="sym-73395"></a>

## LiveLinkMessageBusHelper::CalculateProviderMachineOffset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 18 · function

```
double LiveLinkMessageBusHelper::CalculateProviderMachineOffset(double SourceMachinePlatformSeconds,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 18–30

```
20 Объявляет — const FDateTime Now = FDateTime::UtcNow();
21 Объявляет — const double MyMachineSeconds = FPlatformTime::Seconds();
22 Объявляет — const FTimespan Latency = Now - Context->GetTimeSent();
23 Объявляет — double MachineTimeOffset = 0.0f;
24 Если (SourceMachinePlatformSeconds >= 0.0)
26   Записывает в MachineTimeOffset значение MyMachineSeconds - SourceMachinePlatformSeconds - Latency.GetTotalSeconds()
29 Возвращает MachineTimeOffset
```

<a id="sym-73396"></a>

## ULiveLinkMessageBusFinder::ULiveLinkMessageBusFinder

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 34 · function

```
ULiveLinkMessageBusFinder::ULiveLinkMessageBusFinder()
```

AST · строки 34–38

```
35 Инициализирует — : MessageEndpoint(nullptr)
36 Пустое тело функции.
```

<a id="sym-73397"></a>

## ULiveLinkMessageBusFinder::GetAvailableProviders

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 40 · function

```
void ULiveLinkMessageBusFinder::GetAvailableProviders(UObject * WorldContextObject,struct FLatentActionInfo LatentInfo,float Duration,TArray<FProviderPollResult> & AvailableProviders)
```

AST · строки 40–57

```
42 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
44   Объявляет — FLatentActionManager& LatentManager = World->GetLatentActionManager();
45   Если (LatentManager.FindExistingAction<FLiveLinkMessageBusFinderAction>(LatentInfo.CallbackTarget, LatentInfo.UUID) == nullptr)
47     Вызывает PollNetwork()
49     Объявляет — FLiveLinkMessageBusFinderAction* NewAction = new FLiveLinkMessageBusFinderAction(LatentInfo, this, Duration, AvailableProviders);
50     Вызывает LatentManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, NewAction)
52   Иначе
54     Вызывает UE_LOGF(LogTemp, Warning, "GetAvailableProviders not executed. The previous action hasn't finished yet.")
```

<a id="sym-73398"></a>

## ULiveLinkMessageBusFinder::GetPollResults

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 59 · function

```
void ULiveLinkMessageBusFinder::GetPollResults(TArray<FProviderPollResult> & AvailableProviders)
```

AST · строки 59–63

```
61 Объявляет — FScopeLock ScopedLock(&PollDataCriticalSection);
62 Записывает в AvailableProviders значение PollData
```

<a id="sym-73399"></a>

## ULiveLinkMessageBusFinder::PollNetwork

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 65 · function

```
void ULiveLinkMessageBusFinder::PollNetwork()
```

AST · строки 65–77

```
67 Если (!MessageEndpoint.IsValid())
69   Записывает в MessageEndpoint значение FMessageEndpoint::Builder(TEXT("LiveLinkMessageBusSource")) .Handling<FLiveLinkPongMessage>(this, &ULiveLinkMessageBusFinder::HandlePongMessage)
73 Вызывает PollData.Reset()
74 Записывает в CurrentPollRequest значение FGuid::NewGuid()
75 Объявляет — const int32 Version = ILiveLinkClient::LIVELINK_VERSION;
76 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FLiveLinkPingMessage>(CurrentPollRequest, Version))
```

<a id="sym-73400"></a>

## ULiveLinkMessageBusFinder::HandlePongMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 79 · function

```
void ULiveLinkMessageBusFinder::HandlePongMessage(const FLiveLinkPongMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 79–99

```
81 Если (Message.PollRequest == CurrentPollRequest)
83   Объявляет — FScopeLock ScopedLock(&PollDataCriticalSection);
85   Объявляет — bool bIsValidProvider = true;
87   Если (Message.LiveLinkVersion < ILiveLinkClient::LIVELINK_VERSION)
89     Записывает в bIsValidProvider значение false
92   Объявляет — const double MachineTimeOffset = LiveLinkMessageBusHelper::CalculateProviderMachineOffset(Message.CreationPlatformTime, Context);
94   Объявляет — FProviderPollResult PollResult = { Context->GetSender(), Message.ProviderName, Message.MachineName, MachineTimeOffset, bIsValidProvider, Context->GetAnnotations() };
95   Записывает в PollResult.DiscoveryProtocolVersion значение Message.DiscoveryProtocolVersion
97   Вызывает PollData.Add(MoveTemp(PollResult))
```

<a id="sym-73401"></a>

## ULiveLinkMessageBusFinder::ConnectToProvider

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 101 · function

```
void ULiveLinkMessageBusFinder::ConnectToProvider(FProviderPollResult & Provider,FLiveLinkSourceHandle & SourceHandle)
```

AST · строки 101–124

```
103 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
105 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
107   Объявляет — ILiveLinkClient* LiveLinkClient = &ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
108   Объявляет — TSharedPtr<FLiveLinkMessageBusSource> NewSource = MakeShared<FLiveLinkMessageBusSource>(FText::FromString(Provider.Name), FText::FromString(Provider.MachineName), Provider.Address, Provider.MachineTimeOffset);
109   Объявляет — FGuid NewSourceGuid = LiveLinkClient->AddSource(NewSource);
110   Если (NewSourceGuid.IsValid())
112     Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(NewSourceGuid))
114       Записывает в Settings->ConnectionString значение ULiveLinkMessageBusSourceFactory::CreateConnectionString(Provider)
115       Записывает в Settings->Factory значение ULiveLinkMessageBusSourceFactory::StaticClass()
118   Вызывает SourceHandle.SetSourcePointer(NewSource)
120 Иначе
122   Вызывает SourceHandle.SetSourcePointer(nullptr)
```

<a id="sym-73402"></a>

## ULiveLinkMessageBusFinder::ConstructMessageBusFinder

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusFinder.cpp, строка 126 · function

```
ULiveLinkMessageBusFinder * ULiveLinkMessageBusFinder::ConstructMessageBusFinder()
```

AST · строки 126–129

```
128 Возвращает NewObject<ULiveLinkMessageBusFinder>()
```

<a id="sym-73403"></a>

## UE::LiveLink::Private::IsFrameIdEarlier

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 56 · function

```
bool UE::LiveLink::Private::IsFrameIdEarlier(int32 FrameA,int32 FrameB)
```

AST · строки 56–59

```
58 Возвращает int32(uint32(FrameA) - uint32(FrameB)) < 0
```

<a id="sym-73404"></a>

## UE::LiveLink::Private::IsNextFrameId

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 64 · function

```
bool UE::LiveLink::Private::IsNextFrameId(int32 TestFrameId,int32 BaseFrameId)
```

AST · строки 64–67

```
66 Возвращает TestFrameId == int32(uint32(BaseFrameId) + 1u)
```

<a id="sym-73405"></a>

## UE::LiveLink::Private::ShouldResyncFrameId

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 72 · function

```
bool UE::LiveLink::Private::ShouldResyncFrameId(int32 IncomingFrameId,int32 LastDeliveredFrameId,int32 MaxBufferSize)
```

AST · строки 72–82

```
74 Объявляет — const int32 Diff = int32(uint32(IncomingFrameId) - uint32(LastDeliveredFrameId));
75 Объявляет — const uint32 AbsDiff = (Diff >= 0) ? uint32(Diff) : (0u - uint32(Diff));
79 Объявляет — const int32 Threshold = FMath::Max(MaxBufferSize * 2, 10);
81 Возвращает AbsDiff > uint32(Threshold)
```

<a id="sym-73406"></a>

## UE::LiveLink::Private::IsFrameEarlierThan

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 87 · function

```
bool UE::LiveLink::Private::IsFrameEarlierThan(const FLiveLinkFrameDataStruct & A,const FLiveLinkFrameDataStruct & B)
```

AST · строки 87–109

```
89 Объявляет — const FLiveLinkBaseFrameData* DataA = A.GetBaseData();
90 Объявляет — const FLiveLinkBaseFrameData* DataB = B.GetBaseData();
92 Если (!DataA || !DataB)
94   Возвращает false
99 Объявляет — const bool bHasFrameIdA = DataA->FrameId != INDEX_NONE;
100 Объявляет — const bool bHasFrameIdB = DataB->FrameId != INDEX_NONE;
102 Если (bHasFrameIdA && bHasFrameIdB)
104   Возвращает UE::LiveLink::Private::IsFrameIdEarlier(DataA->FrameId, DataB->FrameId)
108 Возвращает false
```

<a id="sym-73407"></a>

## FLiveLinkMessageBusSource::ValidSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 112 · function

```
FText FLiveLinkMessageBusSource::ValidSourceStatus()
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkMessageBusSource", "ActiveStatus", "Active". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает NSLOCTEXT("LiveLinkMessageBusSource", "ActiveStatus", "Active")
```

<a id="sym-73408"></a>

## FLiveLinkMessageBusSource::InvalidSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 117 · function

```
FText FLiveLinkMessageBusSource::InvalidSourceStatus()
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkMessageBusSource", "InvalidConnection", "Waiting for connection". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает NSLOCTEXT("LiveLinkMessageBusSource", "InvalidConnection", "Waiting for connection")
```

<a id="sym-73409"></a>

## FLiveLinkMessageBusSource::TimeoutSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 122 · function

```
FText FLiveLinkMessageBusSource::TimeoutSourceStatus()
```

Возвращает результат NSLOCTEXT с аргументами "LiveLinkMessageBusSource", "TimeoutStatus", "Not responding". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает NSLOCTEXT("LiveLinkMessageBusSource", "TimeoutStatus", "Not responding")
```

<a id="sym-73410"></a>

## FLiveLinkMessageBusSource::FLiveLinkMessageBusSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 127 · function

```
FLiveLinkMessageBusSource::FLiveLinkMessageBusSource(const FText & InSourceType,const FText & InSourceMachineName,const FMessageAddress & InConnectionAddress,double InMachineTimeOffset)
```

AST · строки 127–138

```
128 Инициализирует — : ConnectionAddress(InConnectionAddress) , bIsValid(false) , Client(nullptr) , SourceType(InSourceType) , SourceMachineName(InSourceMachineName) , ConnectionLastActive(0.0) , MachineTimeOffset(InMachineTimeOffset) , bDiscovering(false) , bInitialized(false )
137 Пустое тело функции.
```

<a id="sym-73411"></a>

## FLiveLinkMessageBusSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 140 · function

```
void FLiveLinkMessageBusSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 140–152

```
142 Если (ULiveLinkMessageBusSourceSettings* MessageBusSettings = Cast<ULiveLinkMessageBusSourceSettings>(Settings))
144   Записывает в SourceSettings значение TWeakObjectPtr<ULiveLinkMessageBusSourceSettings>(MessageBusSettings)
146   Ветка препроцессора — #if WITH_EDITOR
147     Вызывает MessageBusSettings->OnPropertyChangedDelegate.AddRaw(this, &FLiveLinkMessageBusSource::CacheMessageBusSourceSettings)
150   Вызывает CacheMessageBusSourceSettings()
```

<a id="sym-73412"></a>

## FLiveLinkMessageBusSource::CacheMessageBusSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 154 · function

```
void FLiveLinkMessageBusSource::CacheMessageBusSourceSettings()
```

AST · строки 154–162

```
156 Если (const ULiveLinkMessageBusSourceSettings* MessageBusSettings = SourceSettings.Get())
158   Вызывает bCachedEnableFrameResequencing.store(MessageBusSettings->bEnableFrameResequencing, std::memory_order_relaxed)
159   Вызывает CachedResequencerMaxBufferSize.store(MessageBusSettings->ResequencerMaxBufferSize, std::memory_order_relaxed)
160   Вызывает CachedResequencerMaxWaitTimeSeconds.store(MessageBusSettings->ResequencerMaxWaitTimeSeconds, std::memory_order_relaxed)
```

<a id="sym-73413"></a>

## FLiveLinkMessageBusSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 165 · function

```
void FLiveLinkMessageBusSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 165–171

```
167 Записывает в Client значение InClient
168 Записывает в SourceGuid значение InSourceGuid
170 Вызывает Initialize()
```

<a id="sym-73414"></a>

## FLiveLinkMessageBusSource::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 173 · function

```
void FLiveLinkMessageBusSource::Update()
```

AST · строки 173–233

```
175 Если (!ConnectionAddress.IsValid())
177   Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
178     Вызывает StartDiscovering()
180     Объявляет — FLiveLinkMessageBusDiscoveryManager& DiscoveryManager = ILiveLinkModule::Get().GetMessageBusDiscoveryManager();
181     Перебор — for (const FProviderPollResultPtr& Result : DiscoveryManager.GetDiscoveryResults())
183       Если (Client->GetSourceType(SourceGuid).ToString() == Result->Name)
185         Записывает в ConnectionAddress значение Result->Address
186         Записывает в SourceMachineName значение FText::FromString(Result->MachineName)
187         Записывает в MachineTimeOffset значение Result->MachineTimeOffset
188         Вызывает StopDiscovering()
189         Вызывает SendConnectMessage()
190         Вызывает UpdateConnectionLastActive()
191         Выходит из ближайшего цикла или switch — break;
196 Иначе
198   Объявляет — const double HeartbeatTimeout = GetDefault<ULiveLinkSettings>()->GetMessageBusHeartbeatTimeout();
199   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
201   Объявляет — float BytesLastSecond = 0.f;
202   Если (TOptional<FMessageTransportStatistics> Statistics = UE::LiveLinkHub::FClientNetworkStatisticsModel::GetLatestNetworkStatistics(ConnectionAddress))
204     Записывает в BytesLastSecond значение Statistics->TotalBytesReceived - AccumulatedBytes
205     Записывает в AccumulatedBytes значение Statistics->TotalBytesReceived
208   Если (CurrentTime - LastThroughputUpdate > 1.0)
210     Записывает в LastThroughputUpdate значение CurrentTime
211     Записывает в CachedThroughput значение BytesLastSecond / 1'000
214   Записывает в bIsValid значение CurrentTime - ConnectionLastActive < HeartbeatTimeout
215   Если (!bIsValid)
217     Объявляет — const double DeadSourceTimeout = GetDeadSourceTimeout();
218     Если (CurrentTime - ConnectionLastActive > DeadSourceTimeout)
220       Вызывает RequestSourceShutdown()
222       Если (GLiveLinkMessageBusSourceReconnectAfterTimeout)
224         Вызывает Initialize()
226       Иначе
228         Вызывает Client->RemoveSource(SourceGuid)
```

<a id="sym-73415"></a>

## FLiveLinkMessageBusSource::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 235 · function

```
void FLiveLinkMessageBusSource::Initialize()
```

AST · строки 235–262

```
237 Если (bInitialized)
239   Завершает вызов без значения
242 Перебор — for (const TSubclassOf<ULiveLinkRole>& RoleClass : FLiveLinkRoleTrait::GetRoles())
244   Вызывает RoleInstances.Add(RoleClass->GetDefaultObject<ULiveLinkRole>())
247 Вызывает CreateAndInitializeMessageEndpoint()
249 Если (ConnectionAddress.IsValid())
251   Вызывает SendConnectMessage()
253 Иначе
255   Вызывает StartDiscovering()
256   Записывает в bIsValid значение false
259 Вызывает UpdateConnectionLastActive()
261 Записывает в bInitialized значение true
```

<a id="sym-73416"></a>

## FLiveLinkMessageBusSource::InternalHandleMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 264 · function

```
void FLiveLinkMessageBusSource::InternalHandleMessage(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 264–365

```
266 Вызывает UpdateConnectionLastActive()
268 Если (!Context->IsValid())
270   Завершает вызов без значения
273 Если (bIsShuttingDown)
275   Завершает вызов без значения
278 Объявляет — UScriptStruct* MessageTypeInfo = Context->GetMessageTypeInfo().Get();
279 Если (MessageTypeInfo == nullptr)
281   Завершает вызов без значения
284 Объявляет — const bool bIsStaticData = MessageTypeInfo->IsChildOf(FLiveLinkBaseStaticData::StaticStruct());
285 Объявляет — const bool bIsFrameData = MessageTypeInfo->IsChildOf(FLiveLinkBaseFrameData::StaticStruct());
286 Объявляет — const bool bIsSerializedData = MessageTypeInfo->IsChildOf(FLiveLinkSerializedFrameData::StaticStruct());
288 Если (!bIsStaticData && !bIsFrameData && !bIsSerializedData)
290   Завершает вызов без значения
293 Объявляет — FName SubjectName = NAME_None;
294 Если (const FString* SubjectNamePtr = Context->GetAnnotations().Find(FLiveLinkMessageAnnotation::SubjectAnnotation))
296   Записывает в SubjectName значение *(*SubjectNamePtr)
298 Если (SubjectName == NAME_None)
300   Объявляет — static const FName NAME_InvalidSubject = "LiveLinkMessageBusSource_InvalidSubject";
301   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidSubject, FLiveLinkSubjectKey(SourceGuid, NAME_None), TEXT("No Subject Name was provided for connection '%s'"), *GetSourceMachineName().ToString())
302   Завершает вызов без значения
306 Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole;
307 Если (bIsStaticData)
310   Объявляет — FName RoleName = NAME_None;
311   Если (const FString* RoleNamePtr = Context->GetAnnotations().Find(FLiveLinkMessageAnnotation::RoleAnnotation))
313     Записывает в RoleName значение *(*RoleNamePtr)
316   Перебор — for (TWeakObjectPtr<ULiveLinkRole> WeakRole : RoleInstances)
318     Если (ULiveLinkRole* Role = WeakRole.Get())
320       Если (RoleName != NAME_None)
322         Если (RoleName == Role->GetClass()->GetFName())
324           Если (bIsStaticData && MessageTypeInfo->IsChildOf(Role->GetStaticDataStruct()))
326             Записывает в SubjectRole значение Role->GetClass()
327             Выходит из ближайшего цикла или switch — break;
329           Если (bIsFrameData && MessageTypeInfo->IsChildOf(Role->GetFrameDataStruct()))
331             Записывает в SubjectRole значение Role->GetClass()
332             Выходит из ближайшего цикла или switch — break;
336       Иначе
338         Если (Role->GetStaticDataStruct() == MessageTypeInfo)
340           Записывает в SubjectRole значение Role->GetClass()
341           Выходит из ближайшего цикла или switch — break;
347   Если (SubjectRole.Get() == nullptr)
349     Объявляет — static const FName NAME_InvalidRole = "LiveLinkMessageBusSource_InvalidRole";
350     Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidRole, FLiveLinkSubjectKey(SourceGuid, SubjectName), TEXT("No Role was provided or found for subject '%s' with connection '%s'"), *SubjectName.ToString(), *GetSourceMachineName().ToString())
351     Завершает вызов без значения
356 Объявляет — const FLiveLinkSubjectKey SubjectKey(SourceGuid, SubjectName);
357 Если (bIsStaticData)
359   Вызывает InitializeAndPushStaticData_AnyThread(SubjectName, SubjectRole, SubjectKey, Context, MessageTypeInfo)
361 Иначе
363   Вызывает InitializeAndPushFrameData_AnyThread(SubjectName, SubjectKey, Context, MessageTypeInfo)
```

<a id="sym-73417"></a>

## FLiveLinkMessageBusSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 367 · function

```
bool FLiveLinkMessageBusSource::IsSourceStillValid() const
```

AST · строки 367–370

```
369 Возвращает ConnectionAddress.IsValid() && bIsValid
```

<a id="sym-73418"></a>

## FLiveLinkMessageBusSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 372 · function

```
FText FLiveLinkMessageBusSource::GetSourceStatus() const
```

AST · строки 372–383

```
374 Если (!ConnectionAddress.IsValid())
376   Возвращает InvalidSourceStatus()
378 Иначе
378   Если (IsSourceStillValid())
380     Возвращает ValidSourceStatus()
382 Возвращает TimeoutSourceStatus()
```

<a id="sym-73419"></a>

## FLiveLinkMessageBusSource::GetSourceToolTip

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 385 · function

```
FText FLiveLinkMessageBusSource::GetSourceToolTip() const
```

AST · строки 385–389

```
387 Объявляет — const FString TemplateString = FString::Printf(TEXT("Throughput: %.1f KB/s"), CachedThroughput);
388 Возвращает FText::FromString(TemplateString)
```

<a id="sym-73420"></a>

## FLiveLinkMessageBusSource::GetSettingsClass

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 391 · function

```
TSubclassOf<ULiveLinkSourceSettings> FLiveLinkMessageBusSource::GetSettingsClass() const
```

Возвращает результат ULiveLinkMessageBusSourceSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает ULiveLinkMessageBusSourceSettings::StaticClass()
```

<a id="sym-73421"></a>

## FLiveLinkMessageBusSource::GetAddress

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 396 · function

```
FMessageAddress FLiveLinkMessageBusSource::GetAddress() const
```

AST · строки 396–404

```
398 Объявляет — FMessageAddress Address;
399 Если (MessageEndpoint)
401   Записывает в Address значение MessageEndpoint->GetAddress()
403 Возвращает Address
```

<a id="sym-73422"></a>

## FLiveLinkMessageBusSource::StartHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 406 · function

```
void FLiveLinkMessageBusSource::StartHeartbeatEmitter()
```

AST · строки 406–410

```
408 Объявляет — FLiveLinkHeartbeatEmitter& HeartbeatEmitter = ILiveLinkModule::Get().GetHeartbeatEmitter();
409 Вызывает HeartbeatEmitter.StartHeartbeat(ConnectionAddress, MessageEndpoint)
```

<a id="sym-73423"></a>

## FLiveLinkMessageBusSource::CreateAndInitializeMessageEndpoint

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 412 · function

```
void FLiveLinkMessageBusSource::CreateAndInitializeMessageEndpoint()
```

AST · строки 412–417

```
414 Объявляет — FMessageEndpointBuilder EndpointBuilder = FMessageEndpoint::Builder(GetSourceName());
415 Вызывает InitializeMessageEndpoint(EndpointBuilder)
416 Вызывает PostInitializeMessageEndpoint(MessageEndpoint)
```

<a id="sym-73424"></a>

## FLiveLinkMessageBusSource::InitializeAndPushStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 419 · function

```
void FLiveLinkMessageBusSource::InitializeAndPushStaticData_AnyThread(FName SubjectName,TSubclassOf<ULiveLinkRole> SubjectRole,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

AST · строки 419–430

```
425 Вызывает check(MessageTypeInfo->IsChildOf(FLiveLinkBaseStaticData::StaticStruct()))
427 Объявляет — FLiveLinkStaticDataStruct DataStruct(MessageTypeInfo);
428 Вызывает DataStruct.InitializeWith(MessageTypeInfo, reinterpret_cast<const FLiveLinkBaseStaticData*>(Context->GetMessage()))
429 Вызывает PushClientSubjectStaticData_AnyThread(SubjectKey, SubjectRole, MoveTemp(DataStruct))
```

<a id="sym-73425"></a>

## FLiveLinkMessageBusSource::InitializeAndPushFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 432 · function

```
void FLiveLinkMessageBusSource::InitializeAndPushFrameData_AnyThread(FName SubjectName,const FLiveLinkSubjectKey & SubjectKey,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,UScriptStruct * MessageTypeInfo)
```

AST · строки 432–492

```
437 Объявляет — FLiveLinkFrameDataStruct DataStruct;
439 Если (MessageTypeInfo && MessageTypeInfo->IsChildOf(FLiveLinkSerializedFrameData::StaticStruct()))
442   Объявляет — const FLiveLinkSerializedFrameData* SerializedMessage = reinterpret_cast<const FLiveLinkSerializedFrameData*>(Context->GetMessage());
443   Объявляет — FStructOnScope Payload;
444   Вызывает SerializedMessage->GetPayload(Payload)
446   Если (!ensure(Payload.IsValid()))
448     Завершает вызов без значения
452   Если (Payload.GetStruct() == FLiveLinkFloatAnimationFrameData::StaticStruct())
454     Объявляет — const FLiveLinkFloatAnimationFrameData* FloatAnimData = reinterpret_cast<const FLiveLinkFloatAnimationFrameData*>(Payload.GetStructMemory());
455     Объявляет — FLiveLinkAnimationFrameData DoubleFrameData = FLiveLinkFloatAnimationFrameData::ToAnimData(*FloatAnimData);
457     Вызывает DataStruct.InitializeWith(FLiveLinkAnimationFrameData::StaticStruct(), &DoubleFrameData)
458     Записывает в DataStruct.GetBaseData()->WorldTime значение DoubleFrameData.WorldTime.GetOffsettedTime()
460   Иначе
462     Вызывает check(Payload.GetStruct()->IsChildOf<FLiveLinkBaseFrameData>())
464     Объявляет — const FLiveLinkBaseFrameData* Message = reinterpret_cast<const FLiveLinkBaseFrameData*>(Payload.GetStructMemory());
465     Вызывает DataStruct.InitializeWith((UScriptStruct*)Payload.GetStruct(), Message)
466     Записывает в DataStruct.GetBaseData()->WorldTime значение Message->WorldTime.GetOffsettedTime()
469 Иначе
469   Если (MessageTypeInfo && MessageTypeInfo->IsChildOf(FLiveLinkBaseFrameData::StaticStruct()))
471     Объявляет — const FLiveLinkBaseFrameData* Message = reinterpret_cast<const FLiveLinkBaseFrameData*>(Context->GetMessage());
472     Вызывает DataStruct.InitializeWith(MessageTypeInfo, Message)
473     Записывает в DataStruct.GetBaseData()->WorldTime значение Message->WorldTime.GetOffsettedTime()
475   Иначе
477     Объявляет — static const FName NAME_InvalidFrameData = "LiveLinkMessageBusSource_InvalidFrameData";
478     Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidFrameData, SubjectKey, TEXT("Invalid frame data was provided for '%s' with connection '%s'"), *SubjectName.ToString(), *GetSourceMachineName().ToString())
479     Завершает вызов без значения
484 Если (bCachedEnableFrameResequencing.load(std::memory_order_relaxed) && GLiveLinkMessageBusEnableResequencing)
486   Вызывает ResequenceAndPushFrame(SubjectKey, MoveTemp(DataStruct))
488 Иначе
490   Вызывает PushClientSubjectFrameData_AnyThread(SubjectKey, MoveTemp(DataStruct))
```

<a id="sym-73426"></a>

## FLiveLinkMessageBusSource::ResequenceAndPushFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 494 · function

```
void FLiveLinkMessageBusSource::ResequenceAndPushFrame(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

AST · строки 494–578

```
496 Объявляет — FScopeLock Lock(&ResequencerCriticalSection);
498 Объявляет — FFrameResequencer& Resequencer = SubjectResequencers.FindOrAdd(SubjectKey.SubjectName);
499 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
502 Записывает в Resequencer.MaxBufferSize значение CachedResequencerMaxBufferSize.load(std::memory_order_relaxed)
503 Записывает в Resequencer.MaxWaitTimeSeconds значение CachedResequencerMaxWaitTimeSeconds.load(std::memory_order_relaxed)
507 Объявляет — const FLiveLinkBaseFrameData* IncomingData = FrameData.GetBaseData();
509 Если (IncomingData && IncomingData->FrameId != INDEX_NONE)
511   Объявляет — const bool bIsFirstFrame = !Resequencer.LastDeliveredFrameId.IsSet();
512   Объявляет — const bool bIsNextExpectedFrame = Resequencer.LastDeliveredFrameId.IsSet() && UE::LiveLink::Private::IsNextFrameId(IncomingData->FrameId, Resequencer.LastDeliveredFrameId.GetValue());
516   Объявляет — const bool bShouldResync = Resequencer.LastDeliveredFrameId.IsSet() && UE::LiveLink::Private::ShouldResyncFrameId(IncomingData->FrameId, Resequencer.LastDeliveredFrameId.GetValue(), Resequencer.MaxBufferSize);
519   Если (bIsFirstFrame || bIsNextExpectedFrame || bShouldResync)
521     Объявляет — const FQualifiedFrameTime& SceneTime = IncomingData->MetaData.SceneTime;
523     Если (bShouldResync)
525       Вызывает UE_LOGF(LogLiveLink, Warning, "Resequencer [%ls] RESYNC: FrameId=%d (was %d), SceneTime=%d+%.4f - Flushing %d buffered frames", *SubjectKey.SubjectName.ToString(), IncomingData->FrameId, Resequencer.LastDeliveredFrameId.GetValue(), SceneTime.Time.GetFrame().Value, SceneTime.Time.GetSubFrame(), Resequencer.BufferedFrames.Num())
534       Вызывает Resequencer.BufferedFrames.Empty()
535       Записывает в Resequencer.OldestFrameBufferTime значение 0.0
539     Вызывает Resequencer.UpdateLastDelivered(FrameData)
542     Вызывает PushClientSubjectFrameData_AnyThread(SubjectKey, MoveTemp(FrameData))
546     Объявляет — FLiveLinkFrameDataStruct ReadyFrame;
548     Цикл с условием — while (Resequencer.TryPopNextFrame(ReadyFrame, CurrentTime))
550       Объявляет — const FLiveLinkBaseFrameData* BufferedData = ReadyFrame.GetBaseData();
551       Вызывает PushClientSubjectFrameData_AnyThread(SubjectKey, MoveTemp(ReadyFrame))
553     Завершает вызов без значения
559 Если (IncomingData)
561   Объявляет — const FQualifiedFrameTime& SceneTime = IncomingData->MetaData.SceneTime;
564 Вызывает Resequencer.AddFrame(MoveTemp(FrameData), CurrentTime)
567 Записывает в Resequencer.PeakBufferDepth значение FMath::Max(Resequencer.PeakBufferDepth, Resequencer.BufferedFrames.Num())
571 Объявляет — FLiveLinkFrameDataStruct ReadyFrame;
573 Цикл с условием — while (Resequencer.TryPopNextFrame(ReadyFrame, CurrentTime))
575   Объявляет — const FLiveLinkBaseFrameData* BufferedData = ReadyFrame.GetBaseData();
576   Вызывает PushClientSubjectFrameData_AnyThread(SubjectKey, MoveTemp(ReadyFrame))
```

<a id="sym-73427"></a>

## FLiveLinkMessageBusSource::GetDeadSourceTimeout

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 580 · function

```
double FLiveLinkMessageBusSource::GetDeadSourceTimeout() const
```

AST · строки 580–583

```
582 Возвращает GetDefault<ULiveLinkSettings>()->GetMessageBusTimeBeforeRemovingDeadSource()
```

<a id="sym-73428"></a>

## FLiveLinkMessageBusSource::PushClientSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 585 · function

```
void FLiveLinkMessageBusSource::PushClientSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData)
```

AST · строки 585–590

```
589 Вызывает Client->PushSubjectStaticData_AnyThread(SubjectKey, Role, MoveTemp(StaticData))
```

<a id="sym-73429"></a>

## FLiveLinkMessageBusSource::PushClientSubjectFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 592 · function

```
void FLiveLinkMessageBusSource::PushClientSubjectFrameData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

AST · строки 592–596

```
595 Вызывает Client->PushSubjectFrameData_AnyThread(SubjectKey, MoveTemp(FrameData))
```

<a id="sym-73430"></a>

## FLiveLinkMessageBusSource::HandleHeartbeat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 598 · function

```
void FLiveLinkMessageBusSource::HandleHeartbeat(const FLiveLinkHeartbeatMessage & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление UpdateConnectionLastActive без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 598–601

```
600 Вызывает UpdateConnectionLastActive()
```

<a id="sym-73431"></a>

## FLiveLinkMessageBusSource::HandleClearSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 603 · function

```
void FLiveLinkMessageBusSource::HandleClearSubject(const FLiveLinkClearSubject & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 603–631

```
605 Вызывает UpdateConnectionLastActive()
607 Если (!Message.SubjectName.IsNone())
609   Объявляет — const FLiveLinkSubjectKey SubjectKey(SourceGuid, Message.SubjectName);
613   Объявляет — FScopeLock Lock(&ResequencerCriticalSection);
615   Если (FFrameResequencer* Resequencer = SubjectResequencers.Find(Message.SubjectName))
617     Объявляет — TArray<FLiveLinkFrameDataStruct> RemainingFrames;
618     Вызывает Resequencer->Flush(RemainingFrames)
620     Перебор — for (FLiveLinkFrameDataStruct& Frame : RemainingFrames)
622       Вызывает PushClientSubjectFrameData_AnyThread(SubjectKey, MoveTemp(Frame))
625     Вызывает SubjectResequencers.Remove(Message.SubjectName)
629   Вызывает Client->RemoveSubject_AnyThread(SubjectKey)
```

<a id="sym-73432"></a>

## FLiveLinkMessageBusSource::UpdateConnectionLastActive

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 633 · function

```
void FLiveLinkMessageBusSource::UpdateConnectionLastActive()
```

AST · строки 633–638

```
635 Объявляет — FScopeLock ConnectionTimeLock(&ConnectionLastActiveSection);
637 Записывает в ConnectionLastActive значение FPlatformTime::Seconds()
```

<a id="sym-73433"></a>

## FLiveLinkMessageBusSource::StartDiscovering

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 640 · function

```
void FLiveLinkMessageBusSource::StartDiscovering()
```

AST · строки 640–651

```
642 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
643   Если (bDiscovering)
645     Завершает вызов без значения
648   Объявляет — FLiveLinkMessageBusDiscoveryManager& DiscoveryManager = ILiveLinkModule::Get().GetMessageBusDiscoveryManager();
649   Вызывает DiscoveryManager.AddDiscoveryMessageRequest()
```

<a id="sym-73434"></a>

## FLiveLinkMessageBusSource::StopDiscovering

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 653 · function

```
void FLiveLinkMessageBusSource::StopDiscovering()
```

AST · строки 653–664

```
655 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
656   Если (!bDiscovering)
658     Завершает вызов без значения
661   Объявляет — FLiveLinkMessageBusDiscoveryManager& DiscoveryManager = ILiveLinkModule::Get().GetMessageBusDiscoveryManager();
662   Вызывает DiscoveryManager.RemoveDiscoveryMessageRequest()
```

<a id="sym-73435"></a>

## FLiveLinkMessageBusSource::SendConnectMessage

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 666 · function

```
void FLiveLinkMessageBusSource::SendConnectMessage()
```

AST · строки 666–677

```
668 Объявляет — FLiveLinkConnectMessage* ConnectMessage = FMessageEndpoint::MakeMessage<FLiveLinkConnectMessage>();
669 Записывает в ConnectMessage->LiveLinkVersion значение ILiveLinkClient::LIVELINK_VERSION
671 Объявляет — TMap<FName, FString> Annotations;
672 Вызывает AddAnnotations(Annotations)
673 Вызывает SendMessage(ConnectMessage, Annotations)
674 Вызывает StartHeartbeatEmitter()
675 Записывает в bIsValid значение true
676 Записывает в bIsShuttingDown значение false
```

<a id="sym-73436"></a>

## FLiveLinkMessageBusSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 679 · function

```
bool FLiveLinkMessageBusSource::RequestSourceShutdown()
```

AST · строки 679–718

```
681 Ветка препроцессора — #if WITH_EDITOR
682   Если (ULiveLinkMessageBusSourceSettings* MessageBusSettings = SourceSettings.Get())
684     Вызывает MessageBusSettings->OnPropertyChangedDelegate.RemoveAll(this)
688 Если (!bInitialized)
690   Возвращает true
693 Вызывает StopDiscovering()
695 Объявляет — FLiveLinkHeartbeatEmitter& HeartbeatEmitter = ILiveLinkModule::Get().GetHeartbeatEmitter();
696 Вызывает HeartbeatEmitter.StopHeartbeat(ConnectionAddress, MessageEndpoint)
699 Если (MessageEndpoint.IsValid())
701   Вызывает MessageEndpoint->Disable()
703 Вызывает MessageEndpoint.Reset()
704 Вызывает ConnectionAddress.Invalidate()
706 Вызывает RoleInstances.Empty()
710 Объявляет — FScopeLock Lock(&ResequencerCriticalSection);
711 Вызывает SubjectResequencers.Empty()
714 Записывает в bInitialized значение false
715 Записывает в bIsShuttingDown значение true
717 Возвращает true
```

<a id="sym-73437"></a>

## FLiveLinkMessageBusSource::GetSourceName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 720 · function

```
const FName & FLiveLinkMessageBusSource::GetSourceName() const
```

Границы Ctags · строки 720–724

```
722 Объявляет — static FName Name(TEXT("LiveLinkMessageBusSource"));
723 Возвращает Name
```

<a id="sym-73438"></a>

## FLiveLinkMessageBusSource::InitializeMessageEndpoint

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 726 · function

```
void FLiveLinkMessageBusSource::InitializeMessageEndpoint(FMessageEndpointBuilder & EndpointBuilder)
```

AST с фрагментами · строки 726–735

```
728 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS MessageEndpoint = EndpointBuilder .Handling<FLiveLinkHeartbeatMessage>(this, &FLiveLinkMessageBusSource::HandleHeartbeat) .Handling<FLiveLinkClearSubject>(this, &FLiveLinkMessageBusSource::HandleClearSubject) .ReceivingOnAnyThread() .WithCatchall(this, &FLiveLinkMessageBusSource::InternalHandleMessage);
734 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-73439"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::AddFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 737 · function

```
void FLiveLinkMessageBusSource::FFrameResequencer::AddFrame(FLiveLinkFrameDataStruct && Frame,double CurrentTime)
```

Границы Ctags · строки 737–763

```
740 Если (IsFrameTooLate(Frame))
742   Операция — DroppedLateFrameCount++
743   Вызывает UE_LOGF(LogLiveLink, Verbose, "Dropped late frame (already delivered later frame)")
744   Завершает вызов без значения
748 Объявляет — FFrameResequencer::FBufferedFrame& NewEntry = BufferedFrames.AddDefaulted_GetRef();
749 Записывает в NewEntry.Frame значение MoveTemp(Frame)
750 Записывает в NewEntry.BufferedAtSeconds значение CurrentTime
753 Вызывает BufferedFrames.StableSort([](const FFrameResequencer::FBufferedFrame& A, const FFrameResequencer::FBufferedFrame& B) { return UE::LiveLink::Private::IsFrameEarlierThan(A.Frame, B.Frame); })
759 Если (BufferedFrames.Num() == 1)
761   Записывает в OldestFrameBufferTime значение CurrentTime
```

<a id="sym-73440"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::AddFrame::__anon8c2dfcb80102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 754 · function

```
FLiveLinkMessageBusSource::FFrameResequencer::AddFrame::__anon8c2dfcb80102(const FFrameResequencer::FBufferedFrame& A, const FFrameResequencer::FBufferedFrame& B)
```

Лямбда AST · строки 754–756

```
753 Захват лямбды — []
755 Возвращает UE::LiveLink::Private::IsFrameEarlierThan(A.Frame, B.Frame)
```

<a id="sym-73441"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 765 · function

```
bool FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame(FLiveLinkFrameDataStruct & OutFrame,double CurrentTime)
```

Границы Ctags · строки 765–858

```
767 Если (BufferedFrames.Num() == 0)
769   Возвращает false
772 Объявляет — auto PopOldestByBufferedTime = [&]() { int32 OldestIndex = 0; double OldestTime = BufferedFrames[0].BufferedAtSeconds; for (int32 Index = 1; Index < BufferedFrames.Num(); ++Index) { if (BufferedFrames[Index].BufferedAtSeconds < OldestTime) { OldestTime = BufferedFrames[Index].BufferedAtSeconds; OldestIndex = Index; } } OutFrame = MoveTemp(BufferedFrames[OldestIndex].Frame); BufferedFrames.RemoveAt(OldestIndex); };
788 Объявляет — auto UpdateOldestBufferTime = [&]() { if (BufferedFrames.Num() > 0) { double NewOldest = BufferedFrames[0].BufferedAtSeconds; for (int32 Index = 1; Index < BufferedFrames.Num(); ++Index) { NewOldest = FMath::Min(NewOldest, BufferedFrames[Index].BufferedAtSeconds); } OldestFrameBufferTime = NewOldest; } else { OldestFrameBufferTime = 0.0; } };
806 Если (BufferedFrames.Num() >= MaxBufferSize)
808   Вызывает UE_LOGF(LogLiveLink, Verbose, "Resequencer buffer overflow (%d frames), flushing oldest", BufferedFrames.Num())
810   Вызывает PopOldestByBufferedTime()
812   Вызывает UpdateLastDelivered(OutFrame)
814   Вызывает UpdateOldestBufferTime()
816   Операция — ReorderedFrameCount++
818   Возвращает true
822 Если (CurrentTime - OldestFrameBufferTime > MaxWaitTimeSeconds)
824   Вызывает UE_LOGF(LogLiveLink, Verbose, "Resequencer timeout (%.3fs), flushing %d frames", CurrentTime - OldestFrameBufferTime, BufferedFrames.Num())
826   Вызывает PopOldestByBufferedTime()
828   Вызывает UpdateLastDelivered(OutFrame)
830   Вызывает UpdateOldestBufferTime()
832   Возвращает true
837 Если (BufferedFrames.Num() > 0)
839   Объявляет — const FLiveLinkBaseFrameData* OldestData = BufferedFrames[0].Frame.GetBaseData();
840   Если (OldestData && OldestData->FrameId != INDEX_NONE)
842     Объявляет — const bool bIsNextExpected = LastDeliveredFrameId.IsSet() && UE::LiveLink::Private::IsNextFrameId(OldestData->FrameId, LastDeliveredFrameId.GetValue());
845     Если (bIsNextExpected)
847       Записывает в OutFrame значение MoveTemp(BufferedFrames[0].Frame)
848       Вызывает BufferedFrames.RemoveAt(0)
849       Вызывает UpdateLastDelivered(OutFrame)
850       Вызывает UpdateOldestBufferTime()
851       Операция — ReorderedFrameCount++
852       Возвращает true
857 Возвращает false
```

<a id="sym-73442"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame::__anon8c2dfcb80202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 773 · function

```
FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame::__anon8c2dfcb80202()
```

Лямбда AST · строки 773–786

```
772 Захват лямбды — [&]
774 Объявляет — int32 OldestIndex = 0;
775 Объявляет — double OldestTime = BufferedFrames[0].BufferedAtSeconds;
776 Цикл — for (int32 Index = 1; Index < BufferedFrames.Num(); ++Index)
778   Если (BufferedFrames[Index].BufferedAtSeconds < OldestTime)
780     Записывает в OldestTime значение BufferedFrames[Index].BufferedAtSeconds
781     Записывает в OldestIndex значение Index
784 Записывает в OutFrame значение MoveTemp(BufferedFrames[OldestIndex].Frame)
785 Вызывает BufferedFrames.RemoveAt(OldestIndex)
```

<a id="sym-73443"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame::__anon8c2dfcb80302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 789 · function

```
FLiveLinkMessageBusSource::FFrameResequencer::TryPopNextFrame::__anon8c2dfcb80302()
```

Лямбда AST · строки 789–803

```
788 Захват лямбды — [&]
790 Если (BufferedFrames.Num() > 0)
792   Объявляет — double NewOldest = BufferedFrames[0].BufferedAtSeconds;
793   Цикл — for (int32 Index = 1; Index < BufferedFrames.Num(); ++Index)
795     Записывает в NewOldest значение FMath::Min(NewOldest, BufferedFrames[Index].BufferedAtSeconds)
797   Записывает в OldestFrameBufferTime значение NewOldest
799 Иначе
801   Записывает в OldestFrameBufferTime значение 0.0
```

<a id="sym-73444"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::Flush

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 860 · function

```
void FLiveLinkMessageBusSource::FFrameResequencer::Flush(TArray<FLiveLinkFrameDataStruct> & OutFrames)
```

Границы Ctags · строки 860–869

```
862 Вызывает OutFrames.Empty(BufferedFrames.Num())
863 Перебор — for (FFrameResequencer::FBufferedFrame& BufferedFrame : BufferedFrames)
865   Вызывает OutFrames.Add(MoveTemp(BufferedFrame.Frame))
867 Вызывает BufferedFrames.Empty()
868 Записывает в OldestFrameBufferTime значение 0.0
```

<a id="sym-73445"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::IsFrameTooLate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 871 · function

```
bool FLiveLinkMessageBusSource::FFrameResequencer::IsFrameTooLate(const FLiveLinkFrameDataStruct & Frame) const
```

Границы Ctags · строки 871–893

```
873 Объявляет — const FLiveLinkBaseFrameData* Data = Frame.GetBaseData();
874 Если (!Data)
876   Возвращает false
880 Если (LastDeliveredFrameId.IsSet() && Data->FrameId != INDEX_NONE)
884   Если (UE::LiveLink::Private::ShouldResyncFrameId(Data->FrameId, LastDeliveredFrameId.GetValue(), MaxBufferSize))
886     Возвращает false
889   Возвращает UE::LiveLink::Private::IsFrameIdEarlier(Data->FrameId, LastDeliveredFrameId.GetValue())
892 Возвращает false
```

<a id="sym-73446"></a>

## FLiveLinkMessageBusSource::FFrameResequencer::UpdateLastDelivered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 895 · function

```
void FLiveLinkMessageBusSource::FFrameResequencer::UpdateLastDelivered(const FLiveLinkFrameDataStruct & Frame)
```

Границы Ctags · строки 895–908

```
897 Объявляет — const FLiveLinkBaseFrameData* Data = Frame.GetBaseData();
898 Если (!Data)
900   Завершает вызов без значения
904 Если (Data->FrameId != INDEX_NONE)
906   Записывает в LastDeliveredFrameId значение Data->FrameId
```

<a id="sym-73447"></a>

## FLiveLinkMessageBusSource::AddAnnotations

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSource.cpp, строка 910 · function

```
void FLiveLinkMessageBusSource::AddAnnotations(TMap<FName,FString> & InOutAnnotations) const
```

AST · строки 910–917

```
912 Если (CVarLiveLinkSupportCompressPayloads.GetValueOnAnyThread())
915   Вызывает InOutAnnotations.Add({ FLiveLinkMessageAnnotation::CompressedPayloadSupport, TEXT("") })
```

<a id="sym-73448"></a>

## ULiveLinkMessageBusSourceFactory::GetSourceDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 16 · function

```
FText ULiveLinkMessageBusSourceFactory::GetSourceDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "SourceDisplayName", "Message Bus Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает LOCTEXT("SourceDisplayName", "Message Bus Source")
```

<a id="sym-73449"></a>

## ULiveLinkMessageBusSourceFactory::GetSourceTooltip

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 21 · function

```
FText ULiveLinkMessageBusSourceFactory::GetSourceTooltip() const
```

Возвращает результат LOCTEXT с аргументами "SourceTooltip", "Creates a connection to a Message Bus based Live Link Source". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает LOCTEXT("SourceTooltip", "Creates a connection to a Message Bus based Live Link Source")
```

<a id="sym-73450"></a>

## ULiveLinkMessageBusSourceFactory::BuildCreationPanel

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 26 · function

```
TSharedPtr<SWidget> ULiveLinkMessageBusSourceFactory::BuildCreationPanel(FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 26–31

```
28 Возвращает SNew(SLiveLinkMessageBusSourceFactory) .OnSourceSelected(FOnLiveLinkMessageBusSourceSelected::CreateUObject(this, &ULiveLinkMessageBusSourceFactory::OnSourceSelected, InOnLiveLinkSourceCreated)) .FactoryClass(GetClass())
```

<a id="sym-73451"></a>

## ULiveLinkMessageBusSourceFactory::MakeSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 33 · function

```
TSharedPtr<FLiveLinkMessageBusSource> ULiveLinkMessageBusSourceFactory::MakeSource(const FText & Name,const FText & MachineName,const FMessageAddress & Address,double TimeOffset) const
```

AST · строки 33–39

```
38 Возвращает MakeShared<FLiveLinkMessageBusSource>(Name, MachineName, Address, TimeOffset)
```

<a id="sym-73452"></a>

## ULiveLinkMessageBusSourceFactory::CreateSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 41 · function

```
TSharedPtr<ILiveLinkSource> ULiveLinkMessageBusSourceFactory::CreateSource(const FString & ConnectionString) const
```

AST · строки 41–51

```
43 Объявляет — FString Name;
44 Если (!FParse::Value(*ConnectionString, TEXT("Name="), Name))
46   Возвращает TSharedPtr<ILiveLinkSource>()
49 Объявляет — const double TimeOffset = 0.0;
50 Возвращает MakeSource(FText::FromString(Name), FText::GetEmpty(), FMessageAddress(), TimeOffset)
```

<a id="sym-73453"></a>

## ULiveLinkMessageBusSourceFactory::CreateConnectionString

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 54 · function

```
FString ULiveLinkMessageBusSourceFactory::CreateConnectionString(const FProviderPollResult & Result)
```

AST · строки 54–57

```
56 Возвращает FString::Printf(TEXT("Name=\"%s\""), *Result.Name)
```

<a id="sym-73454"></a>

## ULiveLinkMessageBusSourceFactory::OnSourceSelected

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceFactory.cpp, строка 59 · function

```
void ULiveLinkMessageBusSourceFactory::OnSourceSelected(FProviderPollResultPtr SelectedSource,FOnLiveLinkSourceCreated InOnLiveLinkSourceCreated) const
```

AST · строки 59–91

```
61 Если (SelectedSource.IsValid())
63   Ветка препроцессора — #if WITH_EDITOR
64     Объявляет — bool bDoesAlreadyExist = false;
66     Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
67     Объявляет — TArray<FGuid> Sources = LiveLinkClient.GetSources();
68     Перебор — for (FGuid SourceGuid : Sources)
70       Если (LiveLinkClient.GetSourceType(SourceGuid).ToString() == SelectedSource->Name)
72         Записывает в bDoesAlreadyExist значение true
73         Выходит из ближайшего цикла или switch — break;
78     Если (bDoesAlreadyExist)
80       Если (EAppReturnType::No == FMessageDialog::Open(EAppMsgType::YesNo, EAppReturnType::Yes, LOCTEXT("AddSourceWithSameName", "This provider name already exist. Are you sure you want to add a new one?")))
82         Завершает вызов без значения
87   Объявляет — TSharedPtr<FLiveLinkMessageBusSource> SharedPtr = MakeSource(FText::FromString(SelectedSource->Name), FText::FromString(SelectedSource->MachineName), SelectedSource->Address, SelectedSource->MachineTimeOffset);
88   Объявляет — FString ConnectionString = CreateConnectionString(*SelectedSource.Get());
89   Вызывает InOnLiveLinkSourceCreated.ExecuteIfBound(SharedPtr, MoveTemp(ConnectionString))
```

<a id="sym-73455"></a>

## ULiveLinkMessageBusSourceSettings::ULiveLinkMessageBusSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMessageBusSourceSettings.cpp, строка 9 · function

```
ULiveLinkMessageBusSourceSettings::ULiveLinkMessageBusSourceSettings()
```

AST · строки 9–12

```
11 Записывает в Mode значение GetDefault<ULiveLinkSettings>()->DefaultMessageBusSourceMode
```

<a id="sym-73456"></a>

## LLM_DEFINE_TAG

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 19 · prototype

```
LLM_DEFINE_TAG(LiveLink)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-73457"></a>

## LiveLinkModuleUtils::InPluginContent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 25 · function

```
FString LiveLinkModuleUtils::InPluginContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 25–29

```
27 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("LiveLink"))->GetContentDir();
28 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-73458"></a>

## FLiveLinkModule::FLiveLinkModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 37 · function

```
FLiveLinkModule::FLiveLinkModule()
```

AST · строки 37–46

```
38 Инициализирует — : LiveLinkClient() , LiveLinkMotionController(LiveLinkClient) , HeartbeatEmitter(MakeUnique<FLiveLinkHeartbeatEmitter>()) #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD , DiscoveryManager(MakeUnique<FLiveLinkMessageBusDiscoveryManager>()) #endif , LiveLinkDebugCommand(MakeUnique<FLiveLinkDebugCommand>(LiveLinkClient))
45 Пустое тело функции.
```

<a id="sym-73459"></a>

## FLiveLinkModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 48 · function

```
void FLiveLinkModule::StartupModule()
```

AST · строки 48–67

```
50 Вызывает LLM_SCOPE_BYTAG(LiveLink)
51 Вызывает FLiveLinkLogInstance::CreateInstance()
52 Вызывает CreateStyle()
54 Объявляет — const bool bUseModularClientReference = GConfig->GetBoolOrDefault( TEXT("LiveLink"), TEXT("bUseModularClientReference"), false, GEngineIni);
57 Если (!bUseModularClientReference)
59   Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&LiveLinkClient_AnyThread, &LiveLinkClient)
60   Вызывает IModularFeatures::Get().RegisterModularFeature(FLiveLinkClient::ModularFeatureName, &LiveLinkClient)
63 Вызывает LiveLinkMotionController.RegisterController()
66 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddRaw(this, &FLiveLinkModule::OnEngineLoopInitComplete)
```

<a id="sym-73460"></a>

## FLiveLinkModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 69 · function

```
void FLiveLinkModule::ShutdownModule()
```

AST · строки 69–91

```
71 Вызывает LLM_SCOPE_BYTAG(LiveLink)
72 Вызывает FCoreDelegates::OnFEngineLoopInitComplete.RemoveAll(this)
74 Вызывает HeartbeatEmitter->Exit()
75 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
76   Вызывает DiscoveryManager->Stop()
78 Вызывает LiveLinkMotionController.UnregisterController()
80 Объявляет — const bool bUseModularClientReference = GConfig->GetBoolOrDefault( TEXT("LiveLink"), TEXT("bUseModularClientReference"), false, GEngineIni);
83 Если (!bUseModularClientReference)
85   Вызывает IModularFeatures::Get().UnregisterModularFeature(FLiveLinkClient::ModularFeatureName, &LiveLinkClient)
86   Вызывает FPlatformAtomics::InterlockedExchangePtr((void**)&LiveLinkClient_AnyThread, nullptr)
89 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
90 Вызывает FLiveLinkLogInstance::DestroyInstance()
```

<a id="sym-73461"></a>

## FLiveLinkModule::RegisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 93 · function

```
FDelegateHandle FLiveLinkModule::RegisterMessageBusSourceFilter(const FOnLiveLinkShouldDisplaySource & Delegate)
```

AST · строки 93–98

```
95 Объявляет — FDelegateHandle Handle = Delegate.GetHandle();
96 Записывает в RegisteredSourceFilters.FindOrAdd(Handle) значение Delegate
97 Возвращает Handle
```

<a id="sym-73462"></a>

## FLiveLinkModule::UnregisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 100 · function

```
void FLiveLinkModule::UnregisterMessageBusSourceFilter(FDelegateHandle Handle)
```

Передаёт управление RegisteredSourceFilters.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает RegisteredSourceFilters.Remove(Handle)
```

<a id="sym-73463"></a>

## FLiveLinkModule::CreateStyle

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 105 · function

```
void FLiveLinkModule::CreateStyle()
```

AST · строки 105–132

```
107 Объявляет — static FName LiveLinkStyle(TEXT("LiveLinkCoreStyle"));
108 Записывает в StyleSet значение MakeShared<FSlateStyleSet>(LiveLinkStyle)
109 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
111 Объявляет — FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("LiveLink"))->GetContentDir();
113 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
115 Вызывает StyleSet->Set("LiveLinkIcon", new FSlateImageBrush((ContentDir / TEXT("LiveLink_16x")) + TEXT(".png"), Icon16x16))
117 Объявляет — const FSlateColor ValidColor = FSlateColor(FLinearColor(0.0146f, 0.7874f, 0.0736f));
118 Объявляет — const FSlateColor InvalidColor = FSlateColor(FLinearColor(1.0f, 0.4654f, 0.0f));
119 Объявляет — const FSlateColor ErrorColor = FSlateColor(FLinearColor(0.8524f, 0.0372f, 0.0372f));
120 Объявляет — const FSlateColor PausedColor = FSlateColor(FLinearColor(0.2159f, 0.2159f, 0.2159f));
123 Вызывает StyleSet->Set("LiveLink.Color.Valid", ValidColor)
124 Вызывает StyleSet->Set("LiveLink.Color.Invalid", InvalidColor)
125 Вызывает StyleSet->Set("LiveLink.Color.Error", ErrorColor)
126 Вызывает StyleSet->Set("LiveLink.Color.Paused", PausedColor)
128 Вызывает StyleSet->Set("LiveLink.Subject.Okay", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Checkmark"), Icon16x16, ValidColor))
129 Вызывает StyleSet->Set("LiveLink.Subject.Warning", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Warning"), Icon16x16, InvalidColor))
130 Вызывает StyleSet->Set("LiveLink.Subject.Pause", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Pause"), Icon16x16, PausedColor))
131 Вызывает StyleSet->Set("LiveLink.Subject.Error", new IMAGE_PLUGIN_BRUSH_SVG(TEXT("Starship/Error"), Icon16x16, ErrorColor))
```

<a id="sym-73464"></a>

## FLiveLinkModule::OnEngineLoopInitComplete

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 134 · function

```
void FLiveLinkModule::OnEngineLoopInitComplete()
```

AST · строки 134–175

```
136 Объявляет — ULiveLinkPreset* StartupPreset = nullptr;
137 Объявляет — const FString& CommandLine = FCommandLine::Get();
138 Объявляет — const TCHAR* PresetStr = TEXT("LiveLink.Preset.Apply Preset=");
139 Объявляет — const int32 CommandStartPos = CommandLine.Find(PresetStr);
141 Если (CommandStartPos != INDEX_NONE)
143   Объявляет — int32 PresetEndPos = CommandLine.Find(",", ESearchCase::IgnoreCase, ESearchDir::FromStart, CommandStartPos);
144   Объявляет — const int32 NextDoubleQuotesPos = CommandLine.Find("\"", ESearchCase::IgnoreCase, ESearchDir::FromStart, CommandStartPos);
146   Если ((PresetEndPos != INDEX_NONE) && (NextDoubleQuotesPos != INDEX_NONE))
148     Записывает в PresetEndPos значение FMath::Min(PresetEndPos, NextDoubleQuotesPos)
150   Иначе
150     Если (NextDoubleQuotesPos != INDEX_NONE)
152       Записывает в PresetEndPos значение NextDoubleQuotesPos
155   Если (PresetEndPos != INDEX_NONE)
157     Объявляет — const int32 PresetStartPos = CommandStartPos + FCString::Strlen(PresetStr);
158     Если (CommandLine.IsValidIndex(PresetStartPos) && CommandLine.IsValidIndex(PresetEndPos))
160       Объявляет — const FString LiveLinkPresetName = CommandLine.Mid(PresetStartPos, PresetEndPos - PresetStartPos);
161       Записывает в StartupPreset значение Cast<ULiveLinkPreset>(StaticLoadObject(ULiveLinkPreset::StaticClass(), nullptr, *LiveLinkPresetName))
166 Если (StartupPreset == nullptr)
168   Записывает в StartupPreset значение GetDefault<ULiveLinkSettings>()->DefaultLiveLinkPreset.LoadSynchronous()
171 Если (StartupPreset)
173   Вызывает StartupPreset->ApplyToClientLatent()
```

<a id="sym-73465"></a>

## IMPLEMENT_MODULE

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.cpp, строка 177 · prototype

```
IMPLEMENT_MODULE(FLiveLinkModule,LiveLink)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-73466"></a>

## FLiveLinkModule::FLiveLinkModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 22 · prototype

```
FLiveLinkModule::FLiveLinkModule()
```

[Разбор связанной реализации](symbols-0074.md#sym-73458)

<a id="sym-73467"></a>

## FLiveLinkModule::StartupModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 25 · prototype

```
void FLiveLinkModule::StartupModule()
```

[Разбор связанной реализации](symbols-0074.md#sym-73459)

Комментарий исходника

```
~ Begin IModuleInterface interface
```

<a id="sym-73468"></a>

## FLiveLinkModule::ShutdownModule

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 26 · prototype

```
void FLiveLinkModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0074.md#sym-73460)

<a id="sym-73469"></a>

## FLiveLinkModule::SupportsDynamicReloading

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 27 · function

```
bool FLiveLinkModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–27

```
27 Возвращает false
```

<a id="sym-73470"></a>

## FLiveLinkModule::GetHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 31 · function

```
FLiveLinkHeartbeatEmitter & FLiveLinkModule::GetHeartbeatEmitter()
```

Границы Ctags · строки 31–31

```
31 Возвращает *HeartbeatEmitter
```

<a id="sym-73471"></a>

## FLiveLinkModule::GetMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 33 · function

```
FLiveLinkMessageBusDiscoveryManager & FLiveLinkModule::GetMessageBusDiscoveryManager()
```

Границы Ctags · строки 33–33

```
33 Возвращает *DiscoveryManager
```

<a id="sym-73472"></a>

## FLiveLinkModule::GetStyle

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 35 · function

```
TSharedPtr<FSlateStyleSet> FLiveLinkModule::GetStyle()
```

AST · строки 35–35

```
35 Возвращает StyleSet
```

<a id="sym-73473"></a>

## FLiveLinkModule::RegisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 37 · prototype

```
FDelegateHandle FLiveLinkModule::RegisterMessageBusSourceFilter(const FOnLiveLinkShouldDisplaySource & SourceFilter)
```

[Разбор связанной реализации](symbols-0074.md#sym-73461)

<a id="sym-73474"></a>

## FLiveLinkModule::UnregisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 38 · prototype

```
void FLiveLinkModule::UnregisterMessageBusSourceFilter(FDelegateHandle Handle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73462)

<a id="sym-73475"></a>

## FLiveLinkModule::GetSourceFilters

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 40 · function

```
const TMap<FDelegateHandle,FOnLiveLinkShouldDisplaySource> & FLiveLinkModule::GetSourceFilters() const
```

Границы Ctags · строки 40–43

```
42 Возвращает RegisteredSourceFilters
```

<a id="sym-73476"></a>

## FLiveLinkModule::OnSubjectOutboundNameModified

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 45 · function

```
FOnSubjectOutboundNameModified & FLiveLinkModule::OnSubjectOutboundNameModified()
```

Границы Ctags · строки 45–48

```
47 Возвращает OutboundNameModifiedDelegate
```

<a id="sym-73477"></a>

## FLiveLinkModule::CreateStyle

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 53 · prototype

```
void FLiveLinkModule::CreateStyle()
```

[Разбор связанной реализации](symbols-0074.md#sym-73463)

<a id="sym-73478"></a>

## FLiveLinkModule::OnEngineLoopInitComplete

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkModule.h, строка 54 · prototype

```
void FLiveLinkModule::OnEngineLoopInitComplete()
```

[Разбор связанной реализации](symbols-0074.md#sym-73464)

<a id="sym-73479"></a>

## FLiveLinkMotionController::FLiveLinkMotionControllerEnumeratedSource::FLiveLinkMotionControllerEnumeratedSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 27 · function

```
FLiveLinkMotionController::FLiveLinkMotionControllerEnumeratedSource::FLiveLinkMotionControllerEnumeratedSource(const FLiveLinkSubjectKey & Key,FName MotionSourceName)
```

AST · строки 27–27

```
27 Инициализирует — : SubjectKey(Key), MotionSource(MotionSourceName)
27 Пустое тело функции.
```

<a id="sym-73480"></a>

## FLiveLinkMotionController::FLiveLinkMotionController

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 34 · function

```
FLiveLinkMotionController::FLiveLinkMotionController(FLiveLinkClient & InClient)
```

AST · строки 34–39

```
34 Инициализирует — : Client(InClient)
36 Вызывает BuildSourceData()
37 Записывает в OnSubjectsChangedHandle значение Client.OnLiveLinkSubjectsChanged().AddRaw(this, &FLiveLinkMotionController::OnSubjectsChangedHandler)
38 Записывает в WildcardSource значение FGuid::NewGuid()
```

<a id="sym-73481"></a>

## FLiveLinkMotionController::~FLiveLinkMotionController

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 41 · function

```
FLiveLinkMotionController::~FLiveLinkMotionController()
```

AST · строки 41–45

```
43 Вызывает Client.OnLiveLinkSubjectsChanged().Remove(OnSubjectsChangedHandle)
44 Вызывает OnSubjectsChangedHandle.Reset()
```

<a id="sym-73482"></a>

## FLiveLinkMotionController::RegisterController

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 47 · function

```
void FLiveLinkMotionController::RegisterController()
```

AST · строки 47–50

```
49 Вызывает IModularFeatures::Get().RegisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-73483"></a>

## FLiveLinkMotionController::UnregisterController

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 52 · function

```
void FLiveLinkMotionController::UnregisterController()
```

AST · строки 52–55

```
54 Вызывает IModularFeatures::Get().UnregisterModularFeature(GetModularFeatureName(), this)
```

<a id="sym-73484"></a>

## FLiveLinkMotionController::GetControllerOrientationAndPosition

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 57 · function

```
bool FLiveLinkMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,float) const
```

AST · строки 57–72

```
59 Объявляет — FLiveLinkSubjectKey SubjectKey = GetSubjectKeyFromMotionSource(MotionSource);
61 Объявляет — FLiveLinkSubjectFrameData FrameData;
62 Если (Client.EvaluateFrame_AnyThread(SubjectKey.SubjectName, ULiveLinkTransformRole::StaticClass(), FrameData))
64   Если (FLiveLinkTransformFrameData* TransformFrameData = FrameData.FrameData.Cast<FLiveLinkTransformFrameData>())
66     Записывает в OutPosition значение TransformFrameData->Transform.GetLocation()
67     Записывает в OutOrientation значение TransformFrameData->Transform.GetRotation().Rotator()
68     Возвращает true
71 Возвращает false
```

<a id="sym-73485"></a>

## FLiveLinkMotionController::GetControllerOrientationAndPosition

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 74 · function

```
bool FLiveLinkMotionController::GetControllerOrientationAndPosition(const int32 ControllerIndex,const FName MotionSource,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 74–80

```
76 Записывает в OutbProvidedLinearVelocity значение false
77 Записывает в OutbProvidedAngularVelocity значение false
78 Записывает в OutbProvidedLinearAcceleration значение false
79 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-73486"></a>

## FLiveLinkMotionController::GetControllerOrientationAndPositionForTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 82 · function

```
bool FLiveLinkMotionController::GetControllerOrientationAndPositionForTime(const int32 ControllerIndex,const FName MotionSource,FTimespan Time,bool & OutTimeWasUsed,FRotator & OutOrientation,FVector & OutPosition,bool & OutbProvidedLinearVelocity,FVector & OutLinearVelocity,bool & OutbProvidedAngularVelocity,FVector & OutAngularVelocityAsAxisAndLength,bool & OutbProvidedLinearAcceleration,FVector & OutLinearAcceleration,float WorldToMetersScale) const
```

AST · строки 82–89

```
84 Записывает в OutTimeWasUsed значение false
85 Записывает в OutbProvidedLinearVelocity значение false
86 Записывает в OutbProvidedAngularVelocity значение false
87 Записывает в OutbProvidedLinearAcceleration значение false
88 Возвращает GetControllerOrientationAndPosition(ControllerIndex, MotionSource, OutOrientation, OutPosition, WorldToMetersScale)
```

<a id="sym-73487"></a>

## FLiveLinkMotionController::GetCustomParameterValue

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 91 · function

```
float FLiveLinkMotionController::GetCustomParameterValue(const FName MotionSource,FName ParameterName,bool & bValueFound) const
```

AST · строки 91–113

```
93 Объявляет — FLiveLinkSubjectKey SubjectKey = GetSubjectKeyFromMotionSource(MotionSource);
95 Объявляет — FLiveLinkSubjectFrameData EvaluatedData;
96 Если (Client.EvaluateFrame_AnyThread(SubjectKey.SubjectName, ULiveLinkBasicRole::StaticClass(), EvaluatedData))
98   Если (EvaluatedData.FrameData.GetBaseData())
100     Объявляет — FLiveLinkBaseFrameData& BaseFrameData = *EvaluatedData.FrameData.GetBaseData();
102     Объявляет — float FoundValue = 0.f;
103     Если (EvaluatedData.StaticData.GetBaseData()->FindPropertyValue(BaseFrameData, ParameterName, FoundValue))
105       Записывает в bValueFound значение true
106       Возвращает FoundValue
111 Записывает в bValueFound значение false
112 Возвращает 0.f
```

<a id="sym-73488"></a>

## FLiveLinkMotionController::GetControllerTrackingStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 115 · function

```
ETrackingStatus FLiveLinkMotionController::GetControllerTrackingStatus(const int32 ControllerIndex,const FName MotionSource) const
```

AST · строки 115–125

```
117 Объявляет — FLiveLinkSubjectKey SubjectKey = GetSubjectKeyFromMotionSource(MotionSource);
119 Объявляет — FLiveLinkSubjectFrameData EvaluatedData;
120 Если (Client.EvaluateFrame_AnyThread(SubjectKey.SubjectName, ULiveLinkBasicRole::StaticClass(), EvaluatedData))
122   Возвращает ETrackingStatus::Tracked
124 Возвращает ETrackingStatus::NotTracked
```

<a id="sym-73489"></a>

## FLiveLinkMotionController::GetMotionControllerDeviceTypeName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 128 · function

```
FName FLiveLinkMotionController::GetMotionControllerDeviceTypeName() const
```

AST · строки 128–132

```
130 Объявляет — static FName LiveLinkMotionControllerName(TEXT("LiveLinkMotionController"));
131 Возвращает LiveLinkMotionControllerName
```

<a id="sym-73490"></a>

## FLiveLinkMotionController::BuildSourceData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 135 · function

```
void FLiveLinkMotionController::BuildSourceData()
```

AST · строки 135–180

```
137 Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = Client.GetSubjects(true, true);
139 Объявляет — TMap<FGuid, TArray<FName>> LiveLinkSubjects;
140 Вызывает LiveLinkSubjects.Add(WildcardSource)
142 Перебор — for (const FLiveLinkSubjectKey& Subject : SubjectKeys)
144   Вызывает LiveLinkSubjects.FindOrAdd(Subject.Source).Add(Subject.SubjectName)
145   Вызывает LiveLinkSubjects.FindChecked(WildcardSource).Add(Subject.SubjectName)
148 Объявляет — TArray<FGuid> SourceGuids;
149 Вызывает LiveLinkSubjects.GenerateKeyArray(SourceGuids)
151 Операция — typedef TPair<FGuid, FText> FHeaderEntry;
152 Объявляет — TArray<FHeaderEntry> Headers;
153 Вызывает Headers.Reserve(SourceGuids.Num())
155 Перебор — for (const FGuid& Source : SourceGuids)
157   Объявляет — FText SourceName = (Source == WildcardSource) ? LOCTEXT("LiveLinkAnySource", "Any") : Client.GetSourceType(Source);
158   Вызывает Headers.Emplace(Source, SourceName)
162 Объявляет — FGuid& CaptureWildcardSource = WildcardSource;
163 Вызывает Headers.Sort([CaptureWildcardSource](const FHeaderEntry& A, const FHeaderEntry& B) { return A.Key == CaptureWildcardSource || A.Value.CompareToCaseIgnored(B.Value) <= 0; })
167 Вызывает EnumeratedSources.Reset()
168 Вызывает EnumeratedSources.Reserve(SubjectKeys.Num())
170 Перебор — for (const FHeaderEntry& Header : Headers)
172   Объявляет — TArray<FName> Subjects = LiveLinkSubjects.FindChecked(Header.Key);
173   Вызывает Subjects.Sort(FNameLexicalLess())
174   Перебор — for (FName Subject : Subjects)
176     Объявляет — FName FullName = *FString::Format(TEXT("{0} ({1})"), { Subject.ToString(), Header.Value.ToString() });
177     Вызывает EnumeratedSources.Emplace(FLiveLinkSubjectKey(Header.Key, Subject), FullName)
```

<a id="sym-73491"></a>

## FLiveLinkMotionController::BuildSourceData::__anona06db6d70102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 163 · function

```
FLiveLinkMotionController::BuildSourceData::__anona06db6d70102(const FHeaderEntry& A, const FHeaderEntry& B)
```

Лямбда AST · строки 163–163

```
163 Захват лямбды — [CaptureWildcardSource]
163 Возвращает A.Key == CaptureWildcardSource || A.Value.CompareToCaseIgnored(B.Value) <= 0
```

<a id="sym-73492"></a>

## FLiveLinkMotionController::EnumerateSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 182 · function

```
void FLiveLinkMotionController::EnumerateSources(TArray<FMotionControllerSource> & Sources) const
```

AST · строки 182–193

```
184 Перебор — for (const FLiveLinkMotionControllerEnumeratedSource& Source : EnumeratedSources)
186   Объявляет — FMotionControllerSource SourceDesc(Source.MotionSource);
187   Ветка препроцессора — #if WITH_EDITOR
188     Объявляет — static const FName LiveLinkCategoryName(TEXT("LiveLink"));
189     Записывает в SourceDesc.EditorCategory значение LiveLinkCategoryName
191   Вызывает Sources.Add(SourceDesc)
```

<a id="sym-73493"></a>

## FLiveLinkMotionController::GetHandJointPosition

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 195 · function

```
bool FLiveLinkMotionController::GetHandJointPosition(const FName MotionSource,int jointIndex,FVector & OutPosition) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 195–195

```
195 Возвращает false
```

<a id="sym-73494"></a>

## FLiveLinkMotionController::GetSubjectKeyFromMotionSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 198 · function

```
FLiveLinkSubjectKey FLiveLinkMotionController::GetSubjectKeyFromMotionSource(FName MotionSource) const
```

AST · строки 198–206

```
200 Объявляет — const FLiveLinkMotionControllerEnumeratedSource* EnumeratedSource = EnumeratedSources.FindByPredicate([&](const FLiveLinkMotionControllerEnumeratedSource& Item) { return Item.MotionSource == MotionSource; });
201 Если (EnumeratedSource)
203   Возвращает EnumeratedSource->SubjectKey
205 Возвращает FLiveLinkSubjectKey(FGuid(), MotionSource)
```

<a id="sym-73495"></a>

## FLiveLinkMotionController::GetSubjectKeyFromMotionSource::__anona06db6d70202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 200 · function

```
FLiveLinkMotionController::GetSubjectKeyFromMotionSource::__anona06db6d70202(const FLiveLinkMotionControllerEnumeratedSource& Item)
```

Лямбда AST · строки 200–200

```
200 Захват лямбды — [&]
200 Возвращает Item.MotionSource == MotionSource
```

<a id="sym-73496"></a>

## FLiveLinkMotionController::OnSubjectsChangedHandler

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkMotionController.h, строка 209 · function

```
void FLiveLinkMotionController::OnSubjectsChangedHandler()
```

Передаёт управление BuildSourceData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает BuildSourceData()
```

<a id="sym-73497"></a>

## __anon48737ccb0111::__anon48737ccb0202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 23 · function

```
__anon48737ccb0111::__anon48737ccb0202(const TArray<FString>& Args)
```

Лямбда AST · строки 23–41

```
22 Захват лямбды — []
25 Если (GFrameCounter > 1)
27   Перебор — for (const FString& Element : Args)
29     Объявляет — const TCHAR* PresetStr = TEXT("Preset=");
30     Объявляет — const int32 FoundElement = Element.Find(PresetStr);
31     Если (FoundElement != INDEX_NONE)
33       Объявляет — UObject* Object = StaticLoadObject(ULiveLinkPreset::StaticClass(), nullptr, *Element + FoundElement + FCString::Strlen(PresetStr));
34       Если (Object)
36         Вызывает CastChecked<ULiveLinkPreset>(Object)->ApplyToClientLatent()
```

<a id="sym-73498"></a>

## __anon48737ccb0111::__anon48737ccb0302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 48 · function

```
__anon48737ccb0111::__anon48737ccb0302(const TArray<FString>& Args)
```

Лямбда AST · строки 48–62

```
47 Захват лямбды — []
49 Перебор — for (const FString& Element : Args)
51   Объявляет — const TCHAR* PresetStr = TEXT("Preset=");
52   Объявляет — const int32 FoundElement = Element.Find(PresetStr);
53   Если (FoundElement != INDEX_NONE)
55     Объявляет — UObject* Object = StaticLoadObject(ULiveLinkPreset::StaticClass(), nullptr, *Element + FoundElement + FCString::Strlen(PresetStr));
56     Если (Object)
58       Вызывает CastChecked<ULiveLinkPreset>(Object)->AddToClient()
```

<a id="sym-73499"></a>

## __anon48737ccb0111::__anon48737ccb0402

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 69 · function

```
__anon48737ccb0111::__anon48737ccb0402()
```

Лямбда AST · строки 69–81

```
68 Захват лямбды — []
70 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
72   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
73   Вызывает LiveLinkClient.RemoveAllSources()
74   Вызывает LiveLinkClient.Tick()
75   Вызывает FLiveLinkLog::Info(TEXT("Removed all LiveLink sources"))
77 Иначе
79   Вызывает FLiveLinkLog::Error(TEXT("LiveLink client not available"))
```

<a id="sym-73500"></a>

## FApplyToClientPollingOperation::FApplyToClientPollingOperation

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 102 · function

```
FApplyToClientPollingOperation::FApplyToClientPollingOperation(ULiveLinkPreset * Preset)
```

AST · строки 102–105

```
103 Инициализирует — : WeakPreset(Preset)
104 Пустое тело функции.
```

<a id="sym-73501"></a>

## FApplyToClientPollingOperation::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 107 · function

```
EApplyToClientUpdateResult FApplyToClientPollingOperation::Update()
```

AST · строки 107–162

```
109 Объявляет — bool bResult = true;
111 Объявляет — ULiveLinkPreset* Preset = WeakPreset.Get();
112 Если (!Preset || !IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
114   Вызывает FLiveLinkLog::Error(TEXT("Could not apply preset"))
115   Возвращает EApplyToClientUpdateResult::Failure
118 Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
120 Если (LastTimeSinceUpdate == 0.0)
123   Вызывает LiveLinkClient.RemoveAllSources()
124   Записывает в LastTimeSinceUpdate значение FApp::GetCurrentTime()
127 Вызывает LiveLinkClient.Tick()
129 Объявляет — constexpr bool bEvenIfPendingKill = true;
130 Если (LiveLinkClient.GetSources(bEvenIfPendingKill).Num() == 0)
132   Перебор — for (const FLiveLinkSourcePreset& SourcePreset : Preset->GetSourcePresets())
134     Обновляет bResult операцией &= с LiveLinkClient.CreateSource(SourcePreset)
137   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : Preset->GetSubjectPresets())
139     Обновляет bResult операцией &= с LiveLinkClient.CreateSubject(SubjectPreset)
142   Если (bResult)
144     Вызывает FLiveLinkLog::Info(TEXT("Applied '%s'"), *Preset->GetFullName())
146   Иначе
148     Вызывает FLiveLinkLog::Error(TEXT("Could not apply '%s'"), *Preset->GetFullName())
151   Возвращает bResult ? EApplyToClientUpdateResult::Success : EApplyToClientUpdateResult::Failure
154 Обновляет RemainingTime операцией -= с FApp::GetCurrentTime() - LastTimeSinceUpdate
155 Если (RemainingTime <= 0.0)
157   Возвращает EApplyToClientUpdateResult::Failure
160 Записывает в LastTimeSinceUpdate значение FApp::GetCurrentTime()
161 Возвращает EApplyToClientUpdateResult::Pending
```

<a id="sym-73502"></a>

## FApplyToClientLatentAction::FApplyToClientLatentAction

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 175 · function

```
FApplyToClientLatentAction::FApplyToClientLatentAction(const FLatentActionInfo & InLatentInfo,ULiveLinkPreset * InOwnerPreset)
```

AST · строки 175–181

```
176 Инициализирует — : ExecutionFunction(InLatentInfo.ExecutionFunction) , OutputLink(InLatentInfo.Linkage) , CallbackTarget(InLatentInfo.CallbackTarget) , ApplyOperation(InOwnerPreset)
180 Пустое тело функции.
```

<a id="sym-73503"></a>

## FApplyToClientLatentAction::UpdateOperation

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 183 · function

```
void FApplyToClientLatentAction::UpdateOperation(FLatentResponse & Response)
```

AST · строки 183–189

```
185 Если (ApplyOperation.Update() != FApplyToClientPollingOperation::EApplyToClientUpdateResult::Pending)
187   Вызывает Response.FinishAndTriggerIf(true, ExecutionFunction, OutputLink, CallbackTarget)
```

<a id="sym-73504"></a>

## ULiveLinkPreset::~ULiveLinkPreset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 192 · function

```
ULiveLinkPreset::~ULiveLinkPreset()
```

Передаёт управление ClearApplyToClientTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает ClearApplyToClientTimer()
```

<a id="sym-73505"></a>

## ULiveLinkPreset::ApplyToClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 197 · function

```
bool ULiveLinkPreset::ApplyToClient() const
```

AST · строки 197–229

```
199 Объявляет — bool bResult = false;
200 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
202   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
204   Вызывает LiveLinkClient.RemoveAllSources()
205   Вызывает LiveLinkClient.Tick()
207   Записывает в bResult значение true
208   Перебор — for (const FLiveLinkSourcePreset& SourcePreset : Sources)
210     Обновляет bResult операцией &= с LiveLinkClient.CreateSource(SourcePreset)
213   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : Subjects)
215     Обновляет bResult операцией &= с LiveLinkClient.CreateSubject(SubjectPreset)
219 Если (bResult)
221   Вызывает FLiveLinkLog::Info(TEXT("Applied '%s'"), *GetFullName())
223 Иначе
225   Вызывает FLiveLinkLog::Error(TEXT("Could not apply '%s'"), *GetFullName())
228 Возвращает bResult
```

<a id="sym-73506"></a>

## ULiveLinkPreset::ApplyToClientLatent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 231 · function

```
void ULiveLinkPreset::ApplyToClientLatent(UObject * WorldContextObject,FLatentActionInfo LatentInfo)
```

AST · строки 231–241

```
233 Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull))
235   Объявляет — FLatentActionManager& LatentActionManager = World->GetLatentActionManager();
236   Если (!LatentActionManager.FindExistingAction<FApplyToClientLatentAction>(LatentInfo.CallbackTarget, LatentInfo.UUID))
238     Вызывает LatentActionManager.AddNewAction(LatentInfo.CallbackTarget, LatentInfo.UUID, new FApplyToClientLatentAction(LatentInfo, this))
```

<a id="sym-73507"></a>

## ULiveLinkPreset::ApplyToClientLatent

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 243 · function

```
void ULiveLinkPreset::ApplyToClientLatent(TFunction<void (bool)> CompletionCallback)
```

AST · строки 243–280

```
245 Если (ApplyToClientPollingOperation.IsValid())
247   Вызывает FLiveLinkLog::Error(TEXT("Could not apply '%s', operation is already in progress."), *GetFullName())
248   Если (CompletionCallback != nullptr)
250     Вызывает CompletionCallback(false)
252   Завершает вызов без значения
255 Записывает в ApplyToClientPollingOperation значение MakePimpl<FApplyToClientPollingOperation>(this)
258 Записывает в ApplyToClientEndFrameHandle значение FCoreDelegates::OnEndFrame.AddLambda([WeakThis = TWeakObjectPtr<ULiveLinkPreset>(this), WrappedCallback = MoveTemp(CompletionCallback), Count = ApplyCount]() { if (ensure(WeakThis->ApplyToClientPollingOperation)) { FApplyToClientPollingOperation::EApplyToClientUpdateResult Result = WeakThis->ApplyToClientPollingOperation->Update(); if (Result != FApplyToClientPollingOperation::EApplyToClientUpdateResult::Pending) { WeakThis->ApplyToClientPollingOperation.Reset(); if (WrappedCallback != nullptr) { WrappedCallback(Result == FApplyToClientPollingOperation::EApplyToClientUpdateResult::Success ? true : false); } UE_LOGF(LogTemp, Verbose, "Clearing preset %ls (%d)", *WeakThis->GetFullName(), Count); WeakThis->ClearApplyToClientTimer(); } } })
279 Вызывает UE_LOGF(LogTemp, Verbose, "Applying preset %ls (%d)", *GetFullName(), ApplyCount++)
```

<a id="sym-73508"></a>

## ULiveLinkPreset::ApplyToClientLatent::__anon48737ccb0502

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 259 · function

```
ULiveLinkPreset::ApplyToClientLatent::__anon48737ccb0502()
```

Лямбда AST · строки 259–277

```
258 Захват лямбды — [WeakThis = TWeakObjectPtr<ULiveLinkPreset>(this), WrappedCallback = MoveTemp(CompletionCallback), Count = ApplyCount]
260 Если (ensure(WeakThis->ApplyToClientPollingOperation))
262   Объявляет — FApplyToClientPollingOperation::EApplyToClientUpdateResult Result = WeakThis->ApplyToClientPollingOperation->Update();
263   Если (Result != FApplyToClientPollingOperation::EApplyToClientUpdateResult::Pending)
265     Вызывает WeakThis->ApplyToClientPollingOperation.Reset()
267     Если (WrappedCallback != nullptr)
269       Вызывает WrappedCallback(Result == FApplyToClientPollingOperation::EApplyToClientUpdateResult::Success ? true : false)
272     Вызывает UE_LOGF(LogTemp, Verbose, "Clearing preset %ls (%d)", *WeakThis->GetFullName(), Count)
274     Вызывает WeakThis->ClearApplyToClientTimer()
```

<a id="sym-73509"></a>

## ULiveLinkPreset::CancelLatentAction

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 282 · function

```
void ULiveLinkPreset::CancelLatentAction()
```

AST · строки 282–286

```
284 Вызывает ClearApplyToClientTimer()
285 Вызывает ApplyToClientPollingOperation.Reset()
```

<a id="sym-73510"></a>

## ULiveLinkPreset::AddToClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 288 · function

```
bool ULiveLinkPreset::AddToClient(const bool bRecreatePresets) const
```

AST · строки 288–357

```
290 Объявляет — bool bResult = false;
291 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
293   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
295   Объявляет — TArray<FGuid> AllSources;
296   Вызывает AllSources.Append(LiveLinkClient.GetSources())
297   Вызывает AllSources.Append(LiveLinkClient.GetVirtualSources())
298   Объявляет — const TArray<FLiveLinkSubjectKey> AllSubjects = LiveLinkClient.GetSubjects(true, true);
300   Объявляет — TSet<FGuid> FoundSources;
301   Объявляет — TSet<FLiveLinkSubjectKey> FoundSubjects;
303   Перебор — for (const FLiveLinkSourcePreset& SourcePreset : Sources)
305     Если (AllSources.Contains(SourcePreset.Guid))
307       Если (bRecreatePresets)
309         Вызывает LiveLinkClient.RemoveSource(SourcePreset.Guid)
311       Иначе
313         Вызывает FoundSources.Add(SourcePreset.Guid)
318   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : Subjects)
320     Если (AllSubjects.Contains(SubjectPreset.Key))
322       Если (bRecreatePresets)
324         Вызывает LiveLinkClient.RemoveSubject_AnyThread(SubjectPreset.Key)
326       Иначе
328         Вызывает FoundSubjects.Add(SubjectPreset.Key)
333   Вызывает LiveLinkClient.Tick()
335   Записывает в bResult значение true
336   Перебор — for (const FLiveLinkSourcePreset& SourcePreset : Sources)
338     Обновляет bResult операцией &= с (FoundSources.Contains(SourcePreset.Guid) || LiveLinkClient.CreateSource(SourcePreset))
341   Перебор — for (const FLiveLinkSubjectPreset& SubjectPreset : Subjects)
343     Обновляет bResult операцией &= с (FoundSubjects.Contains(SubjectPreset.Key) || LiveLinkClient.CreateSubject(SubjectPreset))
347 Если (bResult)
349   Вызывает FLiveLinkLog::Info(TEXT("Added '%s'"), *GetFullName())
351 Иначе
353   Вызывает FLiveLinkLog::Error(TEXT("Could not add '%s'"), *GetFullName())
356 Возвращает bResult
```

<a id="sym-73511"></a>

## ULiveLinkPreset::BuildFromClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 359 · function

```
void ULiveLinkPreset::BuildFromClient()
```

AST · строки 359–387

```
361 Вызывает Sources.Reset()
362 Вызывает Subjects.Reset()
364 Если (IModularFeatures::Get().IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
366   Объявляет — FLiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName);
368   Перебор — for (const FGuid& SourceGuid : LiveLinkClient.GetSources())
370     Вызывает Sources.Add(LiveLinkClient.GetSourcePreset(SourceGuid, this))
373   Перебор — for (const FGuid& SourceGuid : LiveLinkClient.GetVirtualSources())
375     Объявляет — FLiveLinkSourcePreset NewPreset = LiveLinkClient.GetSourcePreset(SourceGuid, this);
376     Если (NewPreset.Guid.IsValid())
378       Вызывает Sources.Add(MoveTemp(NewPreset))
382   Перебор — for (FLiveLinkSubjectKey SubjectKey : LiveLinkClient.GetSubjects(true, true))
384     Вызывает Subjects.Add(LiveLinkClient.GetSubjectPreset(SubjectKey, this))
```

<a id="sym-73512"></a>

## ULiveLinkPreset::ClearApplyToClientTimer

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkPreset.cpp, строка 389 · function

```
void ULiveLinkPreset::ClearApplyToClientTimer()
```

AST · строки 389–395

```
391 Если (ApplyToClientEndFrameHandle.IsValid())
393   Вызывает FCoreDelegates::OnEndFrame.Remove(ApplyToClientEndFrameHandle)
```

<a id="sym-73513"></a>

## FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSettings.cpp, строка 10 · function

```
FLiveLinkRoleProjectSetting::FLiveLinkRoleProjectSetting(TSubclassOf<ULiveLinkSubjectSettings> DefaultSettingsClass)
```

AST · строки 10–13

```
11 Инициализирует — : SettingClass(DefaultSettingsClass)
12 Пустое тело функции.
```

<a id="sym-73514"></a>

## ULiveLinkSettings::ULiveLinkSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSettings.cpp, строка 16 · function

```
ULiveLinkSettings::ULiveLinkSettings()
```

AST · строки 16–29

```
17 Инициализирует — : ClockOffsetCorrectionStep(100e-6f) , DefaultMessageBusSourceMode(ELiveLinkSourceMode::EngineTime) , MessageBusPingRequestFrequency(1.0) , MessageBusHeartbeatFrequency(1.0) , MessageBusHeartbeatTimeout(2.0) , MessageBusTimeBeforeRemovingInactiveSource(5.0) , TimeWithoutFrameToBeConsiderAsInvalid(0.5) , ValidColor(FColor(31, 228, 75)) , InvalidColor(FColor(255, 184, 0)) , TextSizeSource(16) , TextSizeSubject(12)
28 Пустое тело функции.
```

<a id="sym-73515"></a>

## ULiveLinkSettings::GetDefaultSettingForRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSettings.cpp, строка 31 · function

```
FLiveLinkRoleProjectSetting ULiveLinkSettings::GetDefaultSettingForRole(TSubclassOf<ULiveLinkRole> Role) const
```

AST · строки 31–48

```
33 Объявляет — int32 IndexOf = DefaultRoleSettings.IndexOfByPredicate([Role](const FLiveLinkRoleProjectSetting& Other) {return Other.Role == Role; });
34 Если (IndexOf != INDEX_NONE)
36   Возвращает DefaultRoleSettings[IndexOf]
39 Объявляет — TSubclassOf<ULiveLinkSubjectSettings> DefaultClass = ULiveLinkSubjectSettings::StaticClass();
40 Если (UClass* Class = DefaultSettingsClass.TryLoadClass<ULiveLinkSubjectSettings>())
42   Записывает в DefaultClass значение Class
45 Объявляет — FLiveLinkRoleProjectSetting Result{MoveTemp(DefaultClass)};
46 Записывает в Result.Role значение Role
47 Возвращает Result
```

<a id="sym-73516"></a>

## ULiveLinkSettings::GetDefaultSettingForRole::__anon1aa2d2c90102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSettings.cpp, строка 33 · function

```
ULiveLinkSettings::GetDefaultSettingForRole::__anon1aa2d2c90102(const FLiveLinkRoleProjectSetting& Other)
```

Лямбда AST · строки 33–33

```
33 Захват лямбды — [Role]
33 Возвращает Other.Role == Role
```

<a id="sym-73517"></a>

## ULiveLinkSettings::PostInitProperties

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSettings.cpp, строка 50 · function

```
void ULiveLinkSettings::PostInitProperties()
```

AST с фрагментами · строки 50–69

```
52 Вызывает Super::PostInitProperties()
54 Ветка препроцессора — #if WITH_EDITOR
55   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // If the deprecated preset save directory has a valid path, update the replacement setting in LiveLinkUserSettings with its value if (!PresetSaveDir_DEPRECATED.Path.IsEmpty())
59   Объявляет — ULiveLinkUserSettings* UserSettings = GetMutableDefault<ULiveLinkUserSettings>();
60   Записывает в UserSettings->PresetSaveDir значение PresetSaveDir_DEPRECATED
61   Вызывает UserSettings->SaveConfig()
64   Вызывает PresetSaveDir_DEPRECATED.Path.Empty()
65   Вызывает SaveConfig()
67   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-73518"></a>

## FLiveLinkDefaultVirtualSubjectSource::FLiveLinkDefaultVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 17 · prototype

```
FLiveLinkDefaultVirtualSubjectSource::FLiveLinkDefaultVirtualSubjectSource()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73519"></a>

## FLiveLinkDefaultVirtualSubjectSource::~FLiveLinkDefaultVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 18 · prototype

```
FLiveLinkDefaultVirtualSubjectSource::~FLiveLinkDefaultVirtualSubjectSource()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73520"></a>

## FLiveLinkDefaultVirtualSubjectSource::CanBeDisplayedInUI

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 20 · function

```
bool FLiveLinkDefaultVirtualSubjectSource::CanBeDisplayedInUI() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-73521"></a>

## LiveLinkSourceCollection::SendAnalyticsSourceAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 25 · function

```
void LiveLinkSourceCollection::SendAnalyticsSourceAdded(const ILiveLinkSource * Source)
```

AST · строки 25–36

```
27 Если (!Source || !FEngineAnalytics::IsAvailable())
29   Завершает вызов без значения
32 Объявляет — TArray<FAnalyticsEventAttribute> EventAttributes;
33 Вызывает EventAttributes.Add(FAnalyticsEventAttribute(TEXT("Type"), Source->GetSourceType().ToString()))
35 Вызывает FEngineAnalytics::GetProvider().RecordEvent(TEXT("Usage.LiveLink.SourceAdded"), EventAttributes)
```

<a id="sym-73522"></a>

## FLiveLinkCollectionSourceItem::IsVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 40 · function

```
bool FLiveLinkCollectionSourceItem::IsVirtualSource() const
```

AST · строки 40–43

```
42 Возвращает bIsVirtualSource
```

<a id="sym-73523"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 45 · function

```
FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(FLiveLinkSubjectKey InKey,TUniquePtr<FLiveLinkSubject> InLiveSubject,ULiveLinkSubjectSettings * InSettings,bool bInEnabled)
```

AST · строки 45–53

```
46 Инициализирует — : Key(InKey) , bEnabled(bInEnabled) , bPendingKill(false) , Setting(InSettings) , LiveSubject(MoveTemp(InLiveSubject)) , VirtualSubject(nullptr)
52 Пустое тело функции.
```

<a id="sym-73524"></a>

## FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 56 · function

```
FLiveLinkCollectionSubjectItem::FLiveLinkCollectionSubjectItem(FLiveLinkSubjectKey InKey,ULiveLinkVirtualSubject * InVirtualSubject,bool bInEnabled)
```

AST · строки 56–63

```
57 Инициализирует — : Key(InKey) , bEnabled(bInEnabled) , bPendingKill(false) , Setting(nullptr) , VirtualSubject(InVirtualSubject)
62 Пустое тело функции.
```

<a id="sym-73525"></a>

## FLiveLinkSourceCollection::FLiveLinkSourceCollection

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 68 · function

```
FLiveLinkSourceCollection::FLiveLinkSourceCollection()
```

AST · строки 68–86

```
70 Объявляет — FLiveLinkCollectionSourceItem Data;
71 Записывает в Data.Source значение MakeShared<FLiveLinkDefaultVirtualSubjectSource>()
72 Записывает в Data.Guid значение DefaultVirtualSubjectGuid
73 Объявляет — ULiveLinkVirtualSubjectSourceSettings* NewSettings = NewObject<ULiveLinkVirtualSubjectSourceSettings>(GetTransientPackage(), ULiveLinkVirtualSubjectSourceSettings::StaticClass());
74 Записывает в NewSettings->SourceName значение TEXT("DefaultVirtualSource")
75 Записывает в Data.Setting значение TStrongObjectPtr(NewSettings)
76 Записывает в Data.bIsVirtualSource значение true
77 Вызывает Data.Source->InitializeSettings(NewSettings)
79 Если (!IsInGameThread())
82   Вызывает Data.Setting->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
85 Вызывает Sources.Add(MoveTemp(Data))
```

<a id="sym-73526"></a>

## FLiveLinkSourceCollection::AddSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 88 · function

```
void FLiveLinkSourceCollection::AddSource(FLiveLinkCollectionSourceItem InSource)
```

AST · строки 88–101

```
90 Объявляет — FGuid SourceGuid;
92 Объявляет — UE::TUniqueLock Lock(SourcesLock);
93 Объявляет — FLiveLinkCollectionSourceItem& SourceItem = Sources.Add_GetRef(MoveTemp(InSource));
94 Вызывает LiveLinkSourceCollection::SendAnalyticsSourceAdded(SourceItem.Source.Get())
95 Записывает в SourceGuid значение SourceItem.Guid
98 Вызывает OnLiveLinkSourceAdded().Broadcast(SourceGuid)
99 Вызывает OnLiveLinkSourcesChanged().Broadcast()
```

<a id="sym-73527"></a>

## FLiveLinkSourceCollection::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 104 · function

```
void FLiveLinkSourceCollection::RemoveSource(FGuid InSourceGuid)
```

AST · строки 104–136

```
106 Если (InSourceGuid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
108   Объявляет — UE::TMultiUniqueLock<UE::FTransactionallySafeRecursiveMutex> MultiLock({&SubjectsLock, &SourcesLock});
110   Объявляет — int32 SourceIndex = Sources.IndexOfByPredicate([InSourceGuid](const FLiveLinkCollectionSourceItem& Other) { return Other.Guid == InSourceGuid; });
111   Если (SourceIndex != INDEX_NONE)
113     Объявляет — bool bRemovedSubject = false;
114     Объявляет — FGuid SourceGuid = Sources[SourceIndex].Guid;
115     Цикл — for (int32 SubjectIndex = Subjects.Num() - 1; SubjectIndex >= 0; --SubjectIndex)
117       Если (Subjects[SubjectIndex].Key.Source == SourceGuid)
119         Записывает в bRemovedSubject значение true
120         Объявляет — FLiveLinkSubjectKey Key = Subjects[SubjectIndex].Key;
121         Вызывает Subjects.RemoveAtSwap(SubjectIndex)
122         Вызывает BroadcastOnGameThread(OnLiveLinkSubjectRemoved(), Key)
126     Если (bRemovedSubject)
128       Вызывает BroadcastOnGameThread(OnLiveLinkSubjectsChanged())
131     Вызывает Sources.RemoveAtSwap(SourceIndex)
132     Вызывает BroadcastOnGameThread(OnLiveLinkSourceRemoved(), InSourceGuid)
133     Вызывает BroadcastOnGameThread(OnLiveLinkSourcesChanged())
```

<a id="sym-73528"></a>

## FLiveLinkSourceCollection::RemoveSource::__anon5e605fd50102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 110 · function

```
FLiveLinkSourceCollection::RemoveSource::__anon5e605fd50102(const FLiveLinkCollectionSourceItem& Other)
```

Лямбда AST · строки 110–110

```
110 Захват лямбды — [InSourceGuid]
110 Возвращает Other.Guid == InSourceGuid
```

<a id="sym-73529"></a>

## FLiveLinkSourceCollection::RemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 139 · function

```
void FLiveLinkSourceCollection::RemoveAllSources()
```

AST · строки 139–177

```
141 Объявляет — bool bHasRemovedSubject = false;
143 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
144 Цикл — for (int32 Index = Subjects.Num() - 1; Index >= 0; --Index)
146   Записывает в bHasRemovedSubject значение true
147   Объявляет — FLiveLinkSubjectKey Key = Subjects[Index].Key;
148   Вызывает Subjects.RemoveAtSwap(Index)
149   Вызывает BroadcastOnGameThread(OnLiveLinkSubjectRemoved(), Key)
153 Если (bHasRemovedSubject)
155   Вызывает BroadcastOnGameThread(OnLiveLinkSubjectsChanged())
158 Объявляет — bool bHasRemovedSource = false;
160 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
161 Цикл — for (int32 Index = Sources.Num() - 1; Index >= 0; --Index)
163   Если (Sources[Index].Guid != FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
165     Записывает в bHasRemovedSource значение true
166     Объявляет — FGuid Key = Sources[Index].Guid;
167     Вызывает Sources.RemoveAtSwap(Index)
168     Вызывает BroadcastOnGameThread(OnLiveLinkSourceRemoved(), Key)
173 Если (bHasRemovedSource)
175   Вызывает BroadcastOnGameThread(OnLiveLinkSourcesChanged())
```

<a id="sym-73530"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 180 · function

```
FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(TSharedPtr<ILiveLinkSource> InSource)
```

AST · строки 180–184

```
182 Объявляет — UE::TUniqueLock Lock(SourcesLock);
183 Возвращает Sources.FindByPredicate([InSource](const FLiveLinkCollectionSourceItem& Other) { return Other.Source == InSource; })
```

<a id="sym-73531"></a>

## FLiveLinkSourceCollection::FindSource::__anon5e605fd50202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 183 · function

```
FLiveLinkSourceCollection::FindSource::__anon5e605fd50202(const FLiveLinkCollectionSourceItem& Other)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [InSource]
183 Возвращает Other.Source == InSource
```

<a id="sym-73532"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 187 · function

```
const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(TSharedPtr<ILiveLinkSource> InSource) const
```

AST · строки 187–190

```
189 Возвращает const_cast<FLiveLinkSourceCollection*>(this)->FindSource(InSource)
```

<a id="sym-73533"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 193 · function

```
FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(FGuid InSourceGuid)
```

AST · строки 193–197

```
195 Объявляет — UE::TUniqueLock Lock(SourcesLock);
196 Возвращает Sources.FindByPredicate([InSourceGuid](const FLiveLinkCollectionSourceItem& Other) { return Other.Guid == InSourceGuid; })
```

<a id="sym-73534"></a>

## FLiveLinkSourceCollection::FindSource::__anon5e605fd50302

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 196 · function

```
FLiveLinkSourceCollection::FindSource::__anon5e605fd50302(const FLiveLinkCollectionSourceItem& Other)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [InSourceGuid]
196 Возвращает Other.Guid == InSourceGuid
```

<a id="sym-73535"></a>

## FLiveLinkSourceCollection::FindSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 200 · function

```
const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindSource(FGuid InSourceGuid) const
```

AST · строки 200–203

```
202 Возвращает const_cast<FLiveLinkSourceCollection*>(this)->FindSource(InSourceGuid)
```

<a id="sym-73536"></a>

## FLiveLinkSourceCollection::FindVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 206 · function

```
FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindVirtualSource(FName VirtualSourceName)
```

AST · строки 206–220

```
208 Объявляет — UE::TUniqueLock Lock(SourcesLock);
209 Возвращает Sources.FindByPredicate([VirtualSourceName](const FLiveLinkCollectionSourceItem& Other) { if (Other.IsVirtualSource()) { if (ULiveLinkVirtualSubjectSourceSettings* VirtualSubjectSettings = Cast<ULiveLinkVirtualSubjectSourceSettings>(Other.Setting.Get())) { return VirtualSubjectSettings->SourceName == VirtualSourceName; } } return false; })
```

<a id="sym-73537"></a>

## FLiveLinkSourceCollection::FindVirtualSource::__anon5e605fd50402

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 210 · function

```
FLiveLinkSourceCollection::FindVirtualSource::__anon5e605fd50402(const FLiveLinkCollectionSourceItem& Other)
```

Лямбда AST · строки 210–219

```
209 Захват лямбды — [VirtualSourceName]
211 Если (Other.IsVirtualSource())
213   Если (ULiveLinkVirtualSubjectSourceSettings* VirtualSubjectSettings = Cast<ULiveLinkVirtualSubjectSourceSettings>(Other.Setting.Get()))
215     Возвращает VirtualSubjectSettings->SourceName == VirtualSourceName
218 Возвращает false
```

<a id="sym-73538"></a>

## FLiveLinkSourceCollection::FindVirtualSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 222 · function

```
const FLiveLinkCollectionSourceItem * FLiveLinkSourceCollection::FindVirtualSource(FName VirtualSourceName) const
```

AST · строки 222–225

```
224 Возвращает const_cast<FLiveLinkSourceCollection*>(this)->FindVirtualSource(VirtualSourceName)
```

<a id="sym-73539"></a>

## FLiveLinkSourceCollection::NumSources

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 227 · function

```
int32 FLiveLinkSourceCollection::NumSources() const
```

AST · строки 227–231

```
229 Объявляет — UE::TUniqueLock Lock(SourcesLock);
230 Возвращает Sources.Num()
```

<a id="sym-73540"></a>

## FLiveLinkSourceCollection::AddSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 233 · function

```
void FLiveLinkSourceCollection::AddSubject(FLiveLinkCollectionSubjectItem InSubject)
```

AST · строки 233–249

```
235 Объявляет — FLiveLinkSubjectKey Key = InSubject.Key;
237 Если (FLiveLinkSubject* LiveLinkSubject = InSubject.GetLiveSubject())
239   Вызывает LiveLinkSubject->OnStateChanged().BindRaw(this, &FLiveLinkSourceCollection::HandleSubjectStateChanged, Key)
243 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
244 Вызывает Subjects.Add(MoveTemp(InSubject))
247 Вызывает BroadcastOnGameThread(OnLiveLinkSubjectAdded(), Key)
248 Вызывает BroadcastOnGameThread(OnLiveLinkSubjectsChanged())
```

<a id="sym-73541"></a>

## FLiveLinkSourceCollection::RemoveSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 252 · function

```
void FLiveLinkSourceCollection::RemoveSubject(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 252–290

```
254 Объявляет — bool bWasEnabled = false;
256 Объявляет — TOptional<FLiveLinkSubjectKey> ReEnabledSubject;
258 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
259 Объявляет — int32 IndexOf = Subjects.IndexOfByPredicate([InSubjectKey](const FLiveLinkCollectionSubjectItem& Other) { return Other.Key == InSubjectKey; });
260 Если (IndexOf != INDEX_NONE)
262   Записывает в bWasEnabled значение Subjects[IndexOf].bEnabled
263   Вызывает Subjects.RemoveAtSwap(IndexOf)
269 Если (bWasEnabled && GetDefault<ULiveLinkSettings>()->bReEnableSubjectOnRemoval)
271   Перебор — for (FLiveLinkCollectionSubjectItem& SubjectItem : Subjects)
273     Если (SubjectItem.Key.SubjectName == InSubjectKey.SubjectName && !SubjectItem.bPendingKill)
275       Записывает в SubjectItem.bEnabled значение true
276       Записывает в ReEnabledSubject значение SubjectItem.Key
277       Выходит из ближайшего цикла или switch — break;
283 Если (ReEnabledSubject)
285   Вызывает BroadcastOnGameThread(OnLiveLinkSubjectEnabledChanged(), *ReEnabledSubject, true)
288 Вызывает BroadcastOnGameThread(OnLiveLinkSubjectRemoved(), InSubjectKey)
289 Вызывает BroadcastOnGameThread(OnLiveLinkSubjectsChanged())
```

<a id="sym-73542"></a>

## FLiveLinkSourceCollection::RemoveSubject::__anon5e605fd50502

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 259 · function

```
FLiveLinkSourceCollection::RemoveSubject::__anon5e605fd50502(const FLiveLinkCollectionSubjectItem& Other)
```

Лямбда AST · строки 259–259

```
259 Захват лямбды — [InSubjectKey]
259 Возвращает Other.Key == InSubjectKey
```

<a id="sym-73543"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 293 · function

```
FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 293–297

```
295 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
296 Возвращает Subjects.FindByPredicate([InSubjectKey](const FLiveLinkCollectionSubjectItem& Other) { return Other.Key == InSubjectKey; })
```

<a id="sym-73544"></a>

## FLiveLinkSourceCollection::FindSubject::__anon5e605fd50602

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 296 · function

```
FLiveLinkSourceCollection::FindSubject::__anon5e605fd50602(const FLiveLinkCollectionSubjectItem& Other)
```

Лямбда AST · строки 296–296

```
296 Захват лямбды — [InSubjectKey]
296 Возвращает Other.Key == InSubjectKey
```

<a id="sym-73545"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 300 · function

```
const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectKey InSubjectKey) const
```

AST · строки 300–303

```
302 Возвращает const_cast<FLiveLinkSourceCollection*>(this)->FindSubject(InSubjectKey)
```

<a id="sym-73546"></a>

## FLiveLinkSourceCollection::FindSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 306 · function

```
const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindSubject(FLiveLinkSubjectName SubjectName) const
```

AST · строки 306–310

```
308 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
309 Возвращает Subjects.FindByPredicate([SubjectName](const FLiveLinkCollectionSubjectItem& Other) { return Other.Key.SubjectName == SubjectName; })
```

<a id="sym-73547"></a>

## FLiveLinkSourceCollection::FindSubject::__anon5e605fd50702

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 309 · function

```
FLiveLinkSourceCollection::FindSubject::__anon5e605fd50702(const FLiveLinkCollectionSubjectItem& Other)
```

Лямбда AST · строки 309–309

```
309 Захват лямбды — [SubjectName]
309 Возвращает Other.Key.SubjectName == SubjectName
```

<a id="sym-73548"></a>

## FLiveLinkSourceCollection::FindEnabledSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 312 · function

```
const FLiveLinkCollectionSubjectItem * FLiveLinkSourceCollection::FindEnabledSubject(FLiveLinkSubjectName InSubjectName) const
```

AST · строки 312–316

```
314 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
315 Возвращает Subjects.FindByPredicate([InSubjectName](const FLiveLinkCollectionSubjectItem& Other) { return Other.Key.SubjectName == InSubjectName && Other.bEnabled && !Other.bPendingKill; })
```

<a id="sym-73549"></a>

## FLiveLinkSourceCollection::FindEnabledSubject::__anon5e605fd50802

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 315 · function

```
FLiveLinkSourceCollection::FindEnabledSubject::__anon5e605fd50802(const FLiveLinkCollectionSubjectItem& Other)
```

Лямбда AST · строки 315–315

```
315 Захват лямбды — [InSubjectName]
315 Возвращает Other.Key.SubjectName == InSubjectName && Other.bEnabled && !Other.bPendingKill
```

<a id="sym-73550"></a>

## FLiveLinkSourceCollection::NumSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 318 · function

```
int32 FLiveLinkSourceCollection::NumSubjects() const
```

AST · строки 318–322

```
320 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
321 Возвращает Subjects.Num()
```

<a id="sym-73551"></a>

## FLiveLinkSourceCollection::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 325 · function

```
bool FLiveLinkSourceCollection::IsSubjectEnabled(FLiveLinkSubjectKey InSubjectKey) const
```

AST · строки 325–333

```
327 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
328 Если (const FLiveLinkCollectionSubjectItem* Item = FindSubject(InSubjectKey))
330   Возвращает Item->bEnabled
332 Возвращает false
```

<a id="sym-73552"></a>

## FLiveLinkSourceCollection::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 336 · function

```
void FLiveLinkSourceCollection::SetSubjectEnabled(FLiveLinkSubjectKey InSubjectKey,bool bEnabled)
```

AST · строки 336–371

```
338 Если (bEnabled)
341   Если (FLiveLinkCollectionSubjectItem* NewEnabledItem = FindSubject(InSubjectKey))
343     Объявляет — UE::TUniqueLock Lock(SubjectsLock);
345     Записывает в NewEnabledItem->bEnabled значение true
347     Вызывает BroadcastOnGameThread(OnLiveLinkSubjectEnabledChanged(), NewEnabledItem->Key, NewEnabledItem->bEnabled)
349     Перебор — for (FLiveLinkCollectionSubjectItem& SubjectItem : Subjects)
351       Если (SubjectItem.bEnabled && SubjectItem.Key.SubjectName == InSubjectKey.SubjectName && !(SubjectItem.Key == InSubjectKey))
353         Записывает в SubjectItem.bEnabled значение false
354         Вызывает BroadcastOnGameThread(OnLiveLinkSubjectEnabledChanged(), SubjectItem.Key, SubjectItem.bEnabled)
359 Иначе
361   Объявляет — UE::TUniqueLock Lock(SubjectsLock);
362   Перебор — for (FLiveLinkCollectionSubjectItem& SubjectItem : Subjects)
364     Если (SubjectItem.Key.SubjectName == InSubjectKey.SubjectName)
366       Записывает в SubjectItem.bEnabled значение false
367       Вызывает BroadcastOnGameThread(OnLiveLinkSubjectEnabledChanged(), SubjectItem.Key, SubjectItem.bEnabled)
```

<a id="sym-73553"></a>

## FLiveLinkSourceCollection::RemovePendingKill

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 374 · function

```
void FLiveLinkSourceCollection::RemovePendingKill()
```

AST · строки 374–411

```
376 Объявляет — UE::TMultiUniqueLock<UE::FTransactionallySafeRecursiveMutex> MultiLock({&SubjectsLock, &SourcesLock});
378 Цикл — for (int32 SourceIndex = Sources.Num() - 1; SourceIndex >= 0; --SourceIndex)
380   Объявляет — FLiveLinkCollectionSourceItem& SourceItem = Sources[SourceIndex];
381   Если (SourceItem.bPendingKill)
383     Если (SourceItem.Guid == FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
386       Перебор — for (FLiveLinkCollectionSubjectItem& SubjectItem : Subjects)
388         Если (SubjectItem.Key.Source == FLiveLinkSourceCollection::DefaultVirtualSubjectGuid)
390           Записывает в SubjectItem.bPendingKill значение true
393       Записывает в SourceItem.bPendingKill значение false
395     Иначе
395       Если (SourceItem.Source->RequestSourceShutdown())
397         Вызывает RemoveSource(SourceItem.Guid)
403 Цикл — for (int32 SubjectIndex = Subjects.Num() - 1; SubjectIndex >= 0; --SubjectIndex)
405   Объявляет — const FLiveLinkCollectionSubjectItem& SubjectItem = Subjects[SubjectIndex];
406   Если (SubjectItem.bPendingKill)
408     Вызывает RemoveSubject(SubjectItem.Key)
```

<a id="sym-73554"></a>

## FLiveLinkSourceCollection::RequestShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 414 · function

```
bool FLiveLinkSourceCollection::RequestShutdown()
```

AST · строки 414–433

```
417 Объявляет — UE::TUniqueLock Lock(SubjectsLock);
418 Вызывает Subjects.Reset()
421 Объявляет — UE::TUniqueLock Lock(SourcesLock);
422 Цикл — for (int32 SourceIndex = Sources.Num() - 1; SourceIndex >= 0; --SourceIndex)
424   Объявляет — FLiveLinkCollectionSourceItem& SourceItem = Sources[SourceIndex];
425   Если (SourceItem.Source->RequestSourceShutdown())
427     Вызывает Sources.RemoveAtSwap(SourceIndex)
432 Возвращает Sources.Num() == 0
```

<a id="sym-73555"></a>

## FLiveLinkSourceCollection::ForEachSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 436 · function

```
void FLiveLinkSourceCollection::ForEachSubject(TFunctionRef<void (FLiveLinkCollectionSourceItem &,FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

AST · строки 436–447

```
438 Объявляет — UE::TMultiUniqueLock<UE::FTransactionallySafeRecursiveMutex> MultiLock({&SubjectsLock, &SourcesLock});
440 Перебор — for (FLiveLinkCollectionSubjectItem& Subject : Subjects)
442   Если (FLiveLinkCollectionSourceItem* SourceItem = FindSource(Subject.Key.Source))
444     Вызывает VisitorFunc(*SourceItem, Subject)
```

<a id="sym-73556"></a>

## FLiveLinkSourceCollection::ForEachSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 450 · function

```
void FLiveLinkSourceCollection::ForEachSubject(TFunctionRef<void (const FLiveLinkCollectionSourceItem &,const FLiveLinkCollectionSubjectItem &)> VisitorFunc) const
```

AST · строки 450–461

```
452 Объявляет — UE::TMultiUniqueLock<UE::FTransactionallySafeRecursiveMutex> MultiLock({ &SubjectsLock, &SourcesLock });
454 Перебор — for (const FLiveLinkCollectionSubjectItem& Subject : Subjects)
456   Если (const FLiveLinkCollectionSourceItem* SourceItem = FindSource(Subject.Key.Source))
458     Вызывает VisitorFunc(*SourceItem, Subject)
```

<a id="sym-73557"></a>

## FLiveLinkSourceCollection::ForEachSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 464 · function

```
void FLiveLinkSourceCollection::ForEachSource(TFunctionRef<void (FLiveLinkCollectionSourceItem &)> VisitorFunc)
```

AST · строки 464–472

```
466 Объявляет — UE::TUniqueLock Lock(SourcesLock);
468 Перебор — for (FLiveLinkCollectionSourceItem& Source : Sources)
470   Вызывает VisitorFunc(Source)
```

<a id="sym-73558"></a>

## FLiveLinkSourceCollection::ForEachSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 475 · function

```
void FLiveLinkSourceCollection::ForEachSource(TFunctionRef<void (const FLiveLinkCollectionSourceItem &)> VisitorFunc) const
```

AST · строки 475–483

```
477 Объявляет — UE::TUniqueLock Lock(SourcesLock);
479 Перебор — for (const FLiveLinkCollectionSourceItem& Source : Sources)
481   Вызывает VisitorFunc(Source)
```

<a id="sym-73559"></a>

## FLiveLinkSourceCollection::ApplyToSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 485 · function

```
void FLiveLinkSourceCollection::ApplyToSubject(const FLiveLinkSubjectKey & InSubjectKey,TFunctionRef<void (FLiveLinkCollectionSubjectItem &)> VisitorFunc)
```

AST · строки 485–492

```
487 Если (FLiveLinkCollectionSubjectItem* Subject = FindSubject(InSubjectKey))
489   Объявляет — UE::TUniqueLock Lock(SubjectsLock);
490   Вызывает VisitorFunc(*Subject)
```

<a id="sym-73560"></a>

## FLiveLinkSourceCollection::HandleSubjectStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSourceCollection.cpp, строка 494 · function

```
void FLiveLinkSourceCollection::HandleSubjectStateChanged(ELiveLinkSubjectState NewState,FLiveLinkSubjectKey SubjectKey)
```

AST · строки 494–497

```
496 Вызывает BroadcastOnGameThread(OnLiveLinkSubjectStateChanged(), SubjectKey, NewState)
```

<a id="sym-73561"></a>

## FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 20 · function

```
FLiveLinkSubject::FSubjectEvaluationStatistics::FSubjectEvaluationStatistics()
```

Границы Ctags · строки 20–25

```
24 Пустое тело функции.
```

<a id="sym-73562"></a>

## FLiveLinkSubject::FLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 27 · function

```
FLiveLinkSubject::FLiveLinkSubject(TSharedPtr<FLiveLinkTimedDataInput> InTimedDataGroup)
```

AST · строки 27–32

```
28 Инициализирует — : TimedDataGroup(InTimedDataGroup) , State(ELiveLinkSubjectState::Unknown)
31 Вызывает check(InTimedDataGroup.IsValid())
```

<a id="sym-73563"></a>

## FLiveLinkSubject::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 34 · function

```
void FLiveLinkSubject::Initialize(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * InLiveLinkClient)
```

AST · строки 34–52

```
36 Записывает в SubjectKey значение InSubjectKey
37 Записывает в Role значение InRole
39 Записывает в State значение ELiveLinkSubjectState::Disconnected
41 Вызывает FrameData.Reset()
42 Вызывает ReceivedOrderedFrames.Empty()
43 Записывает в LastTimecodeFrameRate значение FFrameRate(1, -1)
44 Вызывает ResetBufferStats()
46 Если (TSharedPtr<FLiveLinkTimedDataInput> TimedDataGroupPin = TimedDataGroup.Pin())
48   Вызывает TimedDataGroupPin->AddChannel(this)
51 Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().Add(this)
```

<a id="sym-73564"></a>

## FLiveLinkSubject::~FLiveLinkSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 54 · function

```
FLiveLinkSubject::~FLiveLinkSubject()
```

AST · строки 54–61

```
56 Если (TSharedPtr<FLiveLinkTimedDataInput> TimedDataGroupPin = TimedDataGroup.Pin())
58   Вызывает TimedDataGroupPin->RemoveChannel(this)
60 Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().Remove(this)
```

<a id="sym-73565"></a>

## FLiveLinkSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 63 · function

```
void FLiveLinkSubject::Update()
```

AST с фрагментами · строки 63–238

```
65 Объявляет — FScopeLock Lock(&SettingsCriticalSection);
67 Если (bClearOverrideStaticData)
69   Вызывает ClearFrames()
70   Вызывает OverrideStaticData.Reset()
71   Записывает в bClearOverrideStaticData значение false
75 Если (FrameData.Num() > CachedSettings.BufferSettings.MaxNumberOfFrameToBuffered)
77   Объявляет — const int32 NumberOfFrameToRemove = FrameData.Num() - CachedSettings.BufferSettings.MaxNumberOfFrameToBuffered;
78   Объявляет — const int32 Count = CachedSettings.BufferSettings.bKeepAtLeastOneFrame && FrameData.Num() == NumberOfFrameToRemove ? NumberOfFrameToRemove-1 : NumberOfFrameToRemove;
79   Вызывает RemoveFrames(Count)
82 Если (bPaused)
85   Объявляет — FWriteScopeLock WriteLock(FrameSnapshotRWLock);
86   Если (FrameSnapshot.StaticData.IsValid() && FrameSnapshot.FrameData.IsValid())
88     Записывает в FrameSnapshot.FrameData.GetBaseData()->WorldTime значение FPlatformTime::Seconds()
90     Завершает вызов без значения
94 Если (GetMode() == ELiveLinkSourceMode::EngineTime)
96   Если (CachedSettings.BufferSettings.bValidEngineTimeEnabled)
99     Объявляет — const double ValidEngineTime = FApp::GetCurrentTime() - CachedSettings.BufferSettings.EngineTimeOffset - CachedSettings.BufferSettings.ValidEngineTime - CachedSettings.BufferSettings.EngineTimeClockOffset;
100     Объявляет — int32 FrameIndex = 0;
101     Перебор — for (const FLiveLinkFrameDataStruct& SourceFrameData : FrameData)
103       Объявляет — const double FrameTime = SourceFrameData.GetBaseData()->WorldTime.GetSourceTime();
104       Если (FrameTime > ValidEngineTime)
106         Выходит из ближайшего цикла или switch — break;
108       Операция — ++FrameIndex
111     Если (FrameIndex - 1 >= 0)
113       Объявляет — const int32 Count = CachedSettings.BufferSettings.bKeepAtLeastOneFrame && FrameData.Num() == FrameIndex ? FrameIndex - 1 : FrameIndex;
114       Вызывает RemoveFrames(Count)
118 Иначе
118   Если (GetMode() == ELiveLinkSourceMode::Timecode)
120     Если (CachedSettings.BufferSettings.bValidTimecodeFrameEnabled)
122       Если (FApp::GetCurrentFrameTime().IsSet())
125         Объявляет — const FQualifiedFrameTime CurrentSyncTime = FApp::GetCurrentFrameTime().GetValue();
127         Объявляет — FFrameTime ClockOffset;
128         Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
130           Записывает в ClockOffset значение LastTimecodeFrameRate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
133         Объявляет — const FFrameTime CurrentFrameTimeInFrameSpace = CurrentSyncTime.ConvertTo(LastTimecodeFrameRate);
134         Объявляет — const FFrameTime FrameTimeThresholdFrameSpace = CurrentFrameTimeInFrameSpace - (ClockOffset + FFrameTime::FromDecimal(CachedSettings.BufferSettings.TimecodeFrameOffset) + CachedSettings.BufferSettings.ValidTimecodeFrame);
135         Объявляет — int32 FrameIndex = 0;
136         Перебор — for (const FLiveLinkFrameDataStruct& SourceFrameData : FrameData)
138           Объявляет — const FFrameTime FrameTime = SourceFrameData.GetBaseData()->MetaData.SceneTime.Time;
139           Если (FrameTime > FrameTimeThresholdFrameSpace)
141             Выходит из ближайшего цикла или switch — break;
143           Операция — ++FrameIndex
146         Если (FrameIndex - 1 >= 0)
148           Объявляет — const int32 Count = CachedSettings.BufferSettings.bKeepAtLeastOneFrame && FrameData.Num() == FrameIndex ? FrameIndex - 1 : FrameIndex;
149           Вызывает RemoveFrames(Count)
160 Объявляет — FWriteScopeLock WriteLock(FrameSnapshotRWLock);
162 Объявляет — bool bSnapshotIsValid = false;
163 Если (FrameData.Num() > 0)
165   Выбор ветви — switch(GetMode())
167     Ветка ELiveLinkSourceMode::Timecode
169       Если (FApp::GetCurrentFrameTime().IsSet())
173         Объявляет — const FQualifiedFrameTime EngineTimecode = FApp::GetCurrentFrameTime().GetValue();
175         Объявляет — FFrameTime ClockOffset;
176         Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
178           Записывает в ClockOffset значение EngineTimecode.Rate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
181         Объявляет — const FFrameTime FrameOffset = FQualifiedFrameTime(FFrameTime::FromDecimal(CachedSettings.BufferSettings.TimecodeFrameOffset), LastTimecodeFrameRate).ConvertTo(EngineTimecode.Rate);
182         Объявляет — const FFrameTime ReadTime = EngineTimecode.Time - (ClockOffset + FrameOffset);
183         Объявляет — const FQualifiedFrameTime LookupQFrameTime = FQualifiedFrameTime(ReadTime, EngineTimecode.Rate);
184         Записывает в bSnapshotIsValid значение GetFrameAtSceneTime(LookupQFrameTime, FrameSnapshot)
186       Иначе
188         Объявляет — static const FName NAME_InvalidTime = "LiveLinkSubject_NoCurrentFrameTime";
189         Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidTime, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. The engine doesn't have a timecode value set."), *SubjectKey.SubjectName.ToString())
192       Выходит из ближайшего цикла или switch — break;
194     Ветка ELiveLinkSourceMode::EngineTime
196       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppTime Time = FAppTime::Get_UnsafeNoCheck();
198       Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS //Compute the evaluation time using all offsets (user offset + clock offset + smooth offset) const double ReadTime = Time.CurrentTime - CachedSettings.BufferSettings.EngineTimeOffset - CachedSettings.BufferSettings.EngineTimeClockOffset - CachedSettings.BufferSettings.SmoothEngineTimeOffset;
203       Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' Read Time: %lf    User Offset: %.4lf    Clock Offset: %.4lf    Smooth Offset: %.4lf" , *SubjectKey.SubjectName.ToString() , ReadTime , CachedSettings.BufferSettings.EngineTimeOffset , CachedSettings.BufferSettings.EngineTimeClockOffset , CachedSettings.BufferSettings.SmoothEngineTimeOffset)
210       Записывает в bSnapshotIsValid значение GetFrameAtWorldTime(ReadTime, FrameSnapshot)
211       Выходит из ближайшего цикла или switch — break;
214     Ветка ELiveLinkSourceMode::Latest
215     Ветка default
216       Записывает в bSnapshotIsValid значение GetLatestFrame(FrameSnapshot)
220 Если (!bSnapshotIsValid)
223   Вызывает FrameSnapshot.FrameData.Reset()
225 Иначе
228   Объявляет — const FTimecode FrameTC = FTimecode::FromFrameNumber(FrameSnapshot.FrameData.GetBaseData()->MetaData.SceneTime.Time.GetFrame(), FrameSnapshot.FrameData.GetBaseData()->MetaData.SceneTime.Rate);
229   Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' created snapshot with frame ID %d - Timecode:[%ls.%0.3f] - SourceTime: %0.4f, Offset: %0.6f, CorrectedTime: %0.4f", *SubjectKey.SubjectName.ToString(), FrameSnapshot.FrameData.GetBaseData()->FrameId, *FrameTC.ToString(), FrameSnapshot.FrameData.GetBaseData()->MetaData.SceneTime.Time.GetSubFrame(), FrameSnapshot.FrameData.GetBaseData()->WorldTime.GetSourceTime(), FrameSnapshot.FrameData.GetBaseData()->WorldTime.GetOffset(), FrameSnapshot.FrameData.GetBaseData()->WorldTime.GetOffsettedTime())
233 Вызывает UpdateCachedOldestDataTime()
234 Вызывает UpdateCachedNewestDataTime()
235 Вызывает UdpateCachedDataTimes()
237 Вызывает UpdateState()
```

<a id="sym-73566"></a>

## FLiveLinkSubject::ClearFrames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 240 · function

```
void FLiveLinkSubject::ClearFrames()
```

AST · строки 240–247

```
242 Объявляет — FWriteScopeLock WriteLock(FrameSnapshotRWLock);
243 Вызывает FrameSnapshot.StaticData.Reset()
244 Вызывает FrameSnapshot.FrameData.Reset()
245 Вызывает FrameData.Reset()
246 Вызывает ReceivedOrderedFrames.Empty()
```

<a id="sym-73567"></a>

## FLiveLinkSubject::EvaluateFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 249 · function

```
bool FLiveLinkSubject::EvaluateFrame(TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 249–254

```
252 Объявляет — FReadScopeLock ReadLock(FrameSnapshotRWLock);
253 Возвращает ILiveLinkSubject::EvaluateFrame(InDesiredRole, OutFrame)
```

<a id="sym-73568"></a>

## FLiveLinkSubject::HasValidFrameSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 256 · function

```
bool FLiveLinkSubject::HasValidFrameSnapshot() const
```

AST · строки 256–260

```
258 Объявляет — FReadScopeLock ReadLock(FrameSnapshotRWLock);
259 Возвращает FrameSnapshot.StaticData.IsValid() && FrameSnapshot.FrameData.IsValid()
```

<a id="sym-73569"></a>

## FLiveLinkSubject::GetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 262 · function

```
FLiveLinkStaticDataStruct & FLiveLinkSubject::GetStaticData(bool bGetOverrideData)
```

Границы Ctags · строки 262–270

```
264 Если (bGetOverrideData && OverrideStaticData)
266   Возвращает *OverrideStaticData
269 Возвращает StaticData
```

<a id="sym-73570"></a>

## FLiveLinkSubject::GetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 272 · function

```
const FLiveLinkStaticDataStruct & FLiveLinkSubject::GetStaticData() const
```

Границы Ctags · строки 272–280

```
274 Если (OverrideStaticData)
276   Возвращает *OverrideStaticData
279 Возвращает StaticData
```

<a id="sym-73571"></a>

## FLiveLinkSubject::GetFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 282 · function

```
TArray<FLiveLinkTime> FLiveLinkSubject::GetFrameTimes() const
```

AST · строки 282–293

```
284 Объявляет — TArray<FLiveLinkTime> Result;
285 Вызывает Result.Reset(FrameData.Num())
286 Перебор — for (const FLiveLinkFrameDataStruct& Data : FrameData)
289   Объявляет — const double OffsettedWorldTime = Data.GetBaseData()->WorldTime.GetSourceTime() + CachedSettings.BufferSettings.EngineTimeClockOffset + CachedSettings.BufferSettings.SmoothEngineTimeOffset;
290   Вызывает Result.Emplace(OffsettedWorldTime, Data.GetBaseData()->MetaData.SceneTime)
292 Возвращает Result
```

<a id="sym-73572"></a>

## FLiveLinkSubject::EvaluateFrameAtWorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 295 · function

```
bool FLiveLinkSubject::EvaluateFrameAtWorldTime(double InWorldTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 295–342

```
297 Если (Role == nullptr)
299   Объявляет — static const FName NAME_InvalidRole = "LiveLinkSubject_InvalidRole";
300   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidRole, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. No role has been set yet."), *SubjectKey.SubjectName.ToString())
301   Возвращает false
304 Если (InDesiredRole == nullptr)
306   Объявляет — static const FName NAME_InvalidDesiredRole = "LiveLinkSubject_InvalidDesiredRole";
307   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidDesiredRole, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. Invalid role was received for evaluation."), *SubjectKey.SubjectName.ToString())
308   Возвращает false
311 Если (GetMode() != ELiveLinkSourceMode::EngineTime)
313   Объявляет — static const FName NAME_EvalutationWorldTime = "LiveLinkSubject_EvalutationWorldTime";
314   Вызывает FLiveLinkLog::ErrorOnce(NAME_EvalutationWorldTime, SubjectKey, TEXT("Can't evaluate the subject '%s' at world time. The source mode is not set to Engine Time."), *SubjectKey.SubjectName.ToString())
315   Возвращает false
318 Объявляет — bool bSuccess = false;
319 Если (FrameData.Num() != 0)
322   Объявляет — const double ReadTime = InWorldTime - CachedSettings.BufferSettings.EngineTimeOffset - CachedSettings.BufferSettings.EngineTimeClockOffset;
323   Если (Role == InDesiredRole || Role->IsChildOf(InDesiredRole))
325     Вызывает GetFrameAtWorldTime(ReadTime, OutFrame)
326     Записывает в bSuccess значение true
328   Иначе
328     Если (SupportsRole(InDesiredRole))
330       Объявляет — FLiveLinkSubjectFrameData TmpFrameData;
331       Вызывает GetFrameAtWorldTime(ReadTime, TmpFrameData)
332       Записывает в bSuccess значение Translate(this, InDesiredRole, TmpFrameData.StaticData, TmpFrameData.FrameData, OutFrame)
334     Иначе
336       Объявляет — static const FName NAME_CantTranslate = "LiveLinkSubject_CantTranslate";
337       Вызывает FLiveLinkLog::WarningOnce(NAME_CantTranslate, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. Role '%s' is incompatible with current role '%s'."), *SubjectKey.SubjectName.ToString(), *InDesiredRole->GetName(), *Role->GetName())
341 Возвращает bSuccess
```

<a id="sym-73573"></a>

## FLiveLinkSubject::EvaluateFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 344 · function

```
bool FLiveLinkSubject::EvaluateFrameAtSceneTime(const FQualifiedFrameTime & InSceneTime,TSubclassOf<ULiveLinkRole> InDesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 344–399

```
346 Если (Role == nullptr)
348   Объявляет — static const FName NAME_InvalidRole = "LiveLinkSubject_InvalidRole";
349   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidRole, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. No role has been set yet."), *SubjectKey.SubjectName.ToString())
350   Возвращает false
353 Если (InDesiredRole == nullptr)
355   Объявляет — static const FName NAME_InvalidDesiredRole = "LiveLinkSubject_InvalidDesiredRole";
356   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidDesiredRole, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. Invalid role was received for evaluation."), *SubjectKey.SubjectName.ToString())
357   Возвращает false
360 Если (GetMode() != ELiveLinkSourceMode::Timecode)
362   Объявляет — static const FName NAME_EvaluationSceneTime = "LiveLinkSubject_EvalutationSceneTime";
363   Вызывает FLiveLinkLog::ErrorOnce(NAME_EvaluationSceneTime, SubjectKey, TEXT("Can't evaluate the subject '%s' at scene time. The source mode is not set to Timecode."), *SubjectKey.SubjectName.ToString())
364   Возвращает false
367 Объявляет — bool bSuccess = false;
368 Если (FrameData.Num() != 0)
371   Объявляет — FFrameTime ClockOffset;
372   Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
374     Записывает в ClockOffset значение InSceneTime.Rate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
377   Объявляет — const FFrameTime FrameOffset = FQualifiedFrameTime(FFrameTime::FromDecimal(CachedSettings.BufferSettings.TimecodeFrameOffset), LastTimecodeFrameRate).ConvertTo(InSceneTime.Rate);
378   Объявляет — const FFrameTime ReadTime = InSceneTime.Time - (ClockOffset + FrameOffset);
379   Объявляет — const FQualifiedFrameTime LookupQFrameTime = FQualifiedFrameTime(ReadTime, InSceneTime.Rate);
380   Если (Role == InDesiredRole || Role->IsChildOf(InDesiredRole))
382     Вызывает GetFrameAtSceneTime(LookupQFrameTime, OutFrame)
383     Записывает в bSuccess значение true
385   Иначе
385     Если (SupportsRole(InDesiredRole))
387       Объявляет — FLiveLinkSubjectFrameData TmpFrameData;
388       Вызывает GetFrameAtSceneTime(LookupQFrameTime, TmpFrameData)
389       Записывает в bSuccess значение Translate(this, InDesiredRole, TmpFrameData.StaticData, TmpFrameData.FrameData, OutFrame)
391     Иначе
393       Объявляет — static const FName NAME_CantTranslate = "LiveLinkSubject_CantTranslate";
394       Вызывает FLiveLinkLog::WarningOnce(NAME_CantTranslate, SubjectKey, TEXT("Can't evaluate frame for subject '%s'. Role '%s' is incompatible with current role '%s'."), *SubjectKey.SubjectName.ToString(), *InDesiredRole->GetName(), *Role->GetName())
398 Возвращает bSuccess
```

<a id="sym-73574"></a>

## FLiveLinkSubject::HasStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 401 · function

```
bool FLiveLinkSubject::HasStaticData() const
```

Возвращает результат StaticData.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает StaticData.IsValid()
```

<a id="sym-73575"></a>

## FLiveLinkSubject::AddFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 406 · function

```
void FLiveLinkSubject::AddFrameData(FLiveLinkFrameDataStruct && InFrameData)
```

AST с фрагментами · строки 406–522

```
408 Если (!ValidateFrameData(InFrameData))
410   Завершает вызов без значения
414 Объявляет — const bool bRemoveFrame = FrameData.Num() >= CachedSettings.BufferSettings.MaxNumberOfFrameToBuffered;
415 Если (bRemoveFrame)
417   Вызывает RemoveFrames(1)
420 Объявляет — ELiveLinkSourceMode Mode = CachedSettings.SourceMode;
421 Вызывает ModeOverride.Reset()
424 Если (const FString* ForceSyncStr = InFrameData.IsValid() ? InFrameData.GetBaseData()->MetaData.StringMetaData.Find(TEXT("ForceSync")) : nullptr)
428   Записывает в Mode значение ELiveLinkSourceMode::Latest
429   Объявляет — bool bForceSync = false;
430   Вызывает LexFromString(bForceSync, **ForceSyncStr)
432   Если (bForceSync)
434     Записывает в ModeOverride значение Mode
436     Вызывает RemoveFrames(FrameData.Num())
440 Объявляет — int32 FrameIndex = INDEX_NONE;
441 Выбор ветви — switch (Mode)
443   Ветка ELiveLinkSourceMode::EngineTime
444     Записывает в FrameIndex значение FindNewFrame_WorldTime(InFrameData.GetBaseData()->WorldTime)
445     Выходит из ближайшего цикла или switch — break;
446   Ветка ELiveLinkSourceMode::Timecode
449     Если (LastTimecodeFrameRate.IsValid() && InFrameData.GetBaseData()->MetaData.SceneTime.Rate != LastTimecodeFrameRate)
451       Вызывает FLiveLinkLog::Warning(TEXT("Subject '%s' is added a new frame in which the timecode frame rate ('%s') is different than previous frame's frame rate ('%s')."), *SubjectKey.SubjectName.ToString(), *InFrameData.GetBaseData()->MetaData.SceneTime.Rate.ToPrettyText().ToString(), *LastTimecodeFrameRate.ToPrettyText().ToString())
454       Вызывает FrameData.Reset()
455       Вызывает ReceivedOrderedFrames.Empty()
459     Записывает в LastTimecodeFrameRate значение InFrameData.GetBaseData()->MetaData.SceneTime.Rate
462     Записывает в FrameIndex значение FindNewFrame_SceneTime(InFrameData.GetBaseData()->MetaData.SceneTime, InFrameData.GetBaseData()->WorldTime)
464     Выходит из ближайшего цикла или switch — break;
467   Ветка ELiveLinkSourceMode::Latest
468   Ветка default
469     Записывает в FrameIndex значение FindNewFrame_Latest(InFrameData.GetBaseData()->WorldTime)
470     Выходит из ближайшего цикла или switch — break;
474 Если (FrameIndex >= 0)
476   Перебор — for (ULiveLinkFramePreProcessor::FWorkerSharedPtr PreProcessor : FramePreProcessors)
478     Вызывает PreProcessor->PreProcessFrame(GetStaticData(), InFrameData)
482   Если (FLiveLinkBaseFrameData* BaseData = InFrameData.GetBaseData())
484     Если (BaseData->FrameId == INDEX_NONE)
486       Вызывает UE_LOGF(LogLiveLink, Error, "FLiveLinkSubject::AddFrameData: Subject '%ls': FrameId was unexpectedly not set at this point in the pipeline, skipping it.", *SubjectKey.SubjectName.ToString() )
492       Вызывает IncreaseFrameDroppedStat()
494       Записывает в FrameIndex значение -1
496     Иначе
498       Вызывает ReceivedOrderedFrames.Enqueue(BaseData->FrameId)
502   Если (FrameIndex >= 0)
504     Вызывает FrameData.Insert(MoveTemp(InFrameData), FrameIndex)
506     Если (CachedSettings.BufferSettings.bGenerateSubFrame && CachedSettings.SourceMode == ELiveLinkSourceMode::Timecode)
508       Вызывает AdjustSubFrame_SceneTime(FrameIndex)
512 Иначе
515   Вызывает IncreaseFrameDroppedStat()
518 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppTime Time = FAppTime::Get_UnsafeNoCheck();
520 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS LastPushTime = Time.CurrentTime;
```

<a id="sym-73576"></a>

## FLiveLinkSubject::IsPaused

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 524 · function

```
bool FLiveLinkSubject::IsPaused() const
```

AST · строки 524–527

```
526 Возвращает bPaused
```

<a id="sym-73577"></a>

## FLiveLinkSubject::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 529 · function

```
void FLiveLinkSubject::PauseSubject()
```

Выполняет присваивание bPaused из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 529–532

```
531 Записывает в bPaused значение true
```

<a id="sym-73578"></a>

## FLiveLinkSubject::UnpauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 534 · function

```
void FLiveLinkSubject::UnpauseSubject()
```

Выполняет присваивание bPaused из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 534–537

```
536 Записывает в bPaused значение false
```

<a id="sym-73579"></a>

## FLiveLinkSubject::PreprocessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 539 · function

```
void FLiveLinkSubject::PreprocessFrame(const FLiveLinkStaticDataStruct & InStaticData,FLiveLinkFrameDataStruct & InOutFrameData)
```

AST · строки 539–545

```
541 Перебор — for (ULiveLinkFramePreProcessor::FWorkerSharedPtr PreProcessor : FramePreProcessors)
543   Вызывает PreProcessor->PreProcessFrame(InStaticData, InOutFrameData)
```

<a id="sym-73580"></a>

## FLiveLinkSubject::ValidateFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 547 · function

```
bool FLiveLinkSubject::ValidateFrameData(const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 547–576

```
549 Если (!StaticData.IsValid())
551   Объявляет — static const FName InvalidStatFrame = "LiveLinkSubject_InvalidStatFrame";
552   Вызывает FLiveLinkLog::WarningOnce(InvalidStatFrame, SubjectKey, TEXT("Can't add frame for subject '%s'. The static frame data is invalid."), *SubjectKey.SubjectName.ToString())
553   Возвращает false
556 Если (Role == nullptr)
558   Возвращает false
561 Если (Role->GetDefaultObject<ULiveLinkRole>()->GetFrameDataStruct() != InFrameData.GetStruct())
563   Объявляет — static const FName NAME_IncompatibleRoles = "LiveLinkSubject_IncompatibleRoles";
564   Вызывает FLiveLinkLog::WarningOnce(NAME_IncompatibleRoles, SubjectKey, TEXT("Can't add frame for subject '%s'. The frame data is incompatible with current role '%s'."), *SubjectKey.SubjectName.ToString(), *Role->GetName())
565   Возвращает false
568 Если (!FLiveLinkRoleTrait::Validate(Role, InFrameData))
570   Объявляет — static const FName NAME_UnsupportedFrameData = "LiveLinkSubject_UnsupportedFrameData";
571   Вызывает FLiveLinkLog::WarningOnce(NAME_UnsupportedFrameData, SubjectKey, TEXT("Trying to add unsupported frame data type to role '%s'."), *Role->GetName())
572   Возвращает false
575 Возвращает true
```

<a id="sym-73581"></a>

## FLiveLinkSubject::ClearOverrideStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 578 · function

```
void FLiveLinkSubject::ClearOverrideStaticData_AnyThread()
```

Выполняет присваивание bClearOverrideStaticData из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bClearOverrideStaticData значение true
```

<a id="sym-73582"></a>

## FLiveLinkSubject::FindNewFrame_WorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 583 · function

```
int32 FLiveLinkSubject::FindNewFrame_WorldTime(const FLiveLinkWorldTime & WorldTime) const
```

AST · строки 583–598

```
585 Если (CachedSettings.BufferSettings.bValidEngineTimeEnabled)
588   Объявляет — const double ValidEngineTime = FApp::GetCurrentTime() - CachedSettings.BufferSettings.EngineTimeOffset - CachedSettings.BufferSettings.ValidEngineTime - CachedSettings.BufferSettings.EngineTimeClockOffset;
589   Объявляет — const double SourceTime = WorldTime.GetSourceTime();
590   Если (SourceTime < ValidEngineTime)
592     Объявляет — static const FName NAME_InvalidWorldTime = "LiveLinkSubject_InvalidWorldTIme";
593     Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidWorldTime, SubjectKey, TEXT("Trying to add a frame in which the world time has a value too low compare to the engine's time. Do you have an invalid offset? The Subject is '%s'."), *SubjectKey.SubjectName.ToString())
597 Возвращает FindNewFrame_WorldTimeInternal(WorldTime)
```

<a id="sym-73583"></a>

## FLiveLinkSubject::FindNewFrame_WorldTimeInternal

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 600 · function

```
int32 FLiveLinkSubject::FindNewFrame_WorldTimeInternal(const FLiveLinkWorldTime & WorldTime) const
```

AST · строки 600–620

```
603 Объявляет — int32 FrameIndex = FrameData.Num() - 1;
604 Объявляет — const double NewFrameSourceTime = WorldTime.GetSourceTime();
605 Цикл — for (; FrameIndex >= 0; --FrameIndex)
607   Объявляет — const double FrameSourceTime = FrameData[FrameIndex].GetBaseData()->WorldTime.GetSourceTime();
608   Если (FrameSourceTime <= NewFrameSourceTime)
610     Если (FMath::IsNearlyEqual(FrameSourceTime, NewFrameSourceTime))
612       Объявляет — static const FName NAME_SameWorldTime = "LiveLinkSubject_SameWorldTime";
613       Вызывает FLiveLinkLog::WarningOnce(NAME_SameWorldTime, SubjectKey, TEXT("A new frame data for subject '%s' has the same time as a previous frame."), *SubjectKey.SubjectName.ToString())
615     Выходит из ближайшего цикла или switch — break;
619 Возвращает FrameIndex + 1
```

<a id="sym-73584"></a>

## FLiveLinkSubject::FindNewFrame_SceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 622 · function

```
int32 FLiveLinkSubject::FindNewFrame_SceneTime(const FQualifiedFrameTime & QualifiedFrameTime,const FLiveLinkWorldTime & WorldTime) const
```

AST · строки 622–723

```
624 Если (QualifiedFrameTime.Time.FloorToFrame() < 0)
626   Объявляет — static const FName NAME_NoSceneTime = "LiveLinkSubject_NoSceneTime";
627   Вызывает FLiveLinkLog::ErrorOnce(NAME_NoSceneTime, SubjectKey, TEXT("Trying to add a frame that does not have a valid scene time (timecode). The Subject is '%s'."), *SubjectKey.SubjectName.ToString())
628   Возвращает INDEX_NONE
632 Если (FApp::GetCurrentFrameTime().IsSet() && CachedSettings.BufferSettings.bValidTimecodeFrameEnabled)
634   Объявляет — FFrameTime TimecodeClockOffsetTime;
635   Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
637     Записывает в TimecodeClockOffsetTime значение LastTimecodeFrameRate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
640   Объявляет — const FQualifiedFrameTime CurrentSyncTime = FApp::GetCurrentFrameTime().GetValue();
641   Объявляет — const FFrameTime CurrentFrameTimeInFrameSpace = CurrentSyncTime.ConvertTo(LastTimecodeFrameRate);
642   Объявляет — const FFrameTime CurrentOffsetFrameTime = CurrentFrameTimeInFrameSpace - FFrameTime::FromDecimal(CachedSettings.BufferSettings.TimecodeFrameOffset) - CachedSettings.BufferSettings.ValidTimecodeFrame - TimecodeClockOffsetTime;
643   Если (QualifiedFrameTime.Time.AsDecimal() < CurrentOffsetFrameTime.AsDecimal())
645     Объявляет — static const FName NAME_InvalidTC = "LiveLinkSubject_InvalidTC";
646     Вызывает FLiveLinkLog::WarningOnce(NAME_InvalidTC, SubjectKey, TEXT("Trying to add a frame in which the timecode has a value too low compare to the engine's timecode. Do you have an invalid offset?. The Subject is '%s'."), *SubjectKey.SubjectName.ToString())
650 Если (CachedSettings.BufferSettings.bGenerateSubFrame)
654   Объявляет — int32 MinInclusive = FrameData.Num() - 1;
655   Цикл — for (; MinInclusive >= 0; --MinInclusive)
657     Объявляет — const FFrameNumber FrameFrameNumber = FrameData[MinInclusive].GetBaseData()->MetaData.SceneTime.Time.GetFrame();
658     Если (QualifiedFrameTime.Time.GetFrame() > FrameFrameNumber)
660       Выходит из ближайшего цикла или switch — break;
663   Если (MinInclusive < 0)
665     Возвращает 0
667   Операция — ++MinInclusive
668   Если (MinInclusive >= FrameData.Num())
670     Возвращает FrameData.Num()
673   Объявляет — int32 MaxInclusive = MinInclusive;
674   Цикл — for (; MaxInclusive < FrameData.Num(); ++MaxInclusive)
676     Объявляет — const FFrameNumber FrameFrameNumber = FrameData[MaxInclusive].GetBaseData()->MetaData.SceneTime.Time.GetFrame();
677     Если (QualifiedFrameTime.Time.GetFrame() != FrameFrameNumber)
679       Выходит из ближайшего цикла или switch — break;
682   Операция — --MaxInclusive
685   Объявляет — const double NewFrameSourceTime = WorldTime.GetSourceTime();
686   Объявляет — int32 FrameIndex = MaxInclusive;
687   Цикл — for (; FrameIndex >= MinInclusive; --FrameIndex)
689     Объявляет — const double FrameSourceTime = FrameData[FrameIndex].GetBaseData()->WorldTime.GetSourceTime();
690     Если (FrameSourceTime <= NewFrameSourceTime)
692       Если (FMath::IsNearlyEqual(FrameSourceTime, NewFrameSourceTime))
694         Объявляет — static const FName NAME_SameWorldSceneTime = "LiveLinkSubject_SameWorldSceneTime";
695         Вызывает FLiveLinkLog::WarningOnce(NAME_SameWorldSceneTime, SubjectKey, TEXT("A new frame data for subject '%s' has the same timecode and the same time as a previous frame."), *SubjectKey.SubjectName.ToString())
697       Выходит из ближайшего цикла или switch — break;
701   Возвращает FrameIndex + 1
703 Иначе
705   Объявляет — const double NewFrameQFTSeconds = QualifiedFrameTime.AsSeconds();
706   Объявляет — int32 FrameIndex = FrameData.Num() - 1;
707   Цикл — for (; FrameIndex >= 0; --FrameIndex)
709     Объявляет — const double FrameQFTSeconds = FrameData[FrameIndex].GetBaseData()->MetaData.SceneTime.AsSeconds();
710     Если (FrameQFTSeconds <= NewFrameQFTSeconds)
712       Если (FMath::IsNearlyEqual(FrameQFTSeconds, NewFrameQFTSeconds))
714         Объявляет — static const FName NAME_SameSceneTime = "LiveLinkSubject_SameSceneTime";
715         Вызывает FLiveLinkLog::WarningOnce(NAME_SameSceneTime, SubjectKey, TEXT("A new frame data for subject '%s' has the same timecode as a previous frame."), *SubjectKey.SubjectName.ToString())
717       Выходит из ближайшего цикла или switch — break;
721   Возвращает FrameIndex + 1
```

<a id="sym-73585"></a>

## FLiveLinkSubject::FindNewFrame_Latest

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 725 · function

```
int32 FLiveLinkSubject::FindNewFrame_Latest(const FLiveLinkWorldTime & WorldTime) const
```

Возвращает результат FindNewFrame_WorldTimeInternal с аргументами WorldTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 725–728

```
727 Возвращает FindNewFrame_WorldTimeInternal(WorldTime)
```

<a id="sym-73586"></a>

## FLiveLinkSubject::AdjustSubFrame_SceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 730 · function

```
void FLiveLinkSubject::AdjustSubFrame_SceneTime(int32 InFrameIndex)
```

AST · строки 730–793

```
734 Объявляет — const double SourceFrameRate = CachedSettings.BufferSettings.SourceTimecodeFrameRate.AsDecimal();
735 Объявляет — const double TimecodeFrameRateDec = LastTimecodeFrameRate.AsDecimal();
736 Объявляет — float SubFrameIncrement = TimecodeFrameRateDec / SourceFrameRate;
738 Вызывает check(CachedSettings.BufferSettings.bGenerateSubFrame)
741 Объявляет — int32 HigherInclusiveLimit = InFrameIndex;
742 Объявляет — int32 LowerInclusiveLimit = InFrameIndex;
744 Объявляет — const FFrameNumber FrameNumber = FrameData[InFrameIndex].GetBaseData()->MetaData.SceneTime.Time.FrameNumber;
745 Цикл — for (; LowerInclusiveLimit >= 0; --LowerInclusiveLimit)
747   Объявляет — FFrameNumber LowerFrameNumber = FrameData[LowerInclusiveLimit].GetBaseData()->MetaData.SceneTime.Time.FrameNumber;
748   Если (FrameNumber != LowerFrameNumber)
750     Выходит из ближайшего цикла или switch — break;
753 Записывает в LowerInclusiveLimit значение FMath::Clamp(LowerInclusiveLimit + 1, 0, FrameData.Num()-1)
755 Цикл — for (; HigherInclusiveLimit < FrameData.Num(); ++HigherInclusiveLimit)
757   Объявляет — FFrameNumber HigherFrameNumber = FrameData[HigherInclusiveLimit].GetBaseData()->MetaData.SceneTime.Time.FrameNumber;
758   Если (FrameNumber != HigherFrameNumber)
760     Выходит из ближайшего цикла или switch — break;
763 Записывает в HigherInclusiveLimit значение FMath::Clamp(HigherInclusiveLimit, LowerInclusiveLimit, FrameData.Num()-1)
766 Вызывает check(LowerInclusiveLimit <= HigherInclusiveLimit)
767 Если (LowerInclusiveLimit < HigherInclusiveLimit)
769   Вызывает Algo::SortBy(MakeArrayView(&FrameData[LowerInclusiveLimit], HigherInclusiveLimit - LowerInclusiveLimit + 1), [](const FLiveLinkFrameDataStruct& Data) { //Use SourceTime to make final granular sorting when generating subframes. //@note Should be updated to have frame numbers associated to each packet to correctly apply subframes return Data.GetBaseData()->WorldTime.GetSourceTime(); })
779   Если (HigherInclusiveLimit - LowerInclusiveLimit >= static_cast<int32>(1.f / SubFrameIncrement))
781     Объявляет — static const FName NAME_TooManyFrameForGenerateSubFrame = "LiveLinkSubject_TooManyFrameForGenerateSubFrame";
782     Вызывает FLiveLinkLog::WarningOnce(NAME_TooManyFrameForGenerateSubFrame, SubjectKey, TEXT("For subject '%s' they are too many frames with the same timecode that exist to create subframe. Check the Frame Rate?"), *SubjectKey.SubjectName.ToString())
783     Записывает в SubFrameIncrement значение 1.f / (HigherInclusiveLimit - LowerInclusiveLimit + 1)
786   Объявляет — float CurrentIncrement = 0.0;
787   Цикл — for (int32 FrameIndex = LowerInclusiveLimit; FrameIndex <= HigherInclusiveLimit; ++FrameIndex)
789     Записывает в FrameData[FrameIndex].GetBaseData()->MetaData.SceneTime.Time значение FFrameTime(FrameNumber, CurrentIncrement)
790     Обновляет CurrentIncrement операцией += с SubFrameIncrement
```

<a id="sym-73587"></a>

## FLiveLinkSubject::AdjustSubFrame_SceneTime::__anon2480d4080102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 771 · function

```
FLiveLinkSubject::AdjustSubFrame_SceneTime::__anon2480d4080102(const FLiveLinkFrameDataStruct& Data)
```

Лямбда AST · строки 771–775

```
770 Захват лямбды — []
774 Возвращает Data.GetBaseData()->WorldTime.GetSourceTime()
```

<a id="sym-73588"></a>

## FLiveLinkSubject::GetFrameAtWorldTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 795 · function

```
bool FLiveLinkSubject::GetFrameAtWorldTime(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 795–822

```
797 Объявляет — bool bResult = FrameData.Num() != 0;
798 Если (bResult)
800   Если (FrameInterpolationProcessor.IsValid())
802     Записывает в bResult значение GetFrameAtWorldTime_Interpolated(InSeconds, OutFrame)
804   Иначе
806     Записывает в bResult значение GetFrameAtWorldTime_Closest(InSeconds, OutFrame)
809   Если (bResult && !OutFrame.StaticData.IsValid())
811     Вызывает OutFrame.StaticData.InitializeWith(StaticData.GetStruct(), StaticData.GetBaseData())
815   Вызывает OutFrame.FrameData.GetBaseData()->WorldTime.SetClockOffset(CachedSettings.BufferSettings.EngineTimeClockOffset)
817 Иначе
817   Если (IsBufferStatsEnabled())
819     Вызывает IncreaseBufferOverFlowStat()
821 Возвращает bResult
```

<a id="sym-73589"></a>

## FLiveLinkSubject::GetFrameAtWorldTime_Closest

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 824 · function

```
bool FLiveLinkSubject::GetFrameAtWorldTime_Closest(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 824–884

```
826 Вызывает check(FrameData.Num() != 0)
828 Объявляет — bool bOverflowDetected = false;
829 Объявляет — bool bUnderflowDetected = false;
830 Объявляет — bool bBuiltFrame = false;
831 Цикл — for (int32 FrameIndex = FrameData.Num() - 1; FrameIndex >= 0; --FrameIndex)
833   Объявляет — const double FrameTime = FrameData[FrameIndex].GetBaseData()->WorldTime.GetSourceTime();
834   Если (FrameTime <= InSeconds)
836     Если (FrameIndex == FrameData.Num() - 1)
839       Вызывает OutFrame.FrameData.InitializeWith(FrameData[FrameIndex])
840       Записывает в bBuiltFrame значение true
843       Записывает в bUnderflowDetected значение !FMath::IsNearlyEqual(FrameTime, InSeconds)
844       Выходит из ближайшего цикла или switch — break;
846     Иначе
848       Объявляет — const double NextTime = FrameData[FrameIndex + 1].GetBaseData()->WorldTime.GetSourceTime();
849       Объявляет — const float BlendWeight = (InSeconds - NextTime) / (NextTime - FrameTime);
850       Объявляет — const int32 CopyIndex = (BlendWeight > 0.5f) ? FrameIndex : FrameIndex + 1;
851       Вызывает OutFrame.FrameData.InitializeWith(FrameData[CopyIndex].GetStruct(), FrameData[CopyIndex].GetBaseData())
852       Записывает в bBuiltFrame значение true
853       Выходит из ближайшего цикла или switch — break;
858 Если (!bBuiltFrame)
861   Вызывает OutFrame.FrameData.InitializeWith(FrameData[0].GetStruct(), FrameData[0].GetBaseData())
862   Записывает в bUnderflowDetected значение true
865 Если (IsBufferStatsEnabled())
867   Если (bUnderflowDetected)
869     Вызывает IncreaseBufferUnderFlowStat()
872   Если (bOverflowDetected)
874     Вызывает IncreaseBufferOverFlowStat()
877   Объявляет — FTimedDataInputEvaluationData EvaluationData;
878   Записывает в EvaluationData.DistanceToNewestSampleSeconds значение FrameData[FrameData.Num()-1].GetBaseData()->WorldTime.GetSourceTime() - InSeconds
879   Записывает в EvaluationData.DistanceToOldestSampleSeconds значение InSeconds - FrameData[0].GetBaseData()->WorldTime.GetSourceTime()
880   Вызывает UpdateEvaluationData(EvaluationData)
883 Возвращает true
```

<a id="sym-73590"></a>

## FLiveLinkSubject::GetFrameAtWorldTime_Interpolated

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 886 · function

```
bool FLiveLinkSubject::GetFrameAtWorldTime_Interpolated(const double InSeconds,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 886–901

```
888 Вызывает check(FrameData.Num() != 0)
890 Объявляет — FLiveLinkInterpolationInfo InterpolationInfo;
891 Вызывает FrameInterpolationProcessor->Interpolate(InSeconds, StaticData, FrameData, OutFrame, InterpolationInfo)
893 Вызывает UE_LOGF(LogLiveLink, Verbose, "Subject '%ls' interpolating between frames %d and %d" , *SubjectKey.SubjectName.ToString() , InterpolationInfo.FrameIndexA , InterpolationInfo.FrameIndexB)
898 Вызывает VerifyInterpolationInfo(InterpolationInfo)
900 Возвращает true
```

<a id="sym-73591"></a>

## FLiveLinkSubject::GetFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 903 · function

```
bool FLiveLinkSubject::GetFrameAtSceneTime(const FQualifiedFrameTime & InTimeInEngineFrameRate,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 903–927

```
905 Объявляет — bool bResult = FrameData.Num() != 0;
906 Если (bResult)
908   Если (FrameInterpolationProcessor.IsValid())
910     Записывает в bResult значение GetFrameAtSceneTime_Interpolated(InTimeInEngineFrameRate, OutFrame)
912   Иначе
914     Записывает в bResult значение GetFrameAtSceneTime_Closest(InTimeInEngineFrameRate, OutFrame)
917   Если (bResult && !OutFrame.StaticData.IsValid())
919     Вызывает OutFrame.StaticData.InitializeWith(StaticData.GetStruct(), StaticData.GetBaseData())
922 Иначе
922   Если (IsBufferStatsEnabled())
924     Вызывает IncreaseBufferOverFlowStat()
926 Возвращает bResult
```

<a id="sym-73592"></a>

## FLiveLinkSubject::GetFrameAtSceneTime_Closest

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 929 · function

```
bool FLiveLinkSubject::GetFrameAtSceneTime_Closest(const FQualifiedFrameTime & InTimeInEngineFrameRate,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 929–992

```
931 Вызывает check(FrameData.Num() != 0)
933 Объявляет — bool bUnderflowDetected = false;
934 Объявляет — bool bOverflowDetected = false;
935 Объявляет — bool bBuiltFrame = false;
937 Объявляет — const double TimeInSeconds = InTimeInEngineFrameRate.AsSeconds();
938 Цикл — for (int32 FrameIndex = FrameData.Num() - 1; FrameIndex >= 0; --FrameIndex)
940   Объявляет — const double FrameASeconds = FrameData[FrameIndex].GetBaseData()->MetaData.SceneTime.AsSeconds();
941   Если (FrameASeconds <= TimeInSeconds)
943     Если (FrameIndex == FrameData.Num() - 1)
946       Вызывает OutFrame.FrameData.InitializeWith(FrameData[FrameIndex])
947       Записывает в bBuiltFrame значение true
950       Записывает в bOverflowDetected значение !FMath::IsNearlyEqual(FrameASeconds, TimeInSeconds)
951       Выходит из ближайшего цикла или switch — break;
953     Иначе
955       Объявляет — const double FrameBSeconds = FrameData[FrameIndex+1].GetBaseData()->MetaData.SceneTime.AsSeconds();
956       Объявляет — const double BlendWeight = (TimeInSeconds - FrameASeconds) / (FrameBSeconds - FrameASeconds);
957       Объявляет — int32 CopyIndex = (BlendWeight > 0.5) ? FrameIndex : FrameIndex + 1;
958       Вызывает OutFrame.FrameData.InitializeWith(FrameData[CopyIndex].GetStruct(), FrameData[CopyIndex].GetBaseData())
959       Записывает в bBuiltFrame значение true
960       Выходит из ближайшего цикла или switch — break;
965 Если (!bBuiltFrame)
967   Записывает в bUnderflowDetected значение true
970   Вызывает OutFrame.FrameData.InitializeWith(FrameData[0].GetStruct(), FrameData[0].GetBaseData())
973 Если (IsBufferStatsEnabled())
975   Если (bUnderflowDetected)
977     Вызывает IncreaseBufferUnderFlowStat()
980   Если (bOverflowDetected)
982     Вызывает IncreaseBufferOverFlowStat()
985   Объявляет — FTimedDataInputEvaluationData EvaluationData;
986   Записывает в EvaluationData.DistanceToNewestSampleSeconds значение FrameData[FrameData.Num() - 1].GetBaseData()->MetaData.SceneTime.AsSeconds() - TimeInSeconds
987   Записывает в EvaluationData.DistanceToOldestSampleSeconds значение TimeInSeconds - FrameData[0].GetBaseData()->MetaData.SceneTime.AsSeconds()
988   Вызывает UpdateEvaluationData(EvaluationData)
991 Возвращает true
```

<a id="sym-73593"></a>

## FLiveLinkSubject::GetFrameAtSceneTime_Interpolated

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 994 · function

```
bool FLiveLinkSubject::GetFrameAtSceneTime_Interpolated(const FQualifiedFrameTime & InTimeInEngineFrameRate,FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 994–1007

```
996 Вызывает check(FrameData.Num() != 0)
998 Объявляет — FLiveLinkInterpolationInfo InterpolationInfo;
999 Вызывает FrameInterpolationProcessor->Interpolate(InTimeInEngineFrameRate, StaticData, FrameData, OutFrame, InterpolationInfo)
1001 Если (IsBufferStatsEnabled())
1003   Вызывает VerifyInterpolationInfo(InterpolationInfo)
1006 Возвращает true
```

<a id="sym-73594"></a>

## FLiveLinkSubject::VerifyInterpolationInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1009 · function

```
void FLiveLinkSubject::VerifyInterpolationInfo(const FLiveLinkInterpolationInfo & InterpolationInfo)
```

AST · строки 1009–1024

```
1011 Если (InterpolationInfo.bOverflowDetected)
1013   Вызывает IncreaseBufferOverFlowStat()
1015 Иначе
1015   Если (InterpolationInfo.bUnderflowDetected)
1017     Вызывает IncreaseBufferUnderFlowStat()
1020 Объявляет — FTimedDataInputEvaluationData EvaluationData;
1021 Записывает в EvaluationData.DistanceToNewestSampleSeconds значение InterpolationInfo.ExpectedEvaluationDistanceFromNewestSeconds
1022 Записывает в EvaluationData.DistanceToOldestSampleSeconds значение InterpolationInfo.ExpectedEvaluationDistanceFromOldestSeconds
1023 Вызывает UpdateEvaluationData(EvaluationData)
```

<a id="sym-73595"></a>

## FLiveLinkSubject::GetLatestFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1026 · function

```
bool FLiveLinkSubject::GetLatestFrame(FLiveLinkSubjectFrameData & OutFrame)
```

AST · строки 1026–1072

```
1028 Объявляет — bool bResult = FrameData.Num() != 0;
1029 Если (bResult)
1031   Объявляет — bool bUnderflowDetected = false;
1032   Объявляет — bool bOverflowDetected = false;
1034   Объявляет — int32 Index = FrameData.Num() - 1 - CachedSettings.BufferSettings.LatestOffset;
1035   Если (Index >= FrameData.Num())
1037     Записывает в Index значение FrameData.Num() - 1
1038     Записывает в bOverflowDetected значение true
1040   Иначе
1040     Если (Index < 0)
1042       Записывает в Index значение 0
1043       Записывает в bUnderflowDetected значение true
1046   Вызывает check(FrameData.IsValidIndex(Index))
1048   Объявляет — FLiveLinkFrameDataStruct& LastDataStruct = FrameData[Index];
1049   Вызывает OutFrame.FrameData.InitializeWith(LastDataStruct.GetStruct(), LastDataStruct.GetBaseData())
1050   Вызывает OutFrame.StaticData.InitializeWith(StaticData.GetStruct(), StaticData.GetBaseData())
1052   Если (IsBufferStatsEnabled())
1054     Если (bUnderflowDetected)
1056       Вызывает IncreaseBufferUnderFlowStat()
1059     Если (bOverflowDetected)
1061       Вызывает IncreaseBufferOverFlowStat()
1064     Объявляет — FTimedDataInputEvaluationData EvaluationData;
1065     Записывает в EvaluationData.DistanceToNewestSampleSeconds значение FrameData[FrameData.Num() - 1].GetBaseData()->WorldTime.GetOffsettedTime() - OutFrame.FrameData.GetBaseData()->WorldTime.GetOffsettedTime()
1066     Записывает в EvaluationData.DistanceToOldestSampleSeconds значение OutFrame.FrameData.GetBaseData()->WorldTime.GetOffsettedTime() - FrameData[0].GetBaseData()->MetaData.SceneTime.AsSeconds()
1067     Вызывает UpdateEvaluationData(EvaluationData)
1071 Возвращает bResult
```

<a id="sym-73596"></a>

## FLiveLinkSubject::ResetFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1074 · function

```
void FLiveLinkSubject::ResetFrame(FLiveLinkSubjectFrameData & OutFrame) const
```

AST · строки 1074–1081

```
1077 Вызывает OutFrame.StaticData.InitializeWith(StaticData)
1080 Вызывает OutFrame.FrameData.Reset()
```

<a id="sym-73597"></a>

## FLiveLinkSubject::IncreaseFrameDroppedStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1083 · function

```
void FLiveLinkSubject::IncreaseFrameDroppedStat()
```

AST · строки 1083–1086

```
1085 Операция — ++EvaluationStatistics.FrameDrop
```

<a id="sym-73598"></a>

## FLiveLinkSubject::IncreaseBufferUnderFlowStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1088 · function

```
void FLiveLinkSubject::IncreaseBufferUnderFlowStat()
```

AST · строки 1088–1091

```
1090 Операция — ++EvaluationStatistics.BufferUnderflow
```

<a id="sym-73599"></a>

## FLiveLinkSubject::IncreaseBufferOverFlowStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1093 · function

```
void FLiveLinkSubject::IncreaseBufferOverFlowStat()
```

AST · строки 1093–1096

```
1095 Операция — ++EvaluationStatistics.BufferOverflow
```

<a id="sym-73600"></a>

## FLiveLinkSubject::UpdateEvaluationData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1098 · function

```
void FLiveLinkSubject::UpdateEvaluationData(const FTimedDataInputEvaluationData & EvaluationData)
```

AST · строки 1098–1102

```
1100 Объявляет — FScopeLock Lock(&StatisticCriticalSection);
1101 Записывает в EvaluationStatistics.LastEvaluationData значение EvaluationData
```

<a id="sym-73601"></a>

## FLiveLinkSubject::RemoveFrames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1104 · function

```
void FLiveLinkSubject::RemoveFrames(int32 InCount)
```

AST · строки 1104–1123

```
1106 Цикл — for (int32 i = 0; i < InCount; ++i)
1108   Объявляет — FLiveLinkFrameIdentifier FrameToRemove = INDEX_NONE;
1109   Вызывает ReceivedOrderedFrames.Dequeue(FrameToRemove)
1110   Объявляет — const int32 FrameToRemoveIndex = FrameData.IndexOfByPredicate([FrameToRemove](const FLiveLinkFrameDataStruct& Other) { return Other.GetBaseData()->FrameId == FrameToRemove; });
1111   Если (FrameToRemoveIndex != INDEX_NONE)
1113     Объявляет — const int32 Count = 1;
1114     Вызывает FrameData.RemoveAt(FrameToRemoveIndex, Count, EAllowShrinking::No)
1116   Иначе
1118     Вызывает FLiveLinkLog::Error(TEXT("Subject '%s': Could not find frame with identifier %d. Buffers are out of sync, resetting them."), *SubjectKey.SubjectName.ToString(), FrameToRemove)
1119     Вызывает ReceivedOrderedFrames.Empty()
1120     Вызывает FrameData.Reset()
```

<a id="sym-73602"></a>

## FLiveLinkSubject::RemoveFrames::__anon2480d4080202

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1110 · function

```
FLiveLinkSubject::RemoveFrames::__anon2480d4080202(const FLiveLinkFrameDataStruct& Other)
```

Лямбда AST · строки 1110–1110

```
1110 Захват лямбды — [FrameToRemove]
1110 Возвращает Other.GetBaseData()->FrameId == FrameToRemove
```

<a id="sym-73603"></a>

## FLiveLinkSubject::UpdateState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1125 · function

```
void FLiveLinkSubject::UpdateState()
```

AST с фрагментами · строки 1125–1140

```
1127 Объявляет — const ELiveLinkSubjectState PreviousState = State;
1129 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FAppTime Time = FAppTime::Get_UnsafeNoCheck();
1131 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const bool bHasValidFrame = (Time.CurrentTime - GetLastPushTime() < GetDefault<ULiveLinkSettings>()->GetTimeWithoutFrameToBeConsiderAsInvalid());
1134 Записывает в State значение (bHasValidFrame && HasValidFrameSnapshot()) ? ELiveLinkSubjectState::Connected : ELiveLinkSubjectState::Unresponsive
1136 Если (State != PreviousState)
1138   Вызывает OnStateChangedDelegate.ExecuteIfBound(State)
```

<a id="sym-73604"></a>

## FLiveLinkSubject::SetStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1142 · function

```
void FLiveLinkSubject::SetStaticData(TSubclassOf<ULiveLinkRole> InRole,FLiveLinkStaticDataStruct && InStaticData)
```

AST · строки 1142–1166

```
1144 Если (Role == nullptr)
1146   Объявляет — static const FName NAME_NoRoleForSubject = "LiveLinkSubject_NoRoleForSubject";
1147   Вызывает FLiveLinkLog::WarningOnce(NAME_NoRoleForSubject, SubjectKey, TEXT("Setting static data for Subject '%s' before it was initialized."), *SubjectKey.SubjectName.ToString())
1148   Завершает вызов без значения
1151 Если (Role == InRole)
1154   Вызывает FrameData.Reset()
1155   Вызывает ReceivedOrderedFrames.Empty()
1156   Записывает в StaticData значение MoveTemp(InStaticData)
1159   Записывает в bNeedsStaticRemap значение OverrideStaticData.IsSet()
1161 Иначе
1163   Объявляет — static const FName NAME_DifferentRole = "LiveLinkSubject_DifferentRole";
1164   Вызывает FLiveLinkLog::WarningOnce(NAME_DifferentRole, SubjectKey, TEXT("Subject '%s' received data of role %s but was already registered with a different role"), *SubjectKey.SubjectName.ToString(), *InRole->GetName())
```

<a id="sym-73605"></a>

## FLiveLinkSubject::CacheSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1168 · function

```
void FLiveLinkSubject::CacheSettings(ULiveLinkSourceSettings * SourceSetting,ULiveLinkSubjectSettings * SubjectSetting)
```

AST с фрагментами · строки 1168–1317

```
1170 Объявляет — FScopeLock Lock(&SettingsCriticalSection);
1172 Если (SourceSetting)
1174   Объявляет — const bool bSourceModeChanged = SourceSetting->Mode != CachedSettings.SourceMode;
1175   Объявляет — const bool bGenerateSubFrameChanged = SourceSetting->Mode == ELiveLinkSourceMode::Timecode && SourceSetting->BufferSettings.bGenerateSubFrame != CachedSettings.BufferSettings.bGenerateSubFrame;
1176   Объявляет — const bool bTimecodeModeChanged = SourceSetting->Mode == ELiveLinkSourceMode::Timecode && SourceSetting->BufferSettings.bUseTimecodeSmoothLatest != CachedSettings.BufferSettings.bUseTimecodeSmoothLatest;
1177   Если (bSourceModeChanged || bGenerateSubFrameChanged || bTimecodeModeChanged)
1179     Вызывает FrameData.Reset()
1180     Вызывает ReceivedOrderedFrames.Empty()
1183   Записывает в CachedSettings.SourceMode значение SourceSetting->Mode
1184   Записывает в CachedSettings.BufferSettings значение SourceSetting->BufferSettings
1188   Записывает в CachedSettings.BufferSettings.MaxNumberOfFrameToBuffered значение FMath::Max(CachedSettings.BufferSettings.MaxNumberOfFrameToBuffered, 1)
1189   Если (CachedSettings.BufferSettings.bGenerateSubFrame)
1191     Объявляет — const double SourceFrameRate = CachedSettings.BufferSettings.SourceTimecodeFrameRate.AsDecimal();
1192     Объявляет — const double TimecodeFrameRateDec = LastTimecodeFrameRate.AsDecimal();
1193     Если (SourceFrameRate <= TimecodeFrameRateDec)
1195       Записывает в CachedSettings.BufferSettings.bGenerateSubFrame значение false
1197       Объявляет — static const FName NAME_CanGenerateSubFrame = "LiveLinkSubject_CantGenerateSubFrame";
1198       Вызывает FLiveLinkLog::WarningOnce(NAME_CanGenerateSubFrame, SubjectKey, TEXT("Can't generate Sub Frame because the 'Subject's Timecode Frame Rate' is bigger or equal to the 'Source Timecode Frame Rate'"))
1204 Если (SubjectSetting)
1207   Записывает в SubjectSetting->FrameRate значение LastTimecodeFrameRate
1210   Записывает в bRebroadcastSubject значение SubjectSetting->bRebroadcastSubject
1213   Вызывает FramePreProcessors.Reset()
1214   Перебор — for (ULiveLinkFramePreProcessor* PreProcessor : SubjectSetting->PreProcessors)
1216     Если (PreProcessor)
1218       Объявляет — ULiveLinkFramePreProcessor::FWorkerSharedPtr NewPreProcessor = PreProcessor->FetchWorker();
1219       Если (NewPreProcessor.IsValid())
1221         Вызывает FramePreProcessors.Add(NewPreProcessor)
1226   Вызывает SubjectRemapper.Reset()
1228   Если (SubjectSetting->Remapper #if WITH_EDITOR /** Remappers may call FinishCompilation for skinned assets, which isn't safe to do if we are running in a different thread. */ && (IsInGameThread() || FSkinnedAssetCompilingManager::Get().GetNumRemainingJobs() == 0) #endif )
1236     Объявляет — bool bRecreateRemapper = SubjectSetting->Remapper->GetWorker() == nullptr || SubjectSetting->Remapper->bDirty || bNeedsStaticRemap;
1237     Записывает в bNeedsStaticRemap значение false
1239     Объявляет — ULiveLinkSubjectRemapper::FWorkerSharedPtr NewRemapper = bRecreateRemapper ? SubjectSetting->Remapper->CreateWorker() : SubjectSetting->Remapper->GetWorker();
1241     Если (NewRemapper.IsValid())
1244       Если (bRecreateRemapper)
1246         Записывает в SubjectSetting->Remapper->bDirty значение false
1248         Если (SubjectSetting->Remapper->IsValidRemapper())
1251           Объявляет — FLiveLinkStaticDataStruct RemappedStaticData;
1252           Вызывает RemappedStaticData.InitializeWith(StaticData)
1253           Вызывает NewRemapper->RemapStaticData(RemappedStaticData)
1255           Если (NewRemapper->IsRemapperCompatible(StaticData))
1259             Объявляет — FWriteScopeLock WriteLock(FrameSnapshotRWLock);
1260             Если (FrameSnapshot.StaticData.IsValid() && FrameSnapshot.FrameData.IsValid())
1262               Вызывает NewRemapper->RemapStaticData(FrameSnapshot.StaticData)
1263               Вызывает NewRemapper->RemapFrameData(FrameSnapshot.StaticData, FrameSnapshot.FrameData)
1268             Перебор — for (FLiveLinkFrameDataStruct& FrameDataStruct : FrameData)
1270               Вызывает NewRemapper->RemapFrameData(RemappedStaticData, FrameDataStruct)
1273             Записывает в OverrideStaticData значение MoveTemp(RemappedStaticData)
1275             Вызывает SetStaticDataAsRebroadcasted(false)
1277           Иначе
1279             Вызывает UE_LOGF(LogLiveLink, Warning, "Remapper is not compatible with this static data.")
1282         Иначе
1285           Вызывает ClearFrames()
1287           Вызывает OverrideStaticData.Reset()
1293     Записывает в SubjectRemapper значение MoveTemp(NewRemapper)
1297   Вызывает FrameInterpolationProcessor.Reset()
1298   Если (SubjectSetting->InterpolationProcessor)
1300     Записывает в FrameInterpolationProcessor значение SubjectSetting->InterpolationProcessor->FetchWorker()
1304   Вызывает FrameTranslators.Reset()
1305   Перебор — for (ULiveLinkFrameTranslator* Translator : SubjectSetting->Translators)
1307     Если (Translator)
1309       Объявляет — ULiveLinkFrameTranslator::FWorkerSharedPtr NewTranslator = Translator->FetchWorker();
1310       Если (NewTranslator.IsValid())
1312         Вызывает FrameTranslators.Add(NewTranslator)
```

<a id="sym-73606"></a>

## FLiveLinkSubject::GetMode

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1319 · function

```
ELiveLinkSourceMode FLiveLinkSubject::GetMode() const
```

Возвращает результат ModeOverride.Get с аргументами CachedSettings.SourceMode. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1319–1322

```
1321 Возвращает ModeOverride.Get(CachedSettings.SourceMode)
```

<a id="sym-73607"></a>

## FLiveLinkSubject::GetTimeSyncData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1324 · function

```
FLiveLinkSubjectTimeSyncData FLiveLinkSubject::GetTimeSyncData()
```

AST · строки 1324–1337

```
1326 Объявляет — FLiveLinkSubjectTimeSyncData SyncData;
1327 Записывает в SyncData.bIsValid значение FrameData.Num() > 0
1329 Если (SyncData.bIsValid)
1331   Записывает в SyncData.NewestSampleTime значение FrameData.Last().GetBaseData()->MetaData.SceneTime.Time
1332   Записывает в SyncData.OldestSampleTime значение FrameData[0].GetBaseData()->MetaData.SceneTime.Time
1333   Записывает в SyncData.SampleFrameRate значение FrameData[0].GetBaseData()->MetaData.SceneTime.Rate
1336 Возвращает SyncData
```

<a id="sym-73608"></a>

## FLiveLinkSubject::IsTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1339 · function

```
bool FLiveLinkSubject::IsTimeSynchronized() const
```

AST · строки 1339–1353

```
1341 Если (GetMode() == ELiveLinkSourceMode::Timecode)
1343   Объявляет — const FLiveLinkSubjectFrameData& Snapshot = GetFrameSnapshot();
1344   Если (Snapshot.StaticData.IsValid() && Snapshot.FrameData.IsValid() && Snapshot.FrameData.GetBaseData() && FApp::GetCurrentFrameTime().IsSet())
1346     Объявляет — const FQualifiedFrameTime CurrentQualifiedFrameTime = FApp::GetCurrentFrameTime().GetValue();
1347     Объявляет — const FFrameNumber FrameDataInEngineFrameNumber = Snapshot.FrameData.GetBaseData()->MetaData.SceneTime.ConvertTo(CurrentQualifiedFrameTime.Rate).GetFrame();
1348     Объявляет — const FFrameNumber CurrentEngineFrameNumber = CurrentQualifiedFrameTime.Time.GetFrame();
1349     Возвращает FrameDataInEngineFrameNumber == CurrentEngineFrameNumber
1352 Возвращает false
```

<a id="sym-73609"></a>

## FLiveLinkSubject::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1358 · function

```
FText FLiveLinkSubject::GetDisplayName() const
```

Возвращает результат FText::FromName с аргументами SubjectKey.SubjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1358–1361

```
1360 Возвращает FText::FromName(SubjectKey.SubjectName)
```

<a id="sym-73610"></a>

## FLiveLinkSubject::GetState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1363 · function

```
ETimedDataInputState FLiveLinkSubject::GetState() const
```

AST · строки 1363–1375

```
1365 Объявляет — using enum ELiveLinkSubjectState;
1366 Выбор ветви — switch (State)
1368   Ветка Connected
1368     Возвращает ETimedDataInputState::Connected
1369   Ветка Unresponsive
1369     Возвращает ETimedDataInputState::Unresponsive
1370   Ветка Disconnected
1370     Возвращает ETimedDataInputState::Disconnected
1371   Ветка default
1372     Вызывает ensureMsgf(false, TEXT("Unhandled ELiveLinkSubjectState::%d"), EnumToUnderlyingType(State))
1373     Возвращает ETimedDataInputState::Disconnected
```

<a id="sym-73611"></a>

## FLiveLinkSubject::GetOldestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1377 · function

```
FTimedDataChannelSampleTime FLiveLinkSubject::GetOldestDataTime() const
```

AST · строки 1377–1381

```
1379 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1380 Возвращает CachedTimeDataMonitorInfo.OldestDataTime
```

<a id="sym-73612"></a>

## FLiveLinkSubject::UpdateCachedOldestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1383 · function

```
void FLiveLinkSubject::UpdateCachedOldestDataTime()
```

AST · строки 1383–1403

```
1385 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1387 Записывает в CachedTimeDataMonitorInfo.OldestDataTime значение FTimedDataChannelSampleTime()
1389 Если (FrameData.Num() > 0)
1392   Объявляет — FFrameTime TimecodeClockOffsetTime;
1393   Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
1395     Записывает в TimecodeClockOffsetTime значение FrameData[0].GetBaseData()->MetaData.SceneTime.Rate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
1398   Объявляет — const double OffsettedOldestTime = FrameData[0].GetBaseData()->WorldTime.GetSourceTime() + CachedSettings.BufferSettings.EngineTimeClockOffset + CachedSettings.BufferSettings.SmoothEngineTimeOffset;
1399   Объявляет — const FQualifiedFrameTime OldestSceneTime = FQualifiedFrameTime(FrameData[0].GetBaseData()->MetaData.SceneTime.Time + TimecodeClockOffsetTime, FrameData[0].GetBaseData()->MetaData.SceneTime.Rate);
1401   Записывает в CachedTimeDataMonitorInfo.OldestDataTime значение FTimedDataChannelSampleTime(OffsettedOldestTime, OldestSceneTime)
```

<a id="sym-73613"></a>

## FLiveLinkSubject::GetNewestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1405 · function

```
FTimedDataChannelSampleTime FLiveLinkSubject::GetNewestDataTime() const
```

AST · строки 1405–1409

```
1407 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1408 Возвращает CachedTimeDataMonitorInfo.NewestDataTime
```

<a id="sym-73614"></a>

## FLiveLinkSubject::UpdateCachedNewestDataTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1411 · function

```
void FLiveLinkSubject::UpdateCachedNewestDataTime()
```

AST · строки 1411–1430

```
1413 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1415 Записывает в CachedTimeDataMonitorInfo.NewestDataTime значение FTimedDataChannelSampleTime()
1417 Если (FrameData.Num() > 0)
1420   Объявляет — FFrameTime TimecodeClockOffsetTime;
1421   Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
1423     Записывает в TimecodeClockOffsetTime значение FrameData.Last().GetBaseData()->MetaData.SceneTime.Rate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
1426   Объявляет — const double OffsettedNewestTime = FrameData.Last().GetBaseData()->WorldTime.GetSourceTime() + CachedSettings.BufferSettings.EngineTimeClockOffset + CachedSettings.BufferSettings.SmoothEngineTimeOffset;
1427   Объявляет — const FQualifiedFrameTime NewestSceneTime = FQualifiedFrameTime(FrameData.Last().GetBaseData()->MetaData.SceneTime.Time + TimecodeClockOffsetTime, FrameData.Last().GetBaseData()->MetaData.SceneTime.Rate);
1428   Записывает в CachedTimeDataMonitorInfo.NewestDataTime значение FTimedDataChannelSampleTime(OffsettedNewestTime, NewestSceneTime)
```

<a id="sym-73615"></a>

## FLiveLinkSubject::GetDataTimes

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1432 · function

```
TArray<FTimedDataChannelSampleTime> FLiveLinkSubject::GetDataTimes() const
```

AST · строки 1432–1436

```
1434 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1435 Возвращает CachedTimeDataMonitorInfo.DataTimes
```

<a id="sym-73616"></a>

## FLiveLinkSubject::UdpateCachedDataTimes

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1438 · function

```
void FLiveLinkSubject::UdpateCachedDataTimes()
```

AST · строки 1438–1461

```
1440 Объявляет — FScopeLock Lock(&CachedTimedDataMonitorInfoCS);
1442 Вызывает CachedTimeDataMonitorInfo.DataTimes.Reset()
1444 Если (FrameData.Num() > 0)
1447   Объявляет — FFrameTime TimecodeClockOffsetTime;
1448   Если (CachedSettings.BufferSettings.bUseTimecodeSmoothLatest)
1450     Записывает в TimecodeClockOffsetTime значение FrameData[0].GetBaseData()->MetaData.SceneTime.Rate.AsFrameTime(CachedSettings.BufferSettings.TimecodeClockOffset)
1453   Вызывает CachedTimeDataMonitorInfo.DataTimes.Reserve(FrameData.Num())
1454   Перебор — for (const FLiveLinkFrameDataStruct& Data : FrameData)
1456     Объявляет — const double OffsettedEngineTime = Data.GetBaseData()->WorldTime.GetSourceTime() + CachedSettings.BufferSettings.EngineTimeClockOffset + CachedSettings.BufferSettings.SmoothEngineTimeOffset;
1457     Объявляет — const FQualifiedFrameTime AdjustedSceneTime = FQualifiedFrameTime(Data.GetBaseData()->MetaData.SceneTime.Time + TimecodeClockOffsetTime, Data.GetBaseData()->MetaData.SceneTime.Rate);
1458     Вызывает CachedTimeDataMonitorInfo.DataTimes.Emplace(OffsettedEngineTime, AdjustedSceneTime)
```

<a id="sym-73617"></a>

## FLiveLinkSubject::GetNumberOfSamples

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1463 · function

```
int32 FLiveLinkSubject::GetNumberOfSamples() const
```

Возвращает результат FrameData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1463–1466

```
1465 Возвращает FrameData.Num()
```

<a id="sym-73618"></a>

## FLiveLinkSubject::IsBufferStatsEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1468 · function

```
bool FLiveLinkSubject::IsBufferStatsEnabled() const
```

AST · строки 1468–1471

```
1470 Возвращает bIsStatLoggingEnabled
```

<a id="sym-73619"></a>

## FLiveLinkSubject::SetBufferStatsEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1473 · function

```
void FLiveLinkSubject::SetBufferStatsEnabled(bool bEnable)
```

AST · строки 1473–1482

```
1475 Если (bEnable && !bIsStatLoggingEnabled)
1478   Вызывает ResetBufferStats()
1481 Записывает в bIsStatLoggingEnabled значение bEnable
```

<a id="sym-73620"></a>

## FLiveLinkSubject::GetBufferUnderflowStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1484 · function

```
int32 FLiveLinkSubject::GetBufferUnderflowStat() const
```

AST · строки 1484–1487

```
1486 Возвращает EvaluationStatistics.BufferUnderflow
```

<a id="sym-73621"></a>

## FLiveLinkSubject::GetBufferOverflowStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1489 · function

```
int32 FLiveLinkSubject::GetBufferOverflowStat() const
```

AST · строки 1489–1492

```
1491 Возвращает EvaluationStatistics.BufferOverflow
```

<a id="sym-73622"></a>

## FLiveLinkSubject::GetFrameDroppedStat

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1494 · function

```
int32 FLiveLinkSubject::GetFrameDroppedStat() const
```

AST · строки 1494–1497

```
1496 Возвращает EvaluationStatistics.FrameDrop
```

<a id="sym-73623"></a>

## FLiveLinkSubject::GetLastEvaluationData

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1499 · function

```
void FLiveLinkSubject::GetLastEvaluationData(FTimedDataInputEvaluationData & OutEvaluationData) const
```

AST · строки 1499–1503

```
1501 Объявляет — FScopeLock Lock(&StatisticCriticalSection);
1502 Записывает в OutEvaluationData значение EvaluationStatistics.LastEvaluationData
```

<a id="sym-73624"></a>

## FLiveLinkSubject::ResetBufferStats

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkSubject.cpp, строка 1505 · function

```
void FLiveLinkSubject::ResetBufferStats()
```

AST · строки 1505–1512

```
1507 Объявляет — FScopeLock Lock(&StatisticCriticalSection);
1508 Записывает в EvaluationStatistics.BufferUnderflow значение 0
1509 Записывает в EvaluationStatistics.BufferOverflow значение 0
1510 Записывает в EvaluationStatistics.FrameDrop значение 0
1511 Записывает в EvaluationStatistics.LastEvaluationData значение FTimedDataInputEvaluationData()
```

<a id="sym-73625"></a>

## ULiveLinkTimeSynchronizationSource::ULiveLinkTimeSynchronizationSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 10 · function

```
ULiveLinkTimeSynchronizationSource::ULiveLinkTimeSynchronizationSource()
```

AST · строки 10–23

```
12 Если (!HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
14   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
15   Вызывает ModularFeatures.OnModularFeatureRegistered().AddUObject(this, &ThisClass::OnModularFeatureRegistered)
16   Вызывает ModularFeatures.OnModularFeatureUnregistered().AddUObject(this, &ThisClass::OnModularFeatureUnregistered)
18   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
20     Записывает в LiveLinkClient значение &ModularFeatures.GetModularFeature<FLiveLinkClient>(ILiveLinkClient::ModularFeatureName)
```

<a id="sym-73626"></a>

## ULiveLinkTimeSynchronizationSource::GetNewestSampleTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 25 · function

```
FFrameTime ULiveLinkTimeSynchronizationSource::GetNewestSampleTime() const
```

AST · строки 25–29

```
27 Вызывает UpdateCachedState()
28 Возвращает CachedData.NewestSampleTime + FrameOffset
```

<a id="sym-73627"></a>

## ULiveLinkTimeSynchronizationSource::GetOldestSampleTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 31 · function

```
FFrameTime ULiveLinkTimeSynchronizationSource::GetOldestSampleTime() const
```

AST · строки 31–35

```
33 Вызывает UpdateCachedState()
34 Возвращает CachedData.OldestSampleTime + FrameOffset
```

<a id="sym-73628"></a>

## ULiveLinkTimeSynchronizationSource::GetFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 37 · function

```
FFrameRate ULiveLinkTimeSynchronizationSource::GetFrameRate() const
```

AST · строки 37–41

```
39 Вызывает UpdateCachedState()
40 Возвращает CachedData.SampleFrameRate
```

<a id="sym-73629"></a>

## ULiveLinkTimeSynchronizationSource::IsReady

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 43 · function

```
bool ULiveLinkTimeSynchronizationSource::IsReady() const
```

AST · строки 43–47

```
45 Вызывает UpdateCachedState()
46 Возвращает LiveLinkClient && CachedData.bIsValid && IsCurrentStateValid()
```

<a id="sym-73630"></a>

## ULiveLinkTimeSynchronizationSource::Open

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 49 · function

```
bool ULiveLinkTimeSynchronizationSource::Open(const FTimeSynchronizationOpenData & OpenData)
```

AST · строки 49–76

```
51 Записывает в State значение ESyncState::NotSynced
52 Записывает в SubjectKey значение FLiveLinkSubjectKey()
54 Если (LiveLinkClient == nullptr)
56   Возвращает false
59 Объявляет — TArray<FLiveLinkSubjectKey> AllSubjects = LiveLinkClient->GetSubjects(false, false);
60 Объявляет — FLiveLinkSubjectKey* SubjectKeyPtr = AllSubjects.FindByPredicate([this](const FLiveLinkSubjectKey& InSubjectKey) { return InSubjectKey.SubjectName == SubjectName; });
61 Если (SubjectKeyPtr == nullptr)
63   Вызывает FLiveLinkLog::Error(TEXT("The subject '%s' is not valid"), *SubjectName.ToString())
64   Возвращает false
67 Записывает в SubjectKey значение *SubjectKeyPtr
69 Объявляет — bool bResult = IsCurrentStateValid();
71 Если (bResult)
73   Записывает в State значение ESyncState::Opened
75 Возвращает bResult
```

<a id="sym-73631"></a>

## ULiveLinkTimeSynchronizationSource::Open::__anona896868a0102

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 60 · function

```
ULiveLinkTimeSynchronizationSource::Open::__anona896868a0102(const FLiveLinkSubjectKey& InSubjectKey)
```

Лямбда AST · строки 60–60

```
60 Захват лямбды — [this]
60 Возвращает InSubjectKey.SubjectName == SubjectName
```

<a id="sym-73632"></a>

## ULiveLinkTimeSynchronizationSource::Start

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 78 · function

```
void ULiveLinkTimeSynchronizationSource::Start(const FTimeSynchronizationStartData & StartData)
```

AST · строки 78–80

```
79 Пустое тело функции.
```

<a id="sym-73633"></a>

## ULiveLinkTimeSynchronizationSource::Close

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 82 · function

```
void ULiveLinkTimeSynchronizationSource::Close()
```

AST · строки 82–86

```
84 Записывает в State значение ESyncState::NotSynced
85 Записывает в SubjectKey значение FLiveLinkSubjectKey()
```

<a id="sym-73634"></a>

## ULiveLinkTimeSynchronizationSource::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 88 · function

```
FString ULiveLinkTimeSynchronizationSource::GetDisplayName() const
```

Возвращает результат SubjectName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает SubjectName.ToString()
```

<a id="sym-73635"></a>

## ULiveLinkTimeSynchronizationSource::IsCurrentStateValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 93 · function

```
bool ULiveLinkTimeSynchronizationSource::IsCurrentStateValid() const
```

AST · строки 93–131

```
95 Вызывает ensure(LiveLinkClient != nullptr)
96 Если (LiveLinkClient == nullptr)
98   Возвращает false
101 Если (!LiveLinkClient->IsSubjectEnabled(SubjectKey, false))
103   Объявляет — static const FName NAME_DisabledSubject = "ULiveLinkTimeSynchronizationSource_DisabledSubject";
104   Вызывает FLiveLinkLog::ErrorOnce(NAME_DisabledSubject, SubjectKey, TEXT("The subject '%s' is not enabled."), *SubjectName.ToString())
105   Возвращает false
108 Если (LiveLinkClient->IsVirtualSubject(SubjectKey))
110   Объявляет — static const FName NAME_VirtualSubject = "ULiveLinkTimeSynchronizationSource_VirtualSubject";
111   Вызывает FLiveLinkLog::ErrorOnce(NAME_VirtualSubject, SubjectKey, TEXT("The subject '%s' can't be a virtual subject."), *SubjectName.ToString())
112   Возвращает false
115 Объявляет — ULiveLinkSourceSettings* SourceSettings = LiveLinkClient->GetSourceSettings(SubjectKey.Source);
116 Если (SourceSettings == nullptr)
118   Объявляет — static const FName NAME_InvalidSettings = "ULiveLinkTimeSynchronizationSource_InvalidSettings";
119   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidSettings, SubjectKey, TEXT("The subject '%s' source does not have a source settings."), *SubjectName.ToString())
120   Возвращает false
123 Если (SourceSettings->Mode != ELiveLinkSourceMode::Timecode)
125   Объявляет — static const FName NAME_InvalidTimeMode = "ULiveLinkTimeSynchronizationSource_InvalidTimeMode";
126   Вызывает FLiveLinkLog::ErrorOnce(NAME_InvalidTimeMode, SubjectKey, TEXT("The subject '%s' source is not in Timecode mode."), *SubjectName.ToString())
127   Возвращает false
130 Возвращает true
```

<a id="sym-73636"></a>

## ULiveLinkTimeSynchronizationSource::OnModularFeatureRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 133 · function

```
void ULiveLinkTimeSynchronizationSource::OnModularFeatureRegistered(const FName & FeatureName,class IModularFeature * Feature)
```

AST · строки 133–139

```
135 Если (FeatureName == ILiveLinkClient::ModularFeatureName)
137   Записывает в LiveLinkClient значение static_cast<FLiveLinkClient*>(Feature)
```

<a id="sym-73637"></a>

## ULiveLinkTimeSynchronizationSource::OnModularFeatureUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 141 · function

```
void ULiveLinkTimeSynchronizationSource::OnModularFeatureUnregistered(const FName & FeatureName,class IModularFeature * Feature)
```

AST · строки 141–147

```
143 Если (FeatureName == ILiveLinkClient::ModularFeatureName && (LiveLinkClient != nullptr) && ensure(Feature == LiveLinkClient))
145   Записывает в LiveLinkClient значение nullptr
```

<a id="sym-73638"></a>

## ULiveLinkTimeSynchronizationSource::UpdateCachedState

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimeSynchronizationSource.cpp, строка 149 · function

```
void ULiveLinkTimeSynchronizationSource::UpdateCachedState() const
```

AST · строки 149–156

```
151 Если (LastUpdateFrame != GFrameCounter && LiveLinkClient != nullptr)
153   Записывает в LastUpdateFrame значение GFrameCounter
154   Записывает в CachedData значение LiveLinkClient->GetTimeSyncData(SubjectName)
```

<a id="sym-73639"></a>

## UE::LiveLink::Private::GetLiveLinkGenlock

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 17 · function

```
const ULiveLinkCustomTimeStep * UE::LiveLink::Private::GetLiveLinkGenlock()
```

AST · строки 17–25

```
19 Если (!GEngine)
21   Возвращает nullptr
24 Возвращает Cast<ULiveLinkCustomTimeStep>(GEngine->GetCustomTimeStep())
```

<a id="sym-73640"></a>

## ULiveLinkTimecodeProvider::ULiveLinkTimecodeProvider

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 29 · function

```
ULiveLinkTimecodeProvider::ULiveLinkTimecodeProvider()
```

AST · строки 29–36

```
30 Инициализирует — : Evaluation(ELiveLinkTimecodeProviderEvaluationType::Latest) , bOverrideFrameRate(false) , OverrideFrameRate(24, 1) , BufferSize(4) , LiveLinkClient(nullptr)
35 Пустое тело функции.
```

<a id="sym-73641"></a>

## ULiveLinkTimecodeProvider::GetQualifiedFrameTime

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 38 · function

```
FQualifiedFrameTime ULiveLinkTimecodeProvider::GetQualifiedFrameTime() const
```

AST · строки 38–102

```
40 Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
42 Если (SubjectFrameTimes.Num() > 0)
44   Если (Evaluation == ELiveLinkTimecodeProviderEvaluationType::Latest || SubjectFrameTimes.Num() == 1)
47     Объявляет — const bool bIsSequencer = bIsSequencerSourceAnyThread.load(std::memory_order_relaxed);
49     Если (Evaluation == ELiveLinkTimecodeProviderEvaluationType::Latest && !bIsSequencer)
51       Если (const ULiveLinkCustomTimeStep* LiveLinkCTS = UE::LiveLink::Private::GetLiveLinkGenlock())
53         Объявляет — const FQualifiedFrameTime GenlockTime = LiveLinkCTS->GetGenlockTriggerSceneTime();
54         Возвращает ConvertTo(GenlockTime)
59     Возвращает ConvertTo(SubjectFrameTimes.Last().SceneTime)
61   Иначе
64     Объявляет — const double Seconds = FPlatformTime::Seconds();
65     Объявляет — int32 FoundIndex = SubjectFrameTimes.Num() - 1;
66     Цикл — for (; FoundIndex >= 0; --FoundIndex)
68       Если (SubjectFrameTimes[FoundIndex].WorldTime <= Seconds)
70         Выходит из ближайшего цикла или switch — break;
74     Вызывает check(SubjectFrameTimes.Num() >= 2)
75     Объявляет — int32 IndexA = INDEX_NONE;
76     Объявляет — int32 IndexB = INDEX_NONE;
77     Если (FoundIndex < 0)
80       Записывает в IndexA значение 0
81       Записывает в IndexB значение 1
83     Иначе
83       Если (FoundIndex >= SubjectFrameTimes.Num()-1)
86         Записывает в IndexA значение SubjectFrameTimes.Num()-2
87         Записывает в IndexB значение SubjectFrameTimes.Num()-1
89       Иначе
91         Записывает в IndexA значение FoundIndex
92         Записывает в IndexB значение FoundIndex+1
95     Вызывает check(IndexA != INDEX_NONE && IndexB != INDEX_NONE)
97     Возвращает LerpBetweenFrames(Seconds, IndexA, IndexB)
101 Возвращает FQualifiedFrameTime(0, OverrideFrameRate)
```

<a id="sym-73642"></a>

## ULiveLinkTimecodeProvider::ClearFrameHistory

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 105 · function

```
void ULiveLinkTimecodeProvider::ClearFrameHistory()
```

AST · строки 105–109

```
107 Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
108 Вызывает SubjectFrameTimes.Reset()
```

<a id="sym-73643"></a>

## ULiveLinkTimecodeProvider::ConvertTo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 111 · function

```
FQualifiedFrameTime ULiveLinkTimecodeProvider::ConvertTo(FQualifiedFrameTime Value) const
```

AST · строки 111–118

```
113 Если (bOverrideFrameRate)
115   Возвращает FQualifiedFrameTime(Value.ConvertTo(OverrideFrameRate), OverrideFrameRate)
117 Возвращает Value
```

<a id="sym-73644"></a>

## ULiveLinkTimecodeProvider::LerpBetweenFrames

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 121 · function

```
FQualifiedFrameTime ULiveLinkTimecodeProvider::LerpBetweenFrames(double Seconds,int32 IndexA,int32 IndexB) const
```

AST · строки 121–138

```
123 Объявляет — const double TimeA = SubjectFrameTimes[IndexA].WorldTime;
124 Объявляет — const double TimeB = SubjectFrameTimes[IndexB].WorldTime;
125 Объявляет — const double Alpha = (Seconds - TimeA) / (TimeB - TimeA);
127 Если (Evaluation == ELiveLinkTimecodeProviderEvaluationType::Lerp && !FMath::IsNearlyEqual(Alpha, 1.0) && !FMath::IsNearlyZero(Alpha))
129   Объявляет — const FFrameRate Rate = SubjectFrameTimes[IndexA].SceneTime.Rate;
130   Объявляет — const double SceneTimeA = SubjectFrameTimes[IndexA].SceneTime.Time.AsDecimal();
131   Объявляет — const double SceneTimeB = SubjectFrameTimes[IndexB].SceneTime.ConvertTo(Rate).AsDecimal();
132   Объявляет — const double SceneTimeLerp = FMath::Lerp(SceneTimeA, SceneTimeB, Alpha);
133   Возвращает ConvertTo(FQualifiedFrameTime(FFrameTime::FromDecimal(SceneTimeLerp), Rate))
136 Объявляет — const int32 ReturnedIndex = (Alpha < 0.5) ? IndexA : IndexB;
137 Возвращает ConvertTo(SubjectFrameTimes[ReturnedIndex].SceneTime)
```

<a id="sym-73645"></a>

## ULiveLinkTimecodeProvider::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 141 · function

```
bool ULiveLinkTimecodeProvider::Initialize(class UEngine * InEngine)
```

AST · строки 141–155

```
143 Записывает в State значение ETimecodeProviderSynchronizationState::Synchronizing
145 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
146 Вызывает ModularFeatures.OnModularFeatureRegistered().AddUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkClientRegistered)
147 Вызывает ModularFeatures.OnModularFeatureUnregistered().AddUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkClientUnregistered)
149 Вызывает InitClient()
151 Вызывает UnregisterSubject()
152 Вызывает RegisterSubject()
154 Возвращает true
```

<a id="sym-73646"></a>

## ULiveLinkTimecodeProvider::Shutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 158 · function

```
void ULiveLinkTimecodeProvider::Shutdown(class UEngine * InEngine)
```

AST · строки 158–162

```
160 Вызывает UninitClient()
161 Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-73647"></a>

## ULiveLinkTimecodeProvider::BeginDestroy

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 165 · function

```
void ULiveLinkTimecodeProvider::BeginDestroy()
```

AST · строки 165–169

```
167 Вызывает UninitClient()
168 Вызывает Super::BeginDestroy()
```

<a id="sym-73648"></a>

## ULiveLinkTimecodeProvider::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 173 · function

```
void ULiveLinkTimecodeProvider::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 173–191

```
175 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
177 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkTimecodeProvider, SubjectKey))
180   Если (RegisterForFrameDataReceivedHandle.IsValid() && RegisteredSubjectKey.SubjectName != SubjectKey.SubjectName)
182     Вызывает UnregisterSubject()
183     Вызывает RegisterSubject()
186   Иначе
186     Если (LiveLinkClient && LiveLinkClient->IsSubjectValid(SubjectKey.SubjectName))
188       Вызывает OnLiveLinkSubjectAdded(SubjectKey)
```

<a id="sym-73649"></a>

## ULiveLinkTimecodeProvider::InitClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 194 · function

```
void ULiveLinkTimecodeProvider::InitClient()
```

AST · строки 194–211

```
196 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
198 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
200   Записывает в LiveLinkClient значение &IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName)
202   Вызывает LiveLinkClient->OnLiveLinkSubjectAdded().AddUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkSubjectAdded)
203   Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().AddUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkSubjectRemoved)
206   Если (LiveLinkClient->IsSubjectValid(SubjectKey.SubjectName))
208     Вызывает OnLiveLinkSubjectAdded(SubjectKey)
```

<a id="sym-73650"></a>

## ULiveLinkTimecodeProvider::UninitClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 214 · function

```
void ULiveLinkTimecodeProvider::UninitClient()
```

AST · строки 214–225

```
216 Если (LiveLinkClient)
218   Вызывает UnregisterSubject()
220   Вызывает LiveLinkClient->OnLiveLinkSubjectAdded().RemoveAll(this)
221   Вызывает LiveLinkClient->OnLiveLinkSubjectRemoved().RemoveAll(this)
222   Записывает в LiveLinkClient значение nullptr
223   Записывает в State значение ETimecodeProviderSynchronizationState::Closed
```

<a id="sym-73651"></a>

## ULiveLinkTimecodeProvider::RegisterSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 228 · function

```
void ULiveLinkTimecodeProvider::RegisterSubject()
```

AST · строки 228–255

```
230 Если (!LiveLinkClient)
232   Завершает вызов без значения
236 Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
237 Вызывает SubjectFrameTimes.Reset()
240 Записывает в RegisteredSubjectKey значение SubjectKey
243 Объявляет — FText SourceType = LiveLinkClient->GetSourceType(SubjectKey.Source);
244 Объявляет — FString SourceTypeStr = SourceType.ToString();
245 Объявляет — bool bIsSequencer = SourceTypeStr.Contains(UE::LiveLink::SourceTypes::SequencerSourcePrefix, ESearchCase::IgnoreCase);
246 Вызывает bIsSequencerSourceAnyThread.store(bIsSequencer, std::memory_order_relaxed)
248 Объявляет — FDelegateHandle Tmp;
249 Вызывает LiveLinkClient->RegisterForFrameDataReceived( RegisteredSubjectKey , FOnLiveLinkSubjectStaticDataReceived::FDelegate() , FOnLiveLinkSubjectFrameDataReceived::FDelegate::CreateUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread) , Tmp , RegisterForFrameDataReceivedHandle)
```

<a id="sym-73652"></a>

## ULiveLinkTimecodeProvider::UnregisterSubject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 258 · function

```
void ULiveLinkTimecodeProvider::UnregisterSubject()
```

AST · строки 258–285

```
260 Если (!LiveLinkClient)
262   Завершает вызов без значения
265 Если (RegisterForFrameDataReceivedHandle.IsValid())
267   Вызывает LiveLinkClient->UnregisterForFrameDataReceived(RegisteredSubjectKey, FDelegateHandle(), RegisterForFrameDataReceivedHandle)
268   Вызывает RegisterForFrameDataReceivedHandle.Reset()
272 Если (ExternalSubjectFrameDataReceivedHandle.IsValid() && OriginalExternalSubjectKey.Source.IsValid())
274   Вызывает LiveLinkClient->UnregisterForFrameDataReceived(OriginalExternalSubjectKey, FDelegateHandle(), ExternalSubjectFrameDataReceivedHandle)
275   Вызывает ExternalSubjectFrameDataReceivedHandle.Reset()
278 Вызывает bIsSequencerSourceAnyThread.store(false, std::memory_order_relaxed)
279 Записывает в RegisteredSubjectKey значение FLiveLinkSubjectKey()
282 Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
283 Вызывает SubjectFrameTimes.Reset()
```

<a id="sym-73653"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkClientRegistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 288 · function

```
void ULiveLinkTimecodeProvider::OnLiveLinkClientRegistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 288–294

```
290 Если (Type == ILiveLinkClient::ModularFeatureName && !LiveLinkClient)
292   Вызывает InitClient()
```

<a id="sym-73654"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkClientUnregistered

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 297 · function

```
void ULiveLinkTimecodeProvider::OnLiveLinkClientUnregistered(const FName & Type,class IModularFeature * ModularFeature)
```

AST · строки 297–304

```
299 Если (Type == ILiveLinkClient::ModularFeatureName && ModularFeature == LiveLinkClient)
301   Вызывает UninitClient()
302   Вызывает InitClient()
```

<a id="sym-73655"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 307 · function

```
void ULiveLinkTimecodeProvider::OnLiveLinkSubjectAdded(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 307–371

```
309 Если (!LiveLinkClient || InSubjectKey.SubjectName != SubjectKey.SubjectName)
311   Завершает вызов без значения
315 Если (RegisteredSubjectKey.SubjectName == InSubjectKey.SubjectName && RegisteredSubjectKey.Source.IsValid())
317   Вызывает UnregisterSubject()
321 Объявляет — FText SourceType = LiveLinkClient->GetSourceType(InSubjectKey.Source);
322 Объявляет — FString SourceTypeStr = SourceType.ToString();
323 Объявляет — bool bIsSequencer = SourceTypeStr.Contains(UE::LiveLink::SourceTypes::SequencerSourcePrefix, ESearchCase::IgnoreCase);
325 Если (bIsSequencer)
328   Если (!OriginalExternalSubjectKey.Source.IsValid())
330     Записывает в OriginalExternalSubjectKey значение SubjectKey
335   Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
336   Вызывает SubjectFrameTimes.Reset()
339   Записывает в RegisteredSubjectKey значение InSubjectKey
340   Вызывает bIsSequencerSourceAnyThread.store(true, std::memory_order_relaxed)
342   Объявляет — FDelegateHandle Tmp;
343   Вызывает LiveLinkClient->RegisterForFrameDataReceived( RegisteredSubjectKey, FOnLiveLinkSubjectStaticDataReceived::FDelegate(), FOnLiveLinkSubjectFrameDataReceived::FDelegate::CreateUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread), Tmp, RegisterForFrameDataReceivedHandle)
351   Если (OriginalExternalSubjectKey.Source.IsValid() && LiveLinkClient->GetSubjectSettings(OriginalExternalSubjectKey))
353     Объявляет — FDelegateHandle TmpExternal;
354     Вызывает LiveLinkClient->RegisterForFrameDataReceived( OriginalExternalSubjectKey, FOnLiveLinkSubjectStaticDataReceived::FDelegate(), FOnLiveLinkSubjectFrameDataReceived::FDelegate::CreateUObject(this, &ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread), TmpExternal, ExternalSubjectFrameDataReceivedHandle)
361     Вызывает UE_LOGF(LogLiveLink, Log, "LiveLinkTimecodeProvider: Registered to both sequencer and external subject for timecode")
364 Иначе
367   Записывает в OriginalExternalSubjectKey значение InSubjectKey
368   Записывает в SubjectKey значение InSubjectKey
369   Вызывает RegisterSubject()
```

<a id="sym-73656"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 374 · function

```
void ULiveLinkTimecodeProvider::OnLiveLinkSubjectRemoved(FLiveLinkSubjectKey InSubjectKey)
```

AST · строки 374–398

```
376 Если (InSubjectKey.SubjectName == RegisteredSubjectKey.SubjectName)
378   Объявляет — const bool bWasSequencerSource = bIsSequencerSourceAnyThread.load(std::memory_order_relaxed);
379   Вызывает UnregisterSubject()
382   Если (bWasSequencerSource && LiveLinkClient && OriginalExternalSubjectKey.Source.IsValid() && LiveLinkClient->GetSubjectSettings(OriginalExternalSubjectKey))
385     Записывает в SubjectKey значение OriginalExternalSubjectKey
386     Вызывает RegisterSubject()
388     Если (State == ETimecodeProviderSynchronizationState::Error)
390       Записывает в State значение ETimecodeProviderSynchronizationState::Synchronizing
393   Иначе
395     Записывает в State значение ETimecodeProviderSynchronizationState::Error
```

<a id="sym-73657"></a>

## ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimecodeProvider.cpp, строка 401 · function

```
void ULiveLinkTimecodeProvider::OnLiveLinkFrameDataReceived_AnyThread(const FLiveLinkFrameDataStruct & InFrameData)
```

AST · строки 401–432

```
403 Объявляет — const FLiveLinkTime NewLiveLinkTime = InFrameData.GetBaseData()->GetLiveLinkTime();
405 Объявляет — FScopeLock ScopeLock(&SubjectFrameLock);
407 Если (LiveLinkClient)
410   Объявляет — int32 InsertIndex = SubjectFrameTimes.Num() == 0 ? 0 : INDEX_NONE;
411   Цикл — for (int32 Index = SubjectFrameTimes.Num() - 1; Index >= 0; --Index)
413     Если (SubjectFrameTimes[Index].WorldTime < NewLiveLinkTime.WorldTime)
415       Записывает в InsertIndex значение Index + 1
416       Выходит из ближайшего цикла или switch — break;
421   Если (InsertIndex != INDEX_NONE)
423     Вызывает SubjectFrameTimes.Insert(NewLiveLinkTime, InsertIndex)
425     Если (SubjectFrameTimes.Num() > BufferSize)
427       Записывает в State значение ETimecodeProviderSynchronizationState::Synchronized
428       Вызывает SubjectFrameTimes.RemoveAt(0)
```

<a id="sym-73658"></a>

## LiveLinkTimedDataInput::ToTimedDataInputEvaluationType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 49 · function

```
ETimedDataInputEvaluationType LiveLinkTimedDataInput::ToTimedDataInputEvaluationType(ELiveLinkSourceMode SourceMode)
```

AST · строки 49–61

```
51 Выбор ветви — switch (SourceMode)
53   Ветка ELiveLinkSourceMode::EngineTime
54     Возвращает ETimedDataInputEvaluationType::PlatformTime
55   Ветка ELiveLinkSourceMode::Timecode
56     Возвращает ETimedDataInputEvaluationType::Timecode
57   Ветка ELiveLinkSourceMode::Latest
58   Ветка default
59     Возвращает ETimedDataInputEvaluationType::None
```

<a id="sym-73659"></a>

## LiveLinkTimedDataInput::ToLiveLinkSourceMode

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 63 · function

```
ELiveLinkSourceMode LiveLinkTimedDataInput::ToLiveLinkSourceMode(ETimedDataInputEvaluationType EvaluationType)
```

AST · строки 63–75

```
65 Выбор ветви — switch (EvaluationType)
67   Ветка ETimedDataInputEvaluationType::PlatformTime
68     Возвращает ELiveLinkSourceMode::EngineTime
69   Ветка ETimedDataInputEvaluationType::Timecode
70     Возвращает ELiveLinkSourceMode::Timecode
71   Ветка ETimedDataInputEvaluationType::None
72   Ветка default
73     Возвращает ELiveLinkSourceMode::Latest
```

<a id="sym-73660"></a>

## FLiveLinkTimedDataInput::FLiveLinkTimedDataInput

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 79 · function

```
FLiveLinkTimedDataInput::FLiveLinkTimedDataInput(FLiveLinkClient * InClient,FGuid InSource)
```

AST · строки 79–89

```
80 Инициализирует — : LiveLinkClient(InClient) , Source(InSource)
83 Вызывает ITimeManagementModule::Get().GetTimedDataInputCollection().Add(this)
85 Вызывает EngineClockOffset.SetCorrectionStep(GetDefault<ULiveLinkSettings>()->ClockOffsetCorrectionStep)
86 Вызывает TimecodeClockOffset.SetCorrectionStep(GetDefault<ULiveLinkSettings>()->ClockOffsetCorrectionStep)
88 Вызывает FrameTimes.Reserve(FrameTimeBufferSize)
```

<a id="sym-73661"></a>

## FLiveLinkTimedDataInput::~FLiveLinkTimedDataInput

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 91 · function

```
FLiveLinkTimedDataInput::~FLiveLinkTimedDataInput()
```

AST · строки 91–98

```
93 Объявляет — ITimeManagementModule* TimeManagementModule = FModuleManager::GetModulePtr<ITimeManagementModule>("TimeManagement");
94 Если (TimeManagementModule)
96   Вызывает TimeManagementModule->GetTimedDataInputCollection().Remove(this)
```

<a id="sym-73662"></a>

## FLiveLinkTimedDataInput::GetDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 100 · function

```
FText FLiveLinkTimedDataInput::GetDisplayName() const
```

Возвращает результат LiveLinkClient->GetSourceType с аргументами Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает LiveLinkClient->GetSourceType(Source)
```

<a id="sym-73663"></a>

## FLiveLinkTimedDataInput::GetChannels

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 105 · function

```
TArray<ITimedDataInputChannel * > FLiveLinkTimedDataInput::GetChannels() const
```

AST · строки 105–108

```
107 Возвращает Channels
```

<a id="sym-73664"></a>

## FLiveLinkTimedDataInput::GetEvaluationType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 110 · function

```
ETimedDataInputEvaluationType FLiveLinkTimedDataInput::GetEvaluationType() const
```

AST · строки 110–117

```
112 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
114   Возвращает LiveLinkTimedDataInput::ToTimedDataInputEvaluationType(Settings->Mode)
116 Возвращает ETimedDataInputEvaluationType::None
```

<a id="sym-73665"></a>

## FLiveLinkTimedDataInput::SetEvaluationType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 119 · function

```
void FLiveLinkTimedDataInput::SetEvaluationType(ETimedDataInputEvaluationType NewSourceMode)
```

AST · строки 119–129

```
121 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
123   Объявляет — ELiveLinkSourceMode SourceMode = LiveLinkTimedDataInput::ToLiveLinkSourceMode(NewSourceMode);
124   Если (Settings->Mode != SourceMode)
126     Записывает в Settings->Mode значение SourceMode
```

<a id="sym-73666"></a>

## FLiveLinkTimedDataInput::GetEvaluationOffsetInSeconds

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 131 · function

```
double FLiveLinkTimedDataInput::GetEvaluationOffsetInSeconds() const
```

AST · строки 131–147

```
133 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
135   Выбор ветви — switch (Settings->Mode)
137     Ветка ELiveLinkSourceMode::EngineTime
138       Возвращает Settings->BufferSettings.EngineTimeOffset
139     Ветка ELiveLinkSourceMode::Timecode
140       Возвращает ITimedDataInput::ConvertFrameOffsetInSecondOffset(Settings->BufferSettings.TimecodeFrameOffset, Settings->BufferSettings.DetectedFrameRate)
141     Ветка ELiveLinkSourceMode::Latest
142     Ветка default
143       Возвращает Settings->BufferSettings.LatestOffset
146 Возвращает 0.f
```

<a id="sym-73667"></a>

## FLiveLinkTimedDataInput::SetEvaluationOffsetInSeconds

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 149 · function

```
void FLiveLinkTimedDataInput::SetEvaluationOffsetInSeconds(double OffsetInSeconds)
```

AST · строки 149–167

```
151 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
153   Выбор ветви — switch (Settings->Mode)
155     Ветка ELiveLinkSourceMode::Latest
156       Записывает в Settings->BufferSettings.LatestOffset значение (float)OffsetInSeconds
157       Выходит из ближайшего цикла или switch — break;
158     Ветка ELiveLinkSourceMode::EngineTime
159       Записывает в Settings->BufferSettings.EngineTimeOffset значение (float)OffsetInSeconds
160       Выходит из ближайшего цикла или switch — break;
161     Ветка ELiveLinkSourceMode::Timecode
162       Объявляет — float OffsetInFrame = (float)ITimedDataInput::ConvertSecondOffsetInFrameOffset(OffsetInSeconds, Settings->BufferSettings.DetectedFrameRate);
163       Записывает в Settings->BufferSettings.TimecodeFrameOffset значение OffsetInFrame
164       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-73668"></a>

## FLiveLinkTimedDataInput::GetFrameRate

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 169 · function

```
FFrameRate FLiveLinkTimedDataInput::GetFrameRate() const
```

AST · строки 169–179

```
171 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
173   Если (Settings->Mode == ELiveLinkSourceMode::Timecode)
175     Возвращает Settings->BufferSettings.DetectedFrameRate
178 Возвращает ITimedDataInput::UnknownFrameRate
```

<a id="sym-73669"></a>

## FLiveLinkTimedDataInput::GetDataBufferSize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 181 · function

```
int32 FLiveLinkTimedDataInput::GetDataBufferSize() const
```

AST · строки 181–188

```
183 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
185   Возвращает Settings->BufferSettings.MaxNumberOfFrameToBuffered
187 Возвращает 0
```

<a id="sym-73670"></a>

## FLiveLinkTimedDataInput::SetDataBufferSize

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 190 · function

```
void FLiveLinkTimedDataInput::SetDataBufferSize(int32 BufferSize)
```

AST · строки 190–197

```
192 Объявляет — const int32 NewSize = FMath::Clamp(BufferSize, LiveLinkTimedDataInput::CVarLiveLinkMinBufferSize.GetValueOnAnyThread(), LiveLinkTimedDataInput::CVarLiveLinkMaxBufferSize.GetValueOnAnyThread());
193 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
195   Записывает в Settings->BufferSettings.MaxNumberOfFrameToBuffered значение NewSize
```

<a id="sym-73671"></a>

## FLiveLinkTimedDataInput::GetSettingsObject

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 199 · function

```
UObject * FLiveLinkTimedDataInput::GetSettingsObject() const
```

Возвращает результат LiveLinkClient->GetSourceSettings с аргументами Source. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает LiveLinkClient->GetSourceSettings(Source)
```

<a id="sym-73672"></a>

## FLiveLinkTimedDataInput::GetDisplayIcon

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 205 · function

```
const FSlateBrush * FLiveLinkTimedDataInput::GetDisplayIcon() const
```

AST · строки 205–208

```
207 Возвращает ILiveLinkModule::Get().GetStyle()->GetBrush("LiveLinkIcon")
```

<a id="sym-73673"></a>

## FLiveLinkTimedDataInput::ProcessNewFrameTimingInfo

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 211 · function

```
void FLiveLinkTimedDataInput::ProcessNewFrameTimingInfo(FLiveLinkBaseFrameData & NewFrameData)
```

AST · строки 211–248

```
213 Объявляет — const bool bUpdateContinuousClockOffset = LiveLinkTimedDataInput::CVarLiveLinkUpdateContinuousClockOffset.GetValueOnAnyThread();
217 Если (!FMath::IsNearlyEqual(NewFrameData.WorldTime.GetSourceTime(), LastWorldSourceTime))
219   Записывает в LastWorldSourceTime значение NewFrameData.WorldTime.GetSourceTime()
221   Если (bUpdateContinuousClockOffset)
223     Вызывает EngineClockOffset.UpdateEstimation(NewFrameData.WorldTime.GetSourceTime(), NewFrameData.ArrivalTime.WorldTime)
226   Вызывает UpdateSmoothEngineTimeOffset(NewFrameData)
229 Объявляет — const double NewFrameSceneTime = NewFrameData.MetaData.SceneTime.AsSeconds();
230 Если (!FMath::IsNearlyEqual(NewFrameSceneTime, LastSceneTime))
232   Записывает в LastSceneTime значение NewFrameSceneTime
234   Если (bUpdateContinuousClockOffset)
236     Вызывает TimecodeClockOffset.UpdateEstimation(NewFrameSceneTime, NewFrameData.ArrivalTime.SceneTime.AsSeconds())
240 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
242   Записывает в Settings->BufferSettings.EngineTimeClockOffset значение EngineClockOffset.GetEstimatedOffset()
243   Записывает в Settings->BufferSettings.TimecodeClockOffset значение TimecodeClockOffset.GetEstimatedOffset()
247 Вызывает NewFrameData.WorldTime.SetClockOffset(EngineClockOffset.GetEstimatedOffset())
```

<a id="sym-73674"></a>

## FLiveLinkTimedDataInput::UpdateSmoothEngineTimeOffset

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkTimedDataInput.cpp, строка 250 · function

```
void FLiveLinkTimedDataInput::UpdateSmoothEngineTimeOffset(const FLiveLinkBaseFrameData & NewFrameData)
```

AST · строки 250–327

```
253 Если (FrameTimes.Num() >= FrameTimeBufferSize)
255   Объявляет — constexpr int32 Count = 1;
256   Вызывает FrameTimes.RemoveAt(0, Count, EAllowShrinking::No)
260 Вызывает FrameTimes.Add(NewFrameData.WorldTime.GetSourceTime())
262 Если (ULiveLinkSourceSettings* Settings = LiveLinkClient->GetSourceSettings(Source))
265   Объявляет — const float NumFramesForSmoothOffset = LiveLinkTimedDataInput::CVarLiveLinkNumFramesForSmoothOffset.GetValueOnAnyThread();
267   Если (NumFramesForSmoothOffset <= 0)
269     Записывает в Settings->BufferSettings.SmoothEngineTimeOffset значение 0.0
270     Завершает вызов без значения
274   Объявляет — const int32 NumFramesInBuffer = FrameTimes.Num();
275   Если (NumFramesInBuffer > 1)
278     Объявляет — const double LatestFrameInterval = FrameTimes[NumFramesInBuffer - 1] - FrameTimes[NumFramesInBuffer - 2];
281     Если (LatestFrameInterval > VeryLargeFrameIntervalThreshold)
283       Вызывает FrameTimes.RemoveAt(0, NumFramesInBuffer - 1, EAllowShrinking::No)
284       Записывает в Settings->BufferSettings.SmoothEngineTimeOffset значение 0.0
285       Записывает в NumFramesToConsiderForAverage значение 1
286       Завершает вызов без значения
290     Объявляет — const double PreviousAverageFrameInterval = Settings->BufferSettings.SmoothEngineTimeOffset / NumFramesForSmoothOffset;
293     Если (FMath::Abs(LatestFrameInterval - PreviousAverageFrameInterval) > FrameIntervalThreshold)
295       Операция — ++FrameIntervalChangeCount
297       Если (FrameIntervalChangeCount >= FrameIntervalSnapCount)
300         Записывает в NumFramesToConsiderForAverage значение FrameIntervalSnapCount - 1
301         Записывает в FrameIntervalChangeCount значение 0
304     Иначе
306       Записывает в FrameIntervalChangeCount значение 0
310     Если (NumFramesToConsiderForAverage < NumFramesInBuffer)
312       Операция — ++NumFramesToConsiderForAverage
314     Иначе
316       Записывает в NumFramesToConsiderForAverage значение NumFramesInBuffer
319     Вызывает check(NumFramesToConsiderForAverage > 1)
321     Объявляет — const int32 OldestFrameToConsider = NumFramesInBuffer - NumFramesToConsiderForAverage;
322     Объявляет — const double AverageFrameInterval = (FrameTimes[NumFramesInBuffer - 1] - FrameTimes[OldestFrameToConsider]) / (NumFramesToConsiderForAverage - 1);
324     Записывает в Settings->BufferSettings.SmoothEngineTimeOffset значение AverageFrameInterval * NumFramesForSmoothOffset
```

<a id="sym-73675"></a>

## FLiveLinkVirtualSubjectSource::CanBeDisplayedInUI

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 12 · function

```
bool FLiveLinkVirtualSubjectSource::CanBeDisplayedInUI() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 12–15

```
14 Возвращает true
```

<a id="sym-73676"></a>

## FLiveLinkVirtualSubjectSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 17 · function

```
void FLiveLinkVirtualSubjectSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

AST · строки 17–20

```
18 Пустое тело функции.
```

<a id="sym-73677"></a>

## FLiveLinkVirtualSubjectSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 22 · function

```
void FLiveLinkVirtualSubjectSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

AST · строки 22–28

```
24 Объявляет — ULiveLinkVirtualSubjectSourceSettings* VirtualSettings = Cast<ULiveLinkVirtualSubjectSourceSettings>(Settings);
25 Вызывает check(VirtualSettings)
27 Записывает в SourceName значение VirtualSettings->SourceName
```

<a id="sym-73678"></a>

## FLiveLinkVirtualSubjectSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 30 · function

```
bool FLiveLinkVirtualSubjectSource::IsSourceStillValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-73679"></a>

## FLiveLinkVirtualSubjectSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 35 · function

```
bool FLiveLinkVirtualSubjectSource::RequestSourceShutdown()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-73680"></a>

## FLiveLinkVirtualSubjectSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 40 · function

```
FText FLiveLinkVirtualSubjectSource::GetSourceType() const
```

Возвращает результат FText::FromName с аргументами SourceName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает FText::FromName(SourceName)
```

<a id="sym-73681"></a>

## FLiveLinkVirtualSubjectSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 45 · function

```
FText FLiveLinkVirtualSubjectSource::GetSourceMachineName() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает FText()
```

<a id="sym-73682"></a>

## FLiveLinkVirtualSubjectSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.cpp, строка 50 · function

```
FText FLiveLinkVirtualSubjectSource::GetSourceStatus() const
```

Возвращает результат LOCTEXT с аргументами "VirtualSubjectSourceStatus", "Active". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("VirtualSubjectSourceStatus", "Active")
```

<a id="sym-73683"></a>

## FLiveLinkVirtualSubjectSource::FLiveLinkVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 19 · prototype

```
FLiveLinkVirtualSubjectSource::FLiveLinkVirtualSubjectSource()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73684"></a>

## FLiveLinkVirtualSubjectSource::~FLiveLinkVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 20 · prototype

```
FLiveLinkVirtualSubjectSource::~FLiveLinkVirtualSubjectSource()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73685"></a>

## FLiveLinkVirtualSubjectSource::CanBeDisplayedInUI

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 23 · prototype

```
bool FLiveLinkVirtualSubjectSource::CanBeDisplayedInUI() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73675)

Комментарий исходника

```
~ Begin ILiveLinkSource interface
```

<a id="sym-73686"></a>

## FLiveLinkVirtualSubjectSource::ReceiveClient

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 24 · prototype

```
void FLiveLinkVirtualSubjectSource::ReceiveClient(ILiveLinkClient * InClient,FGuid InSourceGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73676)

<a id="sym-73687"></a>

## FLiveLinkVirtualSubjectSource::InitializeSettings

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 25 · prototype

```
void FLiveLinkVirtualSubjectSource::InitializeSettings(ULiveLinkSourceSettings * Settings)
```

[Разбор связанной реализации](symbols-0074.md#sym-73677)

<a id="sym-73688"></a>

## FLiveLinkVirtualSubjectSource::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 26 · prototype

```
bool FLiveLinkVirtualSubjectSource::IsSourceStillValid() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73678)

<a id="sym-73689"></a>

## FLiveLinkVirtualSubjectSource::RequestSourceShutdown

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 27 · prototype

```
bool FLiveLinkVirtualSubjectSource::RequestSourceShutdown()
```

[Разбор связанной реализации](symbols-0074.md#sym-73679)

<a id="sym-73690"></a>

## FLiveLinkVirtualSubjectSource::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 29 · prototype

```
FText FLiveLinkVirtualSubjectSource::GetSourceType() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73680)

<a id="sym-73691"></a>

## FLiveLinkVirtualSubjectSource::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 30 · prototype

```
FText FLiveLinkVirtualSubjectSource::GetSourceMachineName() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73681)

<a id="sym-73692"></a>

## FLiveLinkVirtualSubjectSource::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSource.h, строка 31 · prototype

```
FText FLiveLinkVirtualSubjectSource::GetSourceStatus() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73682)

<a id="sym-73693"></a>

## FLiveLinkVirtualSubjectBoneAttachment::IsValid

Plugins/Animation/LiveLink/Source/LiveLink/Private/LiveLinkVirtualSubjectBoneAttachment.cpp, строка 9 · function

```
bool FLiveLinkVirtualSubjectBoneAttachment::IsValid(const TArray<FLiveLinkSubjectName> & ActiveSubjects) const
```

AST · строки 9–30

```
11 Если (ParentSubject.IsNone() || ChildSubject.IsNone())
13   Записывает в LastError значение LOCTEXT("InvalidSubjectError", "One or more subject name is not specified.")
15 Иначе
15   Если (ParentBone.IsNone() || ChildBone.IsNone())
17     Записывает в LastError значение LOCTEXT("InvalidBoneError", "One or more bone name is not specified.")
19   Иначе
19     Если (!ActiveSubjects.Contains(ParentSubject) || !ActiveSubjects.Contains(ChildSubject))
21       Записывает в LastError значение LOCTEXT("DisabledSubject", "One or more subject is not enabled.")
23     Иначе
25       Записывает в LastError значение FText::GetEmpty()
26       Возвращает true
29 Возвращает false
```

<a id="sym-73694"></a>

## LiveLinkAxisSwitchPreProcessor::LiveLinkAxisToVectorMember

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 18 · function

```
float LiveLinkAxisSwitchPreProcessor::LiveLinkAxisToVectorMember(ELiveLinkAxis InAxis,const FVector & Origin)
```

AST · строки 18–22

```
20 Объявляет — const uint8 Value = static_cast<uint8>(InAxis) % 3;
21 Возвращает Origin[Value]
```

<a id="sym-73695"></a>

## LiveLinkAxisSwitchPreProcessor::AxisSign

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 24 · function

```
float LiveLinkAxisSwitchPreProcessor::AxisSign(ELiveLinkAxis InAxis)
```

AST · строки 24–27

```
26 Возвращает static_cast<uint8>(InAxis) < 3 ? 1.f : -1.f
```

<a id="sym-73696"></a>

## LiveLinkAxisSwitchPreProcessor::AxisAbs

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 29 · function

```
ELiveLinkAxis LiveLinkAxisSwitchPreProcessor::AxisAbs(ELiveLinkAxis InAxis)
```

AST · строки 29–33

```
31 Объявляет — const uint8 Value = static_cast<uint8>(InAxis) % 3;
32 Возвращает static_cast<ELiveLinkAxis>(Value)
```

<a id="sym-73697"></a>

## LiveLinkAxisSwitchPreProcessor::SwitchTransform

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 35 · function

```
void LiveLinkAxisSwitchPreProcessor::SwitchTransform(FTransform & Transform,ELiveLinkAxis FrontAxis,ELiveLinkAxis RightAxis,ELiveLinkAxis UpAxis,bool bUseOffsetPosition,FVector OffsetPosition,bool bUseOffsetOrientation,FRotator OffsetOrientation)
```

AST · строки 35–116

```
37 Объявляет — FVector Location = Transform.GetLocation();
38 Объявляет — FVector NewLocation;
39 Записывает в NewLocation[0] значение LiveLinkAxisToVectorMember(FrontAxis, Location) * AxisSign(FrontAxis)
40 Записывает в NewLocation[1] значение LiveLinkAxisToVectorMember(RightAxis, Location) * AxisSign(RightAxis)
41 Записывает в NewLocation[2] значение LiveLinkAxisToVectorMember(UpAxis, Location) * AxisSign(UpAxis)
43 Объявляет — FVector Scale = Transform.GetScale3D();
44 Объявляет — FVector NewScale;
45 Записывает в NewScale[0] значение LiveLinkAxisToVectorMember(FrontAxis, Scale)
46 Записывает в NewScale[1] значение LiveLinkAxisToVectorMember(RightAxis, Scale)
47 Записывает в NewScale[2] значение LiveLinkAxisToVectorMember(UpAxis, Scale)
49 Объявляет — FQuat Orientation = Transform.GetRotation();
50 Объявляет — FQuat NewOrientation;
51 Выбор ветви — switch (FrontAxis)
53   Ветка ELiveLinkAxis::X
53     Записывает в NewOrientation.X значение Orientation.X
53     Выходит из ближайшего цикла или switch — break;
54   Ветка ELiveLinkAxis::XNeg
54     Записывает в NewOrientation.X значение -Orientation.X
54     Выходит из ближайшего цикла или switch — break;
55   Ветка ELiveLinkAxis::Y
55     Записывает в NewOrientation.X значение Orientation.Y
55     Выходит из ближайшего цикла или switch — break;
56   Ветка ELiveLinkAxis::YNeg
56     Записывает в NewOrientation.X значение -Orientation.Y
56     Выходит из ближайшего цикла или switch — break;
57   Ветка ELiveLinkAxis::Z
57     Записывает в NewOrientation.X значение Orientation.Z
57     Выходит из ближайшего цикла или switch — break;
58   Ветка ELiveLinkAxis::ZNeg
58     Записывает в NewOrientation.X значение -Orientation.Z
58     Выходит из ближайшего цикла или switch — break;
60 Выбор ветви — switch (RightAxis)
62   Ветка ELiveLinkAxis::X
62     Записывает в NewOrientation.Y значение Orientation.X
62     Выходит из ближайшего цикла или switch — break;
63   Ветка ELiveLinkAxis::XNeg
63     Записывает в NewOrientation.Y значение -Orientation.X
63     Выходит из ближайшего цикла или switch — break;
64   Ветка ELiveLinkAxis::Y
64     Записывает в NewOrientation.Y значение Orientation.Y
64     Выходит из ближайшего цикла или switch — break;
65   Ветка ELiveLinkAxis::YNeg
65     Записывает в NewOrientation.Y значение -Orientation.Y
65     Выходит из ближайшего цикла или switch — break;
66   Ветка ELiveLinkAxis::Z
66     Записывает в NewOrientation.Y значение Orientation.Z
66     Выходит из ближайшего цикла или switch — break;
67   Ветка ELiveLinkAxis::ZNeg
67     Записывает в NewOrientation.Y значение -Orientation.Z
67     Выходит из ближайшего цикла или switch — break;
69 Выбор ветви — switch (UpAxis)
71   Ветка ELiveLinkAxis::X
71     Записывает в NewOrientation.Z значение Orientation.X
71     Выходит из ближайшего цикла или switch — break;
72   Ветка ELiveLinkAxis::XNeg
72     Записывает в NewOrientation.Z значение -Orientation.X
72     Выходит из ближайшего цикла или switch — break;
73   Ветка ELiveLinkAxis::Y
73     Записывает в NewOrientation.Z значение Orientation.Y
73     Выходит из ближайшего цикла или switch — break;
74   Ветка ELiveLinkAxis::YNeg
74     Записывает в NewOrientation.Z значение -Orientation.Y
74     Выходит из ближайшего цикла или switch — break;
75   Ветка ELiveLinkAxis::Z
75     Записывает в NewOrientation.Z значение Orientation.Z
75     Выходит из ближайшего цикла или switch — break;
76   Ветка ELiveLinkAxis::ZNeg
76     Записывает в NewOrientation.Z значение -Orientation.Z
76     Выходит из ближайшего цикла или switch — break;
83 Объявляет — float LCSymbol = 0.0f;
84 Объявляет — ELiveLinkAxis FrontAxisAbs = AxisAbs(FrontAxis);
85 Объявляет — ELiveLinkAxis RightAxisAbs = AxisAbs(RightAxis);
86 Объявляет — ELiveLinkAxis UpAxisAbs = AxisAbs(UpAxis);
87 Если (((FrontAxisAbs == ELiveLinkAxis::X) && (RightAxisAbs == ELiveLinkAxis::Y) && (UpAxisAbs == ELiveLinkAxis::Z)) || ((FrontAxisAbs == ELiveLinkAxis::Y) && (RightAxisAbs == ELiveLinkAxis::Z) && (UpAxisAbs == ELiveLinkAxis::X)) || ((FrontAxisAbs == ELiveLinkAxis::Z) && (RightAxisAbs == ELiveLinkAxis::X) && (UpAxisAbs == ELiveLinkAxis::Y)))
91   Записывает в LCSymbol значение 1.0f
93 Иначе
93   Если (((FrontAxisAbs == ELiveLinkAxis::X) && (RightAxisAbs == ELiveLinkAxis::Z) && (UpAxisAbs == ELiveLinkAxis::Y)) || ((FrontAxisAbs == ELiveLinkAxis::Y) && (RightAxisAbs == ELiveLinkAxis::X) && (UpAxisAbs == ELiveLinkAxis::Z)) || ((FrontAxisAbs == ELiveLinkAxis::Z) && (RightAxisAbs == ELiveLinkAxis::Y) && (UpAxisAbs == ELiveLinkAxis::X)))
97     Записывает в LCSymbol значение -1.0f
101 Объявляет — const float FlipSign = AxisSign(FrontAxis) * AxisSign(RightAxis) * AxisSign(UpAxis);
103 Записывает в NewOrientation.W значение Orientation.W * LCSymbol * FlipSign
106 Если (bUseOffsetPosition)
108   Обновляет NewLocation операцией += с OffsetPosition
110 Если (bUseOffsetOrientation)
112   Обновляет NewOrientation операцией *= с OffsetOrientation.Quaternion()
115 Вызывает Transform.SetComponents(NewOrientation.GetNormalized(), NewLocation, NewScale)
```

<a id="sym-73698"></a>

## LiveLinkLocationSwitchPreprocessor::LiveLinkAxisToVectorMember

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 124 · function

```
float LiveLinkLocationSwitchPreprocessor::LiveLinkAxisToVectorMember(ELiveLinkAxis InAxis,const FVector & Origin)
```

AST · строки 124–128

```
126 Объявляет — const uint8 Value = static_cast<uint8>(InAxis) % 3;
127 Возвращает Origin[Value]
```

<a id="sym-73699"></a>

## LiveLinkLocationSwitchPreprocessor::AxisSign

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 130 · function

```
float LiveLinkLocationSwitchPreprocessor::AxisSign(ELiveLinkAxis InAxis)
```

AST · строки 130–133

```
132 Возвращает static_cast<uint8>(InAxis) < 3 ? 1.f : -1.f
```

<a id="sym-73700"></a>

## LiveLinkLocationSwitchPreprocessor::AxisAbs

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 135 · function

```
ELiveLinkAxis LiveLinkLocationSwitchPreprocessor::AxisAbs(ELiveLinkAxis InAxis)
```

AST · строки 135–139

```
137 Объявляет — const uint8 Value = static_cast<uint8>(InAxis) % 3;
138 Возвращает static_cast<ELiveLinkAxis>(Value)
```

<a id="sym-73701"></a>

## LiveLinkLocationSwitchPreprocessor::SwitchTranslation

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 141 · function

```
void LiveLinkLocationSwitchPreprocessor::SwitchTranslation(FVector & Translation,ELiveLinkAxis FrontAxis,ELiveLinkAxis RightAxis,ELiveLinkAxis UpAxis,bool bUseOffsetPosition,FVector OffsetPosition,bool bUseOffsetOrientation,FRotator OffsetOrientation)
```

AST · строки 141–160

```
143 Объявляет — FVector Location = Translation;
144 Объявляет — FVector NewLocation;
145 Записывает в NewLocation[0] значение LiveLinkAxisToVectorMember(FrontAxis, Location) * AxisSign(FrontAxis)
146 Записывает в NewLocation[1] значение LiveLinkAxisToVectorMember(RightAxis, Location) * AxisSign(RightAxis)
147 Записывает в NewLocation[2] значение LiveLinkAxisToVectorMember(UpAxis, Location) * AxisSign(UpAxis)
150 Если (bUseOffsetPosition)
152   Обновляет NewLocation операцией += с OffsetPosition
154 Если (bUseOffsetOrientation)
156   Записывает в NewLocation значение OffsetOrientation.RotateVector(NewLocation)
159 Записывает в Translation значение NewLocation
```

<a id="sym-73702"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 166 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 166–169

```
168 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73703"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 171 · function

```
bool ULiveLinkTransformAxisSwitchPreProcessor::FLiveLinkTransformAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

Границы Ctags · строки 171–176

```
173 Объявляет — FLiveLinkTransformFrameData& TransformData = *InOutFrame.Cast<FLiveLinkTransformFrameData>();
174 Вызывает LiveLinkAxisSwitchPreProcessor::SwitchTransform(TransformData.Transform, FrontAxis, RightAxis, UpAxis, bUseOffsetPosition, OffsetPosition, bUseOffsetOrientation, OffsetOrientation)
175 Возвращает true
```

<a id="sym-73704"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 181 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformAxisSwitchPreProcessor::GetRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73705"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 186 · function

```
ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkTransformAxisSwitchPreProcessor::FetchWorker()
```

AST · строки 186–201

```
188 Если (!Instance.IsValid())
190   Записывает в Instance значение MakeShared<FLiveLinkTransformAxisSwitchPreProcessorWorker, ESPMode::ThreadSafe>()
191   Записывает в Instance->FrontAxis значение FrontAxis
192   Записывает в Instance->RightAxis значение RightAxis
193   Записывает в Instance->UpAxis значение UpAxis
194   Записывает в Instance->bUseOffsetPosition значение bUseOffsetPosition
195   Записывает в Instance->bUseOffsetOrientation значение bUseOffsetOrientation
196   Записывает в Instance->OffsetPosition значение OffsetPosition
197   Записывает в Instance->OffsetOrientation значение OffsetOrientation
200 Возвращает Instance
```

<a id="sym-73706"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 204 · function

```
void ULiveLinkTransformAxisSwitchPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 204–231

```
206 Объявляет — static const FName NAME_FrontAxis = GET_MEMBER_NAME_CHECKED(ThisClass, FrontAxis);
207 Объявляет — static const FName NAME_RightAxis = GET_MEMBER_NAME_CHECKED(ThisClass, RightAxis);
208 Объявляет — static const FName NAME_UpAxis = GET_MEMBER_NAME_CHECKED(ThisClass, UpAxis);
209 Объявляет — static const FName NAME_OffsetPosition = GET_MEMBER_NAME_CHECKED(ThisClass, OffsetPosition);
210 Объявляет — static const FName NAME_OffsetOrientation = GET_MEMBER_NAME_CHECKED(ThisClass, OffsetOrientation);
212 Объявляет — const FName PropertyName = PropertyChangedEvent.Property ? PropertyChangedEvent.Property->GetFName() : NAME_None;
213 Объявляет — const FEditPropertyChain::TDoubleLinkedListNode* ActiveMemberNode = PropertyChangedEvent.PropertyChain.GetActiveMemberNode();
214 Объявляет — const FProperty* MemberProperty = ActiveMemberNode ? ActiveMemberNode->GetValue() : nullptr;
215 Объявляет — const FName StructName = MemberProperty ? MemberProperty->GetFName() : NAME_None;
217 Если (!PropertyChangedEvent.Property || !MemberProperty)
219   Вызывает Instance.Reset()
221 Иначе
221   Если ((PropertyName == NAME_FrontAxis) || (PropertyName == NAME_RightAxis) || (PropertyName == NAME_UpAxis))
223     Вызывает Instance.Reset()
225   Иначе
225     Если ((StructName == NAME_OffsetPosition) || (StructName == NAME_OffsetOrientation))
227       Вызывает Instance.Reset()
230 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-73707"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 238 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 238–241

```
240 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73708"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 243 · function

```
bool ULiveLinkAnimationAxisSwitchPreProcessor::FLiveLinkAnimationAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

Границы Ctags · строки 243–253

```
245 Объявляет — FLiveLinkAnimationFrameData& AnimationData = *InOutFrame.Cast<FLiveLinkAnimationFrameData>();
247 Перебор — for (FTransform& Transform : AnimationData.Transforms)
249   Вызывает LiveLinkAxisSwitchPreProcessor::SwitchTransform(Transform, FrontAxis, RightAxis, UpAxis, bUseOffsetPosition, OffsetPosition, bUseOffsetOrientation, OffsetOrientation)
252 Возвращает true
```

<a id="sym-73709"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 258 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationAxisSwitchPreProcessor::GetRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–261

```
260 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73710"></a>

## ULiveLinkAnimationAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 263 · function

```
ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkAnimationAxisSwitchPreProcessor::FetchWorker()
```

AST · строки 263–278

```
265 Если (!Instance.IsValid())
267   Записывает в Instance значение MakeShared<FLiveLinkAnimationAxisSwitchPreProcessorWorker, ESPMode::ThreadSafe>()
268   Записывает в Instance->FrontAxis значение FrontAxis
269   Записывает в Instance->RightAxis значение RightAxis
270   Записывает в Instance->UpAxis значение UpAxis
271   Записывает в Instance->bUseOffsetPosition значение bUseOffsetPosition
272   Записывает в Instance->bUseOffsetOrientation значение bUseOffsetOrientation
273   Записывает в Instance->OffsetPosition значение OffsetPosition
274   Записывает в Instance->OffsetOrientation значение OffsetOrientation
277 Возвращает Instance
```

<a id="sym-73711"></a>

## ULiveLinkTransformAxisSwitchPreProcessor::Serialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 280 · function

```
void ULiveLinkTransformAxisSwitchPreProcessor::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 280–299

```
282 Вызывает Super::Serialize(Ar)
284 Ветка препроцессора — #if WITH_EDITOR
285   Вызывает Ar.UsingCustomVersion(FReleaseObjectVersion::GUID)
287   Если (Ar.IsLoading())
289     Если (Ar.CustomVer(FReleaseObjectVersion::GUID) < FReleaseObjectVersion::AddedFrontRightUpAxesToLiveLinkPreProcessor)
291       Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FrontAxis = OrientationAxisX_DEPRECATED;
293       Записывает в RightAxis значение OrientationAxisY_DEPRECATED
294       Записывает в UpAxis значение OrientationAxisZ_DEPRECATED
295       Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-73712"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 305 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkLocatorRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 305–308

```
307 Возвращает ULiveLinkLocatorRole::StaticClass()
```

<a id="sym-73713"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 310 · function

```
bool ULiveLinkLocatorAxisSwitchPreProcessor::FLiveLinkLocatorAxisSwitchPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

Границы Ctags · строки 310–319

```
312 Объявляет — FLiveLinkLocatorFrameData& LocatorData = *InOutFrame.Cast<FLiveLinkLocatorFrameData>();
314 Перебор — for (FVector& Location : LocatorData.Locators)
316   Вызывает LiveLinkLocationSwitchPreprocessor::SwitchTranslation(Location, FrontAxis, RightAxis, UpAxis, bUseOffsetPosition, OffsetPosition, bUseOffsetOrientation, OffsetOrientation)
318 Возвращает true
```

<a id="sym-73714"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 321 · function

```
ULiveLinkFramePreProcessor::FWorkerSharedPtr ULiveLinkLocatorAxisSwitchPreProcessor::FetchWorker()
```

AST · строки 321–335

```
323 Если (!Instance.IsValid())
325   Записывает в Instance значение MakeShared<FLiveLinkLocatorAxisSwitchPreProcessorWorker, ESPMode::ThreadSafe>()
326   Записывает в Instance->FrontAxis значение FrontAxis
327   Записывает в Instance->RightAxis значение RightAxis
328   Записывает в Instance->UpAxis значение UpAxis
329   Записывает в Instance->bUseOffsetPosition значение bUseOffsetPosition
330   Записывает в Instance->bUseOffsetOrientation значение bUseOffsetOrientation
331   Записывает в Instance->OffsetPosition значение OffsetPosition
332   Записывает в Instance->OffsetOrientation значение OffsetOrientation
334 Возвращает Instance
```

<a id="sym-73715"></a>

## ULiveLinkLocatorAxisSwitchPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkAxisSwitchPreProcessor.cpp, строка 337 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkLocatorAxisSwitchPreProcessor::GetRole() const
```

Возвращает результат ULiveLinkLocatorRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 337–340

```
339 Возвращает ULiveLinkLocatorRole::StaticClass()
```

<a id="sym-73716"></a>

## ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkDeadbandPreProcessor.cpp, строка 14 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::GetRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 14–17

```
16 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73717"></a>

## ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::PreProcessFrame

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkDeadbandPreProcessor.cpp, строка 19 · function

```
bool ULiveLinkTransformDeadbandPreProcessor::FLiveLinkTransformDeadbandPreProcessorWorker::PreProcessFrame(FLiveLinkFrameDataStruct & InOutFrame) const
```

Границы Ctags · строки 19–53

```
21 Если (!bEnableDeadband)
23   Возвращает true
26 Объявляет — FLiveLinkTransformFrameData& TransformData = *InOutFrame.Cast<FLiveLinkTransformFrameData>();
30 Объявляет — const double DeltaTranslation = (StableTransform.GetLocation() - TransformData.Transform.GetLocation()).Length();
32 Если (DeltaTranslation < TranslationDeadband)
35   Вызывает TransformData.Transform.SetLocation(StableTransform.GetLocation())
41 Объявляет — const double DeltaRotationInDegrees = FMath::RadiansToDegrees(StableTransform.GetRotation().AngularDistance(TransformData.Transform.GetRotation()));
43 Если (DeltaRotationInDegrees < RotationDeadbandInDegrees)
46   Вызывает TransformData.Transform.SetRotation(StableTransform.GetRotation())
50 Записывает в StableTransform значение TransformData.Transform
52 Возвращает true
```

<a id="sym-73718"></a>

## ULiveLinkTransformDeadbandPreProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkDeadbandPreProcessor.cpp, строка 57 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformDeadbandPreProcessor::GetRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73719"></a>

## ULiveLinkTransformDeadbandPreProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkDeadbandPreProcessor.cpp, строка 62 · function

```
ULiveLinkTransformDeadbandPreProcessor::FWorkerSharedPtr ULiveLinkTransformDeadbandPreProcessor::FetchWorker()
```

AST · строки 62–73

```
64 Если (!Instance.IsValid())
66   Записывает в Instance значение MakeShared<FLiveLinkTransformDeadbandPreProcessorWorker, ESPMode::ThreadSafe>()
67   Записывает в Instance->TranslationDeadband значение TranslationDeadband
68   Записывает в Instance->RotationDeadbandInDegrees значение RotationDeadbandInDegrees
69   Записывает в Instance->bEnableDeadband значение bEnableDeadband
72 Возвращает Instance
```

<a id="sym-73720"></a>

## ULiveLinkTransformDeadbandPreProcessor::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/PreProcessor/LiveLinkDeadbandPreProcessor.cpp, строка 76 · function

```
void ULiveLinkTransformDeadbandPreProcessor::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 76–93

```
78 Объявляет — static const FName NAME_TranslationDeadband = GET_MEMBER_NAME_CHECKED(ThisClass, TranslationDeadband);
79 Объявляет — static const FName NAME_RotationDegreesDeadband = GET_MEMBER_NAME_CHECKED(ThisClass, RotationDeadbandInDegrees);
80 Объявляет — static const FName NAME_bEnableDeadband = GET_MEMBER_NAME_CHECKED(ThisClass, bEnableDeadband);
82 Объявляет — const FName PropertyName = PropertyChangedEvent.Property->GetFName();
84 Если ((PropertyName == NAME_TranslationDeadband) || (PropertyName == NAME_RotationDegreesDeadband) || (PropertyName == NAME_bEnableDeadband) )
89   Вызывает Instance.Reset()
92 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-73721"></a>

## __anon9db8a6630111::operator ==

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 22 · function

```
bool __anon9db8a6630111::operator ==(const FProviderPollResult & LHS,const FProviderPollResult & RHS)
```

AST · строки 22–25

```
24 Возвращает LHS.Name == RHS.Name && LHS.MachineName == RHS.MachineName
```

<a id="sym-73722"></a>

## SProviderPollRow::SLATE_BEGIN_ARGS

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 31 · function

```
SProviderPollRow::SLATE_BEGIN_ARGS(SProviderPollRow)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-73723"></a>

## SProviderPollRow::SLATE_ARGUMENT

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 34 · function

```
SProviderPollRow::SLATE_ARGUMENT(FProviderPollResultPtr,PollResultPtr)
```

Границы Ctags · строки 34–54

```
40 Записывает в PollResultPtr значение Args._PollResultPtr
42 Вызывает SMultiColumnTableRow<FProviderPollResultPtr>::Construct( FSuperRowType::FArguments() .Padding(1.0f), OwnerTableView )
48 Если (!PollResultPtr->bIsValidProvider)
50   Вызывает SetEnabled(false)
51   Вызывает SetToolTipText(LOCTEXT("InvalidProvider", "This provider is invalid because it was built with an older version of Unreal Engine. You must upgrade your provider to UE5 to continue using it."))
```

<a id="sym-73724"></a>

## SProviderPollRow::GenerateWidgetForColumn

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 57 · function

```
TSharedRef<SWidget> SProviderPollRow::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 57–71

```
59 Если (ColumnName == ProviderPollUI::TypeColumnName)
61   Возвращает SNew(STextBlock) .Text(FText::FromString(PollResultPtr->Name))
64 Иначе
64   Если (ColumnName == ProviderPollUI::MachineColumnName)
66     Возвращает SNew(STextBlock) .Text(FText::FromString(PollResultPtr->MachineName))
70 Возвращает SNullWidget::NullWidget
```

<a id="sym-73725"></a>

## SLiveLinkMessageBusSourceFactory::~SLiveLinkMessageBusSourceFactory

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 78 · function

```
SLiveLinkMessageBusSourceFactory::~SLiveLinkMessageBusSourceFactory()
```

AST · строки 78–86

```
80 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
81   Если (ILiveLinkModule* ModulePtr = FModuleManager::GetModulePtr<ILiveLinkModule>("LiveLink"))
83     Вызывает ModulePtr->GetMessageBusDiscoveryManager().RemoveDiscoveryMessageRequest()
```

<a id="sym-73726"></a>

## SLiveLinkMessageBusSourceFactory::Construct

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 88 · function

```
void SLiveLinkMessageBusSourceFactory::Construct(const FArguments & Args)
```

AST · строки 88–125

```
90 Записывает в OnSourceSelected значение Args._OnSourceSelected
91 Записывает в FactoryClass значение Args._FactoryClass
93 Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
94   Вызывает ILiveLinkModule::Get().GetMessageBusDiscoveryManager().AddDiscoveryMessageRequest()
97 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1) [ SNew(SBox) .HeightOverride(200) .WidthOverride(200) [ SAssignNew(ListView, SListView<TSharedPtr<FLiveLinkSource>>) .ListItemsSource(&Sources) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SLiveLinkMessageBusSourceFactory::MakeSourceListViewWidget) .OnSelectionChanged(this, &SLiveLinkMessageBusSourceFactory::OnSourceListSelectionChanged) .HeaderRow ( SNew(SHeaderRow) + SHeaderRow::Column(ProviderPollUI::TypeColumnName) .FillWidth(43.0f) .DefaultLabel(LOCTEXT("TypeColumnHeaderName", "Source Type")) + SHeaderRow::Column(ProviderPollUI::MachineColumnName) .FillWidth(43.0f) .DefaultLabel(LOCTEXT("MachineColumnHeaderName", "Source Machine")) ) ] ] ]
```

<a id="sym-73727"></a>

## SLiveLinkMessageBusSourceFactory::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 127 · function

```
void SLiveLinkMessageBusSourceFactory::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 127–192

```
129 Если (FApp::GetCurrentTime() - LastUIUpdateSeconds > 0.5)
131   Вызывает PollData.Reset()
132   Ветка препроцессора — #if WITH_LIVELINK_DISCOVERY_MANAGER_THREAD
133     Вызывает PollData.Append(ILiveLinkModule::Get().GetMessageBusDiscoveryManager().GetDiscoveryResults())
136   Вызывает Sources.RemoveAllSwap([this](TSharedPtr<FLiveLinkSource> Source) { return FApp::GetCurrentTime() - Source->LastTimeSincePong > SecondsBeforeSourcesDisappear; })
142   Объявляет — const TMap<FDelegateHandle, FOnLiveLinkShouldDisplaySource> RegisteredFilters = ILiveLinkModule::Get().GetSourceFilters();
144   Перебор — for (const FProviderPollResultPtr& PollResult : PollData)
146     Объявляет — TSharedPtr<FLiveLinkSource>* FoundSource = Sources.FindByPredicate([&PollResult](const TSharedPtr<FLiveLinkSource> Source){ return Source && PollResult && *Source->PollResult == *PollResult;});
147     Если (FoundSource && *FoundSource)
149       Записывает в (*FoundSource)->LastTimeSincePong значение FApp::GetCurrentTime()
151     Иначе
153       Объявляет — bool bAllowResult = true;
155       Перебор — for (const TPair<FDelegateHandle, FOnLiveLinkShouldDisplaySource>& Filter : RegisteredFilters)
157         Если (!Filter.Value.Execute(FactoryClass, PollResult))
159           Записывает в bAllowResult значение false
160           Выходит из ближайшего цикла или switch — break;
164       Если (bAllowResult)
166         Вызывает Sources.Add(MakeShared<FLiveLinkSource>(PollResult))
171   Вызывает Sources.StableSort([](const TSharedPtr<FLiveLinkSource>& LHS, const TSharedPtr<FLiveLinkSource>& RHS) { if (LHS.IsValid() && RHS.IsValid() && LHS->PollResult.IsValid() && RHS->PollResult.IsValid()) { //List by SourceName first and then by machine name const int32 Result = LHS->PollResult->Name.Compare(RHS->PollResult->Name); if (Result == 0) { return LHS->PollResult->MachineName.Compare(RHS->PollResult->MachineName) <= 0; } else { return Result <= 0; } } return true; })
189   Вызывает ListView->RequestListRefresh()
190   Записывает в LastUIUpdateSeconds значение FApp::GetCurrentTime()
```

<a id="sym-73728"></a>

## SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630202

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 137 · function

```
SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630202(TSharedPtr<FLiveLinkSource> Source)
```

Лямбда AST · строки 137–139

```
136 Захват лямбды — [this]
138 Возвращает FApp::GetCurrentTime() - Source->LastTimeSincePong > SecondsBeforeSourcesDisappear
```

<a id="sym-73729"></a>

## SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630302

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 146 · function

```
SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630302(const TSharedPtr<FLiveLinkSource> Source)
```

Лямбда AST · строки 146–146

```
146 Захват лямбды — [&PollResult]
146 Возвращает Source && PollResult && *Source->PollResult == *PollResult
```

<a id="sym-73730"></a>

## SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630402

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 172 · function

```
SLiveLinkMessageBusSourceFactory::Tick::__anon9db8a6630402(const TSharedPtr<FLiveLinkSource>& LHS, const TSharedPtr<FLiveLinkSource>& RHS)
```

Лямбда AST · строки 172–187

```
171 Захват лямбды — []
173 Если (LHS.IsValid() && RHS.IsValid() && LHS->PollResult.IsValid() && RHS->PollResult.IsValid())
176   Объявляет — const int32 Result = LHS->PollResult->Name.Compare(RHS->PollResult->Name);
177   Если (Result == 0)
179     Возвращает LHS->PollResult->MachineName.Compare(RHS->PollResult->MachineName) <= 0
181   Иначе
183     Возвращает Result <= 0
186 Возвращает true
```

<a id="sym-73731"></a>

## SLiveLinkMessageBusSourceFactory::MakeSourceListViewWidget

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 194 · function

```
TSharedRef<ITableRow> SLiveLinkMessageBusSourceFactory::MakeSourceListViewWidget(TSharedPtr<FLiveLinkSource> Source,const TSharedRef<STableViewBase> & OwnerTable) const
```

AST · строки 194–197

```
196 Возвращает SNew(SProviderPollRow, OwnerTable).PollResultPtr(Source->PollResult)
```

<a id="sym-73732"></a>

## SLiveLinkMessageBusSourceFactory::OnSourceListSelectionChanged

Plugins/Animation/LiveLink/Source/LiveLink/Private/SLiveLinkMessageBusSourceFactory.cpp, строка 199 · function

```
void SLiveLinkMessageBusSourceFactory::OnSourceListSelectionChanged(TSharedPtr<FLiveLinkSource> Source,ESelectInfo::Type SelectionType)
```

AST · строки 199–206

```
201 Если (Source)
203   Записывает в SelectedResult значение Source->PollResult
204   Вызывает OnSourceSelected.ExecuteIfBound(SelectedResult)
```

<a id="sym-73733"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 16 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetFromRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–19

```
18 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73734"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 21 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::GetToRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73735"></a>

## ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::Translate

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 26 · function

```
bool ULiveLinkAnimationRoleToTransform::FLiveLinkAnimationRoleToTransformWorker::Translate(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutTranslatedFrame) const
```

Границы Ctags · строки 26–62

```
28 Если (!InStaticData.IsValid() || !InFrameData.IsValid())
30   Возвращает false
33 Объявляет — const FLiveLinkSkeletonStaticData* SkeletonData = InStaticData.Cast<FLiveLinkSkeletonStaticData>();
34 Объявляет — const FLiveLinkAnimationFrameData* FrameData = InFrameData.Cast<FLiveLinkAnimationFrameData>();
35 Если (SkeletonData == nullptr || FrameData == nullptr)
37   Возвращает false
41 Вызывает OutTranslatedFrame.StaticData.InitializeWith(FLiveLinkTransformStaticData::StaticStruct(), nullptr)
42 Вызывает OutTranslatedFrame.FrameData.InitializeWith(FLiveLinkTransformFrameData::StaticStruct(), nullptr)
44 Объявляет — FLiveLinkTransformStaticData* TransformStaticData = OutTranslatedFrame.StaticData.Cast<FLiveLinkTransformStaticData>();
45 Объявляет — FLiveLinkTransformFrameData* TransformFrameData = OutTranslatedFrame.FrameData.Cast<FLiveLinkTransformFrameData>();
46 Вызывает check(TransformStaticData && TransformFrameData)
48 Объявляет — const int32 BoneIndex = SkeletonData->BoneNames.IndexOfByKey(BoneName);
49 Если (!FrameData->Transforms.IsValidIndex(BoneIndex))
51   Возвращает false
55 Вызывает TransformStaticData->PropertyNames.Append(SkeletonData->PropertyNames)
57 Записывает в TransformFrameData->MetaData значение FrameData->MetaData
58 Записывает в TransformFrameData->PropertyValues значение FrameData->PropertyValues
59 Записывает в TransformFrameData->WorldTime значение FrameData->WorldTime
60 Записывает в TransformFrameData->Transform значение FrameData->Transforms[BoneIndex]
61 Возвращает true
```

<a id="sym-73736"></a>

## ULiveLinkAnimationRoleToTransform::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 68 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::GetFromRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73737"></a>

## ULiveLinkAnimationRoleToTransform::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 73 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationRoleToTransform::GetToRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73738"></a>

## ULiveLinkAnimationRoleToTransform::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 78 · function

```
ULiveLinkFrameTranslator::FWorkerSharedPtr ULiveLinkAnimationRoleToTransform::FetchWorker()
```

AST · строки 78–91

```
80 Если (BoneName.IsNone())
82   Вызывает Instance.Reset()
84 Иначе
84   Если (!Instance.IsValid())
86     Записывает в Instance значение MakeShared<FLiveLinkAnimationRoleToTransformWorker, ESPMode::ThreadSafe>()
87     Записывает в Instance->BoneName значение BoneName
90 Возвращает Instance
```

<a id="sym-73739"></a>

## ULiveLinkAnimationRoleToTransform::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkAnimationRoleToTransform.cpp, строка 94 · function

```
void ULiveLinkAnimationRoleToTransform::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 94–102

```
96 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, BoneName))
98   Вызывает Instance.Reset()
101 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-73740"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 16 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetFromRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 16–19

```
18 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73741"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 21 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::GetToRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 21–24

```
23 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73742"></a>

## ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::Translate

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 26 · function

```
bool ULiveLinkTransformRoleToAnimation::FLiveLinkTransformRoleToAnimationWorker::Translate(const FLiveLinkStaticDataStruct & InStaticData,const FLiveLinkFrameDataStruct & InFrameData,FLiveLinkSubjectFrameData & OutTranslatedFrame) const
```

Границы Ctags · строки 26–59

```
28 Если (!InStaticData.IsValid() || !InFrameData.IsValid())
30   Возвращает false
34 Объявляет — const FLiveLinkTransformStaticData* TransformStaticData = InStaticData.Cast<FLiveLinkTransformStaticData>();
35 Объявляет — const FLiveLinkTransformFrameData* FrameData = InFrameData.Cast<FLiveLinkTransformFrameData>();
37 Если (TransformStaticData == nullptr || FrameData == nullptr)
39   Возвращает false
43 Вызывает OutTranslatedFrame.StaticData.InitializeWith(FLiveLinkSkeletonStaticData::StaticStruct(), nullptr)
44 Вызывает OutTranslatedFrame.FrameData.InitializeWith(FLiveLinkAnimationFrameData::StaticStruct(), nullptr)
46 Объявляет — FLiveLinkSkeletonStaticData* AnimationStaticData = OutTranslatedFrame.StaticData.Cast<FLiveLinkSkeletonStaticData>();
47 Объявляет — FLiveLinkAnimationFrameData* AnimationFrameData = OutTranslatedFrame.FrameData.Cast<FLiveLinkAnimationFrameData>();
48 Вызывает check(AnimationStaticData && AnimationFrameData)
50 Вызывает AnimationStaticData->BoneNames.Add(OutputBoneName)
51 Вызывает AnimationStaticData->BoneParents.Add(-1)
53 Записывает в AnimationFrameData->MetaData значение FrameData->MetaData
54 Записывает в AnimationFrameData->WorldTime значение FrameData->WorldTime
55 Вызывает AnimationFrameData->Transforms.Reset(1)
56 Вызывает AnimationFrameData->Transforms.Add(FrameData->Transform)
58 Возвращает true
```

<a id="sym-73743"></a>

## ULiveLinkTransformRoleToAnimation::GetFromRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 64 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::GetFromRole() const
```

Возвращает результат ULiveLinkTransformRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает ULiveLinkTransformRole::StaticClass()
```

<a id="sym-73744"></a>

## ULiveLinkTransformRoleToAnimation::GetToRole

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 69 · function

```
TSubclassOf<ULiveLinkRole> ULiveLinkTransformRoleToAnimation::GetToRole() const
```

Возвращает результат ULiveLinkAnimationRole::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает ULiveLinkAnimationRole::StaticClass()
```

<a id="sym-73745"></a>

## ULiveLinkTransformRoleToAnimation::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 74 · function

```
ULiveLinkFrameTranslator::FWorkerSharedPtr ULiveLinkTransformRoleToAnimation::FetchWorker()
```

AST · строки 74–87

```
76 Если (OutputBoneName.IsNone())
78   Вызывает Instance.Reset()
80 Иначе
80   Если (!Instance.IsValid())
82     Записывает в Instance значение MakeShared<FLiveLinkTransformRoleToAnimationWorker>()
83     Записывает в Instance->OutputBoneName значение OutputBoneName
86 Возвращает Instance
```

<a id="sym-73746"></a>

## ULiveLinkTransformRoleToAnimation::PostEditChangeChainProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/Translator/LiveLinkTransformRoleToAnimation.cpp, строка 90 · function

```
void ULiveLinkTransformRoleToAnimation::PostEditChangeChainProperty(struct FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 90–98

```
92 Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ThisClass, OutputBoneName))
94   Вызывает Instance.Reset()
97 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-73747"></a>

## ULiveLinkBlueprintVirtualSubject::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 10 · function

```
void ULiveLinkBlueprintVirtualSubject::Initialize(FLiveLinkSubjectKey InSubjectKey,TSubclassOf<ULiveLinkRole> InRole,ILiveLinkClient * InLiveLinkClient)
```

AST · строки 10–29

```
12 Вызывает Super::Initialize(InSubjectKey, Role, LiveLinkClient)
14 Вызывает CachedStaticData.InitializeWith(GetRoleStaticStruct(), nullptr)
16 Объявляет — FLiveLinkStaticDataStruct NewStaticData;
17 Вызывает NewStaticData.InitializeWith(GetRoleStaticStruct(), CachedStaticData.GetBaseData())
18 Вызывает UpdateStaticDataSnapshot(MoveTemp(NewStaticData))
20 Объявляет — FLiveLinkFrameDataStruct NewFrameData;
21 Вызывает NewFrameData.InitializeWith(GetRoleFrameStruct(), nullptr)
22 Вызывает UpdateFrameDataSnapshot(MoveTemp(NewFrameData))
25 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
27 Вызывает OnInitialize()
```

<a id="sym-73748"></a>

## ULiveLinkBlueprintVirtualSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 31 · function

```
void ULiveLinkBlueprintVirtualSubject::Update()
```

AST · строки 31–47

```
33 Вызывает Super::Update()
36 Объявляет — FEditorScriptExecutionGuard ScriptGuard;
38 Вызывает OnUpdate()
41 Если (HasValidFrameData() && !HasValidStaticData() && CachedStaticData.IsValid())
43   Объявляет — FLiveLinkStaticDataStruct NewStaticData;
44   Вызывает NewStaticData.InitializeWith(GetRoleStaticStruct(), CachedStaticData.GetBaseData())
45   Вызывает UpdateStaticDataSnapshot(MoveTemp(NewStaticData))
```

<a id="sym-73749"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 49 · function

```
void ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData(const FLiveLinkBaseStaticData * InStaticData)
```

AST · строки 49–59

```
51 Вызывает CachedStaticData.InitializeWith(GetRoleStaticStruct(), InStaticData)
53 Объявляет — FLiveLinkStaticDataStruct NewStaticData;
54 Вызывает NewStaticData.InitializeWith(GetRoleStaticStruct(), InStaticData)
55 Вызывает UpdateStaticDataSnapshot(MoveTemp(NewStaticData))
58 Вызывает InvalidateFrameData()
```

<a id="sym-73750"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 61 · function

```
void ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData(const FLiveLinkBaseFrameData * InFrameData,bool bInShouldStampCurrentTime)
```

AST · строки 61–84

```
63 Объявляет — FLiveLinkFrameDataStruct NewFrameData;
64 Вызывает NewFrameData.InitializeWith(GetRoleFrameStruct(), InFrameData)
67 Если (bInShouldStampCurrentTime)
69   Если (FLiveLinkBaseFrameData* BaseFrameData = NewFrameData.GetBaseData())
72     Записывает в BaseFrameData->WorldTime значение FLiveLinkWorldTime(FApp::GetCurrentTime())
75     Объявляет — const TOptional<FQualifiedFrameTime> CurrentFrameTime = FApp::GetCurrentFrameTime();
76     Если (CurrentFrameTime.IsSet())
78       Записывает в BaseFrameData->MetaData.SceneTime значение CurrentFrameTime.GetValue()
83 Вызывает UpdateFrameDataSnapshot(MoveTemp(NewFrameData))
```

<a id="sym-73751"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 86 · function

```
bool ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectStaticData_Internal(const FLiveLinkBaseStaticData & InStruct)
```

AST · строки 86–91

```
89 Вызывает check(0)
90 Возвращает false
```

<a id="sym-73752"></a>

## ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData_Internal

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 93 · function

```
bool ULiveLinkBlueprintVirtualSubject::UpdateVirtualSubjectFrameData_Internal(const FLiveLinkBaseFrameData & InStruct,bool bInShouldStampCurrentTime)
```

AST · строки 93–98

```
96 Вызывает check(0)
97 Возвращает false
```

<a id="sym-73753"></a>

## ULiveLinkBlueprintVirtualSubject::GetRoleStaticStruct

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 100 · function

```
UScriptStruct * ULiveLinkBlueprintVirtualSubject::GetRoleStaticStruct()
```

AST · строки 100–104

```
102 Вызывает check(Role)
103 Возвращает Role->GetDefaultObject<ULiveLinkRole>()->GetStaticDataStruct()
```

<a id="sym-73754"></a>

## ULiveLinkBlueprintVirtualSubject::GetRoleFrameStruct

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 106 · function

```
UScriptStruct * ULiveLinkBlueprintVirtualSubject::GetRoleFrameStruct()
```

AST · строки 106–110

```
108 Вызывает check(Role)
109 Возвращает Role->GetDefaultObject<ULiveLinkRole>()->GetFrameDataStruct()
```

<a id="sym-73755"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 112 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintVirtualSubject::execUpdateVirtualSubjectStaticData_Internal)
```

AST · строки 112–136

```
114 Вызывает Stack.StepCompiledIn<FStructProperty>(NULL)
115 Объявляет — void* PropertyAddress = Stack.MostRecentPropertyAddress;
116 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
118 Операция — P_FINISH
120 Операция — P_NATIVE_BEGIN
122 Объявляет — bool bSuccess = false;
124 Если (StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FLiveLinkBaseStaticData::StaticStruct()))
126   Объявляет — FLiveLinkBaseStaticData* StaticData = reinterpret_cast<FLiveLinkBaseStaticData*>(PropertyAddress);
128   Вызывает P_THIS->UpdateVirtualSubjectStaticData(StaticData)
130   Записывает в bSuccess значение true
133 Операция — P_NATIVE_END
135 Записывает в *(bool*)RESULT_PARAM значение true
```

<a id="sym-73756"></a>

## DEFINE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Private/VirtualSubjects/LiveLinkBlueprintVirtualSubject.cpp, строка 138 · function

```
DEFINE_FUNCTION(ULiveLinkBlueprintVirtualSubject::execUpdateVirtualSubjectFrameData_Internal)
```

AST · строки 138–164

```
140 Вызывает Stack.StepCompiledIn<FStructProperty>(nullptr)
141 Объявляет — void* PropertyAddress = Stack.MostRecentPropertyAddress;
142 Объявляет — FStructProperty* StructProp = CastField<FStructProperty>(Stack.MostRecentProperty);
144 Вызывает P_GET_PROPERTY(FBoolProperty, bStampTime)
146 Операция — P_FINISH
148 Операция — P_NATIVE_BEGIN
150 Объявляет — bool bSuccess = false;
152 Если (StructProp && StructProp->Struct && StructProp->Struct->IsChildOf(FLiveLinkBaseFrameData::StaticStruct()))
154   Объявляет — FLiveLinkBaseFrameData* FrameData = reinterpret_cast<FLiveLinkBaseFrameData*>(PropertyAddress);
156   Вызывает P_THIS->UpdateVirtualSubjectFrameData(FrameData, bStampTime)
158   Записывает в bSuccess значение true
161 Операция — P_NATIVE_END
163 Записывает в *(bool*)RESULT_PARAM значение true
```

<a id="sym-73757"></a>

## ALiveLinkDataPreview::ALiveLinkDataPreview

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 23 · function

```
ALiveLinkDataPreview::ALiveLinkDataPreview()
```

AST · строки 23–53

```
26 Записывает в PrimaryActorTick.bCanEverTick значение true
27 Записывает в bEvaluateLiveLink значение true
29 Записывает в BoneMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_Bone.SM_Bone")
30 Записывает в JointMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_Joint.SM_Joint")
31 Записывает в AxisMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_JointAxis.SM_JointAxis")
32 Записывает в TransformMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_TransformAxis.SM_TransformAxis")
33 Записывает в LocatorMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_MarkerSphere.SM_MarkerSphere")
34 Записывает в CameraMesh значение FSoftObjectPath("/LiveLink/Visualizers/SM_LiveLinkCamera.SM_LiveLinkCamera")
35 Записывает в SpriteTexture значение FSoftObjectPath("/LiveLink/Starship/Location_256.Location_256")
37 Объявляет — USceneComponent* SceneRoot = CreateDefaultSubobject<USceneComponent>("Root");
38 Вызывает SetRootComponent(SceneRoot)
39 Записывает в BillboardComponent значение CreateDefaultSubobject<UBillboardComponent>("Sprite")
40 Вызывает BillboardComponent->SetupAttachment(SceneRoot)
42 Если (!IsTemplate())
44   Объявляет — UTexture2D* SpriteTex = SpriteTexture.LoadSynchronous();
45   Если (SpriteTex)
47     Вызывает BillboardComponent->SetSprite(SpriteTex)
48     Записывает в BillboardComponent->bIsScreenSizeScaled значение true
49     Записывает в BillboardComponent->ScreenSize значение 0.0006f
50     Вызывает BillboardComponent->SetRelativeLocation(FVector(0, 0, 10))
```

<a id="sym-73758"></a>

## ALiveLinkDataPreview::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 56 · function

```
void ALiveLinkDataPreview::Tick(float DeltaTime)
```

AST · строки 56–74

```
58 Вызывает Super::Tick(DeltaTime)
60 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
61 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
63   Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
65   Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = LiveLinkClient.GetSubjects(false, false);
68   Если (SubjectKeys.Num() != CachedSubjects.Num())
70     Вызывает InitializeSubjects()
72   Записывает в CachedSubjects значение SubjectKeys
```

<a id="sym-73759"></a>

## ALiveLinkDataPreview::OnConstruction

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 76 · function

```
void ALiveLinkDataPreview::OnConstruction(const FTransform & Transform)
```

AST · строки 76–81

```
78 Вызывает Super::OnConstruction(Transform)
80 Вызывает InitializeSubjects()
```

<a id="sym-73760"></a>

## ALiveLinkDataPreview::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 84 · function

```
void ALiveLinkDataPreview::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 84–101

```
86 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
88 Если (PropertyChangedEvent.Property != nullptr)
90   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ALiveLinkDataPreview, bEvaluateLiveLink))
92     Объявляет — TArray<ULiveLinkDataPreviewComponent*> DebugComponents;
93     Вызывает GetComponents(DebugComponents)
95     Перебор — for (ULiveLinkDataPreviewComponent* DebugComponent : DebugComponents)
97       Вызывает DebugComponent->SetEvaluateLiveLinkData(bEvaluateLiveLink)
```

<a id="sym-73761"></a>

## ALiveLinkDataPreview::SetEnableLiveLinkData

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 104 · function

```
void ALiveLinkDataPreview::SetEnableLiveLinkData(bool bNewEvaluate)
```

AST · строки 104–117

```
106 Записывает в bEvaluateLiveLink значение bNewEvaluate
110 Объявляет — TArray<ULiveLinkDataPreviewComponent*> DebugComponents;
111 Вызывает GetComponents(DebugComponents)
113 Перебор — for (ULiveLinkDataPreviewComponent* DebugComponent : DebugComponents)
115   Вызывает DebugComponent->SetEvaluateLiveLinkData(bEvaluateLiveLink)
```

<a id="sym-73762"></a>

## ALiveLinkDataPreview::InitializeSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 120 · function

```
void ALiveLinkDataPreview::InitializeSubjects()
```

AST · строки 120–196

```
122 Если ((GetWorld() && !GetWorld()->IsPreviewWorld()))
124   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
125   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
127     Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
129     Объявляет — TArray<FLiveLinkSubjectKey> SubjectKeys = LiveLinkClient.GetSubjects(false, false);
131     Вызывает Subjects.Empty()
133     Перебор — for (FLiveLinkSubjectKey Subjectkey : SubjectKeys)
135       Объявляет — FLiveLinkSubjectName Subject = Subjectkey.SubjectName;
136       Вызывает Subjects.Emplace(Subject)
139     Объявляет — TArray<ULiveLinkDataPreviewComponent*> DataPreviewComponents;
140     Вызывает GetComponents(DataPreviewComponents)
142     Перебор — for (ULiveLinkDataPreviewComponent* DataPreviewComponent : DataPreviewComponents)
144       Вызывает DataPreviewComponent->DestroyComponent()
147     Перебор — for (FLiveLinkSubjectName Subject : Subjects)
149       Если (LiveLinkClient.IsSubjectEnabled(Subject))
151         Объявляет — ULiveLinkDataPreviewComponent* DataPreviewComponent;
152         Записывает в DataPreviewComponent значение Cast<ULiveLinkDataPreviewComponent>(AddComponentByClass(ULiveLinkDataPreviewComponent::StaticClass(), false, FTransform::Identity, false))
154         Записывает в DataPreviewComponent->SubjectName значение Subject
155         Записывает в DataPreviewComponent->bEvaluateLiveLink значение bEvaluateLiveLink
156         Записывает в DataPreviewComponent->bDrawLabels значение bDrawLabels
158         Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(Subject, ULiveLinkAnimationRole::StaticClass()))
160           Если (UStaticMesh* StaticMesh = BoneMesh.LoadSynchronous())
162             Вызывает DataPreviewComponent->SetStaticMesh(StaticMesh)
163             Вызывает SetMaterialInstance(DataPreviewComponent)
165           Записывает в DataPreviewComponent->BoneVisualType значение ELiveLinkVisualBoneType::Bone
167         Иначе
167           Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(Subject, ULiveLinkLocatorRole::StaticClass()))
169             Если (UStaticMesh* StaticMesh = LocatorMesh.LoadSynchronous())
171               Вызывает DataPreviewComponent->SetStaticMesh(StaticMesh)
172               Вызывает SetMaterialInstance(DataPreviewComponent)
175           Иначе
175             Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(Subject, ULiveLinkCameraRole::StaticClass()))
178               Если (UStaticMesh* StaticMesh = CameraMesh.LoadSynchronous())
180                 Вызывает DataPreviewComponent->SetStaticMesh(StaticMesh)
181                 Вызывает SetMaterialInstance(DataPreviewComponent)
184             Иначе
184               Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(Subject, ULiveLinkTransformRole::StaticClass()))
186                 Операция — ;
187                 Если (UStaticMesh* StaticMesh = TransformMesh.LoadSynchronous())
189                   Вызывает DataPreviewComponent->SetStaticMesh(StaticMesh)
```

<a id="sym-73763"></a>

## ALiveLinkDataPreview::SetMaterialInstance

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreview.cpp, строка 199 · function

```
void ALiveLinkDataPreview::SetMaterialInstance(ULiveLinkDataPreviewComponent * InDataPreviewComponent)
```

AST · строки 199–216

```
201 Объявляет — UMaterialInterface* DebugMaterial = InDataPreviewComponent->GetMaterial(0);
202 Если (DebugMaterial)
204   Объявляет — UMaterialInstanceDynamic* DynamicMaterial = InDataPreviewComponent->CreateDynamicMaterialInstance(0, DebugMaterial);
205   Вызывает InDataPreviewComponent->SetMaterial(0, DynamicMaterial)
206   Вызывает DynamicMaterial->ClearParameterValues()
208   Объявляет — float Red01 = FMath::FRandRange(0.33,0.8);
209   Объявляет — float Green01 = FMath::FRandRange(0.33,0.8);
210   Объявляет — float Blue01 = FMath::FRandRange(0.33,0.8);
211   Объявляет — float Red02 = Red01 - Green01;
212   Объявляет — float Green02 = Green01 - Blue01;
213   Объявляет — float Blue02 = Green01 - Red01;
214   Вызывает DynamicMaterial->SetVectorParameterValue(FName(TEXT("Color")), FLinearColor(FMath::RandBool() ? Red01 : Red02, FMath::RandBool() ? Green01 : Green02, FMath::RandBool() ? Blue01 : Blue02, 1.0) )
```

<a id="sym-73764"></a>

## ULiveLinkDataPreviewComponent::ULiveLinkDataPreviewComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 17 · function

```
ULiveLinkDataPreviewComponent::ULiveLinkDataPreviewComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–25

```
18 Инициализирует — : bEvaluateLiveLink(true) , bDrawLabels(false) , bIsDirty(true)
22 Записывает в PrimaryComponentTick.bCanEverTick значение true
23 Записывает в bTickInEditor значение true
24 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PostUpdateWork
```

<a id="sym-73765"></a>

## ULiveLinkDataPreviewComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 27 · function

```
void ULiveLinkDataPreviewComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 27–110

```
29 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
32 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
34 Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient.GetSubjectRole_AnyThread(SubjectName);
36 Если (SubjectRole && !bIsDirty)
39   Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkAnimationRole::StaticClass()))
41     Если (LiveLinkClient.IsSubjectValid(SubjectName))
43       Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
44       Вызывает LiveLinkClient.EvaluateFrame_AnyThread(SubjectName, LiveLinkClient.GetSubjectRole_AnyThread(SubjectName), SubjectFrameData)
46       Объявляет — FLiveLinkSkeletonStaticData* SkeletonStaticData = SubjectFrameData.StaticData.Cast<FLiveLinkSkeletonStaticData>();
47       Объявляет — FLiveLinkAnimationFrameData* AnimationFrameData = SubjectFrameData.FrameData.Cast<FLiveLinkAnimationFrameData>();
48       Вызывает check(SkeletonStaticData)
49       Вызывает check(AnimationFrameData)
51       Вызывает CacheSkeletalAnimationData(SkeletonStaticData, AnimationFrameData)
53       Если (GetInstanceCount()<1)
55         Вызывает CreateInstances()
58       Если (bEvaluateLiveLink)
60         Выбор ветви — switch (BoneVisualType)
62           Ветка ELiveLinkVisualBoneType::Joint
64             Вызывает BatchUpdateInstancesTransforms(0, GetJointTransforms(), true, true, false)
65             Выходит из ближайшего цикла или switch — break;
67           Ветка ELiveLinkVisualBoneType::Bone
69             Вызывает BatchUpdateInstancesTransforms(0, GetBoneTransforms(), true, true, false)
70             Выходит из ближайшего цикла или switch — break;
77   Иначе
77     Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkLocatorRole::StaticClass()) && bEvaluateLiveLink)
80       Объявляет — TArray<FTransform> Transforms;
81       Объявляет — TArray<FVector> Locators = GetLocatorPositions();
83       Цикл — for (int32 i = 0; i < Locators.Num(); i++)
85         Объявляет — FVector Locator = Locators[i];
86         Объявляет — FTransform Transform = FTransform::Identity;
87         Вызывает Transform.SetTranslation(Locator)
88         Вызывает Transforms.Emplace(Transform * GetComponentTransform())
90       Вызывает BatchUpdateInstancesTransforms(0, Transforms, true, true, false)
93     Иначе
93       Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkTransformRole::StaticClass()) && bEvaluateLiveLink)
95         Вызывает BatchUpdateInstancesTransform(0,1,GetSingleTransform() * GetComponentTransform(),true,true,false)
97         Если (bDrawLabels)
99           Объявляет — FVector Location = (GetSingleTransform() * GetComponentTransform()).GetTranslation();
100           Объявляет — float Time = 1.0;
101           Объявляет — UWorld* World = GetWorld();
102           Вызывает DrawDebugString(World, Location, TEXT("this is some text"), GetOwner(), FColor::Red, Time, false, 1.0)
106 Если (bIsDirty)
108   Вызывает CreateInstances()
```

<a id="sym-73766"></a>

## ULiveLinkDataPreviewComponent::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 113 · function

```
void ULiveLinkDataPreviewComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 113–141

```
115 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
117 Если (PropertyChangedEvent.Property != nullptr)
119   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDataPreviewComponent, SubjectName))
121     Вызывает ClearInstances()
122     Записывает в bIsDirty значение true
124   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDataPreviewComponent, bEvaluateLiveLink))
126     Вызывает ClearInstances()
127     Записывает в bIsDirty значение true
129   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDataPreviewComponent, BoneVisualType))
131     Вызывает ClearInstances()
132     Записывает в bIsDirty значение true
134   Если (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(ULiveLinkDataPreviewComponent, bDrawLabels))
136     Вызывает ClearInstances()
137     Записывает в bIsDirty значение true
```

<a id="sym-73767"></a>

## ULiveLinkDataPreviewComponent::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 144 · function

```
void ULiveLinkDataPreviewComponent::OnRegister()
```

AST · строки 144–151

```
146 Вызывает Super::OnRegister()
148 Вызывает ClearInstances()
150 Записывает в bIsDirty значение true
```

<a id="sym-73768"></a>

## ULiveLinkDataPreviewComponent::OnUnregister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 153 · function

```
void ULiveLinkDataPreviewComponent::OnUnregister()
```

AST · строки 153–159

```
155 Вызывает Super::OnUnregister()
157 Вызывает ClearInstances()
```

<a id="sym-73769"></a>

## ULiveLinkDataPreviewComponent::GetTransformRootSpace

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 161 · function

```
void ULiveLinkDataPreviewComponent::GetTransformRootSpace(const int32 InTransformIndex,FTransform & OutTransform) const
```

AST · строки 161–201

```
164 Записывает в OutTransform значение FTransform::Identity
166 Если (IsValidTransformIndex(InTransformIndex, CachedAnimationData))
168   Объявляет — TPair<bool, FTransform>& RootSpaceCache = CachedRootSpaceTransforms[InTransformIndex];
169   Объявляет — bool bHasValidCache = RootSpaceCache.Key;
171   Если (bHasValidCache)
173     Записывает в OutTransform значение RootSpaceCache.Value
176   Иначе
178     Объявляет — const TArray<int32>& BoneParents = CachedSkeletonData.GetBoneParents();
179     Объявляет — int32 ParentIndex = BoneParents[InTransformIndex];
181     Объявляет — const FTransform& LocalSpaceTransform = CachedAnimationData.Transforms[InTransformIndex];
183     Объявляет — FTransform ParentRootSpaceTransform;
185     Если (InTransformIndex == 0 && CachedSkeletonData.BoneParents[0] == 0)
187       Записывает в ParentRootSpaceTransform значение FTransform::Identity
189     Иначе
191       Вызывает GetTransformRootSpace(ParentIndex, ParentRootSpaceTransform)
194     Записывает в OutTransform значение LocalSpaceTransform * ParentRootSpaceTransform
197     Записывает в RootSpaceCache.Key значение true
198     Записывает в RootSpaceCache.Value значение OutTransform
```

<a id="sym-73770"></a>

## ULiveLinkDataPreviewComponent::CreateInstances

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 204 · function

```
void ULiveLinkDataPreviewComponent::CreateInstances()
```

AST · строки 204–252

```
206 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
208 Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient.GetSubjectRole_AnyThread(SubjectName);
209 Если (SubjectRole)
212   Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkAnimationRole::StaticClass()))
214     Выбор ветви — switch (BoneVisualType)
216       Ветка ELiveLinkVisualBoneType::Joint
218         Вызывает AddInstances(GetJointTransforms(), false, true, false)
219         Выходит из ближайшего цикла или switch — break;
221       Ветка ELiveLinkVisualBoneType::Bone
223         Вызывает AddInstances(GetBoneTransforms(), false, true, false)
224         Выходит из ближайшего цикла или switch — break;
227     Вызывает UE_LOGF(LogLiveLink, Display, "Created Instances %d", GetInstanceCount())
228     Вызывает UE_LOGF(LogLiveLink, Display, "Created Instances %ls", bIsDirty ? TEXT("true") : TEXT("false") )
229     Записывает в bIsDirty значение false
231   Иначе
231     Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkLocatorRole::StaticClass()))
233       Объявляет — TArray<FTransform> Transforms;
234       Объявляет — TArray<FVector> Locators = GetLocatorPositions();
236       Цикл — for (int32 i = 0; i < Locators.Num(); i++)
238         Объявляет — FVector Locator = Locators[i];
239         Объявляет — FTransform Transform = FTransform::Identity;
240         Вызывает Transform.SetTranslation(Locator)
241         Вызывает Transforms.Emplace(Transform * GetComponentTransform())
243       Вызывает AddInstances(Transforms, false, true, false)
244       Записывает в bIsDirty значение false
246     Иначе
246       Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkTransformRole::StaticClass()))
248         Вызывает AddInstance(GetSingleTransform() * GetComponentTransform(),true)
249         Записывает в bIsDirty значение false
```

<a id="sym-73771"></a>

## ULiveLinkDataPreviewComponent::GetBoneTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 255 · function

```
TArray<FTransform> ULiveLinkDataPreviewComponent::GetBoneTransforms() const
```

AST · строки 255–282

```
257 Объявляет — TArray<FTransform> JointTransforms;
259 Объявляет — FTransform BoneTransform;
260 Объявляет — FTransform ParentBoneTransform;
261 Объявляет — double BoneLength;
262 Объявляет — FVector Aim = FVector( 0, 0, 1);
264 Объявляет — const TArray<FTransform> BoneTransforms = CachedAnimationData.Transforms;
265 Объявляет — const TArray<int32> BoneParents = CachedSkeletonData.BoneParents;
268 Цикл — for (int32 i=0; i < CachedSkeletonData.BoneNames.Num(); i++)
270   Вызывает GetTransformRootSpace(i, BoneTransform)
271   Записывает в BoneTransform значение BoneTransform * GetComponentTransform()
272   Вызывает GetTransformRootSpace(CachedSkeletonData.BoneParents[i],ParentBoneTransform)
273   Записывает в ParentBoneTransform значение ParentBoneTransform * GetComponentTransform()
275   Записывает в BoneLength значение FVector::Distance(BoneTransform.GetTranslation(), ParentBoneTransform.GetTranslation())
276   Вызывает BoneTransform.SetScale3D(FVector(1, 1, BoneLength))
277   Объявляет — FQuat DiffRotation = AnimationCore::SolveAim(BoneTransform, ParentBoneTransform.GetLocation(), Aim.GetSafeNormal(), false, FVector(1, 1, 1), float(0));
278   Вызывает BoneTransform.SetRotation(DiffRotation)
279   Вызывает JointTransforms.Add(BoneTransform)
281 Возвращает JointTransforms
```

<a id="sym-73772"></a>

## ULiveLinkDataPreviewComponent::GetJointTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 285 · function

```
TArray<FTransform> ULiveLinkDataPreviewComponent::GetJointTransforms() const
```

AST · строки 285–300

```
287 Объявляет — TArray<FTransform> BoneTransforms;
290 Объявляет — int32 i = 0;
291 Объявляет — FTransform BoneTransform;
293 Цикл — for (i=0 ; i < CachedSkeletonData.BoneNames.Num() ; i++)
295   Вызывает GetTransformRootSpace(i, BoneTransform)
296   Записывает в BoneTransform значение BoneTransform * GetComponentTransform()
297   Вызывает BoneTransforms.Add(BoneTransform)
299 Возвращает BoneTransforms
```

<a id="sym-73773"></a>

## ULiveLinkDataPreviewComponent::GetLocatorPositions

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 303 · function

```
TArray<FVector> ULiveLinkDataPreviewComponent::GetLocatorPositions() const
```

AST · строки 303–334

```
305 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
307 Объявляет — TArray<FVector> MarkerPostions;
309 Объявляет — TSubclassOf<ULiveLinkRole> SubjectRole = LiveLinkClient.GetSubjectRole_AnyThread(SubjectName);
310 Если (SubjectRole)
312   Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkLocatorRole::StaticClass()))
314     Если (LiveLinkClient.IsSubjectValid(SubjectName))
316       Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
317       Вызывает LiveLinkClient.EvaluateFrame_AnyThread(SubjectName, LiveLinkClient.GetSubjectRole_AnyThread(SubjectName), SubjectFrameData)
319       Объявляет — const FLiveLinkLocatorStaticData* MarkerStaticData = SubjectFrameData.StaticData.Cast<FLiveLinkLocatorStaticData>();
320       Объявляет — const FLiveLinkLocatorFrameData* MarkerFrameData = SubjectFrameData.FrameData.Cast<FLiveLinkLocatorFrameData>();
321       Вызывает check(MarkerStaticData)
322       Вызывает check(MarkerFrameData)
324       Если (MarkerFrameData->Locators.Num() > 0)
326         Объявляет — TArray<FVector> MarkerPositions = MarkerFrameData->Locators;
327         Возвращает MarkerFrameData->Locators
333 Возвращает MarkerPostions
```

<a id="sym-73774"></a>

## ULiveLinkDataPreviewComponent::GetSingleTransform

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 337 · function

```
FTransform ULiveLinkDataPreviewComponent::GetSingleTransform() const
```

AST · строки 337–356

```
339 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
341 Объявляет — FTransform Transform;
343 Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(SubjectName, ULiveLinkTransformRole::StaticClass()))
345   Если (LiveLinkClient.IsSubjectValid(SubjectName))
347     Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
348     Вызывает LiveLinkClient.EvaluateFrame_AnyThread(SubjectName, LiveLinkClient.GetSubjectRole_AnyThread(SubjectName), SubjectFrameData)
349     Объявляет — const FLiveLinkTransformFrameData* TransformFrameData = SubjectFrameData.FrameData.Cast<FLiveLinkTransformFrameData>();
350     Записывает в Transform значение TransformFrameData->Transform
355 Возвращает Transform
```

<a id="sym-73775"></a>

## ULiveLinkDataPreviewComponent::CacheSkeletalAnimationData

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 359 · function

```
void ULiveLinkDataPreviewComponent::CacheSkeletalAnimationData(const FLiveLinkSkeletonStaticData * InStaticData,const FLiveLinkAnimationFrameData * InFrameData)
```

AST · строки 359–377

```
362 Записывает в CachedSkeletonData значение *InStaticData
363 Записывает в CachedAnimationData значение *InFrameData
365 Объявляет — const int32 NumTransforms = InFrameData->Transforms.Num();
366 Вызывает check(InStaticData->BoneNames.Num() == NumTransforms)
367 Вызывает check(InStaticData->BoneParents.Num() == NumTransforms)
368 Вызывает check(InStaticData->PropertyNames.Num() == InFrameData->PropertyValues.Num())
369 Вызывает CachedRootSpaceTransforms.SetNum(NumTransforms)
370 Вызывает CachedChildTransformIndices.SetNum(NumTransforms)
371 Цикл — for (int32 i = 0; i < NumTransforms; ++i)
373   Записывает в CachedRootSpaceTransforms[i].Key значение false
374   Записывает в CachedChildTransformIndices[i].Key значение false
```

<a id="sym-73776"></a>

## ULiveLinkDataPreviewComponent::IsValidTransformIndex

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkDataPreviewComponent.cpp, строка 380 · function

```
bool ULiveLinkDataPreviewComponent::IsValidTransformIndex(int32 InTransformIndex,FLiveLinkAnimationFrameData InAnimData)
```

AST · строки 380–383

```
382 Возвращает (InTransformIndex >= 0) && (InTransformIndex < InAnimData.Transforms.Num())
```

<a id="sym-73777"></a>

## ULiveLinkMarkerVisualizer::ULiveLinkMarkerVisualizer

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 16 · function

```
ULiveLinkMarkerVisualizer::ULiveLinkMarkerVisualizer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–26

```
18 Записывает в PrimaryComponentTick.bCanEverTick значение true
19 Записывает в bTickInEditor значение true
20 Записывает в PrimaryComponentTick.TickGroup значение ETickingGroup::TG_PostUpdateWork
21 Записывает в bDrawLabels значение false
22 Записывает в XAxisSign значение EAxisSign::Positive
23 Записывает в YAxisSign значение EAxisSign::Positive
24 Записывает в bEvaluateLiveLink значение true
```

<a id="sym-73778"></a>

## ULiveLinkMarkerVisualizer::~ULiveLinkMarkerVisualizer

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 28 · function

```
ULiveLinkMarkerVisualizer::~ULiveLinkMarkerVisualizer()
```

AST · строки 28–31

```
29 Пустое тело функции.
```

<a id="sym-73779"></a>

## ULiveLinkMarkerVisualizer::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 33 · function

```
void ULiveLinkMarkerVisualizer::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 33–52

```
35 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
38 Если (GetInstanceCount() == 0)
40   Вызывает AddInstances(GetMarkerTransforms(), true,true,false)
43 Если (bEvaluateLiveLink)
45   Вызывает BatchUpdateInstancesTransforms(0, GetMarkerTransforms(), true,true,false)
48 Если (bDrawLabels)
50   Вызывает DrawLabels(MarkerLabels)
```

<a id="sym-73780"></a>

## ULiveLinkMarkerVisualizer::GetMarkerTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 54 · function

```
TArray<FTransform> ULiveLinkMarkerVisualizer::GetMarkerTransforms()
```

AST с фрагментами · строки 54–115

```
56 Объявляет — FLiveLinkSubjectFrameData SubjectFrameData;
58 Объявляет — ILiveLinkClient& LiveLinkClient = IModularFeatures::Get().GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
60 Вызывает LiveLinkClient.EvaluateFrame_AnyThread(LiveLinkSubject, LiveLinkClient.GetSubjectRole_AnyThread(LiveLinkSubject), SubjectFrameData)
62 Объявляет — const FLiveLinkBaseFrameData* MarkerData = SubjectFrameData.FrameData.GetBaseData();
63 Объявляет — const FLiveLinkBaseStaticData* MarkerNames = SubjectFrameData.StaticData.GetBaseData();
67 Если (MarkerData)
70   Если (MarkerNames->PropertyNames.Num() != MarkerData->PropertyValues.Num())
72     Вызывает UE_LOGF(LogLiveLink, Warning, "LiveLnk data not valid - length of property values does not match length of property names")
73     Возвращает MarkerLocations
76   Вызывает MarkerLocations.Empty()
78   Объявляет — const TArray<float>& LocationValues = MarkerData->PropertyValues;
79   Объявляет — float XScale = GetAxisSign(XAxisSign);
80   Объявляет — float YScale = GetAxisSign(YAxisSign);
81   Объявляет — FTransform MarkerTransform;
82   Объявляет — AActor* OwnerActor = GetOwner();
83   Объявляет — AActor* AttachedParent = GetOwner()->GetAttachParentActor();
85   Если (LiveLinkClient.GetSubjectRole_AnyThread(LiveLinkSubject) == ULiveLinkAnimationRole::StaticClass())
87     Цикл — for ( int i=0; i < MarkerData->PropertyValues.Num(); i = i + 3)
89       Записывает в MarkerTransform значение FTransform(FVector(LocationValues[i], LocationValues[i+1], LocationValues[i+2])) * FTransform(FRotator(0,0,0), FVector(0,0,0),FVector(XScale,YScale,1))
90       Записывает в MarkerTransform значение MarkerTransform * OwnerActor->GetActorTransform()
92       Вызывает MarkerLocations.Add(MarkerTransform)
95   Иначе
97     Цикл — for ( int i=0; i < MarkerData->PropertyValues.Num(); i = i + 3)
99       Если (AttachedParent!=nullptr)
101         Записывает в MarkerTransform значение FTransform(FVector(LocationValues[i], LocationValues[i+1], LocationValues[i+2])) * FTransform(FRotator(0,0,0), FVector(0,0,0),FVector(XScale,YScale,1))
102         Записывает в MarkerTransform значение MarkerTransform * AttachedParent->GetActorTransform()
103         Вызывает MarkerLocations.Add(MarkerTransform)
105       Иначе
107         Записывает в MarkerTransform значение FTransform(FVector(LocationValues[i], LocationValues[i+1], LocationValues[i+2])) * FTransform(FRotator(0,0,0), FVector(0,0,0),FVector(XScale,YScale,1))
108         Вызывает MarkerLocations.Add(MarkerTransform)
114 Возвращает MarkerLocations
```

<a id="sym-73781"></a>

## ULiveLinkMarkerVisualizer::DrawLabels

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 117 · function

```
void ULiveLinkMarkerVisualizer::DrawLabels(TArray<FName> Labels)
```

AST · строки 117–120

```
118 Пустое тело функции.
```

<a id="sym-73782"></a>

## ULiveLinkMarkerVisualizer::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 122 · function

```
void ULiveLinkMarkerVisualizer::OnRegister()
```

AST · строки 122–129

```
124 Вызывает Super::OnRegister()
128 Вызывает AddInstances(GetMarkerTransforms(), true,true,false)
```

<a id="sym-73783"></a>

## ULiveLinkMarkerVisualizer::OnUnregister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.cpp, строка 131 · function

```
void ULiveLinkMarkerVisualizer::OnUnregister()
```

AST · строки 131–136

```
133 Вызывает Super::OnUnregister()
135 Вызывает ClearInstances()
```

<a id="sym-73784"></a>

## ULiveLinkMarkerVisualizer::ULiveLinkMarkerVisualizer

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 35 · prototype

```
UE_API ULiveLinkMarkerVisualizer::ULiveLinkMarkerVisualizer(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0074.md#sym-73777)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-73785"></a>

## ULiveLinkMarkerVisualizer::~ULiveLinkMarkerVisualizer

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 38 · prototype

```
UE_API ULiveLinkMarkerVisualizer::~ULiveLinkMarkerVisualizer()
```

[Разбор связанной реализации](symbols-0074.md#sym-73778)

Комментарий исходника

```
Destructor
```

<a id="sym-73786"></a>

## ULiveLinkMarkerVisualizer::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 41 · prototype

```
UE_API void ULiveLinkMarkerVisualizer::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0074.md#sym-73779)

Комментарий исходника

```
Called every frame
```

<a id="sym-73787"></a>

## ULiveLinkMarkerVisualizer::GetMarkerTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 44 · prototype

```
UE_API TArray<FTransform> ULiveLinkMarkerVisualizer::GetMarkerTransforms()
```

[Разбор связанной реализации](symbols-0074.md#sym-73780)

Комментарий исходника

```
Get marker transforms defined in mocap tracking space
```

<a id="sym-73788"></a>

## ULiveLinkMarkerVisualizer::DrawLabels

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 46 · prototype

```
UE_API void ULiveLinkMarkerVisualizer::DrawLabels(TArray<FName> Labels)
```

[Разбор связанной реализации](symbols-0074.md#sym-73781)

<a id="sym-73789"></a>

## ULiveLinkMarkerVisualizer::OnRegister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 78 · prototype

```
UE_API void ULiveLinkMarkerVisualizer::OnRegister()
```

[Разбор связанной реализации](symbols-0074.md#sym-73782)

<a id="sym-73790"></a>

## ULiveLinkMarkerVisualizer::OnUnregister

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 79 · prototype

```
UE_API void ULiveLinkMarkerVisualizer::OnUnregister()
```

[Разбор связанной реализации](symbols-0074.md#sym-73783)

<a id="sym-73791"></a>

## ULiveLinkMarkerVisualizer::GetAxisSign

Plugins/Animation/LiveLink/Source/LiveLink/Private/Visualizers/LiveLinkMarkerVisualizer.h, строка 85 · function

```
float ULiveLinkMarkerVisualizer::GetAxisSign(EAxisSign AxisSign)
```

AST · строки 85–89

```
87 Выбор ветви — switch (AxisSign)
88   Ветка EAxisSign::Positive
88     Возвращает 1.0f
88   Ветка EAxisSign::Negative
88     Возвращает -1.0f
88   Ветка default
88     Возвращает 1.0f
```

<a id="sym-73792"></a>

## FClockOffsetEstimatorRamp::GetEstimatedOffset

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 18 · prototype

```
double FClockOffsetEstimatorRamp::GetEstimatedOffset() const
```

[Разбор связанной реализации](symbols-0073.md#sym-72993)

Комментарий исходника

```
Get current estimated offset between the two tracked clocks
```

<a id="sym-73793"></a>

## FClockOffsetEstimatorRamp::UpdateEstimation

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 21 · prototype

```
void FClockOffsetEstimatorRamp::UpdateEstimation(double Atime,double Btime)
```

[Разбор связанной реализации](symbols-0073.md#sym-72994)

Комментарий исходника

```
Update the current time offset estimation with a new data sample
```

<a id="sym-73794"></a>

## FClockOffsetEstimatorRamp::SetRequiredConsecutiveBigError

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 24 · prototype

```
void FClockOffsetEstimatorRamp::SetRequiredConsecutiveBigError(int32 NewCount)
```

[Разбор связанной реализации](symbols-0073.md#sym-72995)

Комментарий исходника

```
Set required consecutive big errors to clamp
```

<a id="sym-73795"></a>

## FClockOffsetEstimatorRamp::SetMaxAllowedEstimationError

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 27 · prototype

```
void FClockOffsetEstimatorRamp::SetMaxAllowedEstimationError(double NewValue)
```

[Разбор связанной реализации](symbols-0073.md#sym-72996)

Комментарий исходника

```
Set maximum allowed estimation error before looking to clamp
```

<a id="sym-73796"></a>

## FClockOffsetEstimatorRamp::SetCorrectionStep

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 30 · prototype

```
void FClockOffsetEstimatorRamp::SetCorrectionStep(double NewValue)
```

[Разбор связанной реализации](symbols-0073.md#sym-72997)

Комментарий исходника

```
Sets incremental correction step
```

<a id="sym-73797"></a>

## FClockOffsetEstimatorRamp::Reset

Plugins/Animation/LiveLink/Source/LiveLink/Public/ClockOffsetEstimatorRamp.h, строка 33 · prototype

```
void FClockOffsetEstimatorRamp::Reset()
```

[Разбор связанной реализации](symbols-0073.md#sym-72998)

Комментарий исходника

```
Puts back the estimator in its initial state
```

<a id="sym-73798"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 22 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnLiveLinkShouldDisplaySource,UClass *,FProviderPollResultPtr)
```

Явное объявление · строки 22–22

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnLiveLinkShouldDisplaySource,UClass *,FProviderPollResultPtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-73799"></a>

## ILiveLinkModule::Get

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 37 · function

```
ILiveLinkModule & ILiveLinkModule::Get()
```

Границы Ctags · строки 37–45

```
39 Ветка препроцессора — #if PLATFORM_IOS
40   Объявляет — static ILiveLinkModule& LiveLinkModule = FModuleManager::LoadModuleChecked<ILiveLinkModule>("LiveLink");
41   Возвращает LiveLinkModule
42   Ветка препроцессора — #else
43     Возвращает FModuleManager::LoadModuleChecked<ILiveLinkModule>("LiveLink")
```

<a id="sym-73800"></a>

## ILiveLinkModule::GetStyle

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 47 · prototype

```
TSharedPtr<FSlateStyleSet> ILiveLinkModule::GetStyle()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73801"></a>

## ILiveLinkModule::GetHeartbeatEmitter

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 48 · prototype

```
FLiveLinkHeartbeatEmitter & ILiveLinkModule::GetHeartbeatEmitter()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73802"></a>

## ILiveLinkModule::GetMessageBusDiscoveryManager

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 50 · prototype

```
FLiveLinkMessageBusDiscoveryManager & ILiveLinkModule::GetMessageBusDiscoveryManager()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73803"></a>

## ILiveLinkModule::RegisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 59 · prototype

```
FDelegateHandle ILiveLinkModule::RegisterMessageBusSourceFilter(const FOnLiveLinkShouldDisplaySource & SourceFilter)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73804"></a>

## ILiveLinkModule::UnregisterMessageBusSourceFilter

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 65 · prototype

```
void ILiveLinkModule::UnregisterMessageBusSourceFilter(FDelegateHandle Handle)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73805"></a>

## ILiveLinkModule::GetSourceFilters

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 70 · prototype

```
const TMap<FDelegateHandle,FOnLiveLinkShouldDisplaySource> & ILiveLinkModule::GetSourceFilters() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73806"></a>

## ILiveLinkModule::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 72 · prototype

```
ILiveLinkModule::DECLARE_TS_MULTICAST_DELEGATE_ThreeParams(FOnSubjectOutboundNameModified,const FLiveLinkSubjectKey &,const FString &,const FString &)
```

[Одноимённые определения макроса](macros.md#macro-378)

<a id="sym-73807"></a>

## ILiveLinkModule::OnSubjectOutboundNameModified

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 74 · prototype

```
FOnSubjectOutboundNameModified & ILiveLinkModule::OnSubjectOutboundNameModified()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-73808"></a>

## ILiveLinkModule::~ILiveLinkModule

Plugins/Animation/LiveLink/Source/LiveLink/Public/ILiveLinkModule.h, строка 78 · prototype

```
ILiveLinkModule::~ILiveLinkModule()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-73809"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FLiveLinkAnimationFrameInterpolationProcessorWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 23 · prototype

```
ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::FLiveLinkAnimationFrameInterpolationProcessorWorker(bool bInterpolatePropertyValues)
```

[Разбор связанной реализации](symbols-0074.md#sym-73004)

<a id="sym-73810"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 25 · prototype

```
TSubclassOf<ULiveLinkRole> ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73005)

<a id="sym-73811"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 26 · prototype

```
void ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate(double InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73006)

<a id="sym-73812"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 27 · prototype

```
void ULiveLinkAnimationFrameInterpolationProcessor::FLiveLinkAnimationFrameInterpolationProcessorWorker::Interpolate(const FQualifiedFrameTime & InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73007)

<a id="sym-73813"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 31 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkAnimationFrameInterpolationProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73008)

<a id="sym-73814"></a>

## ULiveLinkAnimationFrameInterpolationProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkAnimationFrameInterpolateProcessor.h, строка 32 · prototype

```
UE_API ULiveLinkFrameInterpolationProcessor::FWorkerSharedPtr ULiveLinkAnimationFrameInterpolationProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73009)

<a id="sym-73815"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FLiveLinkBasicFrameInterpolationProcessorWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 23 · prototype

```
UE_API ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FLiveLinkBasicFrameInterpolationProcessorWorker(bool bInterpolatePropertyValues)
```

[Разбор связанной реализации](symbols-0074.md#sym-73012)

<a id="sym-73816"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 25 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73013)

<a id="sym-73817"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 27 · prototype

```
UE_API void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate(double InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73022)

<a id="sym-73818"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 28 · prototype

```
UE_API void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::Interpolate(const FQualifiedFrameTime & InTime,const FLiveLinkStaticDataStruct & InStaticData,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,FLiveLinkSubjectFrameData & OutBlendedFrame,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73023)

<a id="sym-73819"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GenericInterpolate

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 38 · prototype

```
UE_API void ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GenericInterpolate(double InBlendFactor,const FGenericInterpolateOptions & Options,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB,FLiveLinkFrameDataStruct & OutBlendedFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73024)

<a id="sym-73820"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 39 · prototype

```
UE_API double ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor(double InTime,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB)
```

[Разбор связанной реализации](symbols-0074.md#sym-73025)

<a id="sym-73821"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 40 · prototype

```
UE_API double ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::GetBlendFactor(FQualifiedFrameTime InTime,const FLiveLinkFrameDataStruct & FrameDataA,const FLiveLinkFrameDataStruct & FrameDataB)
```

[Разбор связанной реализации](symbols-0074.md#sym-73026)

<a id="sym-73822"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 41 · prototype

```
UE_API bool ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex(double InTime,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,int32 & OutFrameIndexA,int32 & OutFrameIndexB,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73027)

<a id="sym-73823"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 42 · prototype

```
UE_API bool ULiveLinkBasicFrameInterpolationProcessor::FLiveLinkBasicFrameInterpolationProcessorWorker::FindInterpolateIndex(FQualifiedFrameTime InTime,const TArray<FLiveLinkFrameDataStruct> & InSourceFrames,int32 & OutFrameIndexA,int32 & OutFrameIndexB,FLiveLinkInterpolationInfo & OutInterpolationInfo)
```

[Разбор связанной реализации](symbols-0074.md#sym-73028)

<a id="sym-73824"></a>

## ULiveLinkBasicFrameInterpolationProcessor::GetRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 49 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkBasicFrameInterpolationProcessor::GetRole() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73010)

<a id="sym-73825"></a>

## ULiveLinkBasicFrameInterpolationProcessor::FetchWorker

Plugins/Animation/LiveLink/Source/LiveLink/Public/InterpolationProcessor/LiveLinkBasicFrameInterpolateProcessor.h, строка 50 · prototype

```
UE_API ULiveLinkFrameInterpolationProcessor::FWorkerSharedPtr ULiveLinkBasicFrameInterpolationProcessor::FetchWorker()
```

[Разбор связанной реализации](symbols-0074.md#sym-73011)

<a id="sym-73826"></a>

## ULiveLinkAnimationVirtualSubject::ULiveLinkAnimationVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 35 · prototype

```
UE_API ULiveLinkAnimationVirtualSubject::ULiveLinkAnimationVirtualSubject()
```

[Разбор связанной реализации](symbols-0074.md#sym-73031)

<a id="sym-73827"></a>

## ULiveLinkAnimationVirtualSubject::Update

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 37 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::Update()
```

[Разбор связанной реализации](symbols-0074.md#sym-73032)

<a id="sym-73828"></a>

## ULiveLinkAnimationVirtualSubject::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 41 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73043)

<a id="sym-73829"></a>

## ULiveLinkAnimationVirtualSubject::AreSubjectsValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 47 · prototype

```
UE_API bool ULiveLinkAnimationVirtualSubject::AreSubjectsValid(const TArray<FLiveLinkSubjectKey> & InActiveSubjects) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73033)

Комментарий исходника

```
Validates current source subjects
```

<a id="sym-73830"></a>

## ULiveLinkAnimationVirtualSubject::BuildSubjectSnapshot

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 49 · prototype

```
UE_API bool ULiveLinkAnimationVirtualSubject::BuildSubjectSnapshot(TArray<FLiveLinkSubjectFrameData> & OutSnapshot)
```

[Разбор связанной реализации](symbols-0074.md#sym-73035)

<a id="sym-73831"></a>

## ULiveLinkAnimationVirtualSubject::BuildSkeleton

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 52 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::BuildSkeleton(const TArray<FLiveLinkSubjectFrameData> & InSubjectSnapshots)
```

[Разбор связанной реализации](symbols-0074.md#sym-73036)

Комментарий исходника

```
Builds a new ref skeleton based on the current subject state(can early out if ref skeleton is already up to date)
```

<a id="sym-73832"></a>

## ULiveLinkAnimationVirtualSubject::BuildFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 54 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::BuildFrame(const TArray<FLiveLinkSubjectFrameData> & InSubjectSnapshots)
```

[Разбор связанной реализации](symbols-0074.md#sym-73037)

<a id="sym-73833"></a>

## ULiveLinkAnimationVirtualSubject::PostSkeletonRebuild

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 57 · function

```
void ULiveLinkAnimationVirtualSubject::PostSkeletonRebuild()
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-73834"></a>

## ULiveLinkAnimationVirtualSubject::DoesSkeletonNeedRebuilding

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 60 · prototype

```
UE_API bool ULiveLinkAnimationVirtualSubject::DoesSkeletonNeedRebuilding() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73042)

Комментарий исходника

```
Tests to see if current ref skeleton is up to data
```

<a id="sym-73835"></a>

## ULiveLinkAnimationVirtualSubject::SortSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 64 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::SortSubjects()
```

[Разбор связанной реализации](symbols-0074.md#sym-73038)

Комментарий исходника

```
Sort the subjects according to the dependencies introduced by the attachments.
```

<a id="sym-73836"></a>

## ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 67 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForStaticData(TArray<int32> & InOutBoneParents)
```

[Разбор связанной реализации](symbols-0074.md#sym-73040)

Комментарий исходника

```
Build the ChildBonesInfo list from the specified attachments.
```

<a id="sym-73837"></a>

## ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 70 · prototype

```
UE_API void ULiveLinkAnimationVirtualSubject::ProcessAttachmentsForFrameData(struct FLiveLinkAnimationFrameData * SnapshotFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73041)

Комментарий исходника

```
Apply transform offsets generated by the attachments to the frame data.
```

<a id="sym-73838"></a>

## ULiveLinkAnimationVirtualSubject::GetState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkAnimationVirtualSubject.h, строка 73 · function

```
ELiveLinkSubjectState ULiveLinkAnimationVirtualSubject::GetState() const
```

AST · строки 73–91

```
75 Если (IsPaused())
77   Возвращает ELiveLinkSubjectState::Paused
79 Иначе
79   Если (!bLastSnapshotIsComplete)
81     Возвращает ELiveLinkSubjectState::InvalidOrDisabled
83   Иначе
83     Если (HasValidFrameSnapshot())
85       Возвращает ELiveLinkSubjectState::Connected
87     Иначе
89       Возвращает ELiveLinkSubjectState::InvalidOrDisabled
```

<a id="sym-73839"></a>

## ULiveLinkBlueprintLibrary::GetPropertyValue

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 37 · prototype

```
bool ULiveLinkBlueprintLibrary::GetPropertyValue(FLiveLinkBasicBlueprintData & BasicData,FName PropertyName,float & Value)
```

[Разбор связанной реализации](symbols-0074.md#sym-73044)

Комментарий исходника

```
Returns the value of a property stored in the Subject Frame
```

<a id="sym-73840"></a>

## ULiveLinkBlueprintLibrary::GetCurves

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 43 · prototype

```
void ULiveLinkBlueprintLibrary::GetCurves(FSubjectFrameHandle & SubjectFrameHandle,TMap<FName,float> & Curves)
```

[Разбор связанной реализации](symbols-0074.md#sym-73045)

Комментарий исходника

```
Returns the float curves stored in the Subject Frame as a map
```

<a id="sym-73841"></a>

## ULiveLinkBlueprintLibrary::NumberOfTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 47 · prototype

```
int ULiveLinkBlueprintLibrary::NumberOfTransforms(FSubjectFrameHandle & SubjectFrameHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73046)

Комментарий исходника

```
Returns the number of Transforms stored in the Subject Frame
```

<a id="sym-73842"></a>

## ULiveLinkBlueprintLibrary::TransformNames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 51 · prototype

```
void ULiveLinkBlueprintLibrary::TransformNames(FSubjectFrameHandle & SubjectFrameHandle,TArray<FName> & TransformNames)
```

[Разбор связанной реализации](symbols-0074.md#sym-73047)

Комментарий исходника

```
Returns an array of Transform Names stored in the Subject Frame
```

<a id="sym-73843"></a>

## ULiveLinkBlueprintLibrary::GetRootTransform

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 55 · prototype

```
void ULiveLinkBlueprintLibrary::GetRootTransform(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkTransform & LiveLinkTransform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73048)

Комментарий исходника

```
Returns the Root Transform for the Subject Frame as a LiveLink Transform or the Identity if there are no transforms.
```

<a id="sym-73844"></a>

## ULiveLinkBlueprintLibrary::GetTransformByIndex

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 59 · prototype

```
void ULiveLinkBlueprintLibrary::GetTransformByIndex(FSubjectFrameHandle & SubjectFrameHandle,int TransformIndex,FLiveLinkTransform & LiveLinkTransform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73049)

Комментарий исходника

```
Returns the LiveLink Transform stored in a Subject Frame at a given index. Returns an Identity transform if Transform Index is invalid.
```

<a id="sym-73845"></a>

## ULiveLinkBlueprintLibrary::GetTransformByName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 63 · prototype

```
void ULiveLinkBlueprintLibrary::GetTransformByName(FSubjectFrameHandle & SubjectFrameHandle,FName TransformName,FLiveLinkTransform & LiveLinkTransform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73050)

Комментарий исходника

```
Returns the LiveLink Transform stored in a Subject Frame with a given name. Returns an Identity transform if Transform Name is invalid.
```

<a id="sym-73846"></a>

## ULiveLinkBlueprintLibrary::GetMetadata

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 67 · prototype

```
void ULiveLinkBlueprintLibrary::GetMetadata(FSubjectFrameHandle & SubjectFrameHandle,FSubjectMetadata & Metadata)
```

[Разбор связанной реализации](symbols-0074.md#sym-73051)

Комментарий исходника

```
Returns the Subject Metadata structure stored in the Subject Frame
```

<a id="sym-73847"></a>

## ULiveLinkBlueprintLibrary::GetBasicData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 71 · prototype

```
void ULiveLinkBlueprintLibrary::GetBasicData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkBasicBlueprintData & BasicBlueprintData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73052)

Комментарий исходника

```
Returns the Subject base structure stored in the Subject Frame
```

<a id="sym-73848"></a>

## ULiveLinkBlueprintLibrary::GetAnimationStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 75 · prototype

```
bool ULiveLinkBlueprintLibrary::GetAnimationStaticData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkSkeletonStaticData & AnimationStaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73053)

Комментарий исходника

```
Returns the Subject's static data stored in the Subject Frame. Returns false if no valid data found.
```

<a id="sym-73849"></a>

## ULiveLinkBlueprintLibrary::GetAnimationFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 79 · prototype

```
bool ULiveLinkBlueprintLibrary::GetAnimationFrameData(FSubjectFrameHandle & SubjectFrameHandle,FLiveLinkAnimationFrameData & AnimationFrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73054)

Комментарий исходника

```
Returns the Subject's frame data stored in the Subject Frame. Returns false if no valid data found.
```

<a id="sym-73850"></a>

## ULiveLinkBlueprintLibrary::TransformName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 85 · prototype

```
void ULiveLinkBlueprintLibrary::TransformName(FLiveLinkTransform & LiveLinkTransform,FName & Name)
```

[Разбор связанной реализации](symbols-0074.md#sym-73055)

Комментарий исходника

```
Returns the Name of a given LiveLink Transform
```

<a id="sym-73851"></a>

## ULiveLinkBlueprintLibrary::ParentBoneSpaceTransform

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 89 · prototype

```
void ULiveLinkBlueprintLibrary::ParentBoneSpaceTransform(FLiveLinkTransform & LiveLinkTransform,FTransform & Transform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73056)

Комментарий исходника

```
Returns the Transform value in Parent Space for a given LiveLink Transform
```

<a id="sym-73852"></a>

## ULiveLinkBlueprintLibrary::ComponentSpaceTransform

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 93 · prototype

```
void ULiveLinkBlueprintLibrary::ComponentSpaceTransform(FLiveLinkTransform & LiveLinkTransform,FTransform & Transform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73057)

Комментарий исходника

```
Returns the Transform value in Root Space for a given LiveLink Transform
```

<a id="sym-73853"></a>

## ULiveLinkBlueprintLibrary::HasParent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 97 · prototype

```
bool ULiveLinkBlueprintLibrary::HasParent(FLiveLinkTransform & LiveLinkTransform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73058)

Комментарий исходника

```
Returns whether a given LiveLink Transform has a parent transform
```

<a id="sym-73854"></a>

## ULiveLinkBlueprintLibrary::GetParent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 101 · prototype

```
void ULiveLinkBlueprintLibrary::GetParent(FLiveLinkTransform & LiveLinkTransform,FLiveLinkTransform & Parent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73059)

Комментарий исходника

```
Returns the Parent LiveLink Transform if one exists or an Identity transform if no parent exists
```

<a id="sym-73855"></a>

## ULiveLinkBlueprintLibrary::ChildCount

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 105 · prototype

```
int ULiveLinkBlueprintLibrary::ChildCount(FLiveLinkTransform & LiveLinkTransform)
```

[Разбор связанной реализации](symbols-0074.md#sym-73060)

Комментарий исходника

```
Returns the number of Children for a given LiveLink Transform
```

<a id="sym-73856"></a>

## ULiveLinkBlueprintLibrary::GetChildren

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 109 · prototype

```
void ULiveLinkBlueprintLibrary::GetChildren(FLiveLinkTransform & LiveLinkTransform,TArray<FLiveLinkTransform> & Children)
```

[Разбор связанной реализации](symbols-0074.md#sym-73061)

Комментарий исходника

```
Returns an array of Child LiveLink Transforms for a given LiveLink Transform
```

<a id="sym-73857"></a>

## ULiveLinkBlueprintLibrary::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 115 · prototype

```
bool ULiveLinkBlueprintLibrary::IsSourceStillValid(FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73062)

Комментарий исходника

```
Checks whether the LiveLink Source is valid via its handle
```

<a id="sym-73858"></a>

## ULiveLinkBlueprintLibrary::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 119 · prototype

```
bool ULiveLinkBlueprintLibrary::RemoveSource(FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73063)

Комментарий исходника

```
Requests the given LiveLink Source to shut down via its handle
```

<a id="sym-73859"></a>

## ULiveLinkBlueprintLibrary::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 123 · prototype

```
FText ULiveLinkBlueprintLibrary::GetSourceStatus(FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73064)

Комментарий исходника

```
Get the text status of a LiveLink Source via its handle
```

<a id="sym-73860"></a>

## ULiveLinkBlueprintLibrary::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 127 · prototype

```
FText ULiveLinkBlueprintLibrary::GetSourceType(FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73065)

Комментарий исходника

```
Get the type of a LiveLink Source via its handle
```

<a id="sym-73861"></a>

## ULiveLinkBlueprintLibrary::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 131 · prototype

```
FText ULiveLinkBlueprintLibrary::GetSourceMachineName(FLiveLinkSourceHandle & SourceHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73066)

Комментарий исходника

```
Get the machine name of a LiveLink Source via its handle
```

<a id="sym-73862"></a>

## ULiveLinkBlueprintLibrary::GetSourceTypeFromGuid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 140 · prototype

```
UE_API FText ULiveLinkBlueprintLibrary::GetSourceTypeFromGuid(FGuid SourceGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73067)

Комментарий исходника

```
Get the type of a source from the given GUID
@param SourceGuid the GUID identifying the LiveLink Source
@return The type of the Source as Text
```

<a id="sym-73863"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkEnabledSubjectNames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 144 · prototype

```
UE_API TArray<FLiveLinkSubjectName> ULiveLinkBlueprintLibrary::GetLiveLinkEnabledSubjectNames(bool bIncludeVirtualSubject)
```

[Разбор связанной реализации](symbols-0074.md#sym-73068)

Комментарий исходника

```
Get a list of all enabled subject names
```

<a id="sym-73864"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 148 · prototype

```
UE_API TArray<FLiveLinkSubjectKey> ULiveLinkBlueprintLibrary::GetLiveLinkSubjects(bool bIncludeDisabledSubject,bool bIncludeVirtualSubject)
```

[Разбор связанной реализации](symbols-0074.md#sym-73069)

Комментарий исходника

```
Get a list of all subjects
```

<a id="sym-73865"></a>

## ULiveLinkBlueprintLibrary::IsSpecificLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 157 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::IsSpecificLiveLinkSubjectEnabled(const FLiveLinkSubjectKey SubjectKey,bool bForThisFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73070)

Комментарий исходника

```
Whether or not a subject from the specific source is the enabled subject.
Only 1 subject with the same name can be enabled.
At the start of the frame, a snapshot of the enabled subjects will be made.
That snapshot dictate which subject will be used for the duration of that frame.
```

<a id="sym-73866"></a>

## ULiveLinkBlueprintLibrary::IsLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 166 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::IsLiveLinkSubjectEnabled(const FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73071)

Комментарий исходника

```
Whether or not the client has a subject with this name enabled
Only 1 subject with the same name can be enabled.
At the start of the frame, a snapshot of the enabled subjects will be made.
That snapshot dictate which subject will be used for the duration of that frame.
```

<a id="sym-73867"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjectState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 172 · prototype

```
UE_API ELiveLinkSubjectState ULiveLinkBlueprintLibrary::GetLiveLinkSubjectState(const FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73072)

Комментарий исходника

```
Returns the state of the subject with the given name.
```

<a id="sym-73868"></a>

## ULiveLinkBlueprintLibrary::SetLiveLinkSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 182 · prototype

```
UE_API void ULiveLinkBlueprintLibrary::SetLiveLinkSubjectEnabled(const FLiveLinkSubjectKey SubjectKey,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73073)

Комментарий исходника

```
Set the subject's from a specific source to enabled, disabling the other in the process.
Only 1 subject with the same name can be enabled.
At the start of the frame, a snapshot of the enabled subjects will be made.
That snapshot dictate which subject will be used for the duration of that frame.
SetSubjectEnabled will take effect on the next frame.
```

<a id="sym-73869"></a>

## ULiveLinkBlueprintLibrary::GetSpecificLiveLinkSubjectRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 186 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkBlueprintLibrary::GetSpecificLiveLinkSubjectRole(const FLiveLinkSubjectKey SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73074)

Комментарий исходника

```
Get the role of a subject from a specific source
```

<a id="sym-73870"></a>

## ULiveLinkBlueprintLibrary::GetLiveLinkSubjectRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 190 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> ULiveLinkBlueprintLibrary::GetLiveLinkSubjectRole(const FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73075)

Комментарий исходника

```
Get the role of the subject with this name
```

<a id="sym-73871"></a>

## ULiveLinkBlueprintLibrary::PauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 194 · prototype

```
UE_API void ULiveLinkBlueprintLibrary::PauseSubject(const FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73076)

Комментарий исходника

```
Pause a subject, freezing its evaluation to the last data it received.
```

<a id="sym-73872"></a>

## ULiveLinkBlueprintLibrary::UnpauseSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 198 · prototype

```
UE_API void ULiveLinkBlueprintLibrary::UnpauseSubject(const FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73077)

Комментарий исходника

```
Unpause a subject, resuming its normal operation.
```

<a id="sym-73873"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrame

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 202 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrame(FLiveLinkSubjectRepresentation SubjectRepresentation,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73078)

<a id="sym-73874"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameWithSpecificRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 206 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameWithSpecificRole(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73079)

Комментарий исходника

```
Fetches a frame on a subject for a specific role. Output is evaluated based on the role
```

<a id="sym-73875"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtWorldTimeOffset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 210 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtWorldTimeOffset(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,float WorldTimeOffset,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73080)

Комментарий исходника

```
Fetches a frame on a subject for a specific role at an offset from the application current time. Output is evaluated based on the role
```

<a id="sym-73876"></a>

## ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtSceneTime

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 217 · prototype

```
UE_API bool ULiveLinkBlueprintLibrary::EvaluateLiveLinkFrameAtSceneTime(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FTimecode SceneTime,FLiveLinkBaseBlueprintData & OutBlueprintData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73081)

Комментарий исходника

```
Fetches a frame on a subject for a specific role at a specified scene time (timecode).
The Timecode should be at the frame rate as the engine timecode.
Output is evaluated based on the role
```

<a id="sym-73877"></a>

## ULiveLinkBlueprintLibrary::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 220 · prototype

```
ULiveLinkBlueprintLibrary::DECLARE_FUNCTION(execEvaluateLiveLinkFrame)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-73878"></a>

## ULiveLinkBlueprintLibrary::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 221 · prototype

```
ULiveLinkBlueprintLibrary::DECLARE_FUNCTION(execEvaluateLiveLinkFrameWithSpecificRole)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-73879"></a>

## ULiveLinkBlueprintLibrary::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 222 · prototype

```
ULiveLinkBlueprintLibrary::DECLARE_FUNCTION(execEvaluateLiveLinkFrameAtWorldTimeOffset)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-73880"></a>

## ULiveLinkBlueprintLibrary::DECLARE_FUNCTION

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintLibrary.h, строка 223 · prototype

```
ULiveLinkBlueprintLibrary::DECLARE_FUNCTION(execEvaluateLiveLinkFrameAtSceneTime)
```

[Одноимённые определения макроса](macros.md#macro-313)

<a id="sym-73881"></a>

## LiveLinkBlueprintStructsHeaderDeprecatedWarning

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintStructs.h, строка 10 · function

```
void LiveLinkBlueprintStructsHeaderDeprecatedWarning()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-73882"></a>

## TriggerLiveLinkBlueprintStructsHeaderDeprecatedWarning

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBlueprintStructs.h, строка 14 · function

```
void TriggerLiveLinkBlueprintStructsHeaderDeprecatedWarning()
```

Передаёт управление LiveLinkBlueprintStructsHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает LiveLinkBlueprintStructsHeaderDeprecatedWarning()
```

<a id="sym-73883"></a>

## ULiveLinkBroadcastComponent::ULiveLinkBroadcastComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 24 · prototype

```
UE_API ULiveLinkBroadcastComponent::ULiveLinkBroadcastComponent()
```

[Разбор связанной реализации](symbols-0074.md#sym-73087)

Комментарий исходника

```
Sets default values for this component's properties
```

<a id="sym-73884"></a>

## ULiveLinkBroadcastComponent::TickComponent

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 67 · prototype

```
UE_API void ULiveLinkBroadcastComponent::TickComponent(float DeltaTime,ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0074.md#sym-73092)

Комментарий исходника

```
~ UActorComponent interface
```

<a id="sym-73885"></a>

## ULiveLinkBroadcastComponent::MarkDirty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 70 · function

```
void ULiveLinkBroadcastComponent::MarkDirty()
```

Выполняет присваивание bIsDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в bIsDirty значение true
```

<a id="sym-73886"></a>

## ULiveLinkBroadcastComponent::SetEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 76 · prototype

```
UE_API void ULiveLinkBroadcastComponent::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73093)

Комментарий исходника

```
Sets whether this component should broadcast live link data.
```

<a id="sym-73887"></a>

## ULiveLinkBroadcastComponent::InitiateLiveLink

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 80 · prototype

```
void ULiveLinkBroadcastComponent::InitiateLiveLink()
```

[Разбор связанной реализации](symbols-0074.md#sym-73094)

Комментарий исходника

```
Creates the rebroadcast source if it doesn't exist.
```

<a id="sym-73888"></a>

## ULiveLinkBroadcastComponent::GetSkeletonStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 83 · prototype

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetSkeletonStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73102)

Комментарий исходника

```
~ Populates a static data struct from the chosen mesh
```

<a id="sym-73889"></a>

## ULiveLinkBroadcastComponent::GetCharacterStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 84 · prototype

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetCharacterStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73104)

<a id="sym-73890"></a>

## ULiveLinkBroadcastComponent::GetCameraStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 85 · prototype

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetCameraStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73106)

<a id="sym-73891"></a>

## ULiveLinkBroadcastComponent::GetTransformStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 86 · prototype

```
FLiveLinkStaticDataStruct ULiveLinkBroadcastComponent::GetTransformStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73108)

<a id="sym-73892"></a>

## ULiveLinkBroadcastComponent::GetSkeletonFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 89 · prototype

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetSkeletonFrameData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73103)

Комментарий исходника

```
~ Populates a frame data struct from the chosen mesh
```

<a id="sym-73893"></a>

## ULiveLinkBroadcastComponent::GetCharacterFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 90 · prototype

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetCharacterFrameData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73105)

<a id="sym-73894"></a>

## ULiveLinkBroadcastComponent::GetCameraFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 91 · prototype

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetCameraFrameData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73107)

<a id="sym-73895"></a>

## ULiveLinkBroadcastComponent::GetTransformFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 92 · prototype

```
FLiveLinkFrameDataStruct ULiveLinkBroadcastComponent::GetTransformFrameData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73109)

<a id="sym-73896"></a>

## ULiveLinkBroadcastComponent::GetSkeletalBoneNames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 95 · prototype

```
TArray<FName> ULiveLinkBroadcastComponent::GetSkeletalBoneNames() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73095)

Комментарий исходника

```
Get bone names from the skekelal mesh.
```

<a id="sym-73897"></a>

## ULiveLinkBroadcastComponent::GetSkeletalBoneParents

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 98 · prototype

```
TArray<int32> ULiveLinkBroadcastComponent::GetSkeletalBoneParents() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73096)

Комментарий исходника

```
Get bone parents from the skekelal mesh.
```

<a id="sym-73898"></a>

## ULiveLinkBroadcastComponent::GetBoneTransforms

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 101 · prototype

```
TArray<FTransform> ULiveLinkBroadcastComponent::GetBoneTransforms() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73097)

Комментарий исходника

```
Get the bone transforms from the mesh.
```

<a id="sym-73899"></a>

## ULiveLinkBroadcastComponent::GetCurveNames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 104 · prototype

```
TArray<FName> ULiveLinkBroadcastComponent::GetCurveNames() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73099)

Комментарий исходника

```
Get the curve names from the mesh.
```

<a id="sym-73900"></a>

## ULiveLinkBroadcastComponent::GetCurveValues

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 107 · prototype

```
TArray<float> ULiveLinkBroadcastComponent::GetCurveValues() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73100)

Комментарий исходника

```
Get the curve values from the mesh.
```

<a id="sym-73901"></a>

## ULiveLinkBroadcastComponent::BroadcastStaticData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 110 · prototype

```
void ULiveLinkBroadcastComponent::BroadcastStaticData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73101)

Комментарий исходника

```
Send the static data to the broadcast subsystem.
```

<a id="sym-73902"></a>

## ULiveLinkBroadcastComponent::BroadcastFrameData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 113 · prototype

```
void ULiveLinkBroadcastComponent::BroadcastFrameData() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73110)

Комментарий исходника

```
Send the frame data to the broadcast subsystem.
```

<a id="sym-73903"></a>

## ULiveLinkBroadcastComponent::OnComponentCreated

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 117 · prototype

```
UE_API void ULiveLinkBroadcastComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0074.md#sym-73091)

Комментарий исходника

```
~ Begin UActorComponent interface
```

<a id="sym-73904"></a>

## ULiveLinkBroadcastComponent::OnComponentDestroyed

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 118 · prototype

```
UE_API void ULiveLinkBroadcastComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0074.md#sym-73088)

<a id="sym-73905"></a>

## ULiveLinkBroadcastComponent::PostEditChangeProperty

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 123 · prototype

```
UE_API void ULiveLinkBroadcastComponent::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73089)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-73906"></a>

## ULiveLinkBroadcastComponent::OnObjectModified

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkBroadcastComponent.h, строка 127 · prototype

```
void ULiveLinkBroadcastComponent::OnObjectModified(UObject * ModifiedObject)
```

[Разбор связанной реализации](symbols-0074.md#sym-73090)

Комментарий исходника

```
Object modified callback used to trigger the dirty flag if one of the properties on the tracked source object is modified.
```

<a id="sym-73907"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogLiveLink,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Live Link Log Category
```

<a id="sym-73908"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 50 · prototype

```
UE_API FLiveLinkClient::FLiveLinkClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73130)

Комментарий исходника

```
Default constructor that setups LiveLink to use the SamplingInput delegate to tick.
```

<a id="sym-73909"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 53 · prototype

```
UE_API FLiveLinkClient::FLiveLinkClient(FSimpleMulticastDelegate & InTickingDelegate)
```

[Разбор связанной реализации](symbols-0074.md#sym-73131)

Комментарий исходника

```
~ Constructor that allow providing a custom delegate for ticking LiveLink.
```

<a id="sym-73910"></a>

## FLiveLinkClient::FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 54 · prototype

```
UE_API FLiveLinkClient::FLiveLinkClient(FTSSimpleMulticastDelegate & InTickingDelegate)
```

[Разбор связанной реализации](symbols-0074.md#sym-73132)

<a id="sym-73911"></a>

## FLiveLinkClient::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 56 · prototype

```
FLiveLinkClient::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FLiveLinkTickDelegate,ELiveLinkTickType)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-73912"></a>

## FLiveLinkClient::~FLiveLinkClient

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 59 · prototype

```
UE_API FLiveLinkClient::~FLiveLinkClient()
```

[Разбор связанной реализации](symbols-0074.md#sym-73134)

<a id="sym-73913"></a>

## FLiveLinkClient::AddSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 62 · prototype

```
UE_API FGuid FLiveLinkClient::AddSource(TSharedPtr<ILiveLinkSource> Source)
```

[Разбор связанной реализации](symbols-0074.md#sym-73160)

Комментарий исходника

```
~ Begin ILiveLinkClient implementation
```

<a id="sym-73914"></a>

## FLiveLinkClient::AddVirtualSubjectSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 63 · prototype

```
UE_API FGuid FLiveLinkClient::AddVirtualSubjectSource(FName SourceName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73161)

<a id="sym-73915"></a>

## FLiveLinkClient::CreateSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 64 · prototype

```
UE_API bool FLiveLinkClient::CreateSource(const FLiveLinkSourcePreset & SourcePreset)
```

[Разбор связанной реализации](symbols-0074.md#sym-73162)

<a id="sym-73916"></a>

## FLiveLinkClient::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 65 · prototype

```
UE_API void FLiveLinkClient::RemoveSource(TSharedPtr<ILiveLinkSource> Source)
```

[Разбор связанной реализации](symbols-0074.md#sym-73163)

<a id="sym-73917"></a>

## FLiveLinkClient::RemoveSource

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 66 · prototype

```
UE_API void FLiveLinkClient::RemoveSource(FGuid InEntryGuid)
```

[Разбор связанной реализации](symbols-0074.md#sym-73164)

<a id="sym-73918"></a>

## FLiveLinkClient::HasSourceBeenAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 67 · prototype

```
UE_API bool FLiveLinkClient::HasSourceBeenAdded(TSharedPtr<ILiveLinkSource> Source) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73170)

<a id="sym-73919"></a>

## FLiveLinkClient::GetSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 68 · prototype

```
UE_API TArray<FGuid> FLiveLinkClient::GetSources(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73171)

<a id="sym-73920"></a>

## FLiveLinkClient::GetVirtualSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 69 · prototype

```
UE_API TArray<FGuid> FLiveLinkClient::GetVirtualSources(bool bEvenIfPendingKill=false) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73173)

<a id="sym-73921"></a>

## FLiveLinkClient::GetSourcePreset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 70 · prototype

```
UE_API FLiveLinkSourcePreset FLiveLinkClient::GetSourcePreset(FGuid SourceGuid,UObject * DuplicatedObjectOuter) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73175)

<a id="sym-73922"></a>

## FLiveLinkClient::GetSourceType

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 71 · prototype

```
UE_API FText FLiveLinkClient::GetSourceType(FGuid EntryGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73231)

<a id="sym-73923"></a>

## FLiveLinkClient::GetSourceStatus

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 72 · prototype

```
UE_API FText FLiveLinkClient::GetSourceStatus(FGuid EntryGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73233)

<a id="sym-73924"></a>

## FLiveLinkClient::GetSourceToolTip

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 73 · prototype

```
UE_API FText FLiveLinkClient::GetSourceToolTip(FGuid EntryGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73234)

<a id="sym-73925"></a>

## FLiveLinkClient::GetSourceMachineName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 74 · prototype

```
UE_API FText FLiveLinkClient::GetSourceMachineName(FGuid EntryGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73232)

<a id="sym-73926"></a>

## FLiveLinkClient::IsSourceStillValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 75 · prototype

```
UE_API bool FLiveLinkClient::IsSourceStillValid(FGuid EntryGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73235)

<a id="sym-73927"></a>

## FLiveLinkClient::PushSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 77 · prototype

```
UE_API void FLiveLinkClient::PushSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkStaticDataStruct && StaticData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73176)

<a id="sym-73928"></a>

## FLiveLinkClient::PushSubjectFrameData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 78 · prototype

```
UE_API void FLiveLinkClient::PushSubjectFrameData_AnyThread(const FLiveLinkSubjectKey & SubjectKey,FLiveLinkFrameDataStruct && FrameData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73180)

<a id="sym-73929"></a>

## FLiveLinkClient::CreateSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 80 · prototype

```
UE_API bool FLiveLinkClient::CreateSubject(const FLiveLinkSubjectPreset & SubjectPreset)
```

[Разбор связанной реализации](symbols-0074.md#sym-73183)

<a id="sym-73930"></a>

## FLiveLinkClient::AddVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 81 · prototype

```
UE_API bool FLiveLinkClient::AddVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey,TSubclassOf<ULiveLinkVirtualSubject> VirtualSubjectClass)
```

[Разбор связанной реализации](symbols-0074.md#sym-73187)

<a id="sym-73931"></a>

## FLiveLinkClient::RemoveVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 82 · prototype

```
UE_API void FLiveLinkClient::RemoveVirtualSubject(const FLiveLinkSubjectKey & VirtualSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73189)

<a id="sym-73932"></a>

## FLiveLinkClient::RemoveSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 83 · prototype

```
UE_API void FLiveLinkClient::RemoveSubject_AnyThread(const FLiveLinkSubjectKey & SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73184)

<a id="sym-73933"></a>

## FLiveLinkClient::PauseSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 84 · prototype

```
UE_API void FLiveLinkClient::PauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73185)

<a id="sym-73934"></a>

## FLiveLinkClient::UnpauseSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 85 · prototype

```
UE_API void FLiveLinkClient::UnpauseSubject_AnyThread(FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73186)

<a id="sym-73935"></a>

## FLiveLinkClient::ClearSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 86 · prototype

```
UE_API void FLiveLinkClient::ClearSubjectsFrames_AnyThread(FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73190)

<a id="sym-73936"></a>

## FLiveLinkClient::ClearSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 87 · prototype

```
UE_API void FLiveLinkClient::ClearSubjectsFrames_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73191)

<a id="sym-73937"></a>

## FLiveLinkClient::ClearAllSubjectsFrames_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 88 · prototype

```
UE_API void FLiveLinkClient::ClearAllSubjectsFrames_AnyThread()
```

[Разбор связанной реализации](symbols-0074.md#sym-73193)

<a id="sym-73938"></a>

## FLiveLinkClient::GetSubjectRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 89 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73207)

<a id="sym-73939"></a>

## FLiveLinkClient::GetSubjectRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 90 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectRole_AnyThread(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73208)

<a id="sym-73940"></a>

## FLiveLinkClient::GetSubjectTranslatedRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 91 · prototype

```
UE_API TSubclassOf<ULiveLinkRole> FLiveLinkClient::GetSubjectTranslatedRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73209)

<a id="sym-73941"></a>

## FLiveLinkClient::DoesSubjectSupportsRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 92 · prototype

```
UE_API bool FLiveLinkClient::DoesSubjectSupportsRole_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> SupportedRole) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73210)

<a id="sym-73942"></a>

## FLiveLinkClient::DoesSubjectSupportsRole_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 93 · prototype

```
UE_API bool FLiveLinkClient::DoesSubjectSupportsRole_AnyThread(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> SupportedRole) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73211)

<a id="sym-73943"></a>

## FLiveLinkClient::GetSubjectPreset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 95 · prototype

```
UE_API FLiveLinkSubjectPreset FLiveLinkClient::GetSubjectPreset(const FLiveLinkSubjectKey & SubjectKey,UObject * DuplicatedObjectOuter) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73196)

<a id="sym-73944"></a>

## FLiveLinkClient::GetSubjects

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 96 · prototype

```
UE_API TArray<FLiveLinkSubjectKey> FLiveLinkClient::GetSubjects(bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73197)

<a id="sym-73945"></a>

## FLiveLinkClient::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 98 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectValid(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73199)

<a id="sym-73946"></a>

## FLiveLinkClient::IsSubjectValid

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 99 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectValid(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73200)

<a id="sym-73947"></a>

## FLiveLinkClient::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 100 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectEnabled(const FLiveLinkSubjectKey & SubjectKey,bool bForThisFrame) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73201)

<a id="sym-73948"></a>

## FLiveLinkClient::IsSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 101 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectEnabled(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73202)

<a id="sym-73949"></a>

## FLiveLinkClient::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 102 · prototype

```
UE_API void FLiveLinkClient::SetSubjectEnabled(const FLiveLinkSubjectKey & SubjectKey,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73203)

<a id="sym-73950"></a>

## FLiveLinkClient::SetSubjectEnabled

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 103 · prototype

```
UE_API void FLiveLinkClient::SetSubjectEnabled(FLiveLinkSubjectName SubjectName,bool bEnabled)
```

[Разбор связанной реализации](symbols-0074.md#sym-73204)

<a id="sym-73951"></a>

## FLiveLinkClient::IsSubjectTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 104 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectTimeSynchronized(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73205)

<a id="sym-73952"></a>

## FLiveLinkClient::IsSubjectTimeSynchronized

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 105 · prototype

```
UE_API bool FLiveLinkClient::IsSubjectTimeSynchronized(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73206)

<a id="sym-73953"></a>

## FLiveLinkClient::IsVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 106 · prototype

```
UE_API bool FLiveLinkClient::IsVirtualSubject(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73236)

<a id="sym-73954"></a>

## FLiveLinkClient::GetSubjectState

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 107 · prototype

```
UE_API ELiveLinkSubjectState FLiveLinkClient::GetSubjectState(FLiveLinkSubjectName InSubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73159)

<a id="sym-73955"></a>

## FLiveLinkClient::GetSubjectsSupportingRole

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 110 · prototype

```
UE_API TArray<FLiveLinkSubjectKey> FLiveLinkClient::GetSubjectsSupportingRole(TSubclassOf<ULiveLinkRole> SupportedRole,bool bIncludeDisabledSubject,bool bIncludeVirtualSubject) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73216)

<a id="sym-73956"></a>

## FLiveLinkClient::GetSubjectFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 111 · prototype

```
UE_API TArray<FLiveLinkTime> FLiveLinkClient::GetSubjectFrameTimes(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73212)

<a id="sym-73957"></a>

## FLiveLinkClient::GetSubjectFrameTimes

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 112 · prototype

```
UE_API TArray<FLiveLinkTime> FLiveLinkClient::GetSubjectFrameTimes(FLiveLinkSubjectName SubjectName) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73213)

<a id="sym-73958"></a>

## FLiveLinkClient::GetSourceNameOverride

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 113 · prototype

```
UE_API FText FLiveLinkClient::GetSourceNameOverride(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73214)

<a id="sym-73959"></a>

## FLiveLinkClient::GetSubjectDisplayName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 114 · prototype

```
UE_API FText FLiveLinkClient::GetSubjectDisplayName(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73215)

<a id="sym-73960"></a>

## FLiveLinkClient::GetSourceSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 115 · prototype

```
UE_API ULiveLinkSourceSettings * FLiveLinkClient::GetSourceSettings(const FGuid & SourceGuid) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73238)

<a id="sym-73961"></a>

## FLiveLinkClient::GetSubjectSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 116 · prototype

```
UE_API UObject * FLiveLinkClient::GetSubjectSettings(const FLiveLinkSubjectKey & SubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73239)

<a id="sym-73962"></a>

## FLiveLinkClient::GetSubjectStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 117 · prototype

```
UE_API const FLiveLinkStaticDataStruct * FLiveLinkClient::GetSubjectStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey,bool bGetOverrideData=true) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73240)

<a id="sym-73963"></a>

## FLiveLinkClient::EvaluateFrameFromSource_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 120 · prototype

```
UE_API bool FLiveLinkClient::EvaluateFrameFromSource_AnyThread(const FLiveLinkSubjectKey & SubjectKey,TSubclassOf<ULiveLinkRole> Role,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73218)

<a id="sym-73964"></a>

## FLiveLinkClient::EvaluateFrame_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 121 · prototype

```
UE_API bool FLiveLinkClient::EvaluateFrame_AnyThread(FLiveLinkSubjectName SubjectName,TSubclassOf<ULiveLinkRole> Role,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73222)

<a id="sym-73965"></a>

## FLiveLinkClient::EvaluateFrameAtWorldTime_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 122 · prototype

```
UE_API bool FLiveLinkClient::EvaluateFrameAtWorldTime_AnyThread(FLiveLinkSubjectName SubjectName,double WorldTime,TSubclassOf<ULiveLinkRole> DesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73223)

<a id="sym-73966"></a>

## FLiveLinkClient::EvaluateFrameAtSceneTime_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 123 · prototype

```
UE_API bool FLiveLinkClient::EvaluateFrameAtSceneTime_AnyThread(FLiveLinkSubjectName SubjectName,const FQualifiedFrameTime & FrameTime,TSubclassOf<ULiveLinkRole> DesiredRole,FLiveLinkSubjectFrameData & OutFrame)
```

[Разбор связанной реализации](symbols-0074.md#sym-73224)

<a id="sym-73967"></a>

## FLiveLinkClient::ForceTick

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 124 · prototype

```
UE_API void FLiveLinkClient::ForceTick()
```

[Разбор связанной реализации](symbols-0074.md#sym-73219)

<a id="sym-73968"></a>

## FLiveLinkClient::HasPendingSubjectFrames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 125 · prototype

```
UE_API bool FLiveLinkClient::HasPendingSubjectFrames()
```

[Разбор связанной реализации](symbols-0074.md#sym-73220)

<a id="sym-73969"></a>

## FLiveLinkClient::ClearOverrideStaticData_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 126 · prototype

```
UE_API void FLiveLinkClient::ClearOverrideStaticData_AnyThread(const FLiveLinkSubjectKey & InSubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73221)

<a id="sym-73970"></a>

## FLiveLinkClient::OnLiveLinkTicked

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 128 · prototype

```
UE_API FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkTicked()
```

[Разбор связанной реализации](symbols-0074.md#sym-73225)

<a id="sym-73971"></a>

## FLiveLinkClient::OnLiveLinkSourcesChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 129 · prototype

```
UE_API FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkSourcesChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73245)

<a id="sym-73972"></a>

## FLiveLinkClient::OnLiveLinkSubjectsChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 130 · prototype

```
UE_API FSimpleMulticastDelegate & FLiveLinkClient::OnLiveLinkSubjectsChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73246)

<a id="sym-73973"></a>

## FLiveLinkClient::OnLiveLinkSourceAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 131 · prototype

```
UE_API FOnLiveLinkSourceChangedDelegate & FLiveLinkClient::OnLiveLinkSourceAdded()
```

[Разбор связанной реализации](symbols-0074.md#sym-73247)

<a id="sym-73974"></a>

## FLiveLinkClient::OnLiveLinkSourceRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 132 · prototype

```
UE_API FOnLiveLinkSourceChangedDelegate & FLiveLinkClient::OnLiveLinkSourceRemoved()
```

[Разбор связанной реализации](symbols-0074.md#sym-73248)

<a id="sym-73975"></a>

## FLiveLinkClient::OnLiveLinkSubjectAdded

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 133 · prototype

```
UE_API FOnLiveLinkSubjectChangedDelegate & FLiveLinkClient::OnLiveLinkSubjectAdded()
```

[Разбор связанной реализации](symbols-0074.md#sym-73250)

<a id="sym-73976"></a>

## FLiveLinkClient::OnLiveLinkSubjectRemoved

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 134 · prototype

```
UE_API FOnLiveLinkSubjectChangedDelegate & FLiveLinkClient::OnLiveLinkSubjectRemoved()
```

[Разбор связанной реализации](symbols-0074.md#sym-73249)

<a id="sym-73977"></a>

## FLiveLinkClient::OnLiveLinkSubjectStateChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 135 · prototype

```
UE_API FOnLiveLinkSubjectStateChanged & FLiveLinkClient::OnLiveLinkSubjectStateChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73251)

<a id="sym-73978"></a>

## FLiveLinkClient::OnLiveLinkSubjectEnabledChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 136 · prototype

```
UE_API FOnLiveLinkSubjectEnabledDelegate & FLiveLinkClient::OnLiveLinkSubjectEnabledChanged()
```

[Разбор связанной реализации](symbols-0074.md#sym-73252)

<a id="sym-73979"></a>

## FLiveLinkClient::OnLiveLinkSubjectEvaluated

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 139 · prototype

```
UE_API FOnLiveLinkSubjectEvaluated & FLiveLinkClient::OnLiveLinkSubjectEvaluated()
```

[Разбор связанной реализации](symbols-0074.md#sym-73253)

<a id="sym-73980"></a>

## FLiveLinkClient::RegisterForFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 142 · prototype

```
UE_API void FLiveLinkClient::RegisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,const FOnLiveLinkSubjectStaticDataReceived::FDelegate & OnStaticDataReceived_AnyThread,const FOnLiveLinkSubjectFrameDataReceived::FDelegate & OnFrameDataReceived_AnyThread,FDelegateHandle & OutStaticDataReceivedHandle,FDelegateHandle & OutFrameDataReceivedHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73241)

<a id="sym-73981"></a>

## FLiveLinkClient::UnregisterForFrameDataReceived

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 143 · prototype

```
UE_API void FLiveLinkClient::UnregisterForFrameDataReceived(const FLiveLinkSubjectKey & InSubjectKey,FDelegateHandle InStaticDataReceivedHandle,FDelegateHandle InFrameDataReceivedHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73242)

<a id="sym-73982"></a>

## FLiveLinkClient::RegisterForSubjectFrames

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 144 · prototype

```
UE_API bool FLiveLinkClient::RegisterForSubjectFrames(FLiveLinkSubjectName SubjectName,const FOnLiveLinkSubjectStaticDataAdded::FDelegate & OnStaticDataAdded,const FOnLiveLinkSubjectFrameDataAdded::FDelegate & OnFrameDataAdded,FDelegateHandle & OutStaticDataReceivedHandle,FDelegateHandle & OutFrameDataReceivedHandle,TSubclassOf<ULiveLinkRole> & OutSubjectRole,FLiveLinkStaticDataStruct * OutStaticData=nullptr)
```

[Разбор связанной реализации](symbols-0074.md#sym-73243)

<a id="sym-73983"></a>

## FLiveLinkClient::UnregisterSubjectFramesHandle

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 145 · prototype

```
UE_API void FLiveLinkClient::UnregisterSubjectFramesHandle(FLiveLinkSubjectName InSubjectName,FDelegateHandle InStaticDataReceivedHandle,FDelegateHandle InFrameDataReceivedHandle)
```

[Разбор связанной реализации](symbols-0074.md#sym-73244)

<a id="sym-73984"></a>

## FLiveLinkClient::Tick

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 167 · prototype

```
UE_API void FLiveLinkClient::Tick(ELiveLinkTickType TickType=ELiveLinkTickType::Default)
```

[Разбор связанной реализации](symbols-0074.md#sym-73135)

Комментарий исходника

```
The tick callback to update the pending work and clear the subject's snapshot
```

<a id="sym-73985"></a>

## FLiveLinkClient::RemoveAllSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 170 · prototype

```
UE_API void FLiveLinkClient::RemoveAllSources()
```

[Разбор связанной реализации](symbols-0074.md#sym-73165)

Комментарий исходника

```
Remove all sources from the live link client
```

<a id="sym-73986"></a>

## FLiveLinkClient::RemoveAllSourcesWithTimeout

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 177 · prototype

```
UE_API bool FLiveLinkClient::RemoveAllSourcesWithTimeout(float InTimeout)
```

[Разбор связанной реализации](symbols-0074.md#sym-73167)

Комментарий исходника

```
Remove all sources and wait for them to be removed. This is a blocking operation.
@param InTimeout The timeout in seconds to wait.
@return Whether all sources were removed successfully.
```

<a id="sym-73987"></a>

## FLiveLinkClient::ReinitializeVirtualSubject

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 181 · prototype

```
UE_API void FLiveLinkClient::ReinitializeVirtualSubject(const FLiveLinkSubjectKey & SubjectKey)
```

[Разбор связанной реализации](symbols-0074.md#sym-73195)

Комментарий исходника

```
Call initialize again on an existing virtual subject. Used for when a Blueprint Virtual Subject is compiled
```

<a id="sym-73988"></a>

## FLiveLinkClient::OnPropertyChanged

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 185 · prototype

```
UE_API void FLiveLinkClient::OnPropertyChanged(FGuid EntryGuid,const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0074.md#sym-73237)

Комментарий исходника

```
Callback when property changed for one of the source settings
```

<a id="sym-73989"></a>

## FLiveLinkClient::GetDisplayableSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 192 · prototype

```
UE_API TArray<FGuid> FLiveLinkClient::GetDisplayableSources(bool bIncludeVirtualSources=false) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73226)

Комментарий исходника

```
Get all sources that can be displayed in the UI's source list.
@param bIncludeVirtualSources Whether or not to include virtual sources in the returned list, since virtual sources are not displayed in the source list.
@return the list of displayable sources.
```

<a id="sym-73990"></a>

## FLiveLinkClient::GetTimeSyncData

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 194 · prototype

```
UE_API FLiveLinkSubjectTimeSyncData FLiveLinkClient::GetTimeSyncData(FLiveLinkSubjectName SubjectName)
```

[Разбор связанной реализации](symbols-0074.md#sym-73228)

<a id="sym-73991"></a>

## FLiveLinkClient::GetRebroadcastName

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 197 · prototype

```
UE_API FName FLiveLinkClient::GetRebroadcastName(const FLiveLinkSubjectKey & InSubjectKey) const
```

[Разбор связанной реализации](symbols-0074.md#sym-73229)

Комментарий исходника

```
Get the rebroadcast name for a given subject. (Defaults to the subject's subject name, but can be overriden.
```

<a id="sym-73992"></a>

## FLiveLinkClient::PushPendingSubject_AnyThread

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 200 · prototype

```
UE_API void FLiveLinkClient::PushPendingSubject_AnyThread(FPendingSubjectStatic && PendingSubject)
```

[Разбор связанной реализации](symbols-0074.md#sym-73230)

Комментарий исходника

```
Push subject static data with additional metadata.
```

<a id="sym-73993"></a>

## FLiveLinkClient::CacheSubjectSettings

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 203 · function

```
void FLiveLinkClient::CacheSubjectSettings(const FLiveLinkSubjectKey & SubjectKey,ULiveLinkSubjectSettings * Settings) const
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-73994"></a>

## FLiveLinkClient::SetLastSavedPreset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 205 · prototype

```
UE_API void FLiveLinkClient::SetLastSavedPreset(ULiveLinkPreset * InPreset)
```

[Разбор связанной реализации](symbols-0074.md#sym-73149)

<a id="sym-73995"></a>

## FLiveLinkClient::GetLastSavedPreset

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 206 · prototype

```
UE_API ULiveLinkPreset * FLiveLinkClient::GetLastSavedPreset() const
```

[Разбор связанной реализации](symbols-0074.md#sym-73150)

<a id="sym-73996"></a>

## FLiveLinkClient::RegisterGlobalSubjectFramesDelegate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 217 · prototype

```
UE_API bool FLiveLinkClient::RegisterGlobalSubjectFramesDelegate(const FOnLiveLinkSubjectStaticDataAdded::FDelegate & InOnStaticDataAdded,const FOnLiveLinkSubjectFrameDataAdded::FDelegate & InOnFrameDataAdded,FDelegateHandle & OutStaticDataAddedHandle,FDelegateHandle & OutFrameDataAddedHandle,bool bUseUnmappedData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73255)

Комментарий исходника

```
Add delegates that will be triggered for all subjects.
@param InOnStaticDataAdded The delegate for when static data is added.
@param InOnFrameDataAdded The delegate for when frame data is added.
@param OutStaticDataAddedHandle [Out] The handle for adding static data.
@param OutFrameDataAddedHandle [Out] The handle for adding frame data.
@param bUseUnmappedData Whether to use raw, unmapped data. If false, then the data received may have a remapper applied.
```

<a id="sym-73997"></a>

## FLiveLinkClient::UnregisterGlobalSubjectFramesDelegate

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 226 · prototype

```
UE_API void FLiveLinkClient::UnregisterGlobalSubjectFramesDelegate(FDelegateHandle & InStaticDataAddedHandle,FDelegateHandle & InFrameDataAddedHandle,bool bUseUnmappedData)
```

[Разбор связанной реализации](symbols-0074.md#sym-73254)

Комментарий исходника

```
Remove the delegates that were triggered for all subjects.
@param InStaticDataAddedHandle The static data handle to remove.
@param InFrameDataAddedHandle The frame data handle to remove.
@param bUseUnmappedData Whether this is for unmapped or remapped data.
```

<a id="sym-73998"></a>

## FLiveLinkClient::Initialize

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 230 · prototype

```
void FLiveLinkClient::Initialize()
```

[Разбор связанной реализации](symbols-0074.md#sym-73136)

Комментарий исходника

```
Common initialization code for the different constructors.
```

<a id="sym-73999"></a>

## FLiveLinkClient::DoPendingWork

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 233 · prototype

```
void FLiveLinkClient::DoPendingWork(TSet<FLiveLinkSubjectKey> & OutUpdatedSubjects)
```

[Разбор связанной реализации](symbols-0074.md#sym-73137)

Комментарий исходника

```
Remove old sources & subject,
```

<a id="sym-74000"></a>

## FLiveLinkClient::UpdateSources

Plugins/Animation/LiveLink/Source/LiveLink/Public/LiveLinkClient.h, строка 236 · prototype

```
void FLiveLinkClient::UpdateSources()
```

[Разбор связанной реализации](symbols-0074.md#sym-73138)

Комментарий исходника

```
Update the added sources
```

