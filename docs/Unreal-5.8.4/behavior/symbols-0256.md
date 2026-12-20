# Записи 255001–256000

[По модулям](README.md) · [Предыдущий том](symbols-0255.md) · [Следующий том](symbols-0257.md)

<a id="sym-255001"></a>

## UE::Learning::Array::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 897 · function

```
bool UE::Learning::Array::Equal(const TLearningArrayView<InDimNum,InElementType> Lhs,const TLearningArray<InDimNum,InElementType,AllocatorRhs> & Rhs)
```

AST · строки 897–912

```
901 Вызывает CheckShapesEqual<InDimNum>(Lhs.Shape(), Rhs.Shape())
903 Цикл — for (int64 Idx = 0; Idx < Lhs.Num(); Idx++)
905   Если (Lhs.GetData()[Idx] != Rhs.GetData()[Idx])
907     Возвращает false
911 Возвращает true
```

<a id="sym-255002"></a>

## UE::Learning::Array::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 918 · function

```
bool UE::Learning::Array::Equal(const TLearningArray<InDimNum,InElementType,AllocatorLhs> & Lhs,const TLearningArrayView<InDimNum,const InElementType> & Rhs)
```

AST · строки 918–933

```
922 Вызывает CheckShapesEqual<InDimNum>(Lhs.Shape(), Rhs.Shape())
924 Цикл — for (int64 Idx = 0; Idx < Lhs.Num(); Idx++)
926   Если (Lhs.GetData()[Idx] != Rhs.GetData()[Idx])
928     Возвращает false
932 Возвращает true
```

<a id="sym-255003"></a>

## UE::Learning::Array::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 939 · function

```
bool UE::Learning::Array::Equal(const TLearningArrayView<InDimNum,const InElementType> Lhs,const TLearningArrayView<InDimNum,const InElementType> Rhs)
```

AST · строки 939–954

```
943 Вызывает CheckShapesEqual<InDimNum>(Lhs.Shape(), Rhs.Shape())
945 Цикл — for (int64 Idx = 0; Idx < Lhs.Num(); Idx++)
947   Если (Lhs.GetData()[Idx] != Rhs.GetData()[Idx])
949     Возвращает false
953 Возвращает true
```

<a id="sym-255004"></a>

## UE::Learning::Array::ShiftLeft

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 960 · function

```
void UE::Learning::Array::ShiftLeft(TLearningArray<InDimNum,InElementType,Allocator> & Array,const int64 ShiftNum)
```

AST · строки 960–966

```
962 Цикл — for (int64 Idx = 0; Idx < (int64)Array.template Num<0>() - ShiftNum; Idx++)
964   Вызывает Copy(Array[Idx], Array[Idx + ShiftNum])
```

<a id="sym-255005"></a>

## UE::Learning::Array::ShiftLeft

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 972 · function

```
void UE::Learning::Array::ShiftLeft(TLearningArray<1,InElementType,Allocator> & Array,const int64 ShiftNum)
```

AST · строки 972–978

```
974 Цикл — for (int64 Idx = 0; Idx < (int64)Array.Num() - ShiftNum; Idx++)
976   Записывает в Array.GetData()[Idx] значение Array.GetData()[Idx + ShiftNum]
```

<a id="sym-255006"></a>

## UE::Learning::Array::ShiftLeft

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 984 · function

```
void UE::Learning::Array::ShiftLeft(TLearningArrayView<InDimNum,InElementType> Array,const int64 ShiftNum)
```

AST · строки 984–990

```
986 Цикл — for (int64 Idx = 0; Idx < (int64)Array.template Num<0>() - ShiftNum; Idx++)
988   Вызывает Copy(Array[Idx], Array[Idx + ShiftNum])
```

<a id="sym-255007"></a>

## UE::Learning::Array::ShiftLeft

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 996 · function

```
void UE::Learning::Array::ShiftLeft(TLearningArrayView<1,InElementType> Array,const int64 ShiftNum)
```

AST · строки 996–1002

```
998 Цикл — for (int64 Idx = 0; Idx < (int64)Array.Num() - ShiftNum; Idx++)
1000   Записывает в Array.GetData()[Idx] значение Array.GetData()[Idx + ShiftNum]
```

<a id="sym-255008"></a>

## UE::Learning::Array::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1008 · function

```
void UE::Learning::Array::Serialize(FArchive & Ar,TLearningArray<InDimNum,InElementType,Allocator> & Array)
```

AST · строки 1008–1029

```
1010 Если (Ar.IsLoading())
1012   Объявляет — TLearningArrayShape<InDimNum> Shape;
1013   Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1015     Операция — Ar << Shape[ShapeIdx]
1017   Вызывает Array.SetNumUninitialized(Shape)
1018   Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(InElementType))
1020 Иначе
1020   Если (Ar.IsSaving())
1022     Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1024       Объявляет — int64 Num = Array.Num(ShapeIdx);
1025       Операция — Ar << Num
1027     Вызывает Ar.Serialize(Array.GetData(), Array.Num() * sizeof(InElementType))
```

<a id="sym-255009"></a>

## UE::Learning::Array::SerializationByteNum32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1035 · function

```
int32 UE::Learning::Array::SerializationByteNum32(const TLearningArrayShape<InDimNum> Shape)
```

AST · строки 1035–1038

```
1037 Возвращает sizeof(int32) + sizeof(int32) * InDimNum + sizeof(InElementType) * Shape.Total()
```

<a id="sym-255010"></a>

## UE::Learning::Array::SerializeToBytes32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1044 · function

```
void UE::Learning::Array::SerializeToBytes32(int64 & InOutOffset,TLearningArrayView<1,uint8> Bytes,const TMultiArrayShape<InDimNum> Shape,const TArray<InElementType,Allocator> & InArray)
```

AST · строки 1044–1055

```
1046 Вызывает Learning::SerializeToBytes(InOutOffset, Bytes, (int32)InDimNum)
1047 Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1049   Вызывает Learning::SerializeToBytes(InOutOffset, Bytes, (int32)Shape[ShapeIdx])
1052 Вызывает check(InOutOffset + (int64)sizeof(InElementType) * InArray.Num() <= Bytes.Num())
1053 Вызывает FMemory::Memcpy(&Bytes[InOutOffset], (uint8*)InArray.GetData(), sizeof(InElementType) * InArray.Num())
1054 Обновляет InOutOffset операцией += с sizeof(InElementType) * InArray.Num()
```

<a id="sym-255011"></a>

## UE::Learning::Array::SerializeToBytes32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1061 · function

```
void UE::Learning::Array::SerializeToBytes32(int64 & InOutOffset,TLearningArrayView<1,uint8> Bytes,const TLearningArray<InDimNum,InElementType,Allocator> & InArray)
```

AST · строки 1061–1072

```
1063 Вызывает Learning::SerializeToBytes(InOutOffset, Bytes, (int32)InDimNum)
1064 Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1066   Вызывает Learning::SerializeToBytes(InOutOffset, Bytes, (int32)InArray.Shape()[ShapeIdx])
1069 Вызывает check(InOutOffset + (int64)sizeof(InElementType) * InArray.Num() <= Bytes.Num())
1070 Вызывает FMemory::Memcpy(&Bytes[InOutOffset], (uint8*)InArray.GetData(), sizeof(InElementType) * InArray.Num())
1071 Обновляет InOutOffset операцией += с sizeof(InElementType) * InArray.Num()
```

<a id="sym-255012"></a>

## UE::Learning::Array::DeserializeFromBytes32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1078 · function

```
void UE::Learning::Array::DeserializeFromBytes32(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,TArray<InElementType,Allocator> & OutArray)
```

AST · строки 1078–1097

```
1080 Объявляет — int32 DimNum = INDEX_NONE;
1081 Вызывает Learning::DeserializeFromBytes(InOutOffset, Bytes, DimNum)
1082 Вызывает check(DimNum == InDimNum)
1084 Объявляет — TLearningArrayShape<InDimNum> Shape;
1085 Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1087   Объявляет — int32 Shape32 = 0;
1088   Вызывает Learning::DeserializeFromBytes(InOutOffset, Bytes, Shape32)
1089   Записывает в Shape[ShapeIdx] значение Shape32
1092 Вызывает OutArray.SetNumUninitialized(Shape.Total())
1094 Вызывает check(InOutOffset + (int64)sizeof(InElementType) * OutArray.Num() <= Bytes.Num())
1095 Вызывает FMemory::Memcpy((uint8*)OutArray.GetData(), &Bytes[InOutOffset], sizeof(InElementType) * OutArray.Num())
1096 Обновляет InOutOffset операцией += с sizeof(InElementType) * OutArray.Num()
```

<a id="sym-255013"></a>

## UE::Learning::Array::DeserializeFromBytes32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1103 · function

```
void UE::Learning::Array::DeserializeFromBytes32(int64 & InOutOffset,TLearningArrayView<1,const uint8> Bytes,TLearningArray<InDimNum,InElementType,Allocator> & OutArray)
```

AST · строки 1103–1122

```
1105 Объявляет — int32 DimNum = INDEX_NONE;
1106 Вызывает Learning::DeserializeFromBytes(InOutOffset, Bytes, DimNum)
1107 Вызывает check(DimNum == InDimNum)
1109 Объявляет — TLearningArrayShape<InDimNum> Shape;
1110 Цикл — for (uint8 ShapeIdx = 0; ShapeIdx < InDimNum; ShapeIdx++)
1112   Объявляет — int32 Shape32 = 0;
1113   Вызывает Learning::DeserializeFromBytes(InOutOffset, Bytes, Shape32)
1114   Записывает в Shape[ShapeIdx] значение Shape32
1117 Вызывает OutArray.SetNumUninitialized(Shape)
1119 Вызывает check(InOutOffset + (int64)sizeof(InElementType) * OutArray.Num() <= Bytes.Num())
1120 Вызывает FMemory::Memcpy((uint8*)OutArray.GetData(), &Bytes[InOutOffset], sizeof(InElementType) * OutArray.Num())
1121 Обновляет InOutOffset операцией += с sizeof(InElementType) * OutArray.Num()
```

<a id="sym-255014"></a>

## UE::Learning::Array::IndexOf

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1125 · function

```
int64 UE::Learning::Array::IndexOf(const TLearningArrayView<1,const InElementType> Array,const InElementType & Element)
```

AST · строки 1125–1135

```
1127 Цикл — for (int64 Idx = 0; Idx < Array.Num(); Idx++)
1129   Если (Array.GetData()[Idx] == Element)
1131     Возвращает Idx
1134 Возвращает INDEX_NONE
```

<a id="sym-255015"></a>

## UE::Learning::Array::IndexOf

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1138 · function

```
int64 UE::Learning::Array::IndexOf(const TLearningArray<1,InElementType> & Array,const InElementType & Element)
```

AST · строки 1138–1148

```
1140 Цикл — for (int64 Idx = 0; Idx < Array.Num(); Idx++)
1142   Если (Array.GetData()[Idx] == Element)
1144     Возвращает Idx
1147 Возвращает INDEX_NONE
```

<a id="sym-255016"></a>

## UE::Learning::Array::Format

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1151 · function

```
FString UE::Learning::Array::Format(const TLearningArrayView<1,const InElementType> Array,const TFunctionRef<FString (const InElementType &)> Formatter,const int32 MaxItemNum=16)
```

AST · строки 1151–1185

```
1153 Объявляет — const int64 ItemNum = Array.Num();
1155 Объявляет — FString Output = TEXT("[");
1157 Если (ItemNum <= MaxItemNum)
1159   Цикл — for (int64 Idx = 0; Idx < ItemNum; Idx++)
1161     Вызывает Output.Append(Formatter(Array[Idx]))
1162     Если (Idx != ItemNum - 1)
1162       Вызывает Output.Append(TEXT(" "))
1165 Иначе
1167   Цикл — for (int64 Idx = 0; Idx < MaxItemNum / 2; Idx++)
1169     Вызывает Output.Append(Formatter(Array[Idx]))
1170     Вызывает Output.Append(TEXT(" "))
1173   Вызывает Output.Append(TEXT("... "))
1175   Цикл — for (int64 Idx = 0; Idx < MaxItemNum / 2; Idx++)
1177     Вызывает Output.Append(Formatter(Array[ItemNum - Idx - 1]))
1178     Если (Idx != MaxItemNum / 2 - 1)
1178       Вызывает Output.Append(TEXT(" "))
1182 Вызывает Output.Append(TEXT("]"))
1184 Возвращает Output
```

<a id="sym-255017"></a>

## UE::Learning::Array::FormatFloat

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1187 · function

```
FString UE::Learning::Array::FormatFloat(const TLearningArrayView<1,const float> Array,const int32 MaxItemNum=16)
```

AST · строки 1187–1190

```
1189 Возвращает Format<float>(Array, [](const float& Value) { return FString::Printf(TEXT("%6.3f"), Value); }, MaxItemNum)
```

<a id="sym-255018"></a>

## UE::Learning::Array::FormatFloat::__anon7b0b504d0102

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1189 · function

```
UE::Learning::Array::FormatFloat::__anon7b0b504d0102(const float& Value)
```

Лямбда AST · строки 1189–1189

```
1189 Захват лямбды — []
1189 Возвращает FString::Printf(TEXT("%6.3f"), Value)
```

<a id="sym-255019"></a>

## UE::Learning::Array::FormatInt32

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1192 · function

```
FString UE::Learning::Array::FormatInt32(const TLearningArrayView<1,const int32> Array,const int32 MaxItemNum=16)
```

AST · строки 1192–1195

```
1194 Возвращает Format<int32>(Array, [](const int32& Value) { return FString::Printf(TEXT("%i"), Value); }, MaxItemNum)
```

<a id="sym-255020"></a>

## UE::Learning::Array::FormatInt32::__anon7b0b504d0202

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1194 · function

```
UE::Learning::Array::FormatInt32::__anon7b0b504d0202(const int32& Value)
```

Лямбда AST · строки 1194–1194

```
1194 Захват лямбды — []
1194 Возвращает FString::Printf(TEXT("%i"), Value)
```

<a id="sym-255021"></a>

## UE::Learning::Array::FormatUint64

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1197 · function

```
FString UE::Learning::Array::FormatUint64(const TLearningArrayView<1,const uint64> Array,const int32 MaxItemNum=16)
```

AST · строки 1197–1200

```
1199 Возвращает Format<uint64>(Array, [](const uint64& Value) { return FString::Printf(TEXT("%llu"), Value); }, MaxItemNum)
```

<a id="sym-255022"></a>

## UE::Learning::Array::FormatUint64::__anon7b0b504d0302

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningArray.h, строка 1199 · function

```
UE::Learning::Array::FormatUint64::__anon7b0b504d0302(const uint64& Value)
```

Лямбда AST · строки 1199–1199

```
1199 Захват лямбды — []
1199 Возвращает FString::Printf(TEXT("%llu"), Value)
```

<a id="sym-255023"></a>

## UE::Learning::FCMAOptimizer::FCMAOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 32 · prototype

```
UE_API UE::Learning::FCMAOptimizer::FCMAOptimizer(const uint32 Seed,const FCMAOptimizerSettings & InSettings=FCMAOptimizerSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253951)

<a id="sym-255024"></a>

## UE::Learning::FCMAOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 34 · prototype

```
UE_API void UE::Learning::FCMAOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

[Разбор связанной реализации](symbols-0254.md#sym-253952)

<a id="sym-255025"></a>

## UE::Learning::FCMAOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 36 · prototype

```
UE_API void UE::Learning::FCMAOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

[Разбор связанной реализации](symbols-0254.md#sym-253954)

<a id="sym-255026"></a>

## UE::Learning::FCMAOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 40 · prototype

```
UE_API void UE::Learning::FCMAOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0254.md#sym-253957)

<a id="sym-255027"></a>

## UE::Learning::FCMAOptimizer::DefaultSampleNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 45 · prototype

```
UE_API int32 UE::Learning::FCMAOptimizer::DefaultSampleNum(const int32 DimensionNum)
```

[Разбор связанной реализации](symbols-0254.md#sym-253950)

<a id="sym-255028"></a>

## UE::Learning::FCMAOptimizer::Sample

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCMAOptimizer.h, строка 49 · prototype

```
UE_API void UE::Learning::FCMAOptimizer::Sample(TLearningArrayView<2,float> OutSamples)
```

[Разбор связанной реализации](symbols-0254.md#sym-253953)

<a id="sym-255029"></a>

## UE::Learning::FResetInstanceBuffer::Reserve

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 32 · prototype

```
UE_API void UE::Learning::FResetInstanceBuffer::Reserve(const int32 InMaxInstanceNum)
```

[Разбор связанной реализации](symbols-0254.md#sym-253958)

<a id="sym-255030"></a>

## UE::Learning::FResetInstanceBuffer::SetResetInstances

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 34 · prototype

```
UE_API void UE::Learning::FResetInstanceBuffer::SetResetInstances(const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0254.md#sym-253959)

<a id="sym-255031"></a>

## UE::Learning::FResetInstanceBuffer::SetResetInstancesFromCompletions

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 35 · prototype

```
UE_API void UE::Learning::FResetInstanceBuffer::SetResetInstancesFromCompletions(const TLearningArrayView<1,const ECompletionMode> Completions,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0254.md#sym-253960)

<a id="sym-255032"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstanceNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 36 · prototype

```
UE_API const int32 UE::Learning::FResetInstanceBuffer::GetResetInstanceNum() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253961)

<a id="sym-255033"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstances

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 37 · prototype

```
UE_API const FIndexSet UE::Learning::FResetInstanceBuffer::GetResetInstances() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253963)

<a id="sym-255034"></a>

## UE::Learning::FResetInstanceBuffer::GetResetInstancesArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 38 · prototype

```
UE_API const TArray<int32> & UE::Learning::FResetInstanceBuffer::GetResetInstancesArray() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253962)

<a id="sym-255035"></a>

## UE::Learning::Completion::CompletionModeString

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 51 · prototype

```
UE_API const TCHAR * UE::Learning::Completion::CompletionModeString(const ECompletionMode Completion)
```

[Разбор связанной реализации](symbols-0254.md#sym-253964)

Комментарий исходника

```
Converts a ECompletionMode into a string.
```

<a id="sym-255036"></a>

## UE::Learning::Completion::Or

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 58 · prototype

```
UE_API ECompletionMode UE::Learning::Completion::Or(const ECompletionMode Lhs,const ECompletionMode Rhs)
```

[Разбор связанной реализации](symbols-0254.md#sym-253965)

Комментарий исходника

```
Takes the logical Or of completions. More specifically, if either completion is `Terminated` that 
will be the result of this operator, otherwise either completion being `Truncated` takes priority 
over either being `Running`. Put simply: Terminated > Truncated > Running
```

<a id="sym-255037"></a>

## UE::Learning::Completion::EvaluateEndOfEpisodeCompletions

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCompletion.h, строка 69 · prototype

```
UE_API void UE::Learning::Completion::EvaluateEndOfEpisodeCompletions(TLearningArrayView<1,ECompletionMode> OutCompletions,const TLearningArrayView<1,const int32> EpisodeStepNums,const int32 EpisodeMaxStepNum,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0254.md#sym-253966)

Комментарий исходника

```
Set completions for all instances whose episode has reached the max number of steps.

@param OutCompletions					Output buffer to write completions to
@param EpisodeStepNums				Number of steps taken by each instance
@param EpisodeMaxStepNum				Maximum number of allowed steps
@param Instances						Instances to process
```

<a id="sym-255038"></a>

## UE::Learning::FNeuralNetworkCritic::FNeuralNetworkCritic

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCritic.h, строка 28 · prototype

```
UE_API UE::Learning::FNeuralNetworkCritic::FNeuralNetworkCritic(const int32 InMaxInstanceNum,const int32 InObservationEncodedNum,const int32 InMemoryStateNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings=FNeuralNetworkInferenceSettings ())
```

[Разбор связанной реализации](symbols-0254.md#sym-253967)

Комментарий исходника

```
Create a new Critic Object which takes the encoded observation state, and the memory state, and outputs the expected discounted returns.

@param InMaxInstanceNum				Maximum number of instances
@param InObservationEncodedNum		Size of the encoded observation vector
@param InMemoryStateNum				Size of the memory state
@param InNeuralNetwork				Neural network object
@param InInferenceSettings			Inference settings
```

<a id="sym-255039"></a>

## UE::Learning::FNeuralNetworkCritic::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCritic.h, строка 43 · prototype

```
UE_API void UE::Learning::FNeuralNetworkCritic::Evaluate(TLearningArrayView<1,float> OutputReturns,const TLearningArrayView<2,const float> InputObservationVectorsEncoded,const TLearningArrayView<2,const float> InputMemoryState,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0254.md#sym-253968)

Комментарий исходника

```
Evaluate the Critic

@param OutputReturns						Output expected discounted returns of shape (MaxInstanceNum)
@param InputObservationVectorsEncoded	Input encoded observation vectors of shape (MaxInstanceNum, ObservationEncodedNum)
@param InputMemoryState					Input memory state of shape (MaxInstanceNum, MemoryStateNum)
@param Instances							Set of instances to evaluate
```

<a id="sym-255040"></a>

## UE::Learning::FNeuralNetworkCritic::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCritic.h, строка 50 · prototype

```
UE_API void UE::Learning::FNeuralNetworkCritic::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

[Разбор связанной реализации](symbols-0254.md#sym-253969)

Комментарий исходника

```
Sets the NeuralNetwork and re-creates the NeuralNetworkInference object
```

<a id="sym-255041"></a>

## UE::Learning::FNeuralNetworkCritic::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningCritic.h, строка 53 · prototype

```
UE_API const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkCritic::GetNeuralNetwork() const
```

[Разбор связанной реализации](symbols-0254.md#sym-253970)

Комментарий исходника

```
Gets the NeuralNetwork associated with this Critic
```

<a id="sym-255042"></a>

## UE::Learning::FFrameAttribute::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 32 · prototype

```
UE_API void UE::Learning::FFrameAttribute::Check() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254113)

Комментарий исходника

```
Check if the FrameAttribute is well-formed.
```

<a id="sym-255043"></a>

## UE::Learning::FFrameAttribute::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 35 · prototype

```
UE_API bool UE::Learning::FFrameAttribute::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254115)

Комментарий исходника

```
True if the FrameAttribute is Empty, otherwise false
```

<a id="sym-255044"></a>

## UE::Learning::FFrameAttribute::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 38 · prototype

```
UE_API void UE::Learning::FFrameAttribute::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254114)

Комментарий исходника

```
Empties the FrameAttribute
```

<a id="sym-255045"></a>

## UE::Learning::FFrameAttribute::GetFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 41 · prototype

```
UE_API const FFrameRangeSet & UE::Learning::FFrameAttribute::GetFrameRangeSet() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254116)

Комментарий исходника

```
Gets the internal FrameRangeSet associated to this attribute
```

<a id="sym-255046"></a>

## UE::Learning::FFrameAttribute::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 44 · prototype

```
UE_API int32 UE::Learning::FFrameAttribute::GetTotalFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254117)

Комментарий исходника

```
Gets the total number of frames for this attribute
```

<a id="sym-255047"></a>

## UE::Learning::FFrameAttribute::GetTotalRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 47 · prototype

```
UE_API int32 UE::Learning::FFrameAttribute::GetTotalRangeNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254118)

Комментарий исходника

```
Gets the total number of ranges for this attribute
```

<a id="sym-255048"></a>

## UE::Learning::FFrameAttribute::GetChannelNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 50 · prototype

```
UE_API int32 UE::Learning::FFrameAttribute::GetChannelNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254119)

Комментарий исходника

```
Gets the number of channels in this attribute
```

<a id="sym-255049"></a>

## UE::Learning::FFrameAttribute::GetAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 53 · prototype

```
UE_API TLearningArrayView<2,const float> UE::Learning::FFrameAttribute::GetAttributeData() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254120)

Комментарий исходника

```
Gets a view of the complete large array of attribute data stored as (ChannelNum, TotalFrameNum)
```

<a id="sym-255050"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 56 · prototype

```
UE_API TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelAttributeData(const int32 ChannelIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254121)

Комментарий исходника

```
Gets a view of the complete attribute data for a single channel
```

<a id="sym-255051"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 59 · prototype

```
UE_API const float & UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame(const int32 ChannelIdx,const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254122)

Комментарий исходника

```
Gets the attribute value for a given channel and frame index
```

<a id="sym-255052"></a>

## UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 62 · prototype

```
UE_API TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData(const int32 ChannelIdx,const int32 EntryIdx,const int32 RangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254123)

Комментарий исходника

```
Gets the attribute data associated with a single channel, and range
```

<a id="sym-255053"></a>

## UE::Learning::FFrameAttribute::GetChannelRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 65 · prototype

```
UE_API TLearningArrayView<1,const float> UE::Learning::FFrameAttribute::GetChannelRangeAttributeData(const int32 ChannelIdx,const int32 RangeOffset,const int32 RangeLength) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254124)

Комментарий исходника

```
Gets the attribute data associated with range offset and length
```

<a id="sym-255054"></a>

## UE::Learning::FFrameAttribute::GetAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 68 · prototype

```
UE_API TLearningArrayView<2,float> UE::Learning::FFrameAttribute::GetAttributeData()
```

[Разбор связанной реализации](symbols-0255.md#sym-254125)

Комментарий исходника

```
Gets a view of the complete large array of attribute data stored as (ChannelNum, TotalFrameNum)
```

<a id="sym-255055"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 71 · prototype

```
UE_API TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelAttributeData(const int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-0255.md#sym-254126)

Комментарий исходника

```
Gets a view of the complete attribute data for a single channel
```

<a id="sym-255056"></a>

## UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 74 · prototype

```
UE_API float & UE::Learning::FFrameAttribute::GetChannelAttributeDataAtFrame(const int32 ChannelIdx,const int32 FrameIdx)
```

[Разбор связанной реализации](symbols-0255.md#sym-254127)

Комментарий исходника

```
Gets the attribute value for a given channel and frame index
```

<a id="sym-255057"></a>

## UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 77 · prototype

```
UE_API TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelEntryRangeAttributeData(const int32 ChannelIdx,const int32 EntryIdx,const int32 RangeIdx)
```

[Разбор связанной реализации](symbols-0255.md#sym-254128)

Комментарий исходника

```
Gets the attribute data associated with a single channel, and range
```

<a id="sym-255058"></a>

## UE::Learning::FFrameAttribute::GetChannelRangeAttributeData

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 80 · prototype

```
UE_API TLearningArrayView<1,float> UE::Learning::FFrameAttribute::GetChannelRangeAttributeData(const int32 ChannelIdx,const int32 RangeOffset,const int32 RangeLength)
```

[Разбор связанной реализации](symbols-0255.md#sym-254129)

Комментарий исходника

```
Gets the attribute data associated with range offset and length
```

<a id="sym-255059"></a>

## UE::Learning::FrameAttribute::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 140 · prototype

```
UE_API bool UE::Learning::FrameAttribute::Equal(const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254130)

Комментарий исходника

```
Checks if two frame attributes are equal
```

<a id="sym-255060"></a>

## UE::Learning::FrameAttribute::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 143 · prototype

```
UE_API void UE::Learning::FrameAttribute::Intersection(FFrameAttribute & OutFrameAttribute,const FFrameAttribute & FrameAttribute,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254131)

Комментарий исходника

```
Computes the intersection of a frame attribute and frame range set
```

<a id="sym-255061"></a>

## UE::Learning::FrameAttribute::NonZeroFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 146 · prototype

```
UE_API void UE::Learning::FrameAttribute::NonZeroFrameRangeSet(FFrameRangeSet & OutFrameRangeSet,const FFrameAttribute & FrameAttribute,const int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-0255.md#sym-254132)

Комментарий исходника

```
Computes the frame range set where the given channel is non-zero in the frame attribute.
```

<a id="sym-255062"></a>

## UE::Learning::FrameAttribute::Concat

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 149 · prototype

```
UE_API void UE::Learning::FrameAttribute::Concat(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254133)

Комментарий исходника

```
Concatenates the given frame attributes together.
```

<a id="sym-255063"></a>

## UE::Learning::FrameAttribute::ReduceOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 152 · prototype

```
UE_API void UE::Learning::FrameAttribute::ReduceOp(const FFrameAttribute & In,const ReduceOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254135)

Комментарий исходника

```
Computes a reduction on a frame attribute
```

<a id="sym-255064"></a>

## UE::Learning::FrameAttribute::NullaryOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 157 · prototype

```
UE_API void UE::Learning::FrameAttribute::NullaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameRangeSet & FrameRangeSet,const NullaryOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254136)

Комментарий исходника

```
Creates a frame attribute from zero arguments and the given op
```

<a id="sym-255065"></a>

## UE::Learning::FrameAttribute::UnaryOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 164 · prototype

```
UE_API void UE::Learning::FrameAttribute::UnaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameAttribute & In,const UnaryOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254137)

Комментарий исходника

```
Creates a frame attribute from another and the given op
```

<a id="sym-255066"></a>

## UE::Learning::FrameAttribute::InplaceOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 171 · prototype

```
UE_API void UE::Learning::FrameAttribute::InplaceOp(FFrameAttribute & InOut,const InplaceOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254138)

Комментарий исходника

```
Modifies a frame attribute in-place using the given op
```

<a id="sym-255067"></a>

## UE::Learning::FrameAttribute::BinaryOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 176 · prototype

```
UE_API void UE::Learning::FrameAttribute::BinaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs,const BinaryOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254139)

Комментарий исходника

```
Creates a frame attribute from two others and the given op. Performs an intersection of the Lhs and Rhs if they do not match.
```

<a id="sym-255068"></a>

## UE::Learning::FrameAttribute::NaryOp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 184 · prototype

```
UE_API void UE::Learning::FrameAttribute::NaryOp(FFrameAttribute & Out,const int32 OutChannelNum,const TArrayView<const ConstFrameAttributePtr> Inputs,const NaryOpFunction Op)
```

[Разбор связанной реализации](symbols-0255.md#sym-254140)

Комментарий исходника

```
Creates a frame attribute from multiple others and the given op.
```

<a id="sym-255069"></a>

## UE::Learning::FrameAttribute::FindMinimum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 192 · prototype

```
UE_API bool UE::Learning::FrameAttribute::FindMinimum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMinimumValue,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254141)

Комментарий исходника

```
Find the channel and frame with the smallest value
```

<a id="sym-255070"></a>

## UE::Learning::FrameAttribute::FindMaximum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 199 · prototype

```
UE_API bool UE::Learning::FrameAttribute::FindMaximum(int32 & OutChannelIdx,int32 & OutFrameIdx,float & OutMaximumValue,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254142)

Комментарий исходника

```
Find the channel and frame with the largest value
```

<a id="sym-255071"></a>

## UE::Learning::FrameAttribute::Select

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 207 · prototype

```
UE_API void UE::Learning::FrameAttribute::Select(FFrameAttribute & Out,const FFrameAttribute & Cond,const FFrameAttribute & True,const FFrameAttribute & False)
```

[Разбор связанной реализации](symbols-0255.md#sym-254143)

Комментарий исходника

```
Select between True and False frame attributes based on Cond.
```

<a id="sym-255072"></a>

## UE::Learning::FrameAttribute::Zeros

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 211 · prototype

```
UE_API void UE::Learning::FrameAttribute::Zeros(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const int32 ChannelNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254145)

Комментарий исходника

```
Create a frame attribute made up of zeros
```

<a id="sym-255073"></a>

## UE::Learning::FrameAttribute::Ones

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 214 · prototype

```
UE_API void UE::Learning::FrameAttribute::Ones(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const int32 ChannelNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254146)

Комментарий исходника

```
Create a frame attribute made up of ones
```

<a id="sym-255074"></a>

## UE::Learning::FrameAttribute::Fill

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 217 · prototype

```
UE_API void UE::Learning::FrameAttribute::Fill(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const TLearningArrayView<1,const float> Values)
```

[Разбор связанной реализации](symbols-0255.md#sym-254147)

Комментарий исходника

```
Create a frame attribute filled with the given value at each frame
```

<a id="sym-255075"></a>

## UE::Learning::FrameAttribute::Add

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 221 · prototype

```
UE_API void UE::Learning::FrameAttribute::Add(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254148)

Комментарий исходника

```
Add two frame attributes. Channel numbers must match.
```

<a id="sym-255076"></a>

## UE::Learning::FrameAttribute::Sub

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 224 · prototype

```
UE_API void UE::Learning::FrameAttribute::Sub(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254150)

Комментарий исходника

```
Subtract two frame attributes. Channel numbers must match.
```

<a id="sym-255077"></a>

## UE::Learning::FrameAttribute::Mul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 227 · prototype

```
UE_API void UE::Learning::FrameAttribute::Mul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254152)

Комментарий исходника

```
Multiply two frame attributes. Channel numbers must match.
```

<a id="sym-255078"></a>

## UE::Learning::FrameAttribute::Div

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 230 · prototype

```
UE_API void UE::Learning::FrameAttribute::Div(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254154)

Комментарий исходника

```
Divide two frame attributes. Channel numbers must match.
```

<a id="sym-255079"></a>

## UE::Learning::FrameAttribute::Max

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 233 · prototype

```
UE_API void UE::Learning::FrameAttribute::Max(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254156)

Комментарий исходника

```
Computes the component-wise maximum of two frame attributes. Channel numbers must match.
```

<a id="sym-255080"></a>

## UE::Learning::FrameAttribute::Min

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 236 · prototype

```
UE_API void UE::Learning::FrameAttribute::Min(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254158)

Комментарий исходника

```
Computes the component-wise minimum of two frame attributes. Channel numbers must match.
```

<a id="sym-255081"></a>

## UE::Learning::FrameAttribute::Dot

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 240 · prototype

```
UE_API void UE::Learning::FrameAttribute::Dot(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254160)

Комментарий исходника

```
Compute the dot product of two frame attributes. Channel numbers must match.
```

<a id="sym-255082"></a>

## UE::Learning::FrameAttribute::Cross

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 243 · prototype

```
UE_API void UE::Learning::FrameAttribute::Cross(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254162)

Комментарий исходника

```
Compute the cross product of two frame attributes. Both arguments are assumed to have 3 channels.
```

<a id="sym-255083"></a>

## UE::Learning::FrameAttribute::Copy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 246 · prototype

```
UE_API void UE::Learning::FrameAttribute::Copy(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254164)

Комментарий исходника

```
Copy a frame attribute.
```

<a id="sym-255084"></a>

## UE::Learning::FrameAttribute::Repeat

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 249 · prototype

```
UE_API void UE::Learning::FrameAttribute::Repeat(FFrameAttribute & Out,const int32 ChannelNum,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254166)

Комментарий исходника

```
Create a frame attribute filled with the given single channel frame attribute at each frame
```

<a id="sym-255085"></a>

## UE::Learning::FrameAttribute::Neg

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 252 · prototype

```
UE_API void UE::Learning::FrameAttribute::Neg(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254168)

Комментарий исходника

```
Negate a frame attribute.
```

<a id="sym-255086"></a>

## UE::Learning::FrameAttribute::Inv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 255 · prototype

```
UE_API void UE::Learning::FrameAttribute::Inv(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254170)

Комментарий исходника

```
Invert a frame attribute (compute 1/x).
```

<a id="sym-255087"></a>

## UE::Learning::FrameAttribute::Abs

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 258 · prototype

```
UE_API void UE::Learning::FrameAttribute::Abs(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254172)

Комментарий исходника

```
Compute the absolute value of a frame attribute.
```

<a id="sym-255088"></a>

## UE::Learning::FrameAttribute::Log

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 261 · prototype

```
UE_API void UE::Learning::FrameAttribute::Log(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254174)

Комментарий исходника

```
Compute the log of a frame attribute.
```

<a id="sym-255089"></a>

## UE::Learning::FrameAttribute::Exp

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 264 · prototype

```
UE_API void UE::Learning::FrameAttribute::Exp(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254176)

Комментарий исходника

```
Compute the exp of a frame attribute.
```

<a id="sym-255090"></a>

## UE::Learning::FrameAttribute::Sqrt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 267 · prototype

```
UE_API void UE::Learning::FrameAttribute::Sqrt(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254178)

Комментарий исходника

```
Compute the sqrt of a frame attribute.
```

<a id="sym-255091"></a>

## UE::Learning::FrameAttribute::Sin

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 270 · prototype

```
UE_API void UE::Learning::FrameAttribute::Sin(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254180)

Комментарий исходника

```
Compute the sin of a frame attribute.
```

<a id="sym-255092"></a>

## UE::Learning::FrameAttribute::Cos

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 273 · prototype

```
UE_API void UE::Learning::FrameAttribute::Cos(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254182)

Комментарий исходника

```
Compute the cos of a frame attribute.
```

<a id="sym-255093"></a>

## UE::Learning::FrameAttribute::Atan2

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 276 · prototype

```
UE_API void UE::Learning::FrameAttribute::Atan2(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254184)

Комментарий исходника

```
Compute the atan2 of two frame attributes.
```

<a id="sym-255094"></a>

## UE::Learning::FrameAttribute::NegInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 279 · prototype

```
UE_API void UE::Learning::FrameAttribute::NegInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254186)

Комментарий исходника

```
Compute the negation of a frame attribute in place.
```

<a id="sym-255095"></a>

## UE::Learning::FrameAttribute::InvInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 282 · prototype

```
UE_API void UE::Learning::FrameAttribute::InvInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254190)

Комментарий исходника

```
Compute 1/x of a frame attribute in place.
```

<a id="sym-255096"></a>

## UE::Learning::FrameAttribute::AbsInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 285 · prototype

```
UE_API void UE::Learning::FrameAttribute::AbsInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254192)

Комментарий исходника

```
Compute the absolute value of a frame attribute in place.
```

<a id="sym-255097"></a>

## UE::Learning::FrameAttribute::LogInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 288 · prototype

```
UE_API void UE::Learning::FrameAttribute::LogInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254194)

Комментарий исходника

```
Compute the log of a frame attribute in place.
```

<a id="sym-255098"></a>

## UE::Learning::FrameAttribute::ExpInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 291 · prototype

```
UE_API void UE::Learning::FrameAttribute::ExpInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254196)

Комментарий исходника

```
Compute the exp of a frame attribute in place.
```

<a id="sym-255099"></a>

## UE::Learning::FrameAttribute::SqrtInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 294 · prototype

```
UE_API void UE::Learning::FrameAttribute::SqrtInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254198)

Комментарий исходника

```
Compute the square root of a frame attribute in place.
```

<a id="sym-255100"></a>

## UE::Learning::FrameAttribute::ApproxAcosInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 297 · prototype

```
UE_API void UE::Learning::FrameAttribute::ApproxAcosInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254200)

Комментарий исходника

```
Compute the approximate acos of a frame attribute in place.
```

<a id="sym-255101"></a>

## UE::Learning::FrameAttribute::NormalizeInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 300 · prototype

```
UE_API void UE::Learning::FrameAttribute::NormalizeInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254202)

Комментарий исходника

```
Normalize the frame attribute in place.
```

<a id="sym-255102"></a>

## UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 303 · prototype

```
UE_API void UE::Learning::FrameAttribute::RepeatFirstRangeEntryInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254188)

Комментарий исходника

```
Repeats the first entry in the range across the rest of the range
```

<a id="sym-255103"></a>

## UE::Learning::FrameAttribute::Length

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 307 · prototype

```
UE_API void UE::Learning::FrameAttribute::Length(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254204)

Комментарий исходника

```
Compute the length of a frame attribute over the channels dimension.
```

<a id="sym-255104"></a>

## UE::Learning::FrameAttribute::Normalize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 310 · prototype

```
UE_API void UE::Learning::FrameAttribute::Normalize(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254206)

Комментарий исходника

```
Normalize a frame attribute over the channels dimension.
```

<a id="sym-255105"></a>

## UE::Learning::FrameAttribute::Index

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 313 · prototype

```
UE_API void UE::Learning::FrameAttribute::Index(FFrameAttribute & Out,const FFrameAttribute & In,const int32 ChannelIdx)
```

[Разбор связанной реализации](symbols-0255.md#sym-254208)

Комментарий исходника

```
Extract a single channel from frame attribute.
```

<a id="sym-255106"></a>

## UE::Learning::FrameAttribute::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 316 · prototype

```
UE_API void UE::Learning::FrameAttribute::Slice(FFrameAttribute & Out,const FFrameAttribute & In,const int32 StartChannelIdx,const int32 ChannelNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254210)

Комментарий исходника

```
Extract a range of channels from frame attribute.
```

<a id="sym-255107"></a>

## UE::Learning::FrameAttribute::AddConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 319 · prototype

```
UE_API void UE::Learning::FrameAttribute::AddConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254212)

Комментарий исходника

```
Add a constant value to a frame attribute. Channel number must match the size of Rhs.
```

<a id="sym-255108"></a>

## UE::Learning::FrameAttribute::SubConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 322 · prototype

```
UE_API void UE::Learning::FrameAttribute::SubConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254214)

Комментарий исходника

```
Subtract a constant value to a frame attribute. Channel number must match the size of Rhs.
```

<a id="sym-255109"></a>

## UE::Learning::FrameAttribute::MulConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 325 · prototype

```
UE_API void UE::Learning::FrameAttribute::MulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254216)

Комментарий исходника

```
Multiply a frame attribute by a constant value. Channel number must match the size of Rhs.
```

<a id="sym-255110"></a>

## UE::Learning::FrameAttribute::DivConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 328 · prototype

```
UE_API void UE::Learning::FrameAttribute::DivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254218)

Комментарий исходника

```
Divide a frame attribute by a constant value. Channel number must match the size of Rhs.
```

<a id="sym-255111"></a>

## UE::Learning::FrameAttribute::MaxConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 331 · prototype

```
UE_API void UE::Learning::FrameAttribute::MaxConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254220)

Комментарий исходника

```
Compute the component-wise maximum of a constant value and a frame attribute. Channel number must match the size of Rhs.
```

<a id="sym-255112"></a>

## UE::Learning::FrameAttribute::MinConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 334 · prototype

```
UE_API void UE::Learning::FrameAttribute::MinConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254222)

Комментарий исходника

```
Compute the component-wise minimum of a constant value and a frame attribute. Channel number must match the size of Rhs.
```

<a id="sym-255113"></a>

## UE::Learning::FrameAttribute::ConstantAdd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 338 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantAdd(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254224)

Комментарий исходника

```
Add a constant value to a frame attribute. Channel number must match the size of Lhs.
```

<a id="sym-255114"></a>

## UE::Learning::FrameAttribute::ConstantSub

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 341 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantSub(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254225)

Комментарий исходника

```
Subtract a constant value to a frame attribute. Channel number must match the size of Lhs.
```

<a id="sym-255115"></a>

## UE::Learning::FrameAttribute::ConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 344 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantMul(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254227)

Комментарий исходника

```
Multiply a frame attribute by a constant value. Channel number must match the size of Lhs.
```

<a id="sym-255116"></a>

## UE::Learning::FrameAttribute::ConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 347 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantDiv(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254228)

Комментарий исходника

```
Divide a frame attribute by a constant value. Channel number must match the size of Lhs.
```

<a id="sym-255117"></a>

## UE::Learning::FrameAttribute::ConstantMax

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 350 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantMax(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254230)

Комментарий исходника

```
Compute the component-wise maximum of a constant value and a frame attribute. Channel number must match the size of Lhs.
```

<a id="sym-255118"></a>

## UE::Learning::FrameAttribute::ConstantMin

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 353 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantMin(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254231)

Комментарий исходника

```
Compute the component-wise minimum of a constant value and a frame attribute. Channel number must match the size of Lhs.
```

<a id="sym-255119"></a>

## UE::Learning::FrameAttribute::ConstantDot

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 358 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantDot(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254232)

Комментарий исходника

```
Gets the dot product with a constant value. Channel number must match the size of Lhs.
```

<a id="sym-255120"></a>

## UE::Learning::FrameAttribute::ConstantSquaredDist

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 361 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantSquaredDist(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254234)

Комментарий исходника

```
Gets the squared euclidean distance to a constant value. Channel number must match the size of Lhs.
```

<a id="sym-255121"></a>

## UE::Learning::FrameAttribute::ConstantDist

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 364 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantDist(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254236)

Комментарий исходника

```
Gets the euclidean distance to a constant value. Channel number must match the size of Lhs.
```

<a id="sym-255122"></a>

## UE::Learning::FrameAttribute::AddConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 368 · prototype

```
UE_API void UE::Learning::FrameAttribute::AddConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254238)

Комментарий исходника

```
Add a frame attribute by a constant value in-place. Channel number must match the size of Rhs.
```

<a id="sym-255123"></a>

## UE::Learning::FrameAttribute::SubConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 371 · prototype

```
UE_API void UE::Learning::FrameAttribute::SubConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254240)

Комментарий исходника

```
Subtract a frame attribute by a constant value in-place. Channel number must match the size of Rhs.
```

<a id="sym-255124"></a>

## UE::Learning::FrameAttribute::MulConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 374 · prototype

```
UE_API void UE::Learning::FrameAttribute::MulConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254242)

Комментарий исходника

```
Multiply a frame attribute by a constant value in-place. Channel number must match the size of Rhs.
```

<a id="sym-255125"></a>

## UE::Learning::FrameAttribute::DivConstantInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 377 · prototype

```
UE_API void UE::Learning::FrameAttribute::DivConstantInplace(FFrameAttribute & InOut,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254244)

Комментарий исходника

```
Divide a frame attribute by a constant value in-place. Channel number must match the size of Rhs.
```

<a id="sym-255126"></a>

## UE::Learning::FrameAttribute::Sum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 381 · prototype

```
UE_API void UE::Learning::FrameAttribute::Sum(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> Inputs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254246)

Комментарий исходника

```
Compute the sum of an array of frame attributes. Channel numbers must match.
```

<a id="sym-255127"></a>

## UE::Learning::FrameAttribute::Prod

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 384 · prototype

```
UE_API void UE::Learning::FrameAttribute::Prod(FFrameAttribute & Out,const TArrayView<const ConstFrameAttributePtr> Inputs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254247)

Комментарий исходника

```
Compute the product of an array of frame attributes. Channel numbers must match.
```

<a id="sym-255128"></a>

## UE::Learning::FrameAttribute::LogicalAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 388 · prototype

```
UE_API void UE::Learning::FrameAttribute::LogicalAnd(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254248)

Комментарий исходника

```
Computes the logical and of two frame attributes. Channel numbers must match.
```

<a id="sym-255129"></a>

## UE::Learning::FrameAttribute::LogicalOr

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 391 · prototype

```
UE_API void UE::Learning::FrameAttribute::LogicalOr(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254250)

Комментарий исходника

```
Computes the logical or of two frame attributes. Channel numbers must match.
```

<a id="sym-255130"></a>

## UE::Learning::FrameAttribute::LogicalNot

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 394 · prototype

```
UE_API void UE::Learning::FrameAttribute::LogicalNot(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254252)

Комментарий исходника

```
Computes the logical not of a frame attribute.
```

<a id="sym-255131"></a>

## UE::Learning::FrameAttribute::Gt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 398 · prototype

```
UE_API void UE::Learning::FrameAttribute::Gt(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254254)

Комментарий исходника

```
Computes if the values in one frame attribute are greater than another. Channel numbers must match.
```

<a id="sym-255132"></a>

## UE::Learning::FrameAttribute::Ge

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 401 · prototype

```
UE_API void UE::Learning::FrameAttribute::Ge(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254256)

Комментарий исходника

```
Computes if the values in one frame attribute are greater than or equal to another. Channel numbers must match.
```

<a id="sym-255133"></a>

## UE::Learning::FrameAttribute::Lt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 404 · prototype

```
UE_API void UE::Learning::FrameAttribute::Lt(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254258)

Комментарий исходника

```
Computes if the values in one frame attribute are less than another. Channel numbers must match.
```

<a id="sym-255134"></a>

## UE::Learning::FrameAttribute::Le

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 407 · prototype

```
UE_API void UE::Learning::FrameAttribute::Le(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254260)

Комментарий исходника

```
Computes if the values in one frame attribute are less than or equal to another. Channel numbers must match.
```

<a id="sym-255135"></a>

## UE::Learning::FrameAttribute::Eq

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 410 · prototype

```
UE_API void UE::Learning::FrameAttribute::Eq(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254262)

Комментарий исходника

```
Computes if the values in one frame attribute are equal to another. Channel numbers must match.
```

<a id="sym-255136"></a>

## UE::Learning::FrameAttribute::Neq

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 413 · prototype

```
UE_API void UE::Learning::FrameAttribute::Neq(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254264)

Комментарий исходника

```
Computes if the values in one frame attribute are not equal to another. Channel numbers must match.
```

<a id="sym-255137"></a>

## UE::Learning::FrameAttribute::GtConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 417 · prototype

```
UE_API void UE::Learning::FrameAttribute::GtConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254266)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than a constant. Channel number must match the size of Rhs.
```

<a id="sym-255138"></a>

## UE::Learning::FrameAttribute::GeConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 420 · prototype

```
UE_API void UE::Learning::FrameAttribute::GeConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254268)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than or equal to a constant. Channel number must match the size of Rhs.
```

<a id="sym-255139"></a>

## UE::Learning::FrameAttribute::LtConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 423 · prototype

```
UE_API void UE::Learning::FrameAttribute::LtConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254270)

Комментарий исходника

```
Computes if the values in a frame attribute are less than a constant. Channel number must match the size of Rhs.
```

<a id="sym-255140"></a>

## UE::Learning::FrameAttribute::LeConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 426 · prototype

```
UE_API void UE::Learning::FrameAttribute::LeConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254272)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than or equal to a constant. Channel number must match the size of Rhs.
```

<a id="sym-255141"></a>

## UE::Learning::FrameAttribute::EqConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 429 · prototype

```
UE_API void UE::Learning::FrameAttribute::EqConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254274)

Комментарий исходника

```
Computes if the values in a frame attribute are equal to a constant. Channel number must match the size of Rhs.
```

<a id="sym-255142"></a>

## UE::Learning::FrameAttribute::NeqConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 432 · prototype

```
UE_API void UE::Learning::FrameAttribute::NeqConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const TLearningArrayView<1,const float> Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254276)

Комментарий исходника

```
Computes if the values in a frame attribute are not equal to a constant. Channel number must match the size of Rhs.
```

<a id="sym-255143"></a>

## UE::Learning::FrameAttribute::ConstantGt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 436 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantGt(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254278)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than a constant. Channel number must match the size of Lhs.
```

<a id="sym-255144"></a>

## UE::Learning::FrameAttribute::ConstantGe

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 439 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantGe(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254280)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than or equal to a constant. Channel number must match the size of Lhs.
```

<a id="sym-255145"></a>

## UE::Learning::FrameAttribute::ConstantLt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 442 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantLt(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254282)

Комментарий исходника

```
Computes if the values in a frame attribute are less than a constant. Channel number must match the size of Lhs.
```

<a id="sym-255146"></a>

## UE::Learning::FrameAttribute::ConstantLe

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 445 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantLe(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254284)

Комментарий исходника

```
Computes if the values in a frame attribute are greater than or equal to a constant. Channel number must match the size of Lhs.
```

<a id="sym-255147"></a>

## UE::Learning::FrameAttribute::ConstantEq

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 448 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantEq(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254286)

Комментарий исходника

```
Computes if the values in a frame attribute are equal to a constant. Channel number must match the size of Lhs.
```

<a id="sym-255148"></a>

## UE::Learning::FrameAttribute::ConstantNeq

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 451 · prototype

```
UE_API void UE::Learning::FrameAttribute::ConstantNeq(FFrameAttribute & Out,const TLearningArrayView<1,const float> Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254287)

Комментарий исходника

```
Computes if the values in a frame attribute are not equal to a constant. Channel number must match the size of Lhs.
```

<a id="sym-255149"></a>

## UE::Learning::FrameAttribute::FilterGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 455 · prototype

```
UE_API void UE::Learning::FrameAttribute::FilterGaussian(FFrameAttribute & Out,const FFrameAttribute & In,const float StdInFrames)
```

[Разбор связанной реализации](symbols-0255.md#sym-254288)

Комментарий исходника

```
Applies a Gaussian smoothing filter to the ranges of values in the frame attribute.
```

<a id="sym-255150"></a>

## UE::Learning::FrameAttribute::FilterMajorityVote

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 458 · prototype

```
UE_API void UE::Learning::FrameAttribute::FilterMajorityVote(FFrameAttribute & Out,const FFrameAttribute & In,const int32 FilterWidthFrames)
```

[Разбор связанной реализации](symbols-0255.md#sym-254290)

Комментарий исходника

```
Applies a Majority Vote filter to the ranges of values in the frame attribute.
```

<a id="sym-255151"></a>

## UE::Learning::FrameAttribute::FilterSavGol

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 461 · prototype

```
UE_API void UE::Learning::FrameAttribute::FilterSavGol(FFrameAttribute & Out,const FFrameAttribute & In,const int32 FilterWidthFrames,const int32 PolynomialDegree,const bool bGaussianWindowed)
```

[Разбор связанной реализации](symbols-0255.md#sym-254292)

Комментарий исходника

```
Applies a SavGol filter to the ranges of values in the frame attribute.
```

<a id="sym-255152"></a>

## UE::Learning::FrameAttribute::Mean

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 465 · prototype

```
UE_API void UE::Learning::FrameAttribute::Mean(TLearningArrayView<1,float> OutMean,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254294)

Комментарий исходника

```
Computes the mean across all frames. OutMean should be size of the number of channels
```

<a id="sym-255153"></a>

## UE::Learning::FrameAttribute::MeanStd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 468 · prototype

```
UE_API void UE::Learning::FrameAttribute::MeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutStd,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254296)

Комментарий исходника

```
Computes the mean and std across all frames. OutMean and OutStd should be size of the number of channels
```

<a id="sym-255154"></a>

## UE::Learning::FrameAttribute::LogMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 471 · prototype

```
UE_API void UE::Learning::FrameAttribute::LogMeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutLogStd,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254302)

Комментарий исходника

```
Computes the mean and log std across all frames in the log space. OutMean and OutLogStd should be size of the number of channels
```

<a id="sym-255155"></a>

## UE::Learning::FrameAttribute::MinMax

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 474 · prototype

```
UE_API void UE::Learning::FrameAttribute::MinMax(TLearningArrayView<1,float> OutMin,TLearningArrayView<1,float> OutMax,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254304)

Комментарий исходника

```
Computes the min and max across all frames. OutMin and OutMax should be size of the number of channels
```

<a id="sym-255156"></a>

## UE::Learning::FrameAttribute::AngularMean

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 477 · prototype

```
UE_API void UE::Learning::FrameAttribute::AngularMean(TLearningArrayView<1,float> OutMean,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254298)

Комментарий исходника

```
Computes the angular mean across all frames.
```

<a id="sym-255157"></a>

## UE::Learning::FrameAttribute::AngularMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 480 · prototype

```
UE_API void UE::Learning::FrameAttribute::AngularMeanStd(TLearningArrayView<1,float> OutMean,TLearningArrayView<1,float> OutStd,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254300)

Комментарий исходника

```
Computes the angular mean and std across all frames.
```

<a id="sym-255158"></a>

## UE::Learning::FrameAttribute::QuatMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 484 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254306)

Комментарий исходника

```
Computes the quaternion multiplication of two frame attributes. Both arguments are assumed to have 4 channels.
```

<a id="sym-255159"></a>

## UE::Learning::FrameAttribute::QuatDiv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 487 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatDiv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254308)

Комментарий исходника

```
Computes the quaternion division of two frame attributes. Both arguments are assumed to have 4 channels.
```

<a id="sym-255160"></a>

## UE::Learning::FrameAttribute::QuatInv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 490 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatInv(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254309)

Комментарий исходника

```
Compute the quaternion inverse of a frame attribute. Argument is assumed to have 4 channels.
```

<a id="sym-255161"></a>

## UE::Learning::FrameAttribute::QuatAbs

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 493 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatAbs(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254311)

Комментарий исходника

```
Compute the quaternion closest to the identity quaternion for a frame attribute. Argument is assumed to have 4 channels.
```

<a id="sym-255162"></a>

## UE::Learning::FrameAttribute::QuatToRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 496 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatToRotationVector(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254313)

Комментарий исходника

```
Compute a rotation vector from a quaternion. Argument is assumed to have 4 channels.
```

<a id="sym-255163"></a>

## UE::Learning::FrameAttribute::QuatFromRotationVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 499 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatFromRotationVector(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254315)

Комментарий исходника

```
Compute a quaternion from a rotation vector. Argument is assumed to have 3 channels.
```

<a id="sym-255164"></a>

## UE::Learning::FrameAttribute::QuatFromBasisDirections

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 502 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatFromBasisDirections(FFrameAttribute & Out,const FFrameAttribute & Forward,const FFrameAttribute & Right,const FFrameAttribute & Up)
```

[Разбор связанной реализации](symbols-0255.md#sym-254319)

Комментарий исходника

```
Compute a quaternion from a set of basis directions. Arguments are assumed to have 3 channels.
```

<a id="sym-255165"></a>

## UE::Learning::FrameAttribute::QuatFromPitchYawRoll

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 505 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatFromPitchYawRoll(FFrameAttribute & Out,const FFrameAttribute & Pitch,const FFrameAttribute & Yaw,const FFrameAttribute & Roll)
```

[Разбор связанной реализации](symbols-0255.md#sym-254317)

Комментарий исходника

```
Compute a quaternion from pitch, yaw and roll.
```

<a id="sym-255166"></a>

## UE::Learning::FrameAttribute::QuatInvMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 508 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatInvMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254321)

Комментарий исходника

```
Computes the quaternion inverse multiplication of two frame attributes. Both arguments are assumed to have 4 channels.
```

<a id="sym-255167"></a>

## UE::Learning::FrameAttribute::QuatMulInv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 511 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatMulInv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254323)

Комментарий исходника

```
Computes the quaternion multiplication inverse of two frame attributes. Both arguments are assumed to have 4 channels.
```

<a id="sym-255168"></a>

## UE::Learning::FrameAttribute::QuatRotate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 514 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatRotate(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254325)

Комментарий исходника

```
Computes the rotation of the Rhs by the Lhs quaternion. Lhs is assumed to have 4 channels, and Rhs is assumed to have 3.
```

<a id="sym-255169"></a>

## UE::Learning::FrameAttribute::QuatUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 517 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatUnrotate(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254327)

Комментарий исходника

```
Computes the inverse rotation of the Rhs by the Lhs quaternion. Lhs is assumed to have 4 channels, and Rhs is assumed to have 3.
```

<a id="sym-255170"></a>

## UE::Learning::FrameAttribute::QuatBetween

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 520 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatBetween(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254329)

Комментарий исходника

```
Computes the shortest rotation between two vectors. Both arguments are assumed to have 3 channels.
```

<a id="sym-255171"></a>

## UE::Learning::FrameAttribute::QuatMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 523 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254331)

Комментарий исходника

```
Computes the quaternion multiplication of a frame attribute by the given quaternion. Lhs is assumed to have 4 channels.
```

<a id="sym-255172"></a>

## UE::Learning::FrameAttribute::QuatDivConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 526 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatDivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254333)

Комментарий исходника

```
Computes the quaternion division of a frame attribute by the given quaternion. Lhs is assumed to have 4 channels.
```

<a id="sym-255173"></a>

## UE::Learning::FrameAttribute::QuatInvMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 529 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatInvMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254334)

Комментарий исходника

```
Computes the quaternion inverse multiplication of a frame attribute by the given quaternion. Lhs is assumed to have 4 channels.
```

<a id="sym-255174"></a>

## UE::Learning::FrameAttribute::QuatMulInvConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 532 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatMulInvConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254336)

Комментарий исходника

```
Computes the quaternion multiplication inverse of a frame attribute by the given quaternion. Lhs is assumed to have 4 channels.
```

<a id="sym-255175"></a>

## UE::Learning::FrameAttribute::QuatRotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 535 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatRotateConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254338)

Комментарий исходника

```
Computes the quaternion rotation of the given vector by a frame attribute. Lhs is assumed to have 4 channels.
```

<a id="sym-255176"></a>

## UE::Learning::FrameAttribute::QuatUnrotateConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 538 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatUnrotateConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254340)

Комментарий исходника

```
Computes the quaternion inverse rotation of the given vector by a frame attribute. Lhs is assumed to have 4 channels.
```

<a id="sym-255177"></a>

## UE::Learning::FrameAttribute::QuatBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 541 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatBetweenConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254342)

Комментарий исходника

```
Computes the quaternion between the given frame attribute and vector. Lhs is assumed to have 3 channels.
```

<a id="sym-255178"></a>

## UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 544 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatApproxShortestAngleBetweenConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FQuat4f Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254344)

Комментарий исходника

```
Computes a fast approximation of the shortest angle between the given frame attribute and the quaternion. Lhs is assumed to have 4 channels.
```

<a id="sym-255179"></a>

## UE::Learning::FrameAttribute::QuatConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 547 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantMul(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254346)

Комментарий исходника

```
Computes the quaternion multiplication of a frame attribute by the given quaternion. Rhs is assumed to have 4 channels.
```

<a id="sym-255180"></a>

## UE::Learning::FrameAttribute::QuatConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 550 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantDiv(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254348)

Комментарий исходника

```
Computes the quaternion division of a frame attribute by the given quaternion. Rhs is assumed to have 4 channels.
```

<a id="sym-255181"></a>

## UE::Learning::FrameAttribute::QuatConstantInvMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 553 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantInvMul(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254349)

Комментарий исходника

```
Computes the quaternion inverse multiplication of a frame attribute by the given quaternion. Rhs is assumed to have 4 channels.
```

<a id="sym-255182"></a>

## UE::Learning::FrameAttribute::QuatConstantMulInv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 556 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantMulInv(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254351)

Комментарий исходника

```
Computes the quaternion multiplication inverse of a frame attribute by the given quaternion. Rhs is assumed to have 4 channels.
```

<a id="sym-255183"></a>

## UE::Learning::FrameAttribute::QuatConstantRotate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 559 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantRotate(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254353)

Комментарий исходника

```
Computes the quaternion rotation of the given frame attribute. Rhs is assumed to have 3 channels.
```

<a id="sym-255184"></a>

## UE::Learning::FrameAttribute::QuatConstantUnrotate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 562 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantUnrotate(FFrameAttribute & Out,const FQuat4f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254355)

Комментарий исходника

```
Computes the quaternion inverse rotation of the given frame attribute. Rhs is assumed to have 3 channels.
```

<a id="sym-255185"></a>

## UE::Learning::FrameAttribute::QuatConstantBetween

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 565 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatConstantBetween(FFrameAttribute & Out,const FVector3f Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254357)

Комментарий исходника

```
Computes the quaternion between the given frame attribute and vector. Rhs is assumed to have 3 channels.
```

<a id="sym-255186"></a>

## UE::Learning::FrameAttribute::QuatMeanStd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 568 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatMeanStd(FQuat4f & OutMean,FVector3f & OutStd,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254359)

Комментарий исходника

```
Computes the quaternion mean and std across all frames.
```

<a id="sym-255187"></a>

## UE::Learning::FrameAttribute::QuatPitch

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 571 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatPitch(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254361)

Комментарий исходника

```
Computes the pitch component of a quaternion rotation. Argument is assumed to have 4 channels.
```

<a id="sym-255188"></a>

## UE::Learning::FrameAttribute::QuatYaw

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 574 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatYaw(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254363)

Комментарий исходника

```
Computes the yaw component of a quaternion rotation. Argument is assumed to have 4 channels.
```

<a id="sym-255189"></a>

## UE::Learning::FrameAttribute::QuatRoll

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 577 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatRoll(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254365)

Комментарий исходника

```
Computes the roll component of a quaternion rotation. Argument is assumed to have 4 channels.
```

<a id="sym-255190"></a>

## UE::Learning::FrameAttribute::WrapAngleInplace

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 581 · prototype

```
UE_API void UE::Learning::FrameAttribute::WrapAngleInplace(FFrameAttribute & InOut)
```

[Разбор связанной реализации](symbols-0255.md#sym-254367)

Комментарий исходника

```
Wraps a frame attribute in-place into the range -UE_PI, UE_PI
```

<a id="sym-255191"></a>

## UE::Learning::FrameAttribute::AngleToDirection3D

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 584 · prototype

```
UE_API void UE::Learning::FrameAttribute::AngleToDirection3D(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254369)

Комментарий исходника

```
Computes a 3D direction from a scalar angle, leaving the Z component as zero
```

<a id="sym-255192"></a>

## UE::Learning::FrameAttribute::Direction3DToAngle

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 587 · prototype

```
UE_API void UE::Learning::FrameAttribute::Direction3DToAngle(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254371)

Комментарий исходника

```
Computes an angle from a 3D direction ignoring the Z component
```

<a id="sym-255193"></a>

## UE::Learning::FrameAttribute::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 591 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformMake(FFrameAttribute & Out,const FFrameAttribute & Location,const FFrameAttribute & Rotation,const FFrameAttribute & Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254373)

Комментарий исходника

```
Make a transform attribute from a location, rotation, and scale
```

<a id="sym-255194"></a>

## UE::Learning::FrameAttribute::TransformMake

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 594 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformMake(FFrameAttribute & Out,const FFrameAttribute & Location,const FFrameAttribute & Rotation)
```

[Разбор связанной реализации](symbols-0255.md#sym-254375)

Комментарий исходника

```
Make a transform attribute from a location and rotation
```

<a id="sym-255195"></a>

## UE::Learning::FrameAttribute::TransformMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 597 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformMul(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254377)

Комментарий исходника

```
Computes the transform multiplication of two frame attributes. Both arguments are assumed to have 10 channels.
```

<a id="sym-255196"></a>

## UE::Learning::FrameAttribute::TransformDiv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 600 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformDiv(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254379)

Комментарий исходника

```
Computes the transform division of two frame attributes. Both arguments are assumed to have 10 channels.
```

<a id="sym-255197"></a>

## UE::Learning::FrameAttribute::TransformMulConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 603 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformMulConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FTransform3f & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254381)

Комментарий исходника

```
Computes the transform multiplication of a frame attribute and a constant value. Argument is assumed to have 10 channels.
```

<a id="sym-255198"></a>

## UE::Learning::FrameAttribute::TransformDivConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 606 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformDivConstant(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FTransform3f & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254383)

Комментарий исходника

```
Computes the transform division of a frame attribute and a constant value. Argument is assumed to have 10 channels.
```

<a id="sym-255199"></a>

## UE::Learning::FrameAttribute::TransformConstantMul

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 609 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformConstantMul(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254385)

Комментарий исходника

```
Computes the transform multiplication of a frame attribute and a constant value. Argument is assumed to have 10 channels.
```

<a id="sym-255200"></a>

## UE::Learning::FrameAttribute::TransformConstantDiv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 612 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformConstantDiv(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254387)

Комментарий исходника

```
Computes the transform division of a frame attribute and a constant value. Argument is assumed to have 10 channels.
```

<a id="sym-255201"></a>

## UE::Learning::FrameAttribute::TransformInv

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 615 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformInv(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254389)

Комментарий исходника

```
Compute the transform inverse of a frame attribute. Argument is assumed to have 10 channels.
```

<a id="sym-255202"></a>

## UE::Learning::FrameAttribute::TransformLocation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 618 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformLocation(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254391)

Комментарий исходника

```
Gets the location part of a transform. Argument is assumed to have 10 channels.
```

<a id="sym-255203"></a>

## UE::Learning::FrameAttribute::TransformRotation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 621 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformRotation(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254392)

Комментарий исходника

```
Gets the rotation part of a transform. Argument is assumed to have 10 channels.
```

<a id="sym-255204"></a>

## UE::Learning::FrameAttribute::TransformScale

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 624 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformScale(FFrameAttribute & Out,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254393)

Комментарий исходника

```
Gets the scale part of a transform. Argument is assumed to have 10 channels.
```

<a id="sym-255205"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantLocation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 627 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformApplyConstantLocation(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254394)

Комментарий исходника

```
Applies the transform to a location
```

<a id="sym-255206"></a>

## UE::Learning::FrameAttribute::TransformApplyConstantDirection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 630 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformApplyConstantDirection(FFrameAttribute & Out,const FFrameAttribute & Lhs,const FVector3f & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254396)

Комментарий исходника

```
Applies the transform to a direction
```

<a id="sym-255207"></a>

## UE::Learning::FrameAttribute::TransformConstantApply

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 633 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformConstantApply(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254398)

Комментарий исходника

```
Applies the transform to a vector
```

<a id="sym-255208"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 636 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformConstantApplyNoTranslation(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254400)

Комментарий исходника

```
Applies the transform to a vector without translation (i.e. rotation and scale only)
```

<a id="sym-255209"></a>

## UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 639 · prototype

```
UE_API void UE::Learning::FrameAttribute::TransformConstantApplyNoTranslationScale(FFrameAttribute & Out,const FTransform3f & Lhs,const FFrameAttribute & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254402)

Комментарий исходника

```
Applies the transform to a vector without translation or scale (i.e. rotation only)
```

<a id="sym-255210"></a>

## UE::Learning::FrameAttribute::InertializationDistanceConstant

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 643 · prototype

```
UE_API void UE::Learning::FrameAttribute::InertializationDistanceConstant(FFrameAttribute & Out,const FFrameAttribute & LhsPos,const FFrameAttribute & LhsVel,const TArrayView<const float> RhsLoc,const TArrayView<const float> RhsVel,const float BlendTime,const float LocWeight,const float VelWeight)
```

[Разбор связанной реализации](symbols-0255.md#sym-254404)

Комментарий исходника

```
Inertialization distance for a cubic inertialization function. See: https://theorangeduck.com/page/inertialization-transition-cost
```

<a id="sym-255211"></a>

## UE::Learning::FrameAttribute::LocationDistanceTraveled

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 654 · prototype

```
UE_API void UE::Learning::FrameAttribute::LocationDistanceTraveled(TArrayView<float> OutDistancesTraveled,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254406)

Комментарий исходника

```
Gets distance traveled of each range in a location frame attribute
```

<a id="sym-255212"></a>

## UE::Learning::FrameAttribute::QuatAngleTraveled

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 657 · prototype

```
UE_API void UE::Learning::FrameAttribute::QuatAngleTraveled(TArrayView<float> OutAnglesTraveled,const FFrameAttribute & In)
```

[Разбор связанной реализации](symbols-0255.md#sym-254408)

Комментарий исходника

```
Gets angle traveled of each range in a quat frame attribute
```

<a id="sym-255213"></a>

## UE::Learning::FrameAttribute::ExtractPhase

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameAttribute.h, строка 670 · prototype

```
UE_API void UE::Learning::FrameAttribute::ExtractPhase(FFrameAttribute & Out,const FFrameRangeSet & FrameRangeSet,const FFrameSet & ZeroPhaseFrames,const FFrameSet & HalfPhaseFrames,const EPhaseExtrapolationMode Extrapolation=EPhaseExtrapolationMode::Repeat)
```

[Разбор связанной реализации](symbols-0255.md#sym-254410)

Комментарий исходника

```
Extract the phase for a given set of frame ranges, using the labeled events
```

<a id="sym-255214"></a>

## UE::Learning::FFrameRangeSet::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 34 · prototype

```
UE_API void UE::Learning::FFrameRangeSet::Check() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254438)

Комментарий исходника

```
Check if the FrameRangeSet is well-formed (i.e. correctly sorted without duplicate entries)
```

<a id="sym-255215"></a>

## UE::Learning::FFrameRangeSet::AddEntry

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 40 · prototype

```
UE_API void UE::Learning::FFrameRangeSet::AddEntry(const int32 InSequence,const TLearningArrayView<1,const int32> InStarts,const TLearningArrayView<1,const int32> InLengths)
```

[Разбор связанной реализации](symbols-0255.md#sym-254477)

Комментарий исходника

```
Adds the given ranges associated with the given sequence to the set. Assumes this sequence (and no sequences with a larger index)
are already added to the set.
```

<a id="sym-255216"></a>

## UE::Learning::FFrameRangeSet::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 46 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254439)

Комментарий исходника

```
True if the FrameRangeSet is Empty, otherwise false
```

<a id="sym-255217"></a>

## UE::Learning::FFrameRangeSet::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 49 · prototype

```
UE_API void UE::Learning::FFrameRangeSet::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254440)

Комментарий исходника

```
Empties the FrameRangeSet
```

<a id="sym-255218"></a>

## UE::Learning::FFrameRangeSet::GetEntryNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 52 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254441)

Комментарий исходника

```
Gets the number of entries in the FrameRangeSet
```

<a id="sym-255219"></a>

## UE::Learning::FFrameRangeSet::GetEntrySequences

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 55 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntrySequences() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254442)

Комментарий исходника

```
Returns an array of sequences for each entry
```

<a id="sym-255220"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeNums

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 58 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeNums() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254443)

Комментарий исходника

```
Returns an array for the number of ranges in each entry
```

<a id="sym-255221"></a>

## UE::Learning::FFrameRangeSet::GetEntrySequence

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 61 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntrySequence(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254444)

Комментарий исходника

```
Gets the sequence associated with a given entry
```

<a id="sym-255222"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 64 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryRangeNum(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254445)

Комментарий исходника

```
Gets the number of ranges for a given entry
```

<a id="sym-255223"></a>

## UE::Learning::FFrameRangeSet::GetEntryTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 67 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryTotalFrameNum(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254446)

Комментарий исходника

```
Computes the total number of frames given by all ranges in an entry
```

<a id="sym-255224"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 70 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeStarts(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254447)

Комментарий исходника

```
Gets all the range starts associated with a given entry
```

<a id="sym-255225"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeLengths

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 73 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeLengths(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254448)

Комментарий исходника

```
Gets all the range lengths associated with a given entry
```

<a id="sym-255226"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeOffsets

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 76 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetEntryRangeOffsets(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254449)

Комментарий исходника

```
Gets all the range offsets associated with a given entry
```

<a id="sym-255227"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStart

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 79 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryRangeStart(const int32 EntryIdx,const int32 RangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254450)

Комментарий исходника

```
Gets the range start associated with a given entry and range index
```

<a id="sym-255228"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeLength

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 82 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryRangeLength(const int32 EntryIdx,const int32 RangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254451)

Комментарий исходника

```
Gets the range length associated with a given entry and range index
```

<a id="sym-255229"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStop

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 85 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryRangeStop(const int32 EntryIdx,const int32 RangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254452)

Комментарий исходника

```
Gets the range stop associated with a given entry and range index
```

<a id="sym-255230"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeOffset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 88 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetEntryRangeOffset(const int32 EntryIdx,const int32 RangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254453)

Комментарий исходника

```
Computes the offset associated with a given entry and range index
```

<a id="sym-255231"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeStartTime

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 91 · prototype

```
UE_API float UE::Learning::FFrameRangeSet::GetEntryRangeStartTime(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254454)

Комментарий исходника

```
Gets the range start time associated with a given entry and range index
```

<a id="sym-255232"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeEndTime

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 94 · prototype

```
UE_API float UE::Learning::FFrameRangeSet::GetEntryRangeEndTime(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254455)

Комментарий исходника

```
Gets the range end time associated with a given entry and range index
```

<a id="sym-255233"></a>

## UE::Learning::FFrameRangeSet::GetEntryRangeDuration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 97 · prototype

```
UE_API float UE::Learning::FFrameRangeSet::GetEntryRangeDuration(const int32 EntryIdx,const int32 RangeIdx,const float FrameDeltaTime) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254456)

Комментарий исходника

```
Gets the range duration associated with a given entry and range index
```

<a id="sym-255234"></a>

## UE::Learning::FFrameRangeSet::GetTotalRangeNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 100 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetTotalRangeNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254457)

Комментарий исходника

```
Computes the total number of ranges across all entries
```

<a id="sym-255235"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 103 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeStarts() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254458)

Комментарий исходника

```
Gets an array of the range starts for all ranges
```

<a id="sym-255236"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeLengths

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 106 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeLengths() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254459)

Комментарий исходника

```
Gets an array of the range lengths for all ranges
```

<a id="sym-255237"></a>

## UE::Learning::FFrameRangeSet::GetAllRangeOffsets

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 109 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameRangeSet::GetAllRangeOffsets() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254460)

Комментарий исходника

```
Gets an array of the range offsets for all ranges
```

<a id="sym-255238"></a>

## UE::Learning::FFrameRangeSet::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 112 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetTotalFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254461)

Комментарий исходника

```
Computes the total number of frames across all entries and ranges
```

<a id="sym-255239"></a>

## UE::Learning::FFrameRangeSet::GetAverageFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 115 · prototype

```
UE_API float UE::Learning::FFrameRangeSet::GetAverageFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254462)

Комментарий исходника

```
Computes the average number of frames across all entries and ranges
```

<a id="sym-255240"></a>

## UE::Learning::FFrameRangeSet::GetMaxFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 118 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetMaxFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254464)

Комментарий исходника

```
Gets the largest number of frames across all entries and ranges
```

<a id="sym-255241"></a>

## UE::Learning::FFrameRangeSet::GetMinFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 121 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::GetMinFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254463)

Комментарий исходника

```
Gets the smallest number of frames across all entries and ranges
```

<a id="sym-255242"></a>

## UE::Learning::FFrameRangeSet::ContainsSequence

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 124 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::ContainsSequence(const int32 Sequence) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254465)

Комментарий исходника

```
Checks if this FrameRangeSet contains a given sequence
```

<a id="sym-255243"></a>

## UE::Learning::FFrameRangeSet::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 127 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::Contains(const int32 Sequence,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254466)

Комментарий исходника

```
Checks if this FrameRangeSet contains a given sequence and frame in that sequence
```

<a id="sym-255244"></a>

## UE::Learning::FFrameRangeSet::EntryContains

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 130 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::EntryContains(const int32 EntryIdx,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254467)

Комментарий исходника

```
Checks if the given Entry of this FrameRangeSet contains a frame
```

<a id="sym-255245"></a>

## UE::Learning::FFrameRangeSet::IntersectsRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 133 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::IntersectsRange(const int32 Sequence,const int32 Start,const int32 Length) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254468)

Комментарий исходника

```
Checks if this FrameRangeSet intersects a sequence and any part of a range in that sequence
```

<a id="sym-255246"></a>

## UE::Learning::FFrameRangeSet::EntryContainsRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 136 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::EntryContainsRange(const int32 EntryIdx,const int32 Start,const int32 Length) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254469)

Комментарий исходника

```
Checks if the given Entry of this FrameRangeSet fully contains a range
```

<a id="sym-255247"></a>

## UE::Learning::FFrameRangeSet::EntryIntersectsRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 139 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::EntryIntersectsRange(const int32 EntryIdx,const int32 Start,const int32 Length) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254470)

Комментарий исходника

```
Checks if the given Entry of this FrameRangeSet intersects any part of a range
```

<a id="sym-255248"></a>

## UE::Learning::FFrameRangeSet::ContainsTime

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 142 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::ContainsTime(const int32 Sequence,const float Time,const float FrameDeltaTime,const float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254471)

Комментарий исходника

```
Checks if this FrameRangeSet contains a given sequence and time in that sequence
```

<a id="sym-255249"></a>

## UE::Learning::FFrameRangeSet::FindSequenceEntry

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 145 · prototype

```
UE_API int32 UE::Learning::FFrameRangeSet::FindSequenceEntry(const int32 Sequence) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254472)

Комментарий исходника

```
Finds the entry index associated with a given sequence
```

<a id="sym-255250"></a>

## UE::Learning::FFrameRangeSet::Find

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 148 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::Find(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const int32 Sequence,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254473)

Комментарий исходника

```
Finds the entry index and range index associated with a given sequence and frame in that sequence
```

<a id="sym-255251"></a>

## UE::Learning::FFrameRangeSet::FindTotalRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 151 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::FindTotalRange(int32 & OutEntryIdx,int32 & OutRangeIdx,const int32 TotalRangeIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254475)

Комментарий исходника

```
Finds the entry index and range index associated with a range index into all ranges
```

<a id="sym-255252"></a>

## UE::Learning::FFrameRangeSet::FindTime

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 154 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::FindTime(int32 & OutEntryIdx,int32 & OutRangeIdx,float & OutRangeTime,const int32 Sequence,const float Time,const float FrameDeltaTime,const float Tolerance=UE_KINDA_SMALL_NUMBER) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254474)

Комментарий исходника

```
Finds the entry index and range index associated with a given sequence and time in that sequence
```

<a id="sym-255253"></a>

## UE::Learning::FFrameRangeSet::FindOffset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 157 · prototype

```
UE_API bool UE::Learning::FFrameRangeSet::FindOffset(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const int32 Offset) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254476)

Комментарий исходника

```
Finds entry index, frame index, and frame in that range, associated with some offset
```

<a id="sym-255254"></a>

## UE::Learning::FrameRangeSet::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 183 · prototype

```
UE_API bool UE::Learning::FrameRangeSet::Equal(const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254478)

Комментарий исходника

```
Checks if two frame range sets are equal
```

<a id="sym-255255"></a>

## UE::Learning::FrameRangeSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 186 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Union(FFrameRangeSet & OutFrameRangeSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254479)

Комментарий исходника

```
Computes the union of a frame set and frame range set
```

<a id="sym-255256"></a>

## UE::Learning::FrameRangeSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 189 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Intersection(FFrameSet & OutFrameSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254480)

Комментарий исходника

```
Computes the intersection of a frame set and frame range set
```

<a id="sym-255257"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 192 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Difference(FFrameSet & OutFrameSet,const FFrameSet & FrameSet,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254481)

Комментарий исходника

```
Computes the difference of a frame set and frame range set
```

<a id="sym-255258"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 195 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Difference(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254482)

Комментарий исходника

```
Computes the difference of a frame range set and a frame set
```

<a id="sym-255259"></a>

## UE::Learning::FrameRangeSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 198 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Union(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254483)

Комментарий исходника

```
Computes the union of two frame range sets
```

<a id="sym-255260"></a>

## UE::Learning::FrameRangeSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 201 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Intersection(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254484)

Комментарий исходника

```
Computes the intersection of two frame range sets
```

<a id="sym-255261"></a>

## UE::Learning::FrameRangeSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 204 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Difference(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254485)

Комментарий исходника

```
Computes the difference of two frame range sets
```

<a id="sym-255262"></a>

## UE::Learning::FrameRangeSet::IntersectionWithOffsets

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 211 · prototype

```
UE_API int32 UE::Learning::FrameRangeSet::IntersectionWithOffsets(FFrameRangeSet & Out,TLearningArrayView<1,int32> OutLhsOffsets,TLearningArrayView<1,int32> OutRhsOffsets,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254486)

Комментарий исходника

```
Computes the intersection of two frame range sets while recording the flat frame offsets in the lhs and rhs, associated with each range
that gets added to the output. The OutLhsOffsets and OutRhsOffsets outputs should be pre-allocated to at least the maximum of the
number of ranges in Lhs and Rhs. Returns the number of ranges in the added to the output frame range set.
```

<a id="sym-255263"></a>

## UE::Learning::FrameRangeSet::Bounds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 219 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Bounds(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254487)

Комментарий исходника

```
Computes the bounding ranges of a given frame range set
```

<a id="sym-255264"></a>

## UE::Learning::FrameRangeSet::Bounds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 222 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Bounds(FFrameRangeSet & Out,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254488)

Комментарий исходника

```
Computes the bounding ranges of a given frame set
```

<a id="sym-255265"></a>

## UE::Learning::FrameRangeSet::Intersects

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 225 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Intersects(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameRangeSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254489)

Комментарий исходника

```
Computes all of the ranges in the Lhs which contain any part of the ranges in the Rhs
```

<a id="sym-255266"></a>

## UE::Learning::FrameRangeSet::Intersects

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 228 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Intersects(FFrameRangeSet & Out,const FFrameRangeSet & Lhs,const FFrameSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254490)

Комментарий исходника

```
Computes all of the ranges in the Lhs which contain any part of the frames in the Rhs
```

<a id="sym-255267"></a>

## UE::Learning::FrameRangeSet::TrimStart

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 231 · prototype

```
UE_API void UE::Learning::FrameRangeSet::TrimStart(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254491)

Комментарий исходника

```
Creates a new frame range set with the start of all ranges trimmed by the given number of frames
```

<a id="sym-255268"></a>

## UE::Learning::FrameRangeSet::TrimEnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 234 · prototype

```
UE_API void UE::Learning::FrameRangeSet::TrimEnd(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254492)

Комментарий исходника

```
Creates a new frame range set with the end of all ranges trimmed by the given number of frames
```

<a id="sym-255269"></a>

## UE::Learning::FrameRangeSet::Trim

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 237 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Trim(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 TrimStartFrameNum,const int32 TrimEndFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254493)

Комментарий исходника

```
Creates a new frame range set with both the start and the end of all ranges trimmed by the given numbers of frames
```

<a id="sym-255270"></a>

## UE::Learning::FrameRangeSet::PadStart

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 240 · prototype

```
UE_API void UE::Learning::FrameRangeSet::PadStart(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254494)

Комментарий исходника

```
Creates a new frame range set with the start of all ranges padded by the given number of frames
```

<a id="sym-255271"></a>

## UE::Learning::FrameRangeSet::PadEnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 243 · prototype

```
UE_API void UE::Learning::FrameRangeSet::PadEnd(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254495)

Комментарий исходника

```
Creates a new frame range set with the end of all ranges padded by the given number of frames
```

<a id="sym-255272"></a>

## UE::Learning::FrameRangeSet::Pad

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 246 · prototype

```
UE_API void UE::Learning::FrameRangeSet::Pad(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const int32 PadStartFrameNum,int32 PadEndFrameNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254496)

Комментарий исходника

```
Creates a new frame range set with both the start and the end of all ranges padded by the given numbers of frames
```

<a id="sym-255273"></a>

## UE::Learning::FrameRangeSet::GatherRanges

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 249 · prototype

```
UE_API void UE::Learning::FrameRangeSet::GatherRanges(FFrameRangeSet & Out,const FFrameRangeSet & FrameRangeSet,const FIndexSet Indices)
```

[Разбор связанной реализации](symbols-0255.md#sym-254497)

Комментарий исходника

```
Creates a new frame range set with just the ranges given by the provided indices
```

<a id="sym-255274"></a>

## UE::Learning::FrameRangeSet::MakeFromFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 252 · prototype

```
UE_API void UE::Learning::FrameRangeSet::MakeFromFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254498)

Комментарий исходника

```
Makes a Frame Range Set consisting of single-frame ranges from a frame set
```

<a id="sym-255275"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeStarts

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 255 · prototype

```
UE_API void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeStarts(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254499)

Комментарий исходника

```
Create a frame set from all of the range starts of a given frame range set
```

<a id="sym-255276"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeEnds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 258 · prototype

```
UE_API void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeEnds(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254500)

Комментарий исходника

```
Create a frame set from all of the range ends of a given frame range set
```

<a id="sym-255277"></a>

## UE::Learning::FrameRangeSet::MakeFrameSetFromRangeInterval

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 261 · prototype

```
UE_API void UE::Learning::FrameRangeSet::MakeFrameSetFromRangeInterval(FFrameSet & OutFrameSet,const FFrameRangeSet & FrameRangeSet,const int32 IntervalFrames=10)
```

[Разбор связанной реализации](symbols-0255.md#sym-254501)

Комментарий исходника

```
Create a frame set from a given frame range set, sampling frames at a regular interval
```

<a id="sym-255278"></a>

## UE::Learning::FrameRangeSet::RangesBeforeFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 264 · prototype

```
UE_API void UE::Learning::FrameRangeSet::RangesBeforeFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254502)

Комментарий исходника

```
Trim a frame range set to just the period of time before the first occurrence of a frame from a given frame set
```

<a id="sym-255279"></a>

## UE::Learning::FrameRangeSet::RangesAfterFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 267 · prototype

```
UE_API void UE::Learning::FrameRangeSet::RangesAfterFrameSet(FFrameRangeSet & OutFrameRangeSet,const FFrameRangeSet & FrameRangeSet,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254503)

Комментарий исходника

```
Trim a frame range set to just the period of time after the first occurrence of a frame from a given frame set
```

<a id="sym-255280"></a>

## UE::Learning::FrameRangeSet::AllRangeEntries

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 270 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeEntries(TLearningArrayView<1,int32> OutRangeEntries,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254504)

Комментарий исходника

```
Computes the entry indices associated with every range in the set
```

<a id="sym-255281"></a>

## UE::Learning::FrameRangeSet::AllRangeIndices

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 275 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeIndices(TLearningArrayView<1,int32> OutRangeIndices,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254505)

Комментарий исходника

```
Computes the range indices associated with every range in the set
```

<a id="sym-255282"></a>

## UE::Learning::FrameRangeSet::AllRangeSequences

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 280 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeSequences(TLearningArrayView<1,int32> OutRangeSequences,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254506)

Комментарий исходника

```
Computes the sequences associated with every range in the set
```

<a id="sym-255283"></a>

## UE::Learning::FrameRangeSet::AllRangeStartTimes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 285 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeStartTimes(TLearningArrayView<1,float> OutRangeStartTimes,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

[Разбор связанной реализации](symbols-0255.md#sym-254507)

Комментарий исходника

```
Computes the start times associated with every range in the set
```

<a id="sym-255284"></a>

## UE::Learning::FrameRangeSet::AllRangeEndTimes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 291 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeEndTimes(TLearningArrayView<1,float> OutRangeEndTimes,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

[Разбор связанной реализации](symbols-0255.md#sym-254508)

Комментарий исходника

```
Computes the end times associated with every range in the set
```

<a id="sym-255285"></a>

## UE::Learning::FrameRangeSet::AllRangeDurations

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 297 · prototype

```
UE_API void UE::Learning::FrameRangeSet::AllRangeDurations(TLearningArrayView<1,float> OutRangeDurations,const FFrameRangeSet & FrameRangeSet,const float FrameDeltaTime)
```

[Разбор связанной реализации](symbols-0255.md#sym-254509)

Комментарий исходника

```
Computes the durations associated with every range in the set
```

<a id="sym-255286"></a>

## UE::Learning::FrameRangeSet::ForEachRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 303 · prototype

```
UE_API void UE::Learning::FrameRangeSet::ForEachRange(const FFrameRangeSet & FrameRangeSet,const TFunctionRef<void (const int32 TotalRangeIdx,const int32 EntryIdx,const int32 RangeIdx)> Body)
```

[Разбор связанной реализации](symbols-0255.md#sym-254510)

Комментарий исходника

```
Iterates over every range in the set and calls the provided callback
```

<a id="sym-255287"></a>

## UE::Learning::FrameRangeSet::ParallelForEachRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameRangeSet.h, строка 311 · prototype

```
UE_API void UE::Learning::FrameRangeSet::ParallelForEachRange(const FFrameRangeSet & FrameRangeSet,const TFunctionRef<void (const int32 TotalRangeIdx,const int32 EntryIdx,const int32 RangeIdx)> Body)
```

[Разбор связанной реализации](symbols-0255.md#sym-254511)

Комментарий исходника

```
Iterates over every range in the set in parallel and calls the provided callback
```

<a id="sym-255288"></a>

## UE::Learning::FFrameSet::Check

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 34 · prototype

```
UE_API void UE::Learning::FFrameSet::Check() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254519)

Комментарий исходника

```
Check if the FrameSet is well-formed (i.e. correctly sorted without duplicate entries)
```

<a id="sym-255289"></a>

## UE::Learning::FFrameSet::AddEntry

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 40 · prototype

```
UE_API void UE::Learning::FFrameSet::AddEntry(const int32 InSequence,const TLearningArrayView<1,const int32> InFrames)
```

[Разбор связанной реализации](symbols-0255.md#sym-254541)

Комментарий исходника

```
Adds the given frames associated with the given sequence to the set. Assumes this sequence (and no sequences with a larger index)
are already added to the set.
```

<a id="sym-255290"></a>

## UE::Learning::FFrameSet::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 45 · prototype

```
UE_API bool UE::Learning::FFrameSet::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254520)

Комментарий исходника

```
True if the FrameSet is Empty, otherwise false
```

<a id="sym-255291"></a>

## UE::Learning::FFrameSet::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 48 · prototype

```
UE_API void UE::Learning::FFrameSet::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254521)

Комментарий исходника

```
Empties the FrameSet
```

<a id="sym-255292"></a>

## UE::Learning::FFrameSet::GetEntryNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 51 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetEntryNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254522)

Комментарий исходника

```
Gets the number of entries in the FrameSet
```

<a id="sym-255293"></a>

## UE::Learning::FFrameSet::GetEntrySequences

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 54 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntrySequences() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254523)

Комментарий исходника

```
Returns and array of sequences corresponding to each entry
```

<a id="sym-255294"></a>

## UE::Learning::FFrameSet::GetEntryFrameNums

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 57 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntryFrameNums() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254524)

Комментарий исходника

```
Returns an array containing the number of frames corresponding in each entry
```

<a id="sym-255295"></a>

## UE::Learning::FFrameSet::GetEntrySequence

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 60 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetEntrySequence(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254525)

Комментарий исходника

```
Gets the sequence associated with a given entry
```

<a id="sym-255296"></a>

## UE::Learning::FFrameSet::GetEntryFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 63 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetEntryFrameNum(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254526)

Комментарий исходника

```
Gets the number of frames for a given entry
```

<a id="sym-255297"></a>

## UE::Learning::FFrameSet::GetEntryFrames

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 66 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetEntryFrames(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254527)

Комментарий исходника

```
Gets the array of frames associated with a given entry
```

<a id="sym-255298"></a>

## UE::Learning::FFrameSet::GetEntryFrame

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 69 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetEntryFrame(const int32 EntryIdx,const int32 FrameIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254528)

Комментарий исходника

```
Gets the frame number for an entry and entry frame index
```

<a id="sym-255299"></a>

## UE::Learning::FFrameSet::GetEntryFrameTime

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 72 · prototype

```
UE_API float UE::Learning::FFrameSet::GetEntryFrameTime(const int32 EntryIdx,const int32 FrameIdx,const float FrameDeltaTime) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254529)

Комментарий исходника

```
Gets the frame time associated with an entry and entry frame index
```

<a id="sym-255300"></a>

## UE::Learning::FFrameSet::GetEntryOffset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 75 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetEntryOffset(const int32 EntryIdx) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254530)

Комментарий исходника

```
Gets the flat offset associated with a particular entry if you were to flatten this data structure
```

<a id="sym-255301"></a>

## UE::Learning::FFrameSet::GetAllFrames

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 78 · prototype

```
UE_API TLearningArrayView<1,const int32> UE::Learning::FFrameSet::GetAllFrames() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254531)

Комментарий исходника

```
Gets an array of the frames
```

<a id="sym-255302"></a>

## UE::Learning::FFrameSet::GetTotalFrameNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 81 · prototype

```
UE_API int32 UE::Learning::FFrameSet::GetTotalFrameNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254532)

Комментарий исходника

```
Gets the total number of frames if you were to flatten this data structure
```

<a id="sym-255303"></a>

## UE::Learning::FFrameSet::ContainsSequence

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 84 · prototype

```
UE_API bool UE::Learning::FFrameSet::ContainsSequence(const int32 Sequence) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254533)

Комментарий исходника

```
Checks if this FrameSet contains a given sequence
```

<a id="sym-255304"></a>

## UE::Learning::FFrameSet::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 87 · prototype

```
UE_API bool UE::Learning::FFrameSet::Contains(const int32 Sequence,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254534)

Комментарий исходника

```
Checks if this FrameSet contains a given sequence and frame in that sequence
```

<a id="sym-255305"></a>

## UE::Learning::FFrameSet::FindSequenceEntry

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 90 · prototype

```
UE_API int32 UE::Learning::FFrameSet::FindSequenceEntry(const int32 Sequence) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254535)

Комментарий исходника

```
Finds the entry index associated with a given sequence
```

<a id="sym-255306"></a>

## UE::Learning::FFrameSet::Find

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 93 · prototype

```
UE_API bool UE::Learning::FFrameSet::Find(int32 & OutEntryIdx,int32 & OutFrameIdx,const int32 Sequence,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254536)

Комментарий исходника

```
Finds the entry index and frame index associated with a given sequence and frame in that sequence
```

<a id="sym-255307"></a>

## UE::Learning::FFrameSet::FindNearest

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 96 · prototype

```
UE_API bool UE::Learning::FFrameSet::FindNearest(int32 & OutEntryIdx,int32 & OutFrameIdx,int32 & OutFrameDifference,const int32 Sequence,const int32 Frame) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254537)

Комментарий исходника

```
Finds the nearest entry index, frame index, and the frame difference, for some given sequence and frame in that sequence
```

<a id="sym-255308"></a>

## UE::Learning::FFrameSet::FindNearestInRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 102 · prototype

```
UE_API bool UE::Learning::FFrameSet::FindNearestInRange(int32 & OutEntryIdx,int32 & OutFrameIdx,int32 & OutFrameDifference,const int32 Sequence,const int32 Frame,const int32 RangeStart,const int32 RangeLength) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254538)

Комментарий исходника

```
Finds the nearest entry index, frame index, and the frame difference, for some given sequence and frame in that sequence, 
limited to a given range
```

<a id="sym-255309"></a>

## UE::Learning::FFrameSet::FindOffset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 107 · prototype

```
UE_API bool UE::Learning::FFrameSet::FindOffset(int32 & OutEntryIdx,int32 & OutFrameIdx,const int32 Offset) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254539)

Комментарий исходника

```
Finds entry index and frame index associated with some flat offset
```

<a id="sym-255310"></a>

## UE::Learning::FFrameSet::FindFramesInRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 110 · prototype

```
UE_API bool UE::Learning::FFrameSet::FindFramesInRange(int32 & OutStartFrameIdx,int32 & OutFrameNum,const int32 EntryIdx,const int32 RangeStart,const int32 RangeLength) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254540)

Комментарий исходника

```
Finds all the frames within the given range, returning the first frame index and the number of frames
```

<a id="sym-255311"></a>

## UE::Learning::FrameSet::Equal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 130 · prototype

```
UE_API bool UE::Learning::FrameSet::Equal(const FFrameSet & Lhs,const FFrameSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254542)

Комментарий исходника

```
Checks if two frame sets are equal
```

<a id="sym-255312"></a>

## UE::Learning::FrameSet::Union

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 133 · prototype

```
UE_API void UE::Learning::FrameSet::Union(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254543)

Комментарий исходника

```
Computes the union of two frame sets
```

<a id="sym-255313"></a>

## UE::Learning::FrameSet::Intersection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 136 · prototype

```
UE_API void UE::Learning::FrameSet::Intersection(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254544)

Комментарий исходника

```
Computes the intersection of two frame sets
```

<a id="sym-255314"></a>

## UE::Learning::FrameSet::Difference

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 139 · prototype

```
UE_API void UE::Learning::FrameSet::Difference(FFrameSet & Out,const FFrameSet & Lhs,const FFrameSet & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254545)

Комментарий исходника

```
Computes the difference of two frame sets
```

<a id="sym-255315"></a>

## UE::Learning::FrameSet::AllFrameEntries

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 142 · prototype

```
UE_API void UE::Learning::FrameSet::AllFrameEntries(TLearningArrayView<1,int32> OutFrameEntries,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254546)

Комментарий исходника

```
Computes the entry indices associated with every frame in the set
```

<a id="sym-255316"></a>

## UE::Learning::FrameSet::AllFrameIndices

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 147 · prototype

```
UE_API void UE::Learning::FrameSet::AllFrameIndices(TLearningArrayView<1,int32> OutFrameIndices,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254547)

Комментарий исходника

```
Computes the frame indices associated with every frame in the set
```

<a id="sym-255317"></a>

## UE::Learning::FrameSet::AllFrameSequences

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 152 · prototype

```
UE_API void UE::Learning::FrameSet::AllFrameSequences(TLearningArrayView<1,int32> OutFrameSequences,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254548)

Комментарий исходника

```
Computes the sequences associated with every frame in the set
```

<a id="sym-255318"></a>

## UE::Learning::FrameSet::AllFrameTimes

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 157 · prototype

```
UE_API void UE::Learning::FrameSet::AllFrameTimes(TLearningArrayView<1,float> OutFrameTimes,const FFrameSet & FrameSet,const float FrameDeltaTime)
```

[Разбор связанной реализации](symbols-0255.md#sym-254549)

Комментарий исходника

```
Computes the times associated with every frame in the set
```

<a id="sym-255319"></a>

## UE::Learning::FrameSet::ForEachFrame

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 163 · prototype

```
UE_API void UE::Learning::FrameSet::ForEachFrame(const FFrameSet & FrameSet,const TFunctionRef<void (const int32 TotalFrameIdx,const int32 EntryIdx,const int32 FrameIdx)> Body)
```

[Разбор связанной реализации](symbols-0255.md#sym-254550)

Комментарий исходника

```
Iterates over every frame in the set and calls the provided callback
```

<a id="sym-255320"></a>

## UE::Learning::FrameSet::ParallelForEachFrame

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningFrameSet.h, строка 171 · prototype

```
UE_API void UE::Learning::FrameSet::ParallelForEachFrame(const FFrameSet & FrameSet,const TFunctionRef<void (const int32 TotalFrameIdx,const int32 EntryIdx,const int32 RangeIdx)> Body)
```

Комментарий исходника

```
Iterates over every frame in the set in parallel and calls the provided callback
```

<a id="sym-255321"></a>

## UE::Learning::KMeans::InitCenters

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 20 · prototype

```
UE_API void UE::Learning::KMeans::InitCenters(TLearningArrayView<2,float> OutCenters,const TLearningArrayView<2,const float> Samples,const uint32 Seed)
```

[Разбор связанной реализации](symbols-0255.md#sym-254553)

Комментарий исходника

```
Initialize a set of KMean Cluster centers by taking random points 
from a set of samples

@param Centers			Output cluster centers of shape (ClusterNum, DimensionNum)
@param Samples			Samples to be clustered of shape (SamplesNum, DimensionNum)
@param Seed				Random Seed
```

<a id="sym-255322"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromCenters

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 34 · prototype

```
UE_API void UE::Learning::KMeans::UpdateAssignmentsFromCenters(TLearningArrayView<1,int32> OutAssignments,const TLearningArrayView<2,const float> Centers,const TLearningArrayView<2,const float> Samples,const bool bParallelEvaluation=true,const uint16 MinParallelBatchSize=16)
```

[Разбор связанной реализации](symbols-0255.md#sym-254555)

Комментарий исходника

```
Updates the assignments of each sample to each cluster

@param OutAssignments			For each sample, the index of the cluster it is assigned to - shape (SamplesNum)
@param Centers				Cluster centers of shape (ClusterNum, DimensionNum)
@param Samples				Samples to be clustered of shape (SamplesNum, DimensionNum)
@param bParallelEvaluation	If to allow for multi-threaded evaluation
@param MinParallelBatchSize	Minimum batch size to use for multi-threaded evaluation
```

<a id="sym-255323"></a>

## UE::Learning::KMeans::CountClusterAssignments

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 47 · prototype

```
UE_API void UE::Learning::KMeans::CountClusterAssignments(TLearningArrayView<1,int32> OutAssignmentCounts,const TLearningArrayView<1,const int32> Assignments)
```

[Разбор связанной реализации](symbols-0255.md#sym-254559)

Комментарий исходника

```
Counters the number of assignments in each cluster

@param OutAssignmentCounts	Number of samples assigned to each cluster - shape (ClusterNum)
@param Assignments			Index of the cluster assigned to each sample - shape (SamplesNum
```

<a id="sym-255324"></a>

## UE::Learning::KMeans::UpdateCenters

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 59 · prototype

```
UE_API void UE::Learning::KMeans::UpdateCenters(TLearningArrayView<2,float> OutCenters,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<1,const int32> AssignmentCounts,const TLearningArrayView<2,const float> Samples)
```

[Разбор связанной реализации](symbols-0255.md#sym-254560)

Комментарий исходника

```
Updates the cluster centers based on the samples and their assignments

@param OutCenters			New cluster centers of shape (ClusterNum, DimensionNum)
@param Assignments		Index of the cluster assigned to each sample - shape (SamplesNum)
@param AssignmentCounts	Number of samples assigned to each cluster - shape (ClusterNum)
@param Samples			Samples to be clustered of shape (SamplesNum, DimensionNum)
```

<a id="sym-255325"></a>

## UE::Learning::KMeans::InitBounds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 74 · prototype

```
UE_API void UE::Learning::KMeans::InitBounds(TLearningArrayView<2,float> OutMins,TLearningArrayView<2,float> OutMaxs,const TLearningArrayView<2,const float> Samples,const uint32 Seed)
```

[Разбор связанной реализации](symbols-0255.md#sym-254554)

Комментарий исходника

```
Initialize a set of KMean Cluster bounds by taking random points
from a set of samples

@param OutMins			Output cluster mins of shape (ClusterNum, DimensionNum)
@param OutMaxs			Output cluster maxs of shape (ClusterNum, DimensionNum)
@param Samples			Samples to be clustered of shape (SamplesNum, DimensionNum)
@param Seed				Random Seed
```

<a id="sym-255326"></a>

## UE::Learning::KMeans::UpdateAssignmentsFromBounds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 90 · prototype

```
UE_API void UE::Learning::KMeans::UpdateAssignmentsFromBounds(TLearningArrayView<1,int32> OutAssignments,const TLearningArrayView<2,const float> Mins,const TLearningArrayView<2,const float> Maxs,const TLearningArrayView<2,const float> Samples,const bool bParallelEvaluation=true,const uint16 MinParallelBatchSize=16)
```

[Разбор связанной реализации](symbols-0255.md#sym-254557)

Комментарий исходника

```
Updates the assignments of each sample to each cluster

@param OutAssignments			For each sample, the index of the cluster it is assigned to - shape (SamplesNum)
@param Mins					Cluster mins of shape (ClusterNum, DimensionNum)
@param Maxs					Cluster maxs of shape (ClusterNum, DimensionNum)
@param Samples				Samples to be clustered of shape (SamplesNum, DimensionNum)
@param bParallelEvaluation	If to allow for multi-threaded evaluation
@param MinParallelBatchSize	Minimum batch size to use for multi-threaded evaluation
```

<a id="sym-255327"></a>

## UE::Learning::KMeans::UpdateBounds

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 107 · prototype

```
UE_API void UE::Learning::KMeans::UpdateBounds(TLearningArrayView<2,float> OutMins,TLearningArrayView<2,float> OutMaxs,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<2,const float> Samples)
```

[Разбор связанной реализации](symbols-0255.md#sym-254561)

Комментарий исходника

```
Updates the cluster bounds based on the samples and their assignments

@param OutMins			New cluster mins of shape (ClusterNum, DimensionNum)
@param OutMaxs			New cluster maxs of shape (ClusterNum, DimensionNum)
@param Assignments		Index of the cluster assigned to each sample - shape (SamplesNum)
@param AssignmentCounts	Number of samples assigned to each cluster - shape (ClusterNum)
@param Samples			Samples to be clustered of shape (SamplesNum, DimensionNum)
```

<a id="sym-255328"></a>

## UE::Learning::KMeans::ComputeClusteredIndex

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningKMeans.h, строка 125 · prototype

```
UE_API void UE::Learning::KMeans::ComputeClusteredIndex(TLearningArrayView<2,float> OutClusteredSamples,TLearningArrayView<1,int32> OutClusterStarts,TLearningArrayView<1,int32> OutClusterLengths,TLearningArrayView<1,int32> OutSampleMapping,TLearningArrayView<1,int32> OutInverseSampleMapping,const TLearningArrayView<1,const int32> Assignments,const TLearningArrayView<1,const int32> AssignmentCounts,const TLearningArrayView<2,const float> Samples)
```

[Разбор связанной реализации](symbols-0255.md#sym-254562)

Комментарий исходника

```
Generates an array of samples points, re-ordered and grouped into their clusters

@param OutClusteredSamples		Array of samples, grouped into their clusters of shape (SamplesNum, DimensionNum)
@param OutClusterStarts			Start index into OutClusteredSamples for each cluster of shape (ClusterNum)
@param OutClusterLengths			Number of samples in each cluster of shape (ClusterNum)
@param OutSampleMapping			Index mapping into OutClusteredSamples for each sample in the original array - shape (SamplesNum)
@param OutInverseSampleMapping	Index mapping from OutClusteredSamples into the original array for each sample - shape (SamplesNum)
@param Assignments				Index of the cluster assigned to each sample - shape (SamplesNum)
@param AssignmentCounts			Number of samples assigned to each cluster - shape (ClusterNum)
@param Samples					Samples to be clustered of shape (SamplesNum, DimensionNum)
```

<a id="sym-255329"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningLog.h, строка 24 · prototype

```
UE_API DECLARE_LOG_CATEGORY_EXTERN(LogLearning,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-255330"></a>

## ULearningNeuralNetworkData::GetNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 45 · prototype

```
UE_API TSharedPtr<UE::Learning::FNeuralNetwork> & ULearningNeuralNetworkData::GetNetwork()
```

[Разбор связанной реализации](symbols-0255.md#sym-254570)

Комментарий исходника

```
Get the FNeuralNetwork object that can be used to do inference.
```

<a id="sym-255331"></a>

## ULearningNeuralNetworkData::Init

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 55 · prototype

```
UE_API void ULearningNeuralNetworkData::Init(const int32 InInputSize,const int32 InOutputSize,const int32 InCompatibilityHash,const TArrayView<const uint8> InFileData)
```

[Разбор связанной реализации](symbols-0255.md#sym-254565)

Комментарий исходника

```
Initialize the ULearningNeuralNetworkData object given some input and output sizes as well as a compatibility hash and FileData.

@param InInputSize			Network Input Size
@param InOutputSize			Network Output Size
@param InCompatibilityHash	Compatibility Hash
@param InFileData			Network FileData
```

<a id="sym-255332"></a>

## ULearningNeuralNetworkData::InitFrom

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 62 · prototype

```
UE_API void ULearningNeuralNetworkData::InitFrom(const ULearningNeuralNetworkData * OtherNetworkData)
```

[Разбор связанной реализации](symbols-0255.md#sym-254566)

Комментарий исходника

```
Initialize this network from another ULearningNeuralNetworkData object
```

<a id="sym-255333"></a>

## ULearningNeuralNetworkData::LoadFromSnapshot

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 65 · prototype

```
UE_API bool ULearningNeuralNetworkData::LoadFromSnapshot(const TArrayView<const uint8> InBytes)
```

[Разбор связанной реализации](symbols-0255.md#sym-254567)

Комментарий исходника

```
Load a snapshot of this network from the given array of bytes
```

<a id="sym-255334"></a>

## ULearningNeuralNetworkData::SaveToSnapshot

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 68 · prototype

```
UE_API void ULearningNeuralNetworkData::SaveToSnapshot(TArrayView<uint8> OutBytes) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254568)

Комментарий исходника

```
Save a snapshot of this network to the given array of bytes
```

<a id="sym-255335"></a>

## ULearningNeuralNetworkData::GetSnapshotByteNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 71 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetSnapshotByteNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254569)

Комментарий исходника

```
Number of bytes required to save or load a snapshot of this network
```

<a id="sym-255336"></a>

## ULearningNeuralNetworkData::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 74 · prototype

```
UE_API bool ULearningNeuralNetworkData::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254571)

Комментарий исходника

```
If this network is empty or not
```

<a id="sym-255337"></a>

## ULearningNeuralNetworkData::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 77 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetInputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254572)

Комментарий исходника

```
Gets the network input size
```

<a id="sym-255338"></a>

## ULearningNeuralNetworkData::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 80 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetOutputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254573)

Комментарий исходника

```
Gets the network output size
```

<a id="sym-255339"></a>

## ULearningNeuralNetworkData::GetCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 83 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetCompatibilityHash() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254574)

Комментарий исходника

```
Gets the compatibility hash
```

<a id="sym-255340"></a>

## ULearningNeuralNetworkData::GetContentHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 86 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetContentHash() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254575)

Комментарий исходника

```
Gets the content hash
```

<a id="sym-255341"></a>

## ULearningNeuralNetworkData::GetUpdateNumber

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 89 · prototype

```
UE_API int32 ULearningNeuralNetworkData::GetUpdateNumber() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254576)

Комментарий исходника

```
Gets the update number which is incremented each time the network is loaded from a snapshot
```

<a id="sym-255342"></a>

## ULearningNeuralNetworkData::PostLoad

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 94 · prototype

```
UE_API void ULearningNeuralNetworkData::PostLoad()
```

[Разбор связанной реализации](symbols-0255.md#sym-254564)

Комментарий исходника

```
Calls UpdateNetwork to update the internal representation.
```

<a id="sym-255343"></a>

## ULearningNeuralNetworkData::UpdateNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 97 · prototype

```
UE_API void ULearningNeuralNetworkData::UpdateNetwork()
```

[Разбор связанной реализации](symbols-0255.md#sym-254577)

Комментарий исходника

```
Uploads the FileData to NNE and updates the internal in-memory representation of the network used for inference.
```

<a id="sym-255344"></a>

## UE::Learning::FNeuralNetwork::CreateInferenceObject

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 151 · prototype

```
UE_API TSharedRef<FNeuralNetworkInference> UE::Learning::FNeuralNetwork::CreateInferenceObject(const int32 MaxBatchSize,const FNeuralNetworkInferenceSettings & Settings=FNeuralNetworkInferenceSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254578)

Комментарий исходника

```
Create a new inference object for this network with the given maximum batch size and inference settings.
```

<a id="sym-255345"></a>

## UE::Learning::FNeuralNetwork::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 155 · prototype

```
UE_API bool UE::Learning::FNeuralNetwork::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254579)

<a id="sym-255346"></a>

## UE::Learning::FNeuralNetwork::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 156 · prototype

```
UE_API int32 UE::Learning::FNeuralNetwork::GetInputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254580)

<a id="sym-255347"></a>

## UE::Learning::FNeuralNetwork::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 157 · prototype

```
UE_API int32 UE::Learning::FNeuralNetwork::GetOutputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254581)

<a id="sym-255348"></a>

## UE::Learning::FNeuralNetwork::UpdateModel

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 159 · prototype

```
UE_API void UE::Learning::FNeuralNetwork::UpdateModel(const TSharedPtr<NNE::IModelCPU> & InModel,const int32 InInputSize,const int32 InOutputSize)
```

[Разбор связанной реализации](symbols-0255.md#sym-254582)

<a id="sym-255349"></a>

## UE::Learning::FNeuralNetworkInference::FNeuralNetworkInference

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 185 · prototype

```
UE_API UE::Learning::FNeuralNetworkInference::FNeuralNetworkInference(UE::NNE::IModelCPU & InModel,const int32 InMaxBatchSize,const int32 InInputSize,const int32 InOutputSize,const FNeuralNetworkInferenceSettings & InSettings=FNeuralNetworkInferenceSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254584)

Комментарий исходника

```
Constructs a new network inference object. Generally this should not be called directly and FNeuralNetwork::CreateInferenceObject should 
be used instead so that created instances are tracked.

@param InModel			NNE Model
@param InMaxBatchSize	Maximum batch size
@param InInputSize		Network input size
@param InOutputSize		Network output size
@param InSettings		Inference settings
```

<a id="sym-255350"></a>

## UE::Learning::FNeuralNetworkInference::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 198 · prototype

```
UE_API void UE::Learning::FNeuralNetworkInference::Evaluate(TLearningArrayView<2,float> Output,const TLearningArrayView<2,const float> Input)
```

[Разбор связанной реализации](symbols-0255.md#sym-254589)

Комментарий исходника

```
Evaluate this network.

@param Output		The Output Buffer of shape (<= MaxBatchSize, OutputSize)
@param Input			The Input Buffer of shape (<= MaxBatchSize, InputSize)
```

<a id="sym-255351"></a>

## UE::Learning::FNeuralNetworkInference::ReloadModelInstances

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 201 · prototype

```
UE_API void UE::Learning::FNeuralNetworkInference::ReloadModelInstances(NNE::IModelCPU & Model,const int32 InInputSize,const int32 InOutputSize)
```

[Разбор связанной реализации](symbols-0255.md#sym-254585)

Комментарий исходника

```
This function will re-build the internal Model Instances used for multi-threading. It should be called whenever the given Model is updated.
```

<a id="sym-255352"></a>

## UE::Learning::FNeuralNetworkInference::GetMaxBatchSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 203 · prototype

```
UE_API int32 UE::Learning::FNeuralNetworkInference::GetMaxBatchSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254586)

<a id="sym-255353"></a>

## UE::Learning::FNeuralNetworkInference::GetInputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 204 · prototype

```
UE_API int32 UE::Learning::FNeuralNetworkInference::GetInputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254587)

<a id="sym-255354"></a>

## UE::Learning::FNeuralNetworkInference::GetOutputSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 205 · prototype

```
UE_API int32 UE::Learning::FNeuralNetworkInference::GetOutputSize() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254588)

<a id="sym-255355"></a>

## UE::Learning::FNeuralNetworkFunction::FNeuralNetworkFunction

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 228 · prototype

```
UE_API UE::Learning::FNeuralNetworkFunction::FNeuralNetworkFunction(const int32 InMaxInstanceNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings=FNeuralNetworkInferenceSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254591)

Комментарий исходника

```
Constructs a Neural Network Function from the given Neural Network

@param InMaxInstanceNum		Maximum number of instances to evaluate for
@param InNeuralNetwork		Neural network to use
@param InInferenceSettings	Inference settings
```

<a id="sym-255356"></a>

## UE::Learning::FNeuralNetworkFunction::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 244 · prototype

```
UE_API void UE::Learning::FNeuralNetworkFunction::Evaluate(TLearningArrayView<2,float> Output,const TLearningArrayView<2,const float> Input,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0255.md#sym-254592)

Комментарий исходника

```
Evaluate this network for the given instances.

Note: this function takes a lock, so although it can be called from multiple threads if the set of Instances don't overlap, it will not 
benefit from multi-threading. This is because to use the NNE interface all the instances that need to be evaluated must be gathered and 
scattered into internal buffers. 

@param Output		The Output Buffer of shape (<= MaxInstanceNum, OutputSize)
@param Input			The Input Buffer of shape (<= MaxInstanceNum, InputSize)
@param Instances		The instances to evaluate
```

<a id="sym-255357"></a>

## UE::Learning::FNeuralNetworkFunction::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 250 · prototype

```
UE_API void UE::Learning::FNeuralNetworkFunction::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

[Разбор связанной реализации](symbols-0255.md#sym-254593)

Комментарий исходника

```
Sets the NeuralNetwork and re-creates the NeuralNetworkInference object.
```

<a id="sym-255358"></a>

## UE::Learning::FNeuralNetworkFunction::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningNeuralNetwork.h, строка 253 · prototype

```
UE_API const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkFunction::GetNeuralNetwork() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254594)

Комментарий исходника

```
Gets the NeuralNetwork associated with this function
```

<a id="sym-255359"></a>

## UE::Learning::Observation::GetNormalizationOptionAsString

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 83 · function

```
FString UE::Learning::Observation::GetNormalizationOptionAsString(const ENormalization NormalizationOption)
```

AST · строки 83–93

```
85 Выбор ветви — switch (NormalizationOption)
87   Ветка UE::Learning::Observation::ENormalization::Manual
87     Возвращает TEXT("Manual")
88   Ветка UE::Learning::Observation::ENormalization::AutoShared
88     Возвращает TEXT("AutoShared")
89   Ветка UE::Learning::Observation::ENormalization::AutoPerDimension
89     Возвращает TEXT("AutoPerDimension")
90   Ветка UE::Learning::Observation::ENormalization::AutoDimensionAverage
90     Возвращает TEXT("AutoDimensionAverage")
91   Ветка default
91     Вызывает checkNoEntry()
91     Возвращает TEXT("")
```

<a id="sym-255360"></a>

## UE::Learning::Observation::FSchema::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 320 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateNull(const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254603)

<a id="sym-255361"></a>

## UE::Learning::Observation::FSchema::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 321 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateContinuous(const FSchemaContinuousParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254604)

<a id="sym-255362"></a>

## UE::Learning::Observation::FSchema::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 322 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateDiscreteExclusive(const FSchemaDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254605)

<a id="sym-255363"></a>

## UE::Learning::Observation::FSchema::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 323 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateDiscreteInclusive(const FSchemaDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254606)

<a id="sym-255364"></a>

## UE::Learning::Observation::FSchema::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 324 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateNamedDiscreteExclusive(const FSchemaNamedDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254607)

<a id="sym-255365"></a>

## UE::Learning::Observation::FSchema::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 325 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateNamedDiscreteInclusive(const FSchemaNamedDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254608)

<a id="sym-255366"></a>

## UE::Learning::Observation::FSchema::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 326 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateAnd(const FSchemaAndParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254609)

<a id="sym-255367"></a>

## UE::Learning::Observation::FSchema::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 327 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateOrExclusive(const FSchemaOrExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254610)

<a id="sym-255368"></a>

## UE::Learning::Observation::FSchema::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 328 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateOrInclusive(const FSchemaOrInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254611)

<a id="sym-255369"></a>

## UE::Learning::Observation::FSchema::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 329 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateArray(const FSchemaArrayParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254612)

<a id="sym-255370"></a>

## UE::Learning::Observation::FSchema::CreateSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 330 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateSet(const FSchemaSetParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254613)

<a id="sym-255371"></a>

## UE::Learning::Observation::FSchema::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 331 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateEncoding(const FSchemaEncodingParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254614)

<a id="sym-255372"></a>

## UE::Learning::Observation::FSchema::CreateConv1d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 332 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateConv1d(const FSchemaConv1dParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254615)

<a id="sym-255373"></a>

## UE::Learning::Observation::FSchema::CreateConv2d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 333 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateConv2d(const FSchemaConv2dParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254616)

<a id="sym-255374"></a>

## UE::Learning::Observation::FSchema::CreateSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 334 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateSparse(const FSchemaSparseParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254617)

<a id="sym-255375"></a>

## UE::Learning::Observation::FSchema::CreateNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 335 · prototype

```
UE_API FSchemaElement UE::Learning::Observation::FSchema::CreateNamedSparse(const FSchemaNamedSparseParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254618)

<a id="sym-255376"></a>

## UE::Learning::Observation::FSchema::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 337 · prototype

```
UE_API FSchemaContinuousParameters UE::Learning::Observation::FSchema::GetContinuous(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254625)

<a id="sym-255377"></a>

## UE::Learning::Observation::FSchema::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 338 · prototype

```
UE_API FSchemaDiscreteExclusiveParameters UE::Learning::Observation::FSchema::GetDiscreteExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254626)

<a id="sym-255378"></a>

## UE::Learning::Observation::FSchema::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 339 · prototype

```
UE_API FSchemaDiscreteInclusiveParameters UE::Learning::Observation::FSchema::GetDiscreteInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254627)

<a id="sym-255379"></a>

## UE::Learning::Observation::FSchema::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 340 · prototype

```
UE_API FSchemaNamedDiscreteExclusiveParameters UE::Learning::Observation::FSchema::GetNamedDiscreteExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254628)

<a id="sym-255380"></a>

## UE::Learning::Observation::FSchema::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 341 · prototype

```
UE_API FSchemaNamedDiscreteInclusiveParameters UE::Learning::Observation::FSchema::GetNamedDiscreteInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254629)

<a id="sym-255381"></a>

## UE::Learning::Observation::FSchema::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 342 · prototype

```
UE_API FSchemaAndParameters UE::Learning::Observation::FSchema::GetAnd(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254630)

<a id="sym-255382"></a>

## UE::Learning::Observation::FSchema::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 343 · prototype

```
UE_API FSchemaOrExclusiveParameters UE::Learning::Observation::FSchema::GetOrExclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254631)

<a id="sym-255383"></a>

## UE::Learning::Observation::FSchema::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 344 · prototype

```
UE_API FSchemaOrInclusiveParameters UE::Learning::Observation::FSchema::GetOrInclusive(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254632)

<a id="sym-255384"></a>

## UE::Learning::Observation::FSchema::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 345 · prototype

```
UE_API FSchemaArrayParameters UE::Learning::Observation::FSchema::GetArray(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254633)

<a id="sym-255385"></a>

## UE::Learning::Observation::FSchema::GetSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 346 · prototype

```
UE_API FSchemaSetParameters UE::Learning::Observation::FSchema::GetSet(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254634)

<a id="sym-255386"></a>

## UE::Learning::Observation::FSchema::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 347 · prototype

```
UE_API FSchemaEncodingParameters UE::Learning::Observation::FSchema::GetEncoding(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254635)

<a id="sym-255387"></a>

## UE::Learning::Observation::FSchema::GetConv1d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 348 · prototype

```
UE_API FSchemaConv1dParameters UE::Learning::Observation::FSchema::GetConv1d(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254636)

<a id="sym-255388"></a>

## UE::Learning::Observation::FSchema::GetConv2d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 349 · prototype

```
UE_API FSchemaConv2dParameters UE::Learning::Observation::FSchema::GetConv2d(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254637)

<a id="sym-255389"></a>

## UE::Learning::Observation::FSchema::GetSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 350 · prototype

```
UE_API FSchemaSparseParameters UE::Learning::Observation::FSchema::GetSparse(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254638)

<a id="sym-255390"></a>

## UE::Learning::Observation::FSchema::GetNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 351 · prototype

```
UE_API FSchemaNamedSparseParameters UE::Learning::Observation::FSchema::GetNamedSparse(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254639)

<a id="sym-255391"></a>

## UE::Learning::Observation::FSchema::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 354 · prototype

```
UE_API bool UE::Learning::Observation::FSchema::IsValid(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254619)

Комментарий исходника

```
Checks if the given element is valid
```

<a id="sym-255392"></a>

## UE::Learning::Observation::FSchema::GetType

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 357 · prototype

```
UE_API EType UE::Learning::Observation::FSchema::GetType(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254620)

Комментарий исходника

```
Gets the type of the given element
```

<a id="sym-255393"></a>

## UE::Learning::Observation::FSchema::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 360 · prototype

```
UE_API FName UE::Learning::Observation::FSchema::GetTag(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254621)

Комментарий исходника

```
Gets the tag of the given element
```

<a id="sym-255394"></a>

## UE::Learning::Observation::FSchema::GetObservationVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 363 · prototype

```
UE_API int32 UE::Learning::Observation::FSchema::GetObservationVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254622)

Комментарий исходника

```
Get the observation vector size of the given element
```

<a id="sym-255395"></a>

## UE::Learning::Observation::FSchema::GetEncodedVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 366 · prototype

```
UE_API int32 UE::Learning::Observation::FSchema::GetEncodedVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254623)

Комментарий исходника

```
Get the encoded vector size of the given element
```

<a id="sym-255396"></a>

## UE::Learning::Observation::FSchema::GetObservationDistributionVectorSize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 369 · prototype

```
UE_API int32 UE::Learning::Observation::FSchema::GetObservationDistributionVectorSize(const FSchemaElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254624)

Комментарий исходника

```
Get the observation distribution vector size of the given element
```

<a id="sym-255397"></a>

## UE::Learning::Observation::FSchema::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 372 · prototype

```
UE_API void UE::Learning::Observation::FSchema::SetGeneration(const uint32 InGeneration)
```

[Разбор связанной реализации](symbols-0255.md#sym-254640)

Комментарий исходника

```
Set the current generation
```

<a id="sym-255398"></a>

## UE::Learning::Observation::FSchema::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 375 · prototype

```
UE_API uint32 UE::Learning::Observation::FSchema::GetGeneration() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254641)

Комментарий исходника

```
Get the current generation
```

<a id="sym-255399"></a>

## UE::Learning::Observation::FSchema::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 378 · prototype

```
UE_API bool UE::Learning::Observation::FSchema::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254643)

Комментарий исходника

```
Checks if the given schema is empty of elements.
```

<a id="sym-255400"></a>

## UE::Learning::Observation::FSchema::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 381 · prototype

```
UE_API void UE::Learning::Observation::FSchema::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254642)

Комментарий исходника

```
Empty all internal buffers of elements. This invalidates all existing elements.
```

<a id="sym-255401"></a>

## UE::Learning::Observation::FSchema::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 384 · prototype

```
UE_API void UE::Learning::Observation::FSchema::Reset()
```

[Разбор связанной реализации](symbols-0255.md#sym-254644)

Комментарий исходника

```
Reset all internal buffers (without freeing memory). This invalidates all existing elements.
```

<a id="sym-255402"></a>

## UE::Learning::Observation::FSchema::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 387 · prototype

```
UE_API bool UE::Learning::Observation::FSchema::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0255.md#sym-254645)

Комментарий исходника

```
Serializes an observation schema. Returns false if serialization fails.
```

<a id="sym-255403"></a>

## UE::Learning::Observation::FObject::CreateNull

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 660 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateNull(const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254646)

<a id="sym-255404"></a>

## UE::Learning::Observation::FObject::CreateContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 661 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateContinuous(const FObjectContinuousParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254647)

<a id="sym-255405"></a>

## UE::Learning::Observation::FObject::CreateDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 662 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateDiscreteExclusive(const FObjectDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254648)

<a id="sym-255406"></a>

## UE::Learning::Observation::FObject::CreateDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 663 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateDiscreteInclusive(const FObjectDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254649)

<a id="sym-255407"></a>

## UE::Learning::Observation::FObject::CreateNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 664 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateNamedDiscreteExclusive(const FObjectNamedDiscreteExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254650)

<a id="sym-255408"></a>

## UE::Learning::Observation::FObject::CreateNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 665 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateNamedDiscreteInclusive(const FObjectNamedDiscreteInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254651)

<a id="sym-255409"></a>

## UE::Learning::Observation::FObject::CreateAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 666 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateAnd(const FObjectAndParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254652)

<a id="sym-255410"></a>

## UE::Learning::Observation::FObject::CreateOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 667 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateOrExclusive(const FObjectOrExclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254653)

<a id="sym-255411"></a>

## UE::Learning::Observation::FObject::CreateOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 668 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateOrInclusive(const FObjectOrInclusiveParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254654)

<a id="sym-255412"></a>

## UE::Learning::Observation::FObject::CreateArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 669 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateArray(const FObjectArrayParameters Parametes,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254655)

<a id="sym-255413"></a>

## UE::Learning::Observation::FObject::CreateSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 670 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateSet(const FObjectSetParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254656)

<a id="sym-255414"></a>

## UE::Learning::Observation::FObject::CreateEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 671 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateEncoding(const FObjectEncodingParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254657)

<a id="sym-255415"></a>

## UE::Learning::Observation::FObject::CreateConv1d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 672 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateConv1d(const FObjectConv1dParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254658)

<a id="sym-255416"></a>

## UE::Learning::Observation::FObject::CreateConv2d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 673 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateConv2d(const FObjectConv2dParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254659)

<a id="sym-255417"></a>

## UE::Learning::Observation::FObject::CreateSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 674 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateSparse(const FObjectSparseParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254660)

<a id="sym-255418"></a>

## UE::Learning::Observation::FObject::CreateNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 675 · prototype

```
UE_API FObjectElement UE::Learning::Observation::FObject::CreateNamedSparse(const FObjectNamedSparseParameters Parameters,const FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-0255.md#sym-254661)

<a id="sym-255419"></a>

## UE::Learning::Observation::FObject::GetContinuous

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 677 · prototype

```
UE_API FObjectContinuousParameters UE::Learning::Observation::FObject::GetContinuous(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254665)

<a id="sym-255420"></a>

## UE::Learning::Observation::FObject::GetDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 678 · prototype

```
UE_API FObjectDiscreteExclusiveParameters UE::Learning::Observation::FObject::GetDiscreteExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254666)

<a id="sym-255421"></a>

## UE::Learning::Observation::FObject::GetDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 679 · prototype

```
UE_API FObjectDiscreteInclusiveParameters UE::Learning::Observation::FObject::GetDiscreteInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254667)

<a id="sym-255422"></a>

## UE::Learning::Observation::FObject::GetNamedDiscreteExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 680 · prototype

```
UE_API FObjectNamedDiscreteExclusiveParameters UE::Learning::Observation::FObject::GetNamedDiscreteExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254668)

<a id="sym-255423"></a>

## UE::Learning::Observation::FObject::GetNamedDiscreteInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 681 · prototype

```
UE_API FObjectNamedDiscreteInclusiveParameters UE::Learning::Observation::FObject::GetNamedDiscreteInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254669)

<a id="sym-255424"></a>

## UE::Learning::Observation::FObject::GetAnd

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 682 · prototype

```
UE_API FObjectAndParameters UE::Learning::Observation::FObject::GetAnd(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254670)

<a id="sym-255425"></a>

## UE::Learning::Observation::FObject::GetOrExclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 683 · prototype

```
UE_API FObjectOrExclusiveParameters UE::Learning::Observation::FObject::GetOrExclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254671)

<a id="sym-255426"></a>

## UE::Learning::Observation::FObject::GetOrInclusive

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 684 · prototype

```
UE_API FObjectOrInclusiveParameters UE::Learning::Observation::FObject::GetOrInclusive(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254672)

<a id="sym-255427"></a>

## UE::Learning::Observation::FObject::GetArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 685 · prototype

```
UE_API FObjectArrayParameters UE::Learning::Observation::FObject::GetArray(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254673)

<a id="sym-255428"></a>

## UE::Learning::Observation::FObject::GetSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 686 · prototype

```
UE_API FObjectSetParameters UE::Learning::Observation::FObject::GetSet(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254674)

<a id="sym-255429"></a>

## UE::Learning::Observation::FObject::GetEncoding

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 687 · prototype

```
UE_API FObjectEncodingParameters UE::Learning::Observation::FObject::GetEncoding(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254675)

<a id="sym-255430"></a>

## UE::Learning::Observation::FObject::GetConv1d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 688 · prototype

```
UE_API FObjectConv1dParameters UE::Learning::Observation::FObject::GetConv1d(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254676)

<a id="sym-255431"></a>

## UE::Learning::Observation::FObject::GetConv2d

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 689 · prototype

```
UE_API FObjectConv2dParameters UE::Learning::Observation::FObject::GetConv2d(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254677)

<a id="sym-255432"></a>

## UE::Learning::Observation::FObject::GetSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 690 · prototype

```
UE_API FObjectSparseParameters UE::Learning::Observation::FObject::GetSparse(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254678)

<a id="sym-255433"></a>

## UE::Learning::Observation::FObject::GetNamedSparse

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 691 · prototype

```
UE_API FObjectNamedSparseParameters UE::Learning::Observation::FObject::GetNamedSparse(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254679)

<a id="sym-255434"></a>

## UE::Learning::Observation::FObject::IsValid

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 694 · prototype

```
UE_API bool UE::Learning::Observation::FObject::IsValid(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254662)

Комментарий исходника

```
Checks if the given element is valid
```

<a id="sym-255435"></a>

## UE::Learning::Observation::FObject::GetType

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 697 · prototype

```
UE_API EType UE::Learning::Observation::FObject::GetType(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254663)

Комментарий исходника

```
Gets the type of the given element
```

<a id="sym-255436"></a>

## UE::Learning::Observation::FObject::GetTag

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 700 · prototype

```
UE_API FName UE::Learning::Observation::FObject::GetTag(const FObjectElement Element) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254664)

Комментарий исходника

```
Gets the tag of the given element
```

<a id="sym-255437"></a>

## UE::Learning::Observation::FObject::SetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 703 · prototype

```
UE_API void UE::Learning::Observation::FObject::SetGeneration(const uint32 InGeneration)
```

[Разбор связанной реализации](symbols-0255.md#sym-254680)

Комментарий исходника

```
Set the current generation
```

<a id="sym-255438"></a>

## UE::Learning::Observation::FObject::GetGeneration

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 706 · prototype

```
UE_API uint32 UE::Learning::Observation::FObject::GetGeneration() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254681)

Комментарий исходника

```
Get the current generation
```

<a id="sym-255439"></a>

## UE::Learning::Observation::FObject::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 709 · prototype

```
UE_API bool UE::Learning::Observation::FObject::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254683)

Комментарий исходника

```
Checks if the given object is empty of elements.
```

<a id="sym-255440"></a>

## UE::Learning::Observation::FObject::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 712 · prototype

```
UE_API void UE::Learning::Observation::FObject::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254682)

Комментарий исходника

```
Empty all internal buffers of elements. This invalidates all existing elements.
```

<a id="sym-255441"></a>

## UE::Learning::Observation::FObject::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 715 · prototype

```
UE_API void UE::Learning::Observation::FObject::Reset()
```

[Разбор связанной реализации](symbols-0255.md#sym-254684)

Комментарий исходника

```
Reset all internal buffers (without freeing memory). This invalidates all existing elements.
```

<a id="sym-255442"></a>

## UE::Learning::Observation::FObject::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 718 · prototype

```
UE_API bool UE::Learning::Observation::FObject::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0255.md#sym-254685)

Комментарий исходника

```
Serializes an observation object. Returns false if serialization fails.
```

<a id="sym-255443"></a>

## UE::Learning::Observation::GetSchemaObjectsCompatibilityHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 748 · prototype

```
UE_API int32 UE::Learning::Observation::GetSchemaObjectsCompatibilityHash(const FSchema & Schema,const FSchemaElement SchemaElement,const int32 Salt=0x62625165)
```

[Разбор связанной реализации](symbols-0255.md#sym-254693)

Комментарий исходника

```
Gets a hash value representing object compatibility between schemas i.e. if objects from one schema can be used by objects expecting another
schema. This is not a cryptographic hash, and so `AreSchemaObjectsCompatible` should still be used as the ultimate source of truth.
This function returns an int32 so that it can be used in blueprints.

@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
@param Salt						Hash salt
```

<a id="sym-255444"></a>

## UE::Learning::Observation::AreSchemaObjectsCompatible

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 762 · prototype

```
UE_API bool UE::Learning::Observation::AreSchemaObjectsCompatible(const FSchema & SchemaA,const FSchemaElement SchemaElementA,const FSchema & SchemaB,const FSchemaElement SchemaElementB)
```

[Разбор связанной реализации](symbols-0255.md#sym-254694)

Комментарий исходника

```
Test if two schemas are compatible i.e. if objects from one schema can be used by objects expecting another schema.

@param SchemaA					First Schema
@param SchemaElementA			First Schema Element
@param SchemaB					Second Schema
@param SchemaElementB			Second Schema Element
@returns							true when the schemas are compatible
```

<a id="sym-255445"></a>

## UE::Learning::Observation::MakeEncoderNetworkModelBuilderElementFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 797 · prototype

```
UE_API void UE::Learning::Observation::MakeEncoderNetworkModelBuilderElementFromSchema(NNE::RuntimeBasic::FModelBuilderElement & OutElement,NNE::RuntimeBasic::FModelBuilder & Builder,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings=FNetworkSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254695)

Комментарий исходника

```
Make a NNE::RuntimeBasic::FModelBuilderElement for the given Schema. This can be used if you want to plug the Encoder generated by this
schema as a part of a larger model you are making with a NNE::RuntimeBasic::FModelBuilder.

@param OutElement				Output Builder Element
@param Builder					Model Builder
@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
@param NetworkSettings			Network Generation Settings
```

<a id="sym-255446"></a>

## UE::Learning::Observation::GenerateEncoderNetworkFileDataFromSchema

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 816 · prototype

```
UE_API void UE::Learning::Observation::GenerateEncoderNetworkFileDataFromSchema(TArray<uint8> & OutFileData,uint32 & OutInputSize,uint32 & OutOutputSize,const FSchema & Schema,const FSchemaElement SchemaElement,const FNetworkSettings & NetworkSettings=FNetworkSettings (),const uint32 Seed=0x08ab1c49)
```

[Разбор связанной реализации](symbols-0255.md#sym-254696)

Комментарий исходника

```
Generate FileData for a Neural Network that can act as a Encoder for the given schema. This network will take as input a vector of size
ObservationVectorSize and produce a vector of size EncodedVectorSize.

@param OutFileData				Output File Data to write to
@param OutInputSize				Size of the vector this network takes as input
@param OutOutputSize				Size of the vector this network takes as output
@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
@param NetworkSettings			Network Generation Settings
@param Seed						The random seed used in initializing the network weights
```

<a id="sym-255447"></a>

## UE::Learning::Observation::SetVectorFromObject

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 834 · prototype

```
UE_API void UE::Learning::Observation::SetVectorFromObject(TLearningArrayView<1,float> OutObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement,const FObject & Object,const FObjectElement ObjectElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254697)

Комментарий исходника

```
Convert an observation object into an observation vector.

@param OutObservationVector		Output observation vector
@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
@param Object					Observation Object
@param ObjectElement				Observation Object Element
```

<a id="sym-255448"></a>

## UE::Learning::Observation::GetObjectFromVector

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 850 · prototype

```
UE_API void UE::Learning::Observation::GetObjectFromVector(FObject & OutObject,FObjectElement & OutObjectElement,const FSchema & Schema,const FSchemaElement SchemaElement,const TLearningArrayView<1,const float> ObservationVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254698)

Комментарий исходника

```
Convert an observation vector into an observation object

@param OutObject					Output Observation Object
@param OutObjectElement			Output Observation Object Element
@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
@param ObservationVector			Input Observation vector
```

<a id="sym-255449"></a>

## UE::Learning::Observation::GetContinuousObservationVectorMask

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 867 · prototype

```
UE_API void UE::Learning::Observation::GetContinuousObservationVectorMask(TLearningArrayView<1,bool> OutObservationVectorMask,const TLearningArrayView<1,const float> InObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254699)

Комментарий исходника

```
Outputs a vector mask which has 1s for entries in the observation vector which correspond to continuous observation values and 0s elsewhere. 
This can be useful if you want to apply some kind of numerical modifications to observation vectors such as adding noise or clamping, without 
breaking the parts of the vector which encode the structure.  

@param OutObservationVectorMask	Observation vector mask
@param InObservationVector		Input observation vector
@param Schema					Observation Schema
@param SchemaElement				Observation Schema Element
```

<a id="sym-255450"></a>

## UE::Learning::Observation::InitObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 879 · prototype

```
UE_API void UE::Learning::Observation::InitObservationDistributionMinMax(TLearningArrayView<1,float> OutObservationDistributionMin,TLearningArrayView<1,float> OutObservationDistributionMax)
```

[Разбор связанной реализации](symbols-0255.md#sym-254700)

Комментарий исходника

```
Initializes mins and maxs for observation distribution vectors. Should be called before any calls to FitObservationDistributionMinMax

@param OutObservationDistributionMin		Minimum values for observations
@param OutObservationDistributionMax		Maximum values for observations
```

<a id="sym-255451"></a>

## UE::Learning::Observation::FitObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 893 · prototype

```
UE_API void UE::Learning::Observation::FitObservationDistributionMinMax(TLearningArrayView<1,float> InOutObservationDistributionMin,TLearningArrayView<1,float> InOutObservationDistributionMax,const TLearningArrayView<1,const float> InObservationVector,const FSchema & Schema,const FSchemaElement SchemaElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254701)

Комментарий исходника

```
Fits the mins and the maxs of each continuous observation in the observation vector. Typically you will want to call this function 
in a loop over multiple observation vectors to refine the fitted mins and maxs since this updates them in place.

@param InOutObservationDistributionMin		Minimum values for observations
@param InOutObservationDistributionMax		Maximum values for observations
@param InObservationVector					Observation vector to fit the mins and maxs from
@param Schema								Observation Schema
@param SchemaElement							Observation Schema Element
```

<a id="sym-255452"></a>

## UE::Learning::Observation::ClampToObservationDistributionMinMax

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 909 · prototype

```
UE_API void UE::Learning::Observation::ClampToObservationDistributionMinMax(TLearningArrayView<1,float> InOutObservationVector,const TLearningArrayView<1,const float> ObservationDistributionMin,const TLearningArrayView<1,const float> ObservationDistributionMax,const FSchema & Schema,const FSchemaElement SchemaElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254702)

Комментарий исходника

```
Clamps an observation vector using mins and maxs given by two observation distribution vectors.

@param InOutObservationVector				Observation vector to clamp
@param ObservationDistributionMin			Minimum values for observations
@param ObservationDistributionMax			Maximum values for observations
@param Schema								Observation Schema
@param SchemaElement							Observation Schema Element
```

<a id="sym-255453"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 918 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,UE::Learning::Observation::FSchemaElement & SchemaElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254703)

<a id="sym-255454"></a>

## operator <<

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 919 · prototype

```
UE_API FArchive & operator <<(FArchive & Ar,UE::Learning::Observation::FObjectElement & ObjectElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254704)

<a id="sym-255455"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 920 · prototype

```
UE_API bool operator ==(const UE::Learning::Observation::FSchemaElement & Lhs,const UE::Learning::Observation::FSchemaElement & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254705)

<a id="sym-255456"></a>

## operator ==

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 921 · prototype

```
UE_API bool operator ==(const UE::Learning::Observation::FObjectElement & Lhs,const UE::Learning::Observation::FObjectElement & Rhs)
```

[Разбор связанной реализации](symbols-0255.md#sym-254706)

<a id="sym-255457"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 922 · prototype

```
UE_API uint32 GetTypeHash(const UE::Learning::Observation::FSchemaElement & SchemaElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254707)

<a id="sym-255458"></a>

## GetTypeHash

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningObservation.h, строка 923 · prototype

```
UE_API uint32 GetTypeHash(const UE::Learning::Observation::FObjectElement & ObjectElement)
```

[Разбор связанной реализации](symbols-0255.md#sym-254708)

<a id="sym-255459"></a>

## UE::Learning::FOptimizationPlannerBuffer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizationPlanner.h, строка 20 · prototype

```
UE_API void UE::Learning::FOptimizationPlannerBuffer::Resize(const int32 SampleNum,const int32 StepNum,const int32 ActionVectorDimensionNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254709)

<a id="sym-255460"></a>

## UE::Learning::OptimizationPlanner::RunPlan

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizationPlanner.h, строка 42 · prototype

```
UE_API void UE::Learning::OptimizationPlanner::RunPlan(TLearningArrayView<2,float> ActionVectorBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TLearningArrayView<3,const float> ActionVectors,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0255.md#sym-254710)

Комментарий исходника

```
Runs a sequence of action vectors for a set instances

@param ActionVectorBuffer				Buffer to write action vectors into
@param ResetFunction					Function to run for resetting the environment
@param ActionFunction					Function to run for evaluating actions
@param UpdateFunction					Function to run for updating the environment
@param ActionVectors					Action Vectors of shape (StepNum, InstanceNum, ActionVectorDimNum)
@param Instances						Set of instances to run action vectors for
```

<a id="sym-255461"></a>

## UE::Learning::OptimizationPlanner::Plan

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizationPlanner.h, строка 69 · prototype

```
UE_API void UE::Learning::OptimizationPlanner::Plan(TLearningArrayView<2,float> InOutActionVectors,FOptimizationPlannerBuffer & OptimizationPlannerBuffer,IOptimizer & Optimizer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<1,float> RewardBuffer,const int32 IterationNum,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const FIndexSet SampleInstances,const ELogSetting LogSettings=ELogSetting::Normal,FProgress * Progress=nullptr,FRWLock * ActionVectorsLock=nullptr,TAtomic<bool> * bActionVectorsUpdatedFlag=nullptr)
```

[Разбор связанной реализации](symbols-0255.md#sym-254713)

Комментарий исходника

```
Run the optimization based planner on the provided action vectors to maximize the reward

@param InOutActionVectors				Action vectors to adjust of shape (StepNum, ActionVectorDimNum)
@param OptimizationPlannerBuffer		Buffer for the optimization planner
@param Optimizer						Optimizer to use
@param ActionVectorBuffer				Buffer to read/write action vectors into
@param RewardBuffer					Buffer to read/write rewards into
@param IterationNum					Number of iterations to run the planner for
@param ResetFunction					Function to run for resetting the environment
@param ActionFunction					Function to run for evaluating actions
@param UpdateFunction					Function to run for updating the environment
@param RewardFunction					Function to run for evaluating rewards
@param SampleInstances				Instances to use for sampling during the optimization
@param LogSettings					Log settings to use
@param Progress						Optional progress to record progress in
@param ActionVectorsLock				Optional lock to use when updating InOutActionVectors
@param bActionVectorsUpdatedFlag		Optional signal to set when updating InOutActionVectors
```

<a id="sym-255462"></a>

## UE::Learning::OptimizationPlanner::PlanWindowed

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizationPlanner.h, строка 113 · prototype

```
UE_API void UE::Learning::OptimizationPlanner::PlanWindowed(TLearningArrayView<2,float> InOutActionVectors,FOptimizationPlannerBuffer & OptimizationPlannerBuffer,IOptimizer & Optimizer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<1,float> RewardBuffer,const int32 InitialIterationsNum,const int32 FinalIterationsNum,const int32 WindowIterationsNum,const int32 WindowStepNum,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances,const int32 Instance)> ResetFromInstanceFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const int32 PlanInstance,const FIndexSet SampleInstances,const ELogSetting LogSettings=ELogSetting::Normal,FProgress * Progress=nullptr,FRWLock * ActionVectorsLock=nullptr,TAtomic<bool> * bActionVectorsUpdatedFlag=nullptr)
```

[Разбор связанной реализации](symbols-0255.md#sym-254714)

Комментарий исходника

```
Run the optimization based planner windowed on the provided action vectors to maximize the reward.

In windowed mode the optimization planner will only optimize a fixed window of steps over the action
vectors at a time. This gives the optimizer an easier job, but limits how for the system can plan ahead.

@param InOutActionVectors				Action vectors to adjust of shape (StepNum, ActionVectorDimNum)
@param OptimizationPlannerBuffer		Buffer for the optimization planner
@param Optimizer						Optimizer to use
@param ActionVectorBuffer				Buffer to read/write action vectors into
@param RewardBuffer					Buffer to read/write rewards into
@param InitialIterationsNum			Number of iterations to run the planner for on the initial window
@param FinalIterationsNum				Number of iterations to run the planner for on the final window
@param WindowIterationsNum			Number of iterations to run the planner for on the intermediate windows
@param WindowStepNum					Number of steps to consider in the window
@param ResetFunction					Function to run for resetting the environment
@param ResetFromInstanceFunction		Function to run to reset the planning instances from the state of single instance
@param ActionFunction					Function to run for evaluating actions
@param UpdateFunction					Function to run for updating the environment
@param RewardFunction					Function to run for evaluating rewards
@param PlanInstance					The instance used to execute the plan. Should not be included in the SampleInstances.
@param SampleInstances				Instances to use for sampling during the optimization
@param LogSettings					Log settings to use
@param Progress						Optional progress to record progress in
@param ActionVectorsLock				Optional lock to use when updating InOutActionVectors
@param bActionVectorsUpdatedFlag		Optional signal to set when updating InOutActionVectors
```

<a id="sym-255463"></a>

## UE::Learning::IOptimizer::~IOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizer.h, строка 15 · prototype

```
UE::Learning::IOptimizer::~IOptimizer()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-255464"></a>

## UE::Learning::IOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizer.h, строка 23 · prototype

```
void UE::Learning::IOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255465"></a>

## UE::Learning::IOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizer.h, строка 31 · prototype

```
void UE::Learning::IOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255466"></a>

## UE::Learning::IOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningOptimizer.h, строка 42 · prototype

```
void UE::Learning::IOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings=ELogSetting::Normal)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255467"></a>

## UE::Learning::FPCAEncoder::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 59 · prototype

```
UE_API void UE::Learning::FPCAEncoder::Empty()
```

[Разбор связанной реализации](symbols-0255.md#sym-254715)

<a id="sym-255468"></a>

## UE::Learning::FPCAEncoder::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 60 · prototype

```
UE_API bool UE::Learning::FPCAEncoder::IsEmpty() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254716)

<a id="sym-255469"></a>

## UE::Learning::FPCAEncoder::Serialize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 61 · prototype

```
UE_API bool UE::Learning::FPCAEncoder::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0255.md#sym-254717)

<a id="sym-255470"></a>

## UE::Learning::FPCAEncoder::DimensionNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 63 · prototype

```
UE_API int32 UE::Learning::FPCAEncoder::DimensionNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254718)

<a id="sym-255471"></a>

## UE::Learning::FPCAEncoder::FeatureNum

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 64 · prototype

```
UE_API int32 UE::Learning::FPCAEncoder::FeatureNum() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254719)

<a id="sym-255472"></a>

## UE::Learning::FPCAEncoder::Fit

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 75 · prototype

```
UE_API FPCAResult UE::Learning::FPCAEncoder::Fit(const TLearningArrayView<2,const float> Data,const FPCASettings & Settings,const ELogSetting LogSettings=ELogSetting::Normal,FProgress * Progress=nullptr)
```

[Разбор связанной реализации](symbols-0255.md#sym-254720)

Комментарий исходника

```
Fits a PCA transform to some data

@param Data				Data to fit the PCA transformation to of shape (SampleNum, FeatureNum). Assumes data is already centered and normalized.
@param Settings			Fitting settings
@param LogSettings		Logging settings
@param Progress			Optional progress object to report progress
@returns					Result of PCA fitting process. Used to check for success.
```

<a id="sym-255473"></a>

## UE::Learning::FPCAEncoder::Transform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 88 · prototype

```
UE_API void UE::Learning::FPCAEncoder::Transform(TLearningArrayView<2,float> OutData,const TLearningArrayView<2,const float> Data,FProgress * Progress=nullptr) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254721)

Комментарий исходника

```
Transform multiple vectors using the PCA transformation

@param OutData			Output transformed data of shape (SampleNum, DimensionNum)
@param Data				Data to transform of shape (SampleNum, FeatureNum)
@param Progress			Optional progress object to report progress
```

<a id="sym-255474"></a>

## UE::Learning::FPCAEncoder::Transform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 99 · prototype

```
UE_API void UE::Learning::FPCAEncoder::Transform(TLearningArrayView<1,float> OutData,const TLearningArrayView<1,const float> Data) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254723)

Комментарий исходника

```
Transform a single vector using the PCA transformation

@param OutData			Output transformed data of shape (DimensionNum)
@param Data				Data to transform of shape (FeatureNum)
```

<a id="sym-255475"></a>

## UE::Learning::FPCAEncoder::InverseTransform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPCA.h, строка 109 · prototype

```
UE_API void UE::Learning::FPCAEncoder::InverseTransform(TLearningArrayView<1,float> OutData,const TLearningArrayView<1,const float> Data) const
```

[Разбор связанной реализации](symbols-0255.md#sym-254724)

Комментарий исходника

```
Inverse Transform a single vector using the PCA transformation

@param OutData			Output transformed data of shape (FeatureNum)
@param Data				Data to transform of shape (DimensionNum)
```

<a id="sym-255476"></a>

## UE::Learning::FPSOOptimizer::FPSOOptimizer

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPSOOptimizer.h, строка 33 · prototype

```
UE_API UE::Learning::FPSOOptimizer::FPSOOptimizer(const uint32 Seed,const FPSOOptimizerSettings & InSettings=FPSOOptimizerSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254725)

<a id="sym-255477"></a>

## UE::Learning::FPSOOptimizer::Resize

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPSOOptimizer.h, строка 35 · prototype

```
UE_API void UE::Learning::FPSOOptimizer::Resize(const int32 SampleNum,const int32 DimensionsNum)
```

[Разбор связанной реализации](symbols-0255.md#sym-254726)

<a id="sym-255478"></a>

## UE::Learning::FPSOOptimizer::Reset

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPSOOptimizer.h, строка 37 · prototype

```
UE_API void UE::Learning::FPSOOptimizer::Reset(TLearningArrayView<2,float> OutSamples,const TLearningArrayView<1,const float> InitialGuess)
```

[Разбор связанной реализации](symbols-0255.md#sym-254727)

<a id="sym-255479"></a>

## UE::Learning::FPSOOptimizer::Update

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPSOOptimizer.h, строка 41 · prototype

```
UE_API void UE::Learning::FPSOOptimizer::Update(TLearningArrayView<2,float> InOutSamples,const TLearningArrayView<1,const float> Losses,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0255.md#sym-254728)

<a id="sym-255480"></a>

## UE::Learning::FNeuralNetworkPolicy::FNeuralNetworkPolicy

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPolicy.h, строка 29 · prototype

```
UE_API UE::Learning::FNeuralNetworkPolicy::FNeuralNetworkPolicy(const int32 InMaxInstanceNum,const int32 InObservationEncodedNum,const int32 InActionEncodedNum,const int32 InMemoryStateNum,const TSharedPtr<FNeuralNetwork> & InNeuralNetwork,const FNeuralNetworkInferenceSettings & InInferenceSettings=FNeuralNetworkInferenceSettings ())
```

[Разбор связанной реализации](symbols-0255.md#sym-254729)

Комментарий исходника

```
Create a new Policy Object which takes the encoded observation state, and the memory state, and outputs the encoded action state.

@param InMaxInstanceNum				Maximum number of instances
@param InObservationEncodedNum		Size of the encoded observation vector
@param InActionEncodedNum			Size of the encoded action vector
@param InMemoryStateNum				Size of the memory state
@param InNeuralNetwork				Neural network object
@param InInferenceSettings			Inference settings
```

<a id="sym-255481"></a>

## UE::Learning::FNeuralNetworkPolicy::Evaluate

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPolicy.h, строка 46 · prototype

```
UE_API void UE::Learning::FNeuralNetworkPolicy::Evaluate(TLearningArrayView<2,float> OutputActionVectorsEncoded,TLearningArrayView<2,float> OutputMemoryState,const TLearningArrayView<2,const float> InputObservationVectorsEncoded,const TLearningArrayView<2,const float> InputMemoryState,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0255.md#sym-254730)

Комментарий исходника

```
Evaluate the Policy

@param OutputActionVectorsEncoded		Output encoded action vectors of shape (MaxInstanceNum, ActionEncodedNum)
@param OutputMemoryState					Output updated memory state of shape (MaxInstanceNum, MemoryStateNum)
@param InputObservationVectorsEncoded	Input encoded observation vectors of shape (MaxInstanceNum, ObservationEncodedNum)
@param InputMemoryState					Input memory state of shape (MaxInstanceNum, MemoryStateNum)
@param Instances							Set of instances to evaluate
```

<a id="sym-255482"></a>

## UE::Learning::FNeuralNetworkPolicy::UpdateNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPolicy.h, строка 54 · prototype

```
UE_API void UE::Learning::FNeuralNetworkPolicy::UpdateNeuralNetwork(const TSharedPtr<FNeuralNetwork> & NewNeuralNetwork)
```

[Разбор связанной реализации](symbols-0255.md#sym-254731)

Комментарий исходника

```
Sets the NeuralNetwork and re-creates the NeuralNetworkInference object
```

<a id="sym-255483"></a>

## UE::Learning::FNeuralNetworkPolicy::GetNeuralNetwork

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningPolicy.h, строка 57 · prototype

```
UE_API const TSharedPtr<FNeuralNetwork> & UE::Learning::FNeuralNetworkPolicy::GetNeuralNetwork() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254732)

Комментарий исходника

```
Gets the NeuralNetwork associated with this Policy
```

<a id="sym-255484"></a>

## UE::Learning::FProgress::GetProgress

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 17 · prototype

```
UE_API int32 UE::Learning::FProgress::GetProgress() const
```

[Разбор связанной реализации](symbols-0255.md#sym-254733)

<a id="sym-255485"></a>

## UE::Learning::FProgress::SetProgress

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 18 · prototype

```
UE_API void UE::Learning::FProgress::SetProgress(const int32 InProgress)
```

[Разбор связанной реализации](symbols-0255.md#sym-254735)

<a id="sym-255486"></a>

## UE::Learning::FProgress::GetMessage

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 20 · prototype

```
UE_API void UE::Learning::FProgress::GetMessage(FText & OutMessage)
```

[Разбор связанной реализации](symbols-0255.md#sym-254734)

<a id="sym-255487"></a>

## UE::Learning::FProgress::SetMessage

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 21 · prototype

```
UE_API void UE::Learning::FProgress::SetMessage(const FText & InMessage)
```

[Разбор связанной реализации](symbols-0255.md#sym-254736)

<a id="sym-255488"></a>

## UE::Learning::FProgress::Decrement

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 23 · prototype

```
UE_API void UE::Learning::FProgress::Decrement()
```

[Разбор связанной реализации](symbols-0255.md#sym-254737)

<a id="sym-255489"></a>

## UE::Learning::FProgress::Decrement

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 24 · prototype

```
UE_API void UE::Learning::FProgress::Decrement(const int32 Num)
```

[Разбор связанной реализации](symbols-0255.md#sym-254738)

<a id="sym-255490"></a>

## UE::Learning::FProgress::Done

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 25 · prototype

```
UE_API void UE::Learning::FProgress::Done()
```

[Разбор связанной реализации](symbols-0255.md#sym-254739)

<a id="sym-255491"></a>

## UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 40 · prototype

```
UE_NODISCARD_CTOR UE_API UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock(FRWLock * InLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-255492"></a>

## UE::Learning::FScopeNullableReadLock::~FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 41 · prototype

```
UE_API UE::Learning::FScopeNullableReadLock::~FScopeNullableReadLock()
```

[Разбор связанной реализации](symbols-0255.md#sym-254741)

<a id="sym-255493"></a>

## UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 43 · prototype

```
UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock()
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-255494"></a>

## UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 44 · prototype

```
UE::Learning::FScopeNullableReadLock::FScopeNullableReadLock(const FScopeNullableReadLock & InScopeLock)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-255495"></a>

## UE::Learning::FScopeNullableReadLock::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 45 · prototype

```
FScopeNullableReadLock & UE::Learning::FScopeNullableReadLock::operator =(FScopeNullableReadLock & InScopeLock)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-255496"></a>

## UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 58 · prototype

```
UE_NODISCARD_CTOR UE_API UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock(FRWLock * InLock)
```

Реализация для этой записи пока не установлена.

<a id="sym-255497"></a>

## UE::Learning::FScopeNullableWriteLock::~FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 59 · prototype

```
UE_API UE::Learning::FScopeNullableWriteLock::~FScopeNullableWriteLock()
```

[Разбор связанной реализации](symbols-0255.md#sym-254743)

<a id="sym-255498"></a>

## UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 61 · prototype

```
UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock()
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-255499"></a>

## UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 62 · prototype

```
UE::Learning::FScopeNullableWriteLock::FScopeNullableWriteLock(const FScopeNullableWriteLock & InScopeLock)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-255500"></a>

## UE::Learning::FScopeNullableWriteLock::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningProgress.h, строка 63 · prototype

```
FScopeNullableWriteLock & UE::Learning::FScopeNullableWriteLock::operator =(FScopeNullableWriteLock & InScopeLock)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-255501"></a>

## UE::Learning::Random::Int

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 66 · prototype

```
UE_API uint32 UE::Learning::Random::Int(const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254746)

<a id="sym-255502"></a>

## UE::Learning::Random::Float

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 68 · prototype

```
UE_API float UE::Learning::Random::Float(const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254747)

<a id="sym-255503"></a>

## UE::Learning::Random::IntInRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 70 · prototype

```
UE_API int32 UE::Learning::Random::IntInRange(const uint32 State,const int32 Min,const int32 Max)
```

[Разбор связанной реализации](symbols-0255.md#sym-254748)

<a id="sym-255504"></a>

## UE::Learning::Random::Uniform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 72 · prototype

```
UE_API float UE::Learning::Random::Uniform(const uint32 State,const float Min=0.0f,const float Max=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254749)

<a id="sym-255505"></a>

## UE::Learning::Random::Gaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 77 · prototype

```
UE_API float UE::Learning::Random::Gaussian(const uint32 State,const float Mean=0.0f,const float Std=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254750)

<a id="sym-255506"></a>

## UE::Learning::Random::VectorGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 82 · prototype

```
UE_API FVector UE::Learning::Random::VectorGaussian(const uint32 State,const FVector Mean=FVector::ZeroVector,const FVector Std=FVector::OneVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254751)

<a id="sym-255507"></a>

## UE::Learning::Random::ClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 87 · prototype

```
UE_API float UE::Learning::Random::ClippedGaussian(const uint32 State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254752)

<a id="sym-255508"></a>

## UE::Learning::Random::PlanarUniform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 93 · prototype

```
UE_API FVector UE::Learning::Random::PlanarUniform(const uint32 State,const float Min=0.0f,const float Max=1.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254753)

<a id="sym-255509"></a>

## UE::Learning::Random::PlanarGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 100 · prototype

```
UE_API FVector UE::Learning::Random::PlanarGaussian(const uint32 State,const float Mean=0.0f,const float Std=1.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254754)

<a id="sym-255510"></a>

## UE::Learning::Random::PlanarClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 107 · prototype

```
UE_API FVector UE::Learning::Random::PlanarClippedGaussian(const uint32 State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254755)

<a id="sym-255511"></a>

## UE::Learning::Random::PlanarDirection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 115 · prototype

```
UE_API FVector UE::Learning::Random::PlanarDirection(const uint32 State,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254756)

<a id="sym-255512"></a>

## UE::Learning::Random::Rotation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 120 · prototype

```
UE_API FQuat UE::Learning::Random::Rotation(const uint32 Input)
```

[Разбор связанной реализации](symbols-0255.md#sym-254757)

<a id="sym-255513"></a>

## UE::Learning::Random::IntArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 122 · prototype

```
UE_API void UE::Learning::Random::IntArray(TLearningArrayView<1,uint32> Output,const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254758)

<a id="sym-255514"></a>

## UE::Learning::Random::IntArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 126 · prototype

```
UE_API void UE::Learning::Random::IntArray(TLearningArrayView<1,uint32> Output,const uint32 State,const FIndexSet Indices)
```

[Разбор связанной реализации](symbols-0255.md#sym-254759)

<a id="sym-255515"></a>

## UE::Learning::Random::FloatArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 131 · prototype

```
UE_API void UE::Learning::Random::FloatArray(TLearningArrayView<1,float> Output,const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254760)

<a id="sym-255516"></a>

## UE::Learning::Random::UniformArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 135 · prototype

```
UE_API void UE::Learning::Random::UniformArray(TLearningArrayView<1,float> Output,const uint32 State,const float Min=0.0f,const float Max=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254761)

<a id="sym-255517"></a>

## UE::Learning::Random::GaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 141 · prototype

```
UE_API void UE::Learning::Random::GaussianArray(TLearningArrayView<1,float> Output,const uint32 State,const float Mean=0.0f,const float Std=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254762)

<a id="sym-255518"></a>

## UE::Learning::Random::ClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 147 · prototype

```
UE_API void UE::Learning::Random::ClippedGaussianArray(TLearningArrayView<1,float> Output,const uint32 State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254763)

<a id="sym-255519"></a>

## UE::Learning::Random::PlanarClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 154 · prototype

```
UE_API void UE::Learning::Random::PlanarClippedGaussianArray(TLearningArrayView<1,FVector> Output,const uint32 State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254764)

<a id="sym-255520"></a>

## UE::Learning::Random::PlanarDirectionArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 163 · prototype

```
UE_API void UE::Learning::Random::PlanarDirectionArray(TLearningArrayView<1,FVector> Output,const uint32 State,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254765)

<a id="sym-255521"></a>

## UE::Learning::Random::DistributionIndependantNormal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 169 · prototype

```
UE_API void UE::Learning::Random::DistributionIndependantNormal(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254766)

<a id="sym-255522"></a>

## UE::Learning::Random::DistributionIndependantNormalMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 176 · prototype

```
UE_API void UE::Learning::Random::DistributionIndependantNormalMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const TLearningArrayView<1,const bool> Masked,const TLearningArrayView<1,const float> MaskedValues,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254767)

<a id="sym-255523"></a>

## UE::Learning::Random::DistributionMultinoulli

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 185 · prototype

```
UE_API void UE::Learning::Random::DistributionMultinoulli(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254768)

<a id="sym-255524"></a>

## UE::Learning::Random::DistributionMultinoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 191 · prototype

```
UE_API void UE::Learning::Random::DistributionMultinoulliMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254769)

<a id="sym-255525"></a>

## UE::Learning::Random::DistributionBernoulli

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 198 · prototype

```
UE_API void UE::Learning::Random::DistributionBernoulli(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254770)

<a id="sym-255526"></a>

## UE::Learning::Random::DistributionBernoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 204 · prototype

```
UE_API void UE::Learning::Random::DistributionBernoulliMasked(TLearningArrayView<1,float> Output,const uint32 State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254771)

<a id="sym-255527"></a>

## UE::Learning::Random::FrameInFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 211 · prototype

```
UE_API void UE::Learning::Random::FrameInFrameSet(int32 & OutEntryIdx,int32 & OutFrameIdx,const FFrameSet & FrameSet,const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254772)

<a id="sym-255528"></a>

## UE::Learning::Random::FrameInFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 217 · prototype

```
UE_API void UE::Learning::Random::FrameInFrameRangeSet(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,const FFrameRangeSet & FrameRangeSet,const uint32 State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254773)

<a id="sym-255529"></a>

## UE::Learning::Random::SampleInt

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 231 · prototype

```
UE_API uint32 UE::Learning::Random::SampleInt(uint32 & State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254774)

<a id="sym-255530"></a>

## UE::Learning::Random::SampleFloat

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 233 · prototype

```
UE_API float UE::Learning::Random::SampleFloat(uint32 & State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254775)

<a id="sym-255531"></a>

## UE::Learning::Random::SampleIntInRange

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 235 · prototype

```
UE_API int32 UE::Learning::Random::SampleIntInRange(uint32 & State,const int32 Min,const int32 Max)
```

[Разбор связанной реализации](symbols-0255.md#sym-254776)

<a id="sym-255532"></a>

## UE::Learning::Random::SampleUniform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 237 · prototype

```
UE_API float UE::Learning::Random::SampleUniform(uint32 & State,const float Min=0.0f,const float Max=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254777)

<a id="sym-255533"></a>

## UE::Learning::Random::SampleGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 242 · prototype

```
UE_API float UE::Learning::Random::SampleGaussian(uint32 & State,const float Mean=0.0f,const float Std=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254778)

<a id="sym-255534"></a>

## UE::Learning::Random::SampleVectorGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 247 · prototype

```
UE_API FVector UE::Learning::Random::SampleVectorGaussian(uint32 & State,const FVector Mean=FVector::ZeroVector,const FVector Std=FVector::OneVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254779)

<a id="sym-255535"></a>

## UE::Learning::Random::SampleClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 252 · prototype

```
UE_API float UE::Learning::Random::SampleClippedGaussian(uint32 & State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254780)

<a id="sym-255536"></a>

## UE::Learning::Random::SamplePlanarUniform

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 258 · prototype

```
UE_API FVector UE::Learning::Random::SamplePlanarUniform(uint32 & State,const float Min=0.0f,const float Max=1.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254781)

<a id="sym-255537"></a>

## UE::Learning::Random::SamplePlanarGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 265 · prototype

```
UE_API FVector UE::Learning::Random::SamplePlanarGaussian(uint32 & State,const float Mean=0.0f,const float Std=1.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254782)

<a id="sym-255538"></a>

## UE::Learning::Random::SamplePlanarClippedGaussian

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 272 · prototype

```
UE_API FVector UE::Learning::Random::SamplePlanarClippedGaussian(uint32 & State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254783)

<a id="sym-255539"></a>

## UE::Learning::Random::SamplePlanarDirection

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 280 · prototype

```
UE_API FVector UE::Learning::Random::SamplePlanarDirection(uint32 & State,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254784)

<a id="sym-255540"></a>

## UE::Learning::Random::SampleRotation

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 285 · prototype

```
UE_API FQuat UE::Learning::Random::SampleRotation(uint32 & State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254785)

<a id="sym-255541"></a>

## UE::Learning::Random::SampleIntArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 287 · prototype

```
UE_API void UE::Learning::Random::SampleIntArray(TLearningArrayView<1,uint32> Output,uint32 & State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254786)

<a id="sym-255542"></a>

## UE::Learning::Random::SampleIntArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 291 · prototype

```
UE_API void UE::Learning::Random::SampleIntArray(TLearningArrayView<1,uint32> Output,uint32 & State,const FIndexSet Indices)
```

[Разбор связанной реализации](symbols-0255.md#sym-254787)

<a id="sym-255543"></a>

## UE::Learning::Random::SampleFloatArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 296 · prototype

```
UE_API void UE::Learning::Random::SampleFloatArray(TLearningArrayView<1,float> Output,uint32 & State)
```

[Разбор связанной реализации](symbols-0255.md#sym-254788)

<a id="sym-255544"></a>

## UE::Learning::Random::SampleUniformArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 300 · prototype

```
UE_API void UE::Learning::Random::SampleUniformArray(TLearningArrayView<1,float> Output,uint32 & State,const float Min=0.0f,const float Max=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254789)

<a id="sym-255545"></a>

## UE::Learning::Random::SampleGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 306 · prototype

```
UE_API void UE::Learning::Random::SampleGaussianArray(TLearningArrayView<1,float> Output,uint32 & State,const float Mean=0.0f,const float Std=1.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254790)

<a id="sym-255546"></a>

## UE::Learning::Random::SampleClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 312 · prototype

```
UE_API void UE::Learning::Random::SampleClippedGaussianArray(TLearningArrayView<1,float> Output,uint32 & State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f)
```

[Разбор связанной реализации](symbols-0255.md#sym-254791)

<a id="sym-255547"></a>

## UE::Learning::Random::SamplePlanarClippedGaussianArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 319 · prototype

```
UE_API void UE::Learning::Random::SamplePlanarClippedGaussianArray(TLearningArrayView<1,FVector> Output,uint32 & State,const float Mean=0.0f,const float Std=1.0f,const float Clip=10.0f,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254792)

<a id="sym-255548"></a>

## UE::Learning::Random::SamplePlanarDirectionArray

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 328 · prototype

```
UE_API void UE::Learning::Random::SamplePlanarDirectionArray(TLearningArrayView<1,FVector> Output,uint32 & State,const FVector Axis0=FVector::ForwardVector,const FVector Axis1=FVector::RightVector)
```

[Разбор связанной реализации](symbols-0255.md#sym-254793)

<a id="sym-255549"></a>

## UE::Learning::Random::SampleDistributionIndependantNormal

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 334 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionIndependantNormal(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254794)

<a id="sym-255550"></a>

## UE::Learning::Random::SampleDistributionIndependantNormalMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 341 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionIndependantNormalMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Mean,const TLearningArrayView<1,const float> LogStd,const TLearningArrayView<1,const bool> Masked,const TLearningArrayView<1,const float> MaskedValues,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254795)

<a id="sym-255551"></a>

## UE::Learning::Random::SampleDistributionMultinoulli

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 350 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionMultinoulli(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254796)

<a id="sym-255552"></a>

## UE::Learning::Random::SampleDistributionMultinoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 356 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionMultinoulliMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254797)

<a id="sym-255553"></a>

## UE::Learning::Random::SampleDistributionBernoulli

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 363 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionBernoulli(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254798)

<a id="sym-255554"></a>

## UE::Learning::Random::SampleDistributionBernoulliMasked

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 369 · prototype

```
UE_API void UE::Learning::Random::SampleDistributionBernoulliMasked(TLearningArrayView<1,float> Output,uint32 & State,const TLearningArrayView<1,const float> Logits,const TLearningArrayView<1,const bool> Masked,const float Scale)
```

[Разбор связанной реализации](symbols-0255.md#sym-254799)

<a id="sym-255555"></a>

## UE::Learning::Random::SampleFrameInFrameSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 376 · prototype

```
UE_API void UE::Learning::Random::SampleFrameInFrameSet(int32 & OutEntryIdx,int32 & OutFrameIdx,uint32 & State,const FFrameSet & FrameSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254800)

<a id="sym-255556"></a>

## UE::Learning::Random::SampleFrameInFrameRangeSet

Plugins/Experimental/LearningCore/Source/Learning/Public/LearningRandom.h, строка 382 · prototype

```
UE_API void UE::Learning::Random::SampleFrameInFrameRangeSet(int32 & OutEntryIdx,int32 & OutRangeIdx,int32 & OutRangeFrame,uint32 & State,const FFrameRangeSet & FrameRangeSet)
```

[Разбор связанной реализации](symbols-0255.md#sym-254801)

<a id="sym-255557"></a>

## TMultiArray::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 75 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArray::operator [](int64 Index)
```

AST · строки 75–86

```
77 Вызывает RangeCheck(0, Index)
79 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
80 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
82   Записывает в NewShape[Idx] значение ArrayShape[Idx + 1]
85 Возвращает TMultiArrayView<DimNum - 1, ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255558"></a>

## TMultiArray::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 95 · function

```
TMultiArrayView<DimNum-1,const ElementType> TMultiArray::operator [](int64 Index) const
```

AST · строки 95–106

```
97 Вызывает RangeCheck(0, Index)
99 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
100 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
102   Записывает в NewShape[Idx] значение ArrayShape[Idx + 1]
105 Возвращает TMultiArrayView<DimNum - 1, const ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255559"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 113 · function

```
TMultiArrayView<1,ElementType> TMultiArray::Flatten()
```

AST · строки 113–116

```
115 Возвращает TMultiArrayView<1, ElementType>(GetData(), Num())
```

<a id="sym-255560"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 123 · function

```
TMultiArrayView<1,const ElementType> TMultiArray::Flatten() const
```

AST · строки 123–126

```
125 Возвращает TMultiArrayView<1, const ElementType>(GetData(), Num())
```

<a id="sym-255561"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 134 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArray::Flatten(uint8 Dimension)
```

AST · строки 134–155

```
136 Вызывает checkf((Dimension < DimNum - 1), TEXT("MultiArray flatten dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
138 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
139 Объявляет — uint8 SrcIdx = 0;
140 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
142   Если (Idx == Dimension)
144     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx + 1]
145     Обновляет SrcIdx операцией += с 2
147   Иначе
149     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
150     Обновляет SrcIdx операцией += с 1
154 Возвращает TMultiArrayView<DimNum - 1, ElementType>(GetData(), NewShape)
```

<a id="sym-255562"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 163 · function

```
TMultiArrayView<DimNum-1,const ElementType> TMultiArray::Flatten(uint8 Dimension) const
```

AST · строки 163–184

```
165 Вызывает checkf((Dimension < DimNum - 1), TEXT("MultiArray flatten dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
167 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
168 Объявляет — uint8 SrcIdx = 0;
169 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
171   Если (Idx == Dimension)
173     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx + 1]
174     Обновляет SrcIdx операцией += с 2
176   Иначе
178     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
179     Обновляет SrcIdx операцией += с 1
183 Возвращает TMultiArrayView<DimNum - 1, const ElementType>(GetData(), NewShape)
```

<a id="sym-255563"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 193 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArray::Flatten()
```

AST · строки 193–214

```
195 Операция — static_assert(Dimension < DimNum - 1, "MultiArray flatten dimension out of bounds");
197 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
198 Объявляет — uint8 SrcIdx = 0;
199 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
201   Если (Idx == Dimension)
203     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx + 1]
204     Обновляет SrcIdx операцией += с 2
206   Иначе
208     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
209     Обновляет SrcIdx операцией += с 1
213 Возвращает TMultiArrayView<DimNum - 1, ElementType>(GetData(), NewShape)
```

<a id="sym-255564"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 223 · function

```
TMultiArrayView<DimNum-1,const ElementType> TMultiArray::Flatten() const
```

AST · строки 223–244

```
225 Операция — static_assert(Dimension < DimNum - 1, "MultiArray flatten dimension out of bounds");
227 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
228 Объявляет — uint8 SrcIdx = 0;
229 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
231   Если (Idx == Dimension)
233     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx + 1]
234     Обновляет SrcIdx операцией += с 2
236   Иначе
238     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
239     Обновляет SrcIdx операцией += с 1
243 Возвращает TMultiArrayView<DimNum - 1, const ElementType>(GetData(), NewShape)
```

<a id="sym-255565"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 252 · prototype

```
TMultiArray::TMultiArray()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-255566"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 260 · function

```
TMultiArray::TMultiArray(const ElementType * Ptr,TMultiArrayShape<DimNum> Shape)
```

AST · строки 260–265

```
262 Вызывает check(Ptr != nullptr || Shape.Total() == 0)
264 Вызывает CopyToEmpty(Ptr, Shape)
```

<a id="sym-255567"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 268 · function

```
TMultiArray::TMultiArray(const TMultiArrayView<DimNum,OtherElementType> & Other)
```

AST · строки 268–269

```
269 Инициализирует — : TMultiArray(Other.GetData(), Other.Shape())
269 Пустое тело функции.
```

<a id="sym-255568"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 281 · function

```
TMultiArray::TMultiArray(const TMultiArray<DimNum,OtherElementType,OtherAllocator> & Other)
```

AST · строки 281–284

```
283 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
```

<a id="sym-255569"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 291 · function

```
TMultiArray::TMultiArray(const TMultiArray & Other)
```

AST · строки 291–294

```
293 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
```

<a id="sym-255570"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 305 · function

```
TMultiArray & TMultiArray::operator =(const TMultiArray<DimNum,ElementType,OtherAllocatorType> & Other)
```

Границы Ctags · строки 305–310

```
307 Вызывает DestructItems(GetData(), Num())
308 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
309 Возвращает *this
```

<a id="sym-255571"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 318 · function

```
TMultiArray & TMultiArray::operator =(const TMultiArray & Other)
```

Границы Ctags · строки 318–326

```
320 Если (this != &Other)
322   Вызывает DestructItems(GetData(), Num())
323   Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
325 Возвращает *this
```

<a id="sym-255572"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 329 · prototype

```
TMultiArray & TMultiArray::operator =(const TMultiArrayView<DimNum,OtherElementType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-255573"></a>

## TMultiArray::MoveOrCopy

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 342 · function

```
void TMultiArray::MoveOrCopy(ToArrayType & ToArray,FromArrayType & FromArray)
```

AST · строки 342–345

```
344 Вызывает ToArray.CopyToEmpty(FromArray.GetData(), FromArray.Shape())
```

<a id="sym-255574"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 353 · function

```
TMultiArray::TMultiArray(TMultiArray && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 353–356

```
355 Вызывает MoveOrCopy(*this, Other)
```

<a id="sym-255575"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 368 · function

```
TMultiArray::TMultiArray(TMultiArray<DimNum,OtherElementType,OtherAllocator> && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает MoveOrCopy(*this, Other)
```

<a id="sym-255576"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 378 · function

```
TMultiArray & TMultiArray::operator =(TMultiArray && Other)
```

Границы Ctags · строки 378–386

```
380 Если (this != &Other)
382   Вызывает DestructItems(GetData(), Num())
383   Вызывает MoveOrCopy(*this, Other)
385 Возвращает *this
```

<a id="sym-255577"></a>

## TMultiArray::~TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 389 · function

```
TMultiArray::~TMultiArray()
```

AST · строки 389–395

```
391 Вызывает DestructItems(GetData(), Num())
```

<a id="sym-255578"></a>

## TMultiArray::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 402 · function

```
ElementType * TMultiArray::GetData()
```

AST · строки 402–405

```
404 Возвращает (ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-255579"></a>

## TMultiArray::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 412 · function

```
const ElementType * TMultiArray::GetData() const
```

AST · строки 412–415

```
414 Возвращает (const ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-255580"></a>

## TMultiArray::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 421 · function

```
ElementType * TMultiArray::begin()
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 421–421

```
421 Возвращает GetData()
```

<a id="sym-255581"></a>

## TMultiArray::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 422 · function

```
ElementType * TMultiArray::end()
```

AST · строки 422–422

```
422 Возвращает GetData() + Num()
```

<a id="sym-255582"></a>

## TMultiArray::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 428 · function

```
const ElementType * TMultiArray::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 428–428

```
428 Возвращает GetData()
```

<a id="sym-255583"></a>

## TMultiArray::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 429 · function

```
const ElementType * TMultiArray::end() const
```

AST · строки 429–429

```
429 Возвращает GetData() + Num()
```

<a id="sym-255584"></a>

## TMultiArray::GetTypeSize

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 436 · function

```
uint32 TMultiArray::GetTypeSize() const
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 436–439

```
438 Возвращает sizeof(ElementType)
```

<a id="sym-255585"></a>

## TMultiArray::CheckInvariants

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 445 · function

```
void TMultiArray::CheckInvariants() const
```

AST · строки 445–451

```
447 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
449   Вызывает checkSlow(ArrayShape[Idx] >= 0)
```

<a id="sym-255586"></a>

## TMultiArray::DimensionCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 458 · function

```
void TMultiArray::DimensionCheck(uint8 Dimension) const
```

AST · строки 458–461

```
460 Вызывает checkf((Dimension < DimNum), TEXT("MultiArray dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
```

<a id="sym-255587"></a>

## TMultiArray::RangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 469 · function

```
void TMultiArray::RangeCheck(uint8 Dimension,int64 Index) const
```

AST · строки 469–475

```
471 Вызывает DimensionCheck(Dimension)
472 Вызывает CheckInvariants()
474 Вызывает checkf((Index >= 0) & (Index < ArrayShape[Dimension]), TEXT("Array index out of bounds: %lld from a dimension of size %lld"), (long long)Index, (long long)ArrayShape[Dimension])
```

<a id="sym-255588"></a>

## TMultiArray::SliceRangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 485 · function

```
void TMultiArray::SliceRangeCheck(uint8 Dimension,int64 Index,int64 InNum) const
```

AST · строки 485–492

```
487 Вызывает DimensionCheck(Dimension)
489 Вызывает checkf(Index >= 0, TEXT("Invalid index (%lld)"), (long long)Index)
490 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%lld)"), (long long)InNum)
491 Вызывает checkf(Index + InNum <= ArrayShape[Dimension], TEXT("Range (index: %lld, count: %lld) lies outside the view of %lld elements"), (long long)Index, (long long)InNum, (long long)ArrayShape[Dimension])
```

<a id="sym-255589"></a>

## TMultiArray::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 500 · function

```
bool TMultiArray::IsEmpty() const
```

AST · строки 500–503

```
502 Возвращает Num() == 0
```

<a id="sym-255590"></a>

## TMultiArray::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 512 · function

```
bool TMultiArray::IsEmpty(uint8 Dimension) const
```

AST · строки 512–517

```
514 Вызывает DimensionCheck(Dimension)
516 Возвращает ArrayShape[Dimension] == 0
```

<a id="sym-255591"></a>

## TMultiArray::Rank

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 524 · function

```
uint8 TMultiArray::Rank() const
```

AST · строки 524–527

```
526 Возвращает DimNum
```

<a id="sym-255592"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 534 · function

```
int64 TMultiArray::Num() const
```

Возвращает результат ArrayShape.Total без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает ArrayShape.Total()
```

<a id="sym-255593"></a>

## TMultiArray::NumBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 544 · function

```
int64 TMultiArray::NumBytes() const
```

AST · строки 544–547

```
546 Возвращает ArrayShape.Total() * sizeof(ElementType)
```

<a id="sym-255594"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 555 · function

```
int64 TMultiArray::Num() const
```

AST · строки 555–559

```
557 Операция — static_assert(InDimIdx < DimNum);
558 Возвращает ArrayShape[InDimIdx]
```

<a id="sym-255595"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 567 · function

```
int64 TMultiArray::Num(uint8 Dimension) const
```

AST · строки 567–572

```
569 Вызывает DimensionCheck(Dimension)
571 Возвращает ArrayShape[Dimension]
```

<a id="sym-255596"></a>

## TMultiArray::Shape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 579 · function

```
TMultiArrayShape<DimNum> TMultiArray::Shape() const
```

AST · строки 579–582

```
581 Возвращает ArrayShape
```

<a id="sym-255597"></a>

## TMultiArray::Stride

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 590 · function

```
int64 TMultiArray::Stride(uint8 Dimension) const
```

AST · строки 590–600

```
592 Вызывает DimensionCheck(Dimension)
594 Объявляет — int64 Total = 1;
595 Цикл — for (uint8 Idx = Dimension + 1; Idx < DimNum; Idx++)
597   Обновляет Total операцией *= с ArrayShape[Idx]
599 Возвращает Total
```

<a id="sym-255598"></a>

## TMultiArray::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 609 · function

```
TMultiArrayView<DimNum,ElementType> TMultiArray::Slice(int64 Index,int64 InNum)
```

AST · строки 609–615

```
611 Вызывает SliceRangeCheck(0, Index, InNum)
612 Объявляет — TMultiArrayShape NewShape = ArrayShape;
613 Записывает в NewShape[0] значение InNum
614 Возвращает TMultiArrayView<DimNum, ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255599"></a>

## TMultiArray::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 624 · function

```
TMultiArrayView<DimNum,const ElementType> TMultiArray::Slice(int64 Index,int64 InNum) const
```

AST · строки 624–630

```
626 Вызывает SliceRangeCheck(0, Index, InNum)
627 Объявляет — TMultiArrayShape NewShape = ArrayShape;
628 Записывает в NewShape[0] значение InNum
629 Возвращает TMultiArrayView<DimNum, const ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255600"></a>

## TMultiArray::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 638 · function

```
bool TMultiArray::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 638–648

```
640 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + Num(); Data != DataEnd; ++Data)
642   Если (*Data == Item)
644     Возвращает true
647 Возвращает false
```

<a id="sym-255601"></a>

## TMultiArray::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 655 · function

```
void TMultiArray::Empty()
```

AST · строки 655–661

```
657 Объявляет — int64 CurrTotal = Num();
658 Вызывает DestructItems(GetData(), CurrTotal)
659 Записывает в ArrayShape значение TMultiArrayShape<DimNum>()
660 Вызывает AllocatorResizeAllocation(CurrTotal, 0)
```

<a id="sym-255602"></a>

## TMultiArray::SetNum

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 668 · function

```
void TMultiArray::SetNum(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 668–685

```
670 Объявляет — int64 CurrTotal = ArrayShape.Total();
671 Объявляет — int64 NewTotal = NewShape.Total();
673 Если (NewTotal > CurrTotal)
675   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
676   Вызывает ConstructItems<ElementType>(GetData() + CurrTotal, GetData(), NewTotal - CurrTotal)
678 Иначе
678   Если (NewTotal < CurrTotal)
680     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
681     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
684 Записывает в ArrayShape значение NewShape
```

<a id="sym-255603"></a>

## TMultiArray::SetNumZeroed

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 692 · function

```
void TMultiArray::SetNumZeroed(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 692–709

```
694 Объявляет — int64 CurrTotal = ArrayShape.Total();
695 Объявляет — int64 NewTotal = NewShape.Total();
697 Если (NewTotal > CurrTotal)
699   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
700   Вызывает FMemory::Memzero((void*)(GetData() + CurrTotal), (NewTotal - CurrTotal) * sizeof(ElementType))
702 Иначе
702   Если (NewTotal < CurrTotal)
704     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
705     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
708 Записывает в ArrayShape значение NewShape
```

<a id="sym-255604"></a>

## TMultiArray::SetNumUninitialized

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 716 · function

```
void TMultiArray::SetNumUninitialized(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 716–732

```
718 Объявляет — int64 CurrTotal = ArrayShape.Total();
719 Объявляет — int64 NewTotal = NewShape.Total();
721 Если (NewTotal > CurrTotal)
723   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
725 Иначе
725   Если (NewTotal < CurrTotal)
727     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
728     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
731 Записывает в ArrayShape значение NewShape
```

<a id="sym-255605"></a>

## TMultiArray::AllocatorResizeAllocation

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 735 · function

```
void TMultiArray::AllocatorResizeAllocation(int64 CurrentNum,int64 NewNum)
```

AST · строки 735–745

```
737 Если (TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
739   Вызывает AllocatorInstance.ResizeAllocation(CurrentNum, NewNum, sizeof(ElementType), alignof(ElementType))
741 Иначе
743   Вызывает AllocatorInstance.ResizeAllocation(CurrentNum, NewNum, sizeof(ElementType))
```

<a id="sym-255606"></a>

## TMultiArray::CopyToEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 755 · function

```
void TMultiArray::CopyToEmpty(const OtherElementType * OtherData,TMultiArrayShape<DimNum> OtherShape)
```

AST · строки 755–772

```
757 Объявляет — int64 CurrTotal = ArrayShape.Total();
758 Объявляет — int64 OtherTotal = OtherShape.Total();
760 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
762   Объявляет — int64 NewNum = OtherShape[Idx];
763   Вызывает checkf(NewNum == OtherShape[Idx], TEXT("Invalid number of elements to add to this array type: %lld"), (long long)NewNum)
765   Записывает в ArrayShape[Idx] значение NewNum
768 Объявляет — int64 NewTotal = ArrayShape.Total();
770 Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
771 Вызывает ConstructItems<ElementType>(GetData(), OtherData, OtherTotal)
```

<a id="sym-255607"></a>

## TMultiArray::GetAllocatorInstance

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 776 · function

```
const ElementAllocatorType & TMultiArray::GetAllocatorInstance() const
```

Границы Ctags · строки 776–776

```
776 Возвращает AllocatorInstance
```

<a id="sym-255608"></a>

## TMultiArray::GetAllocatorInstance

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 777 · function

```
ElementAllocatorType & TMultiArray::GetAllocatorInstance()
```

Границы Ctags · строки 777–777

```
777 Возвращает AllocatorInstance
```

<a id="sym-255609"></a>

## TMultiArray::operator TMultiArrayView<DimNum,ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 781 · function

```
TMultiArray::operator TMultiArrayView<DimNum,ElementType>()
```

Границы Ctags · строки 781–784

```
783 Возвращает TMultiArrayView<DimNum, ElementType>(GetData(), ArrayShape)
```

<a id="sym-255610"></a>

## TMultiArray::operator TMultiArrayView<DimNum,const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 786 · function

```
TMultiArray::operator TMultiArrayView<DimNum,const ElementType>() const
```

Границы Ctags · строки 786–789

```
788 Возвращает TMultiArrayView<DimNum, const ElementType>(GetData(), ArrayShape)
```

<a id="sym-255611"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 818 · function

```
TMultiArray::TMultiArray(std::initializer_list<InElementType> InitList)
```

AST · строки 818–824

```
823 Вызывает CopyToEmpty<InElementType>(InitList.begin(), { (int64)InitList.size() })
```

<a id="sym-255612"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 832 · function

```
TMultiArray & TMultiArray::operator =(std::initializer_list<InElementType> InitList)
```

Границы Ctags · строки 832–840

```
834 Вызывает DestructItems(GetData(), Num())
838 Вызывает CopyToEmpty<InElementType>(InitList.begin(), { (int64)InitList.size() })
839 Возвращает *this
```

<a id="sym-255613"></a>

## TMultiArray::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 847 · function

```
ElementType & TMultiArray::operator [](int64 Index)
```

Границы Ctags · строки 847–851

```
849 Вызывает RangeCheck(0, Index)
850 Возвращает GetData()[Index]
```

<a id="sym-255614"></a>

## TMultiArray::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 860 · function

```
const ElementType & TMultiArray::operator [](int64 Index) const
```

Границы Ctags · строки 860–864

```
862 Вызывает RangeCheck(0, Index)
863 Возвращает GetData()[Index]
```

<a id="sym-255615"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 871 · function

```
TMultiArrayView<1,ElementType> TMultiArray::Flatten()
```

AST · строки 871–874

```
873 Возвращает TMultiArrayView<1, ElementType>(GetData(), Num())
```

<a id="sym-255616"></a>

## TMultiArray::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 881 · function

```
TMultiArrayView<1,const ElementType> TMultiArray::Flatten() const
```

AST · строки 881–884

```
883 Возвращает TMultiArrayView<1, const ElementType>(GetData(), Num())
```

<a id="sym-255617"></a>

## TMultiArray::ArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 887 · function

```
TArrayView<ElementType> TMultiArray::ArrayView()
```

AST · строки 887–890

```
889 Возвращает TArrayView<ElementType>(GetData(), Num())
```

<a id="sym-255618"></a>

## TMultiArray::ArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 893 · function

```
TArrayView<const ElementType> TMultiArray::ArrayView() const
```

AST · строки 893–896

```
895 Возвращает TArrayView<const ElementType>(GetData(), Num())
```

<a id="sym-255619"></a>

## TMultiArray::operator TArrayView<ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 899 · function

```
TMultiArray::operator TArrayView<ElementType>()
```

Границы Ctags · строки 899–902

```
901 Возвращает TArrayView<ElementType>(GetData(), Num())
```

<a id="sym-255620"></a>

## TMultiArray::operator TArrayView<const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 905 · function

```
TMultiArray::operator TArrayView<const ElementType>() const
```

Границы Ctags · строки 905–908

```
907 Возвращает TArrayView<const ElementType>(GetData(), Num())
```

<a id="sym-255621"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 915 · prototype

```
TMultiArray::TMultiArray()
```

Явное объявление · строки 915–915

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-255622"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 923 · function

```
TMultiArray::TMultiArray(const ElementType * Ptr,TMultiArrayShape<DimNum> Shape)
```

AST · строки 923–928

```
925 Вызывает check(Ptr != nullptr || Shape.Total() == 0)
927 Вызывает CopyToEmpty(Ptr, Shape)
```

<a id="sym-255623"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 931 · function

```
TMultiArray::TMultiArray(const TMultiArrayView<DimNum,OtherElementType> & Other)
```

AST · строки 931–932

```
932 Инициализирует — : TMultiArray(Other.GetData(), Other.Shape())
932 Пустое тело функции.
```

<a id="sym-255624"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 944 · function

```
TMultiArray::TMultiArray(const TMultiArray<DimNum,OtherElementType,OtherAllocator> & Other)
```

AST · строки 944–947

```
946 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
```

<a id="sym-255625"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 954 · function

```
TMultiArray::TMultiArray(const TMultiArray & Other)
```

AST · строки 954–957

```
956 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
```

<a id="sym-255626"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 968 · function

```
TMultiArray & TMultiArray::operator =(const TMultiArray<DimNum,ElementType,OtherAllocatorType> & Other)
```

Границы Ctags · строки 968–973

```
970 Вызывает DestructItems(GetData(), Num())
971 Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
972 Возвращает *this
```

<a id="sym-255627"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 981 · function

```
TMultiArray & TMultiArray::operator =(const TMultiArray & Other)
```

Границы Ctags · строки 981–989

```
983 Если (this != &Other)
985   Вызывает DestructItems(GetData(), Num())
986   Вызывает CopyToEmpty(Other.GetData(), Other.Shape())
988 Возвращает *this
```

<a id="sym-255628"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 992 · prototype

```
TMultiArray & TMultiArray::operator =(const TMultiArrayView<DimNum,OtherElementType> & Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-255629"></a>

## TMultiArray::MoveOrCopy

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1005 · function

```
void TMultiArray::MoveOrCopy(ToArrayType & ToArray,FromArrayType & FromArray)
```

AST · строки 1005–1008

```
1007 Вызывает ToArray.CopyToEmpty(FromArray.GetData(), FromArray.Shape())
```

<a id="sym-255630"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1016 · function

```
TMultiArray::TMultiArray(TMultiArray && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 1016–1019

```
1018 Вызывает MoveOrCopy(*this, Other)
```

<a id="sym-255631"></a>

## TMultiArray::TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1031 · function

```
TMultiArray::TMultiArray(TMultiArray<DimNum,OtherElementType,OtherAllocator> && Other)
```

Передаёт управление MoveOrCopy с аргументами *this, Other. Сам вызов записан как отдельная инструкция.

AST · строки 1031–1034

```
1033 Вызывает MoveOrCopy(*this, Other)
```

<a id="sym-255632"></a>

## TMultiArray::operator =

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1041 · function

```
TMultiArray & TMultiArray::operator =(TMultiArray && Other)
```

Границы Ctags · строки 1041–1049

```
1043 Если (this != &Other)
1045   Вызывает DestructItems(GetData(), Num())
1046   Вызывает MoveOrCopy(*this, Other)
1048 Возвращает *this
```

<a id="sym-255633"></a>

## TMultiArray::~TMultiArray

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1052 · function

```
TMultiArray::~TMultiArray()
```

AST · строки 1052–1058

```
1054 Вызывает DestructItems(GetData(), Num())
```

<a id="sym-255634"></a>

## TMultiArray::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1065 · function

```
ElementType * TMultiArray::GetData()
```

AST · строки 1065–1068

```
1067 Возвращает (ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-255635"></a>

## TMultiArray::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1075 · function

```
const ElementType * TMultiArray::GetData() const
```

AST · строки 1075–1078

```
1077 Возвращает (const ElementType*)AllocatorInstance.GetAllocation()
```

<a id="sym-255636"></a>

## TMultiArray::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1084 · function

```
ElementType * TMultiArray::begin()
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1084

```
1084 Возвращает GetData()
```

<a id="sym-255637"></a>

## TMultiArray::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1085 · function

```
ElementType * TMultiArray::end()
```

AST · строки 1085–1085

```
1085 Возвращает GetData() + Num()
```

<a id="sym-255638"></a>

## TMultiArray::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1092 · function

```
const ElementType * TMultiArray::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1092–1092

```
1092 Возвращает GetData()
```

<a id="sym-255639"></a>

## TMultiArray::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1093 · function

```
const ElementType * TMultiArray::end() const
```

AST · строки 1093–1093

```
1093 Возвращает GetData() + Num()
```

<a id="sym-255640"></a>

## TMultiArray::GetTypeSize

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1100 · function

```
uint32 TMultiArray::GetTypeSize() const
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1100–1103

```
1102 Возвращает sizeof(ElementType)
```

<a id="sym-255641"></a>

## TMultiArray::CheckInvariants

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1109 · function

```
void TMultiArray::CheckInvariants() const
```

AST · строки 1109–1115

```
1111 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
1113   Вызывает checkSlow(ArrayShape[Idx] >= 0)
```

<a id="sym-255642"></a>

## TMultiArray::DimensionCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1122 · function

```
void TMultiArray::DimensionCheck(uint8 Dimension) const
```

AST · строки 1122–1125

```
1124 Вызывает checkf((Dimension < DimNum), TEXT("MultiArray dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
```

<a id="sym-255643"></a>

## TMultiArray::RangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1133 · function

```
void TMultiArray::RangeCheck(uint8 Dimension,int64 Index) const
```

AST · строки 1133–1139

```
1135 Вызывает DimensionCheck(Dimension)
1136 Вызывает CheckInvariants()
1138 Вызывает checkf((Index >= 0) & (Index < ArrayShape[Dimension]), TEXT("Array index out of bounds: %lld from a dimension of size %lld"), (long long)Index, (long long)ArrayShape[Dimension])
```

<a id="sym-255644"></a>

## TMultiArray::SliceRangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1149 · function

```
void TMultiArray::SliceRangeCheck(uint8 Dimension,int64 Index,int64 InNum) const
```

AST · строки 1149–1156

```
1151 Вызывает DimensionCheck(Dimension)
1153 Вызывает checkf(Index >= 0, TEXT("Invalid index (%lld)"), (long long)Index)
1154 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%lld)"), (long long)InNum)
1155 Вызывает checkf(Index + InNum <= ArrayShape[Dimension], TEXT("Range (index: %lld, count: %lld) lies outside the view of %lld elements"), (long long)Index, (long long)InNum, (long long)ArrayShape[Dimension])
```

<a id="sym-255645"></a>

## TMultiArray::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1164 · function

```
bool TMultiArray::IsEmpty() const
```

AST · строки 1164–1167

```
1166 Возвращает Num() == 0
```

<a id="sym-255646"></a>

## TMultiArray::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1176 · function

```
bool TMultiArray::IsEmpty(uint8 Dimension) const
```

AST · строки 1176–1181

```
1178 Вызывает DimensionCheck(Dimension)
1180 Возвращает ArrayShape[Dimension] == 0
```

<a id="sym-255647"></a>

## TMultiArray::Rank

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1188 · function

```
uint8 TMultiArray::Rank() const
```

AST · строки 1188–1191

```
1190 Возвращает DimNum
```

<a id="sym-255648"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1198 · function

```
int64 TMultiArray::Num() const
```

Возвращает результат ArrayShape.Total без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1198–1201

```
1200 Возвращает ArrayShape.Total()
```

<a id="sym-255649"></a>

## TMultiArray::NumBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1208 · function

```
int64 TMultiArray::NumBytes() const
```

AST · строки 1208–1211

```
1210 Возвращает ArrayShape.Total() * sizeof(ElementType)
```

<a id="sym-255650"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1219 · function

```
int64 TMultiArray::Num() const
```

AST · строки 1219–1223

```
1221 Операция — static_assert(InDimIdx < DimNum);
1222 Возвращает ArrayShape[InDimIdx]
```

<a id="sym-255651"></a>

## TMultiArray::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1231 · function

```
int64 TMultiArray::Num(uint8 Dimension) const
```

AST · строки 1231–1236

```
1233 Вызывает DimensionCheck(Dimension)
1235 Возвращает ArrayShape[Dimension]
```

<a id="sym-255652"></a>

## TMultiArray::Shape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1243 · function

```
TMultiArrayShape<DimNum> TMultiArray::Shape() const
```

AST · строки 1243–1246

```
1245 Возвращает ArrayShape
```

<a id="sym-255653"></a>

## TMultiArray::Stride

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1254 · function

```
int64 TMultiArray::Stride(uint8 Dimension) const
```

AST · строки 1254–1264

```
1256 Вызывает DimensionCheck(Dimension)
1258 Объявляет — int64 Total = 1;
1259 Цикл — for (uint8 Idx = Dimension + 1; Idx < DimNum; Idx++) //-V621
1261   Обновляет Total операцией *= с ArrayShape[Idx]
1263 Возвращает Total
```

<a id="sym-255654"></a>

## TMultiArray::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1273 · function

```
TMultiArrayView<DimNum,ElementType> TMultiArray::Slice(int64 Index,int64 InNum)
```

AST · строки 1273–1279

```
1275 Вызывает SliceRangeCheck(0, Index, InNum)
1276 Объявляет — TMultiArrayShape NewShape = ArrayShape;
1277 Записывает в NewShape[0] значение InNum
1278 Возвращает TMultiArrayView<DimNum, ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255655"></a>

## TMultiArray::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1288 · function

```
TMultiArrayView<DimNum,const ElementType> TMultiArray::Slice(int64 Index,int64 InNum) const
```

AST · строки 1288–1294

```
1290 Вызывает SliceRangeCheck(0, Index, InNum)
1291 Объявляет — TMultiArrayShape NewShape = ArrayShape;
1292 Записывает в NewShape[0] значение InNum
1293 Возвращает TMultiArrayView<DimNum, const ElementType>(GetData() + Index * Stride(0), NewShape)
```

<a id="sym-255656"></a>

## TMultiArray::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1302 · function

```
bool TMultiArray::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 1302–1312

```
1304 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + Num(); Data != DataEnd; ++Data)
1306   Если (*Data == Item)
1308     Возвращает true
1311 Возвращает false
```

<a id="sym-255657"></a>

## TMultiArray::Empty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1319 · function

```
void TMultiArray::Empty()
```

AST · строки 1319–1325

```
1321 Объявляет — int64 CurrTotal = Num();
1322 Вызывает DestructItems(GetData(), CurrTotal)
1323 Записывает в ArrayShape значение TMultiArrayShape<DimNum>()
1324 Вызывает AllocatorResizeAllocation(CurrTotal, 0)
```

<a id="sym-255658"></a>

## TMultiArray::SetNum

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1332 · function

```
void TMultiArray::SetNum(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 1332–1349

```
1334 Объявляет — int64 CurrTotal = ArrayShape.Total();
1335 Объявляет — int64 NewTotal = NewShape.Total();
1337 Если (NewTotal > CurrTotal)
1339   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1340   Вызывает ConstructItems<ElementType>(GetData() + CurrTotal, GetData(), NewTotal - CurrTotal)
1342 Иначе
1342   Если (NewTotal < CurrTotal)
1344     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
1345     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1348 Записывает в ArrayShape значение NewShape
```

<a id="sym-255659"></a>

## TMultiArray::SetNumZeroed

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1356 · function

```
void TMultiArray::SetNumZeroed(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 1356–1373

```
1358 Объявляет — int64 CurrTotal = ArrayShape.Total();
1359 Объявляет — int64 NewTotal = NewShape.Total();
1361 Если (NewTotal > CurrTotal)
1363   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1364   Вызывает FMemory::Memzero((void*)(GetData() + CurrTotal), (NewTotal - CurrTotal) * sizeof(ElementType))
1366 Иначе
1366   Если (NewTotal < CurrTotal)
1368     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
1369     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1372 Записывает в ArrayShape значение NewShape
```

<a id="sym-255660"></a>

## TMultiArray::SetNumUninitialized

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1380 · function

```
void TMultiArray::SetNumUninitialized(TMultiArrayShape<DimNum> NewShape)
```

AST · строки 1380–1396

```
1382 Объявляет — int64 CurrTotal = ArrayShape.Total();
1383 Объявляет — int64 NewTotal = NewShape.Total();
1385 Если (NewTotal > CurrTotal)
1387   Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1389 Иначе
1389   Если (NewTotal < CurrTotal)
1391     Вызывает DestructItems<ElementType>(GetData() + NewTotal, CurrTotal - NewTotal)
1392     Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1395 Записывает в ArrayShape значение NewShape
```

<a id="sym-255661"></a>

## TMultiArray::AllocatorResizeAllocation

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1399 · function

```
void TMultiArray::AllocatorResizeAllocation(int64 CurrentNum,int64 NewNum)
```

AST · строки 1399–1409

```
1401 Если (TAllocatorTraits<AllocatorType>::SupportsElementAlignment)
1403   Вызывает AllocatorInstance.ResizeAllocation(CurrentNum, NewNum, sizeof(ElementType), alignof(ElementType))
1405 Иначе
1407   Вызывает AllocatorInstance.ResizeAllocation(CurrentNum, NewNum, sizeof(ElementType))
```

<a id="sym-255662"></a>

## TMultiArray::CopyToEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1419 · function

```
void TMultiArray::CopyToEmpty(const OtherElementType * OtherData,TMultiArrayShape<DimNum> OtherShape)
```

AST · строки 1419–1437

```
1421 Объявляет — int64 CurrTotal = ArrayShape.Total();
1422 Объявляет — int64 OtherTotal = OtherShape.Total();
1424 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
1426   Объявляет — int64 NewNum = OtherShape[Idx];
1428   Вызывает checkf(NewNum == OtherShape[Idx], TEXT("Invalid number of elements to add to this array type: %lld"), (long long)NewNum)
1430   Записывает в ArrayShape[Idx] значение NewNum
1433 Объявляет — int64 NewTotal = ArrayShape.Total();
1435 Вызывает AllocatorResizeAllocation(CurrTotal, NewTotal)
1436 Вызывает ConstructItems<ElementType>(GetData(), OtherData, OtherTotal)
```

<a id="sym-255663"></a>

## TMultiArray::GetAllocatorInstance

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1441 · function

```
const ElementAllocatorType & TMultiArray::GetAllocatorInstance() const
```

Границы Ctags · строки 1441–1441

```
1441 Возвращает AllocatorInstance
```

<a id="sym-255664"></a>

## TMultiArray::GetAllocatorInstance

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1442 · function

```
ElementAllocatorType & TMultiArray::GetAllocatorInstance()
```

Границы Ctags · строки 1442–1442

```
1442 Возвращает AllocatorInstance
```

<a id="sym-255665"></a>

## TMultiArray::operator TMultiArrayView<DimNum,ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1446 · function

```
TMultiArray::operator TMultiArrayView<DimNum,ElementType>()
```

Границы Ctags · строки 1446–1449

```
1448 Возвращает TMultiArrayView<DimNum, ElementType>(GetData(), ArrayShape)
```

<a id="sym-255666"></a>

## TMultiArray::operator TMultiArrayView<DimNum,const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArray.h, строка 1451 · function

```
TMultiArray::operator TMultiArrayView<DimNum,const ElementType>() const
```

Границы Ctags · строки 1451–1454

```
1453 Возвращает TMultiArrayView<DimNum, const ElementType>(GetData(), ArrayShape)
```

<a id="sym-255667"></a>

## UE::MultiArrayView::Private::GetDataHelper

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 32 · function

```
decltype(auto) UE::MultiArrayView::Private::GetDataHelper(T && Arg)
```

AST · строки 32–35

```
34 Возвращает GetData(Forward<T>(Arg))
```

<a id="sym-255668"></a>

## UE::MultiArrayView::Private::GetReinterpretedDataHelper

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 41 · function

```
decltype(auto) UE::MultiArrayView::Private::GetReinterpretedDataHelper(T && Arg)
```

AST · строки 41–50

```
43 Объявляет — auto NaturalPtr = GetData(Forward<T>(Arg));
44 Операция — using NaturalElementType = std::remove_pointer_t<decltype(NaturalPtr)>;
46 Объявляет — auto EndPtr = NaturalPtr + GetNum(Arg);
47 Вызывает TContainerElementTypeCompatibility<NaturalElementType>::ReinterpretRange(NaturalPtr, EndPtr)
49 Возвращает reinterpret_cast<typename TContainerElementTypeCompatibility<NaturalElementType>::ReinterpretType*>(NaturalPtr)
```

<a id="sym-255669"></a>

## UE::MultiArrayView::Private::TIsCompatibleRangeType::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 63 · function

```
decltype(auto) UE::MultiArrayView::Private::TIsCompatibleRangeType::GetData(T && Arg)
```

AST · строки 63–66

```
65 Возвращает UE::MultiArrayView::Private::GetDataHelper(Forward<T>(Arg))
```

<a id="sym-255670"></a>

## UE::MultiArrayView::Private::TIsReinterpretableRangeType::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 87 · function

```
decltype(auto) UE::MultiArrayView::Private::TIsReinterpretableRangeType::GetData(T && Arg)
```

AST · строки 87–90

```
89 Возвращает UE::MultiArrayView::Private::GetReinterpretedDataHelper(Forward<T>(Arg))
```

<a id="sym-255671"></a>

## TMultiArrayShape::TMultiArrayShape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 104 · prototype

```
TMultiArrayShape::TMultiArrayShape()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-255672"></a>

## TMultiArrayShape::TMultiArrayShape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 106 · function

```
TMultiArrayShape::TMultiArrayShape(std::initializer_list<int64> InNums)
```

AST · строки 106–116

```
108 Вызывает checkf(InNums.size() == DimNum, TEXT("Wrong number of elements in constructor"))
110 Объявляет — uint8 Idx = 0;
111 Перебор — for (int64 InNum : InNums)
113   Записывает в Nums[Idx] значение InNum
114   Операция — Idx++
```

<a id="sym-255673"></a>

## TMultiArrayShape::TMultiArrayShape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 118 · function

```
TMultiArrayShape::TMultiArrayShape(const int64 * InNums)
```

AST · строки 118–124

```
120 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
122   Записывает в Nums[Idx] значение InNums[Idx]
```

<a id="sym-255674"></a>

## TMultiArrayShape::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 126 · function

```
int64 & TMultiArrayShape::operator [](uint8 Dimension)
```

Возвращает результат индексирования Nums значением Dimension. Проверка допустимости индекса внутри оператора [] зависит от типа Nums.

Границы Ctags · строки 126–129

```
128 Возвращает Nums[Dimension]
```

<a id="sym-255675"></a>

## TMultiArrayShape::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 131 · function

```
const int64 & TMultiArrayShape::operator [](uint8 Dimension) const
```

Возвращает результат индексирования Nums значением Dimension. Проверка допустимости индекса внутри оператора [] зависит от типа Nums.

Границы Ctags · строки 131–134

```
133 Возвращает Nums[Dimension]
```

<a id="sym-255676"></a>

## TMultiArrayShape::Total

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 136 · function

```
int64 TMultiArrayShape::Total() const
```

AST · строки 136–151

```
138 Если (DimNum == 1)
140   Возвращает Nums[0]
142 Иначе
144   Объявляет — int64 Total = Nums[0];
145   Цикл — for (uint8 Idx = 1; Idx < DimNum; Idx++)
147     Обновляет Total операцией *= с Nums[Idx]
149   Возвращает Total
```

<a id="sym-255677"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 178 · function

```
TMultiArrayView::TMultiArrayView()
```

AST · строки 178–178

```
178 Инициализирует — : DataPtr(nullptr)
178 Пустое тело функции.
```

<a id="sym-255678"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 186 · function

```
TMultiArrayView::TMultiArrayView(ElementType * InData,TMultiArrayShape<DimNum> InShape)
```

AST · строки 186–191

```
187 Инициализирует — : DataPtr(InData) , ArrayShape(InShape)
190 Вызывает CheckInvariants()
```

<a id="sym-255679"></a>

## TMultiArrayView::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 198 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArrayView::operator [](int64 Index) const
```

AST · строки 198–209

```
200 Вызывает RangeCheck(0, Index)
202 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
203 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
205   Записывает в NewShape[Idx] значение ArrayShape[Idx + 1]
208 Возвращает TMultiArrayView<DimNum - 1, ElementType>(DataPtr + Index * Stride(0), NewShape)
```

<a id="sym-255680"></a>

## TMultiArrayView::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 216 · function

```
TMultiArrayView<1,ElementType> TMultiArrayView::Flatten() const
```

AST · строки 216–219

```
218 Возвращает TMultiArrayView<1, ElementType>(DataPtr, Num())
```

<a id="sym-255681"></a>

## TMultiArrayView::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 227 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArrayView::Flatten(uint8 Dimension) const
```

AST · строки 227–248

```
229 Вызывает checkf((Dimension < DimNum - 1), TEXT("MultiArray flatten dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
231 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
232 Объявляет — uint8 SrcIdx = 0;
233 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
235   Если (Idx == Dimension)
237     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx+1]
238     Обновляет SrcIdx операцией += с 2
240   Иначе
242     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
243     Обновляет SrcIdx операцией += с 1
247 Возвращает TMultiArrayView<DimNum - 1, ElementType>(DataPtr, NewShape)
```

<a id="sym-255682"></a>

## TMultiArrayView::Flatten

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 257 · function

```
TMultiArrayView<DimNum-1,ElementType> TMultiArrayView::Flatten() const
```

AST · строки 257–278

```
259 Операция — static_assert(Dimension < DimNum - 1, "MultiArray flatten dimension out of bounds");
261 Объявляет — TMultiArrayShape<DimNum - 1> NewShape;
262 Объявляет — uint8 SrcIdx = 0;
263 Цикл — for (uint8 Idx = 0; Idx < DimNum - 1; Idx++)
265   Если (Idx == Dimension)
267     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx] * ArrayShape[SrcIdx + 1]
268     Обновляет SrcIdx операцией += с 2
270   Иначе
272     Записывает в NewShape[Idx] значение ArrayShape[SrcIdx]
273     Обновляет SrcIdx операцией += с 1
277 Возвращает TMultiArrayView<DimNum - 1, ElementType>(DataPtr, NewShape)
```

<a id="sym-255683"></a>

## TMultiArrayView::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 287 · function

```
ElementType * TMultiArrayView::GetData() const
```

AST · строки 287–290

```
289 Возвращает DataPtr
```

<a id="sym-255684"></a>

## TMultiArrayView::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 297 · function

```
ElementType * TMultiArrayView::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает GetData()
```

<a id="sym-255685"></a>

## TMultiArrayView::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 298 · function

```
ElementType * TMultiArrayView::end() const
```

AST · строки 298–298

```
298 Возвращает GetData() + Num()
```

<a id="sym-255686"></a>

## TMultiArrayView::GetTypeSize

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 305 · function

```
size_t TMultiArrayView::GetTypeSize()
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 305–308

```
307 Возвращает sizeof(ElementType)
```

<a id="sym-255687"></a>

## TMultiArrayView::GetTypeAlignment

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 313 · function

```
size_t TMultiArrayView::GetTypeAlignment()
```

Возвращает результат alignof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает alignof(ElementType)
```

<a id="sym-255688"></a>

## TMultiArrayView::CheckInvariants

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 321 · function

```
void TMultiArrayView::CheckInvariants() const
```

AST · строки 321–327

```
323 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
325   Вызывает checkSlow(ArrayShape[Idx] >= 0)
```

<a id="sym-255689"></a>

## TMultiArrayView::DimensionCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 334 · function

```
void TMultiArrayView::DimensionCheck(uint8 Dimension) const
```

AST · строки 334–337

```
336 Вызывает checkf((Dimension < DimNum), TEXT("MultiArray dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
```

<a id="sym-255690"></a>

## TMultiArrayView::RangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 345 · function

```
void TMultiArrayView::RangeCheck(uint8 Dimension,int64 Index) const
```

AST · строки 345–351

```
347 Вызывает DimensionCheck(Dimension)
348 Вызывает CheckInvariants()
350 Вызывает checkf((Index >= 0) & (Index < ArrayShape[Dimension]), TEXT("MultiArray index out of bounds: %lld from a dimension of size %lld"), (long long)Index, (long long)ArrayShape[Dimension])
```

<a id="sym-255691"></a>

## TMultiArrayView::SliceRangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 361 · function

```
void TMultiArrayView::SliceRangeCheck(uint8 Dimension,int64 Index,int64 InNum) const
```

AST · строки 361–368

```
363 Вызывает DimensionCheck(Dimension)
365 Вызывает checkf(Index >= 0, TEXT("Invalid index (%lld)"), (long long)Index)
366 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%lld)"), (long long)InNum)
367 Вызывает checkf(Index + InNum <= ArrayShape[Dimension], TEXT("Range (index: %lld, count: %lld) lies outside the view of %lld elements"), (long long)Index, (long long)InNum, (long long)ArrayShape[Dimension])
```

<a id="sym-255692"></a>

## TMultiArrayView::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 376 · function

```
bool TMultiArrayView::IsEmpty() const
```

AST · строки 376–379

```
378 Возвращает Num() == 0
```

<a id="sym-255693"></a>

## TMultiArrayView::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 388 · function

```
bool TMultiArrayView::IsEmpty(uint8 Dimension) const
```

AST · строки 388–393

```
390 Вызывает DimensionCheck(Dimension)
392 Возвращает ArrayShape[Dimension] == 0
```

<a id="sym-255694"></a>

## TMultiArrayView::Rank

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 400 · function

```
uint8 TMultiArrayView::Rank() const
```

AST · строки 400–403

```
402 Возвращает DimNum
```

<a id="sym-255695"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 410 · function

```
int64 TMultiArrayView::Num() const
```

Возвращает результат ArrayShape.Total без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает ArrayShape.Total()
```

<a id="sym-255696"></a>

## TMultiArrayView::NumBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 420 · function

```
int64 TMultiArrayView::NumBytes() const
```

AST · строки 420–423

```
422 Возвращает ArrayShape.Total() * sizeof(ElementType)
```

<a id="sym-255697"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 431 · function

```
int64 TMultiArrayView::Num() const
```

AST · строки 431–435

```
433 Операция — static_assert(InDimIdx < DimNum);
434 Возвращает ArrayShape[InDimIdx]
```

<a id="sym-255698"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 443 · function

```
int64 TMultiArrayView::Num(uint8 Dimension) const
```

AST · строки 443–448

```
445 Вызывает DimensionCheck(Dimension)
447 Возвращает ArrayShape[Dimension]
```

<a id="sym-255699"></a>

## TMultiArrayView::Shape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 455 · function

```
TMultiArrayShape<DimNum> TMultiArrayView::Shape() const
```

AST · строки 455–458

```
457 Возвращает ArrayShape
```

<a id="sym-255700"></a>

## TMultiArrayView::Stride

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 466 · function

```
int64 TMultiArrayView::Stride(uint8 Dimension) const
```

AST · строки 466–476

```
468 Вызывает DimensionCheck(Dimension)
470 Объявляет — int64 Total = 1;
471 Цикл — for (uint8 Idx = Dimension + 1; Idx < DimNum; Idx++)
473   Обновляет Total операцией *= с ArrayShape[Idx]
475 Возвращает Total
```

<a id="sym-255701"></a>

## TMultiArrayView::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 485 · function

```
TMultiArrayView TMultiArrayView::Slice(int64 Index,int64 InNum) const
```

AST · строки 485–491

```
487 Вызывает SliceRangeCheck(0, Index, InNum)
488 Объявляет — TMultiArrayShape NewShape = ArrayShape;
489 Записывает в NewShape[0] значение InNum
490 Возвращает TMultiArrayView(DataPtr + Index * Stride(0), NewShape)
```

<a id="sym-255702"></a>

## TMultiArrayView::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 499 · function

```
bool TMultiArrayView::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 499–509

```
501 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + Num(); Data != DataEnd; ++Data)
503   Если (*Data == Item)
505     Возвращает true
508 Возвращает false
```

<a id="sym-255703"></a>

## TMultiArrayView::operator TMultiArrayView<DimNum,const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 512 · function

```
TMultiArrayView::operator TMultiArrayView<DimNum,const ElementType>() const
```

Границы Ctags · строки 512–515

```
514 Возвращает TMultiArrayView<DimNum, const ElementType>(DataPtr, ArrayShape)
```

<a id="sym-255704"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 537 · function

```
TMultiArrayView::TMultiArrayView()
```

AST · строки 537–537

```
537 Инициализирует — : DataPtr(nullptr)
537 Пустое тело функции.
```

<a id="sym-255705"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 565 · function

```
TMultiArrayView::TMultiArrayView(OtherRangeType && Other)
```

AST · строки 565–575

```
566 Инициализирует — : DataPtr(std::conditional_t< TIsCompatibleRangeType<OtherRangeType>::Value, TIsCompatibleRangeType<OtherRangeType>, TIsReinterpretableRangeType<OtherRangeType> >::GetData(Forward<OtherRangeType>(Other)))
572 Объявляет — const auto InCount = GetNum(Forward<OtherRangeType>(Other));
573 Вызывает check((InCount >= 0) && ((sizeof(InCount) < sizeof(int64)) || (InCount <= static_cast<decltype(InCount)>(TNumericLimits<int64>::Max()))))
574 Записывает в ArrayShape[0] значение (int64)InCount
```

<a id="sym-255706"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 583 · function

```
TMultiArrayView::TMultiArrayView(ElementType * InData,TMultiArrayShape<DimNum> InShape)
```

AST · строки 583–588

```
584 Инициализирует — : DataPtr(InData) , ArrayShape(InShape)
587 Вызывает CheckInvariants()
```

<a id="sym-255707"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 600 · function

```
TMultiArrayView::TMultiArrayView(OtherElementType * InData,int64 InNum)
```

AST · строки 600–605

```
601 Инициализирует — : DataPtr(InData)
603 Записывает в ArrayShape[0] значение InNum
604 Вызывает CheckInvariants()
```

<a id="sym-255708"></a>

## TMultiArrayView::TMultiArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 612 · function

```
TMultiArrayView::TMultiArrayView(std::initializer_list<ElementType> List)
```

AST · строки 612–617

```
613 Инициализирует — : DataPtr(UE::MultiArrayView::Private::GetDataHelper(List))
615 Записывает в ArrayShape[0] значение GetNum(List)
616 Вызывает CheckInvariants()
```

<a id="sym-255709"></a>

## TMultiArrayView::operator []

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 626 · function

```
ElementType & TMultiArrayView::operator [](int64 Index) const
```

Границы Ctags · строки 626–630

```
628 Вызывает RangeCheck(0, Index)
629 Возвращает DataPtr[Index]
```

<a id="sym-255710"></a>

## TMultiArrayView::ArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 633 · function

```
TArrayView<ElementType> TMultiArrayView::ArrayView()
```

AST · строки 633–636

```
635 Возвращает TArrayView<ElementType>(GetData(), Num())
```

<a id="sym-255711"></a>

## TMultiArrayView::ArrayView

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 639 · function

```
TArrayView<const ElementType> TMultiArrayView::ArrayView() const
```

AST · строки 639–642

```
641 Возвращает TArrayView<const ElementType>(GetData(), Num())
```

<a id="sym-255712"></a>

## TMultiArrayView::operator TArrayView<ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 645 · function

```
TMultiArrayView::operator TArrayView<ElementType>()
```

Границы Ctags · строки 645–648

```
647 Возвращает TArrayView<ElementType>(DataPtr, ArrayShape[0])
```

<a id="sym-255713"></a>

## TMultiArrayView::operator TArrayView<const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 651 · function

```
TMultiArrayView::operator TArrayView<const ElementType>() const
```

Границы Ctags · строки 651–654

```
653 Возвращает TArrayView<const ElementType>(DataPtr, ArrayShape[0])
```

<a id="sym-255714"></a>

## TMultiArrayView::GetData

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 663 · function

```
ElementType * TMultiArrayView::GetData() const
```

AST · строки 663–666

```
665 Возвращает DataPtr
```

<a id="sym-255715"></a>

## TMultiArrayView::begin

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 672 · function

```
ElementType * TMultiArrayView::begin() const
```

Возвращает результат GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 672–672

```
672 Возвращает GetData()
```

<a id="sym-255716"></a>

## TMultiArrayView::end

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 673 · function

```
ElementType * TMultiArrayView::end() const
```

AST · строки 673–673

```
673 Возвращает GetData() + Num()
```

<a id="sym-255717"></a>

## TMultiArrayView::GetTypeSize

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 680 · function

```
size_t TMultiArrayView::GetTypeSize()
```

Возвращает результат sizeof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает sizeof(ElementType)
```

<a id="sym-255718"></a>

## TMultiArrayView::GetTypeAlignment

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 688 · function

```
size_t TMultiArrayView::GetTypeAlignment()
```

Возвращает результат alignof с аргументами ElementType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 688–691

```
690 Возвращает alignof(ElementType)
```

<a id="sym-255719"></a>

## TMultiArrayView::CheckInvariants

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 696 · function

```
void TMultiArrayView::CheckInvariants() const
```

AST · строки 696–702

```
698 Цикл — for (uint8 Idx = 0; Idx < DimNum; Idx++)
700   Вызывает checkSlow(ArrayShape[Idx] >= 0)
```

<a id="sym-255720"></a>

## TMultiArrayView::DimensionCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 709 · function

```
void TMultiArrayView::DimensionCheck(uint8 Dimension) const
```

AST · строки 709–712

```
711 Вызывает checkf((Dimension < DimNum), TEXT("MultiArray dimension out of bounds: %lld from a rank of %lld"), (long long)Dimension, (long long)DimNum)
```

<a id="sym-255721"></a>

## TMultiArrayView::RangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 720 · function

```
void TMultiArrayView::RangeCheck(uint8 Dimension,int64 Index) const
```

AST · строки 720–726

```
722 Вызывает DimensionCheck(Dimension)
723 Вызывает CheckInvariants()
725 Вызывает checkf((Index >= 0) & (Index < ArrayShape[Dimension]), TEXT("MultiArray index out of bounds: %lld from a dimension of size %lld"), (long long)Index, (long long)ArrayShape[Dimension])
```

<a id="sym-255722"></a>

## TMultiArrayView::SliceRangeCheck

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 736 · function

```
void TMultiArrayView::SliceRangeCheck(uint8 Dimension,int64 Index,int64 InNum) const
```

AST · строки 736–743

```
738 Вызывает DimensionCheck(Dimension)
740 Вызывает checkf(Index >= 0, TEXT("Invalid index (%lld)"), (long long)Index)
741 Вызывает checkf(InNum >= 0, TEXT("Invalid count (%lld)"), (long long)InNum)
742 Вызывает checkf(Index + InNum <= ArrayShape[Dimension], TEXT("Range (index: %lld, count: %lld) lies outside the view of %lld elements"), (long long)Index, (long long)InNum, (long long)ArrayShape[Dimension])
```

<a id="sym-255723"></a>

## TMultiArrayView::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 751 · function

```
bool TMultiArrayView::IsEmpty() const
```

AST · строки 751–754

```
753 Возвращает Num() == 0
```

<a id="sym-255724"></a>

## TMultiArrayView::IsEmpty

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 763 · function

```
bool TMultiArrayView::IsEmpty(uint8 Dimension) const
```

AST · строки 763–768

```
765 Вызывает DimensionCheck(Dimension)
767 Возвращает ArrayShape[Dimension] == 0
```

<a id="sym-255725"></a>

## TMultiArrayView::Rank

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 775 · function

```
uint8 TMultiArrayView::Rank() const
```

AST · строки 775–778

```
777 Возвращает DimNum
```

<a id="sym-255726"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 785 · function

```
int64 TMultiArrayView::Num() const
```

Возвращает результат ArrayShape.Total без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 785–788

```
787 Возвращает ArrayShape.Total()
```

<a id="sym-255727"></a>

## TMultiArrayView::NumBytes

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 795 · function

```
int64 TMultiArrayView::NumBytes() const
```

AST · строки 795–798

```
797 Возвращает ArrayShape.Total() * sizeof(ElementType)
```

<a id="sym-255728"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 806 · function

```
int64 TMultiArrayView::Num() const
```

AST · строки 806–810

```
808 Операция — static_assert(InDimIdx < DimNum);
809 Возвращает ArrayShape[InDimIdx]
```

<a id="sym-255729"></a>

## TMultiArrayView::Num

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 818 · function

```
int64 TMultiArrayView::Num(uint8 Dimension) const
```

AST · строки 818–823

```
820 Вызывает DimensionCheck(Dimension)
822 Возвращает ArrayShape[Dimension]
```

<a id="sym-255730"></a>

## TMultiArrayView::Shape

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 830 · function

```
TMultiArrayShape<DimNum> TMultiArrayView::Shape() const
```

AST · строки 830–833

```
832 Возвращает ArrayShape
```

<a id="sym-255731"></a>

## TMultiArrayView::Stride

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 841 · function

```
int64 TMultiArrayView::Stride(uint8 Dimension) const
```

AST · строки 841–851

```
843 Вызывает DimensionCheck(Dimension)
845 Объявляет — int64 Total = 1;
846 Цикл — for (uint8 Idx = Dimension + 1; Idx < DimNum; Idx++) //-V621
848   Обновляет Total операцией *= с ArrayShape[Idx]
850 Возвращает Total
```

<a id="sym-255732"></a>

## TMultiArrayView::Slice

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 860 · function

```
TMultiArrayView TMultiArrayView::Slice(int64 Index,int64 InNum) const
```

AST · строки 860–866

```
862 Вызывает SliceRangeCheck(0, Index, InNum)
863 Объявляет — TMultiArrayShape NewShape = ArrayShape;
864 Записывает в NewShape[0] значение InNum
865 Возвращает TMultiArrayView(DataPtr + Index * Stride(0), NewShape)
```

<a id="sym-255733"></a>

## TMultiArrayView::Contains

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 874 · function

```
bool TMultiArrayView::Contains(const ComparisonType & Item) const
```

AST с фрагментами · строки 874–884

```
876 Цикл — for (const ElementType* RESTRICT Data = GetData(), *RESTRICT DataEnd = Data + Num(); Data != DataEnd; ++Data)
878   Если (*Data == Item)
880     Возвращает true
883 Возвращает false
```

<a id="sym-255734"></a>

## TMultiArrayView::operator TMultiArrayView<DimNum,const ElementType>

Plugins/Experimental/LearningCore/Source/Learning/Public/MultiArrayView.h, строка 887 · function

```
TMultiArrayView::operator TMultiArrayView<DimNum,const ElementType>() const
```

Границы Ctags · строки 887–890

```
889 Возвращает TMultiArrayView<DimNum, const ElementType>(DataPtr, ArrayShape)
```

<a id="sym-255735"></a>

## UE::Learning::FEpisodeBuffer::Resize

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 15 · function

```
void UE::Learning::FEpisodeBuffer::Resize(const int32 InMaxInstanceNum,const int32 InMaxStepNum)
```

AST · строки 15–60

```
17 Записывает в MaxInstanceNum значение InMaxInstanceNum
18 Записывает в MaxStepNum значение InMaxStepNum
21 Цикл — for (int32 NameIndex = 0; NameIndex < ObservationNames.Num(); NameIndex++)
23   Объявляет — int32 ObservationSize = ObservationSizes[NameIndex];
24   Вызывает ObservationArrays[NameIndex].SetNumUninitialized({ InMaxInstanceNum, InMaxStepNum, ObservationSize })
28 Цикл — for (int32 NameIndex = 0; NameIndex < ActionNames.Num(); NameIndex++)
30   Объявляет — int32 ActionSize = ActionSizes[NameIndex];
31   Вызывает ActionArrays[NameIndex].SetNumUninitialized({ InMaxInstanceNum, InMaxStepNum, ActionSize })
35 Цикл — for (int32 NameIndex = 0; NameIndex < ActionModifierNames.Num(); NameIndex++)
37   Объявляет — int32 ActionModifierSize = ActionModifierSizes[NameIndex];
38   Вызывает ActionModifierArrays[NameIndex].SetNumUninitialized({ InMaxInstanceNum, InMaxStepNum, ActionModifierSize })
42 Цикл — for (int32 NameIndex = 0; NameIndex < MemoryStateNames.Num(); NameIndex++)
44   Объявляет — int32 MemoryStateSize = MemoryStateSizes[NameIndex];
45   Вызывает MemoryStateArrays[NameIndex].SetNumUninitialized({ InMaxInstanceNum, InMaxStepNum, MemoryStateSize })
49 Цикл — for (int32 NameIndex = 0; NameIndex < RewardNames.Num(); NameIndex++)
51   Объявляет — int32 RewardSize = RewardSizes[NameIndex];
52   Вызывает RewardArrays[NameIndex].SetNumUninitialized({ InMaxInstanceNum, InMaxStepNum, RewardSize })
56 Вызывает EpisodeStepNums.SetNumUninitialized({ InMaxInstanceNum })
57 Вызывает Array::Zero(EpisodeStepNums)
59 Записывает в bHasBeenSized значение true
```

<a id="sym-255736"></a>

## UE::Learning::FEpisodeBuffer::Reset

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 62 · function

```
void UE::Learning::FEpisodeBuffer::Reset(const FIndexSet Instances)
```

Передаёт управление Array::Zero с аргументами EpisodeStepNums, Instances. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает Array::Zero(EpisodeStepNums, Instances)
```

<a id="sym-255737"></a>

## UE::Learning::FEpisodeBuffer::AddObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 67 · function

```
int32 UE::Learning::FEpisodeBuffer::AddObservations(const FName & Name,const int32 SchemaId,const int32 Size)
```

AST · строки 67–83

```
69 Вызывает checkf(!ObservationNames.Contains(Name), TEXT("Observation name collision!"))
71 Объявляет — int32 ObservationId = ObservationNames.Num();
72 Вызывает ObservationNames.Add(Name)
73 Вызывает ObservationSchemaIds.Add(SchemaId)
74 Вызывает ObservationSizes.Add(Size)
75 Объявляет — TLearningArray<3, float>& NewObservation = ObservationArrays.AddDefaulted_GetRef();
77 Если (bHasBeenSized)
79   Вызывает NewObservation.SetNumUninitialized({ MaxInstanceNum, MaxStepNum, Size })
82 Возвращает ObservationId
```

<a id="sym-255738"></a>

## UE::Learning::FEpisodeBuffer::PushObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 85 · function

```
void UE::Learning::FEpisodeBuffer::PushObservations(const int32 ObservationId,const TLearningArrayView<2,const float> InObservations,const FIndexSet Instances)
```

AST · строки 85–95

```
87 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushObservations)
89 Вызывает checkf(ObservationId >= 0 && ObservationId < ObservationArrays.Num(), TEXT("Observation id invalid!"))
91 Перебор — for (const int32 InstanceIdx : Instances)
93   Вызывает Array::Copy(ObservationArrays[ObservationId][InstanceIdx][EpisodeStepNums[InstanceIdx]], InObservations[InstanceIdx])
```

<a id="sym-255739"></a>

## UE::Learning::FEpisodeBuffer::GetObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 97 · function

```
const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetObservations(const int32 ObservationId,const int32 InstanceIdx) const
```

AST · строки 97–102

```
99 Вызывает checkf(ObservationId >= 0 && ObservationId < ObservationArrays.Num(), TEXT("Observation id invalid!"))
101 Возвращает ObservationArrays[ObservationId][InstanceIdx].Slice(0, EpisodeStepNums[InstanceIdx])
```

<a id="sym-255740"></a>

## UE::Learning::FEpisodeBuffer::AddActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 104 · function

```
int32 UE::Learning::FEpisodeBuffer::AddActions(const FName & Name,const int32 SchemaId,const int32 Size)
```

AST · строки 104–120

```
106 Вызывает checkf(!ActionNames.Contains(Name), TEXT("Action name collision!"))
108 Объявляет — int32 ActionId = ActionNames.Num();
109 Вызывает ActionNames.Add(Name)
110 Вызывает ActionSchemaIds.Add(SchemaId)
111 Вызывает ActionSizes.Add(Size)
112 Объявляет — TLearningArray<3, float>& NewAction = ActionArrays.AddDefaulted_GetRef();
114 Если (bHasBeenSized)
116   Вызывает NewAction.SetNumUninitialized({ MaxInstanceNum, MaxStepNum, Size })
119 Возвращает ActionId
```

<a id="sym-255741"></a>

## UE::Learning::FEpisodeBuffer::PushActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 122 · function

```
void UE::Learning::FEpisodeBuffer::PushActions(const int32 ActionId,const TLearningArrayView<2,const float> InActions,const FIndexSet Instances)
```

AST · строки 122–132

```
124 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushActions)
126 Вызывает checkf(ActionId >= 0 && ActionId < ActionArrays.Num(), TEXT("Action id invalid!"))
128 Перебор — for (const int32 InstanceIdx : Instances)
130   Вызывает Array::Copy(ActionArrays[ActionId][InstanceIdx][EpisodeStepNums[InstanceIdx]], InActions[InstanceIdx])
```

<a id="sym-255742"></a>

## UE::Learning::FEpisodeBuffer::GetActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 134 · function

```
const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetActions(const int32 ActionId,const int32 InstanceIdx) const
```

AST · строки 134–139

```
136 Вызывает checkf(ActionId >= 0 && ActionId < ActionArrays.Num(), TEXT("Action id invalid!"))
138 Возвращает ActionArrays[ActionId][InstanceIdx].Slice(0, EpisodeStepNums[InstanceIdx])
```

<a id="sym-255743"></a>

## UE::Learning::FEpisodeBuffer::AddActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 141 · function

```
int32 UE::Learning::FEpisodeBuffer::AddActionModifiers(const FName & Name,const int32 SchemaId,const int32 Size)
```

AST · строки 141–157

```
143 Вызывает checkf(!ActionModifierNames.Contains(Name), TEXT("Action Modifier name collision!"))
145 Объявляет — int32 ActionModifierId = ActionModifierNames.Num();
146 Вызывает ActionModifierNames.Add(Name)
147 Вызывает ActionModifierSchemaIds.Add(SchemaId)
148 Вызывает ActionModifierSizes.Add(Size)
149 Объявляет — TLearningArray<3, float>& NewActionModifier = ActionModifierArrays.AddDefaulted_GetRef();
151 Если (bHasBeenSized)
153   Вызывает NewActionModifier.SetNumUninitialized({ MaxInstanceNum, MaxStepNum, Size })
156 Возвращает ActionModifierId
```

<a id="sym-255744"></a>

## UE::Learning::FEpisodeBuffer::PushActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 159 · function

```
void UE::Learning::FEpisodeBuffer::PushActionModifiers(const int32 ActionModifierId,const TLearningArrayView<2,const float> InActionModifiers,const FIndexSet Instances)
```

AST · строки 159–169

```
161 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushActionModifiers)
163 Вызывает checkf(ActionModifierId >= 0 && ActionModifierId < ActionModifierArrays.Num(), TEXT("Action Modifier id invalid!"))
165 Перебор — for (const int32 InstanceIdx : Instances)
167   Вызывает Array::Copy(ActionModifierArrays[ActionModifierId][InstanceIdx][EpisodeStepNums[InstanceIdx]], InActionModifiers[InstanceIdx])
```

<a id="sym-255745"></a>

## UE::Learning::FEpisodeBuffer::GetActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 171 · function

```
const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetActionModifiers(const int32 ActionModifierId,const int32 InstanceIdx) const
```

AST · строки 171–176

```
173 Вызывает checkf(ActionModifierId >= 0 && ActionModifierId < ActionModifierArrays.Num(), TEXT("Action Modifier id invalid!"))
175 Возвращает ActionModifierArrays[ActionModifierId][InstanceIdx].Slice(0, EpisodeStepNums[InstanceIdx])
```

<a id="sym-255746"></a>

## UE::Learning::FEpisodeBuffer::AddMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 178 · function

```
int32 UE::Learning::FEpisodeBuffer::AddMemoryStates(const FName & Name,const int32 Size)
```

AST · строки 178–193

```
180 Вызывает checkf(!MemoryStateNames.Contains(Name), TEXT("Memory State name collision!"))
182 Объявляет — int32 MemoryStateId = MemoryStateNames.Num();
183 Вызывает MemoryStateNames.Add(Name)
184 Вызывает MemoryStateSizes.Add(Size)
185 Объявляет — TLearningArray<3, float>& NewMemoryState = MemoryStateArrays.AddDefaulted_GetRef();
187 Если (bHasBeenSized)
189   Вызывает NewMemoryState.SetNumUninitialized({ MaxInstanceNum, MaxStepNum, Size })
192 Возвращает MemoryStateId
```

<a id="sym-255747"></a>

## UE::Learning::FEpisodeBuffer::PushMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 195 · function

```
void UE::Learning::FEpisodeBuffer::PushMemoryStates(const int32 MemoryStateId,const TLearningArrayView<2,const float> InMemoryStates,const FIndexSet Instances)
```

AST · строки 195–205

```
197 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushMemoryStates)
199 Вызывает checkf(MemoryStateId >= 0 && MemoryStateId < MemoryStateArrays.Num(), TEXT("Memory state id invalid!"))
201 Перебор — for (const int32 InstanceIdx : Instances)
203   Вызывает Array::Copy(MemoryStateArrays[MemoryStateId][InstanceIdx][EpisodeStepNums[InstanceIdx]], InMemoryStates[InstanceIdx])
```

<a id="sym-255748"></a>

## UE::Learning::FEpisodeBuffer::GetMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 207 · function

```
const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetMemoryStates(const int32 MemoryStateId,const int32 InstanceIdx) const
```

AST · строки 207–212

```
209 Вызывает checkf(MemoryStateId >= 0 && MemoryStateId < MemoryStateArrays.Num(), TEXT("Memory state id invalid!"))
211 Возвращает MemoryStateArrays[MemoryStateId][InstanceIdx].Slice(0, EpisodeStepNums[InstanceIdx])
```

<a id="sym-255749"></a>

## UE::Learning::FEpisodeBuffer::AddRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 214 · function

```
int32 UE::Learning::FEpisodeBuffer::AddRewards(const FName & Name,const int32 Size)
```

AST · строки 214–229

```
216 Вызывает checkf(!RewardNames.Contains(Name), TEXT("Reward name collision!"))
218 Объявляет — int32 RewardId = RewardNames.Num();
219 Вызывает RewardNames.Add(Name)
220 Вызывает RewardSizes.Add(Size)
221 Объявляет — TLearningArray<3, float>& NewReward = RewardArrays.AddDefaulted_GetRef();
223 Если (bHasBeenSized)
225   Вызывает NewReward.SetNumUninitialized({ MaxInstanceNum, MaxStepNum, Size })
228 Возвращает RewardId
```

<a id="sym-255750"></a>

## UE::Learning::FEpisodeBuffer::PushRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 231 · function

```
void UE::Learning::FEpisodeBuffer::PushRewards(const int32 RewardId,const TLearningArrayView<1,const float> InRewards,const FIndexSet Instances)
```

AST · строки 231–242

```
233 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushRewards)
235 Вызывает checkf(RewardId >= 0 && RewardId < RewardArrays.Num(), TEXT("Reward id invalid!"))
237 Объявляет — TLearningArrayView<2, const float> RewardsReshaped(InRewards.GetData(), { InRewards.Num(), 1 });
238 Перебор — for (const int32 InstanceIdx : Instances)
240   Вызывает Array::Copy(RewardArrays[RewardId][InstanceIdx][EpisodeStepNums[InstanceIdx]], RewardsReshaped[InstanceIdx])
```

<a id="sym-255751"></a>

## UE::Learning::FEpisodeBuffer::PushRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 244 · function

```
void UE::Learning::FEpisodeBuffer::PushRewards(const int32 RewardId,const TLearningArrayView<2,const float> InRewards,const FIndexSet Instances)
```

AST · строки 244–254

```
246 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::PushRewards)
248 Вызывает checkf(RewardId >= 0 && RewardId < RewardArrays.Num(), TEXT("Reward id invalid!"))
250 Перебор — for (const int32 InstanceIdx : Instances)
252   Вызывает Array::Copy(RewardArrays[RewardId][InstanceIdx][EpisodeStepNums[InstanceIdx]], InRewards[InstanceIdx])
```

<a id="sym-255752"></a>

## UE::Learning::FEpisodeBuffer::GetRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 256 · function

```
const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetRewards(const int32 RewardId,const int32 InstanceIdx) const
```

AST · строки 256–261

```
258 Вызывает checkf(RewardId >= 0 && RewardId < RewardArrays.Num(), TEXT("Reward id invalid!"))
260 Возвращает RewardArrays[RewardId][InstanceIdx].Slice(0, EpisodeStepNums[InstanceIdx])
```

<a id="sym-255753"></a>

## UE::Learning::FEpisodeBuffer::IncrementEpisodeStepNums

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 263 · function

```
void UE::Learning::FEpisodeBuffer::IncrementEpisodeStepNums(const FIndexSet Instances)
```

AST · строки 263–272

```
265 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FEpisodeBuffer::IncrementEpisodeStepNums)
267 Перебор — for (const int32 InstanceIdx : Instances)
269   Вызывает checkf(EpisodeStepNums[InstanceIdx] < MaxStepNum, TEXT("Episode Buffer full!"))
270   Операция — EpisodeStepNums[InstanceIdx]++
```

<a id="sym-255754"></a>

## UE::Learning::FEpisodeBuffer::GetEpisodeStepNums

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 274 · function

```
const TLearningArrayView<1,const int32> UE::Learning::FEpisodeBuffer::GetEpisodeStepNums() const
```

AST · строки 274–277

```
276 Возвращает EpisodeStepNums
```

<a id="sym-255755"></a>

## UE::Learning::FEpisodeBuffer::GetMaxInstanceNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 279 · function

```
int32 UE::Learning::FEpisodeBuffer::GetMaxInstanceNum() const
```

AST · строки 279–282

```
281 Возвращает MaxInstanceNum
```

<a id="sym-255756"></a>

## UE::Learning::FEpisodeBuffer::GetMaxStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 284 · function

```
int32 UE::Learning::FEpisodeBuffer::GetMaxStepNum() const
```

AST · строки 284–287

```
286 Возвращает MaxStepNum
```

<a id="sym-255757"></a>

## UE::Learning::FReplayBuffer::Resize

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 289 · function

```
void UE::Learning::FReplayBuffer::Resize(const FEpisodeBuffer & EpisodeBuffer,const int32 InMaxEpisodeNum,const int32 InMaxStepNum)
```

AST · строки 289–373

```
294 Записывает в bHasCompletions значение true
295 Записывает в bHasFinalObservations значение true
296 Записывает в bHasFinalMemoryStates значение true
298 Записывает в MaxEpisodeNum значение InMaxEpisodeNum
299 Записывает в EpisodeNum значение 0
301 Записывает в MaxStepNum значение InMaxStepNum
302 Записывает в StepNum значение 0
304 Вызывает EpisodeStarts.SetNumUninitialized({ InMaxEpisodeNum })
305 Вызывает EpisodeLengths.SetNumUninitialized({ InMaxEpisodeNum })
306 Вызывает EpisodeCompletionModes.SetNumUninitialized({ InMaxEpisodeNum })
309 Вызывает Observations.Empty()
310 Цикл — for (int32 NameIndex = 0; NameIndex < EpisodeBuffer.ObservationNames.Num(); NameIndex++)
312   Вызывает ObservationNames.Add(EpisodeBuffer.ObservationNames[NameIndex])
313   Вызывает ObservationSchemaIds.Add(EpisodeBuffer.ObservationSchemaIds[NameIndex])
315   Объявляет — int32 ObservationSize = EpisodeBuffer.ObservationSizes[NameIndex];
317   Объявляет — TLearningArray<2, float>& NewObservation = Observations.AddDefaulted_GetRef();
318   Вызывает NewObservation.SetNumUninitialized({ InMaxStepNum, ObservationSize })
320   Объявляет — TLearningArray<2, float>& NewEpisodeFinalObservation = EpisodeFinalObservations.AddDefaulted_GetRef();
321   Вызывает NewEpisodeFinalObservation.SetNumUninitialized({ InMaxEpisodeNum, ObservationSize })
325 Вызывает Actions.Empty()
326 Цикл — for (int32 NameIndex = 0; NameIndex < EpisodeBuffer.ActionNames.Num(); NameIndex++)
328   Вызывает ActionNames.Add(EpisodeBuffer.ActionNames[NameIndex])
329   Вызывает ActionSchemaIds.Add(EpisodeBuffer.ActionSchemaIds[NameIndex])
331   Объявляет — int32 ActionSize = EpisodeBuffer.ActionSizes[NameIndex];
332   Объявляет — TLearningArray<2, float>& NewAction = Actions.AddDefaulted_GetRef();
333   Вызывает NewAction.SetNumUninitialized({ InMaxStepNum, ActionSize })
337 Вызывает ActionModifiers.Empty()
338 Цикл — for (int32 NameIndex = 0; NameIndex < EpisodeBuffer.ActionModifierNames.Num(); NameIndex++)
340   Вызывает ActionModifierNames.Add(EpisodeBuffer.ActionModifierNames[NameIndex])
341   Вызывает ActionModifierSchemaIds.Add(EpisodeBuffer.ActionModifierSchemaIds[NameIndex])
343   Объявляет — int32 ActionModifierSize = EpisodeBuffer.ActionModifierSizes[NameIndex];
344   Объявляет — TLearningArray<2, float>& NewActionModifier = ActionModifiers.AddDefaulted_GetRef();
345   Вызывает NewActionModifier.SetNumUninitialized({ InMaxStepNum, ActionModifierSize })
349 Вызывает MemoryStates.Empty()
350 Цикл — for (int32 NameIndex = 0; NameIndex < EpisodeBuffer.MemoryStateNames.Num(); NameIndex++)
352   Вызывает MemoryStateNames.Add(EpisodeBuffer.MemoryStateNames[NameIndex])
354   Объявляет — int32 MemoryStateSize = EpisodeBuffer.MemoryStateSizes[NameIndex];
356   Объявляет — TLearningArray<2, float>& NewMemoryState = MemoryStates.AddDefaulted_GetRef();
357   Вызывает NewMemoryState.SetNumUninitialized({ InMaxStepNum, MemoryStateSize })
359   Объявляет — TLearningArray<2, float>& NewEpisodeFinalMemoryState = EpisodeFinalMemoryStates.AddDefaulted_GetRef();
360   Вызывает NewEpisodeFinalMemoryState.SetNumUninitialized({ InMaxEpisodeNum, MemoryStateSize })
364 Вызывает Rewards.Empty()
365 Цикл — for (int32 NameIndex = 0; NameIndex < EpisodeBuffer.RewardNames.Num(); NameIndex++)
367   Вызывает RewardNames.Add(EpisodeBuffer.RewardNames[NameIndex])
369   Объявляет — int32 RewardSize = EpisodeBuffer.RewardSizes[NameIndex];
370   Объявляет — TLearningArray<2, float>& NewReward = Rewards.AddDefaulted_GetRef();
371   Вызывает NewReward.SetNumUninitialized({ InMaxStepNum, RewardSize })
```

<a id="sym-255758"></a>

## UE::Learning::FReplayBuffer::Reset

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 375 · function

```
void UE::Learning::FReplayBuffer::Reset()
```

AST · строки 375–379

```
377 Записывает в EpisodeNum значение 0
378 Записывает в StepNum значение 0
```

<a id="sym-255759"></a>

## UE::Learning::FReplayBuffer::AddEpisodes

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 381 · function

```
bool UE::Learning::FReplayBuffer::AddEpisodes(const TLearningArrayView<1,const ECompletionMode> InEpisodeCompletionModes,const TArrayView<const TLearningArrayView<2,const float>> InEpisodeFinalObservations,const TArrayView<const TLearningArrayView<2,const float>> InEpisodeFinalMemoryStates,const FEpisodeBuffer & EpisodeBuffer,const FIndexSet Instances,const bool bAddTruncatedEpisodeWhenFull)
```

AST · строки 381–529

```
389 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::FReplayBuffer::AddEpisodes)
391 Вызывает checkf(EpisodeBuffer.ObservationArrays.Num() == Observations.Num(), TEXT("Observation number mismatch!"))
392 Вызывает checkf(EpisodeBuffer.ObservationArrays.Num() == InEpisodeFinalObservations.Num(), TEXT("Final Observation number mismatch!"))
393 Вызывает checkf(EpisodeBuffer.ActionArrays.Num() == Actions.Num(), TEXT("Action number mismatch!"))
394 Вызывает checkf(EpisodeBuffer.ActionModifierArrays.Num() == ActionModifiers.Num(), TEXT("Action Modifier number mismatch!"))
395 Вызывает checkf(EpisodeBuffer.MemoryStateArrays.Num() == MemoryStates.Num(), TEXT("Memory State number mismatch!"))
396 Вызывает checkf(EpisodeBuffer.MemoryStateArrays.Num() == InEpisodeFinalMemoryStates.Num(), TEXT("Final Memory State number mismatch!"))
397 Вызывает checkf(EpisodeBuffer.RewardArrays.Num() == Rewards.Num(), TEXT("Reward number mismatch!"))
399 Перебор — for (const int32 InstanceIdx : Instances)
401   Вызывает checkf(InEpisodeCompletionModes[InstanceIdx] != ECompletionMode::Running, TEXT("Tried to add experience from episode that is still running..."))
404   Объявляет — const int32 EpisodeStepNum = EpisodeBuffer.GetEpisodeStepNums()[InstanceIdx];
407   Если (EpisodeNum < MaxEpisodeNum && StepNum + EpisodeStepNum <= MaxStepNum)
411     Цикл — for(int32 Index = 0; Index < Observations.Num(); Index++)
413       Вызывает Array::Copy( Observations[Index].Slice(StepNum, EpisodeStepNum), EpisodeBuffer.ObservationArrays[Index][InstanceIdx].Slice(0, EpisodeBuffer.EpisodeStepNums[InstanceIdx]))
416       Вызывает Array::Copy( EpisodeFinalObservations[Index][EpisodeNum], InEpisodeFinalObservations[Index][InstanceIdx])
421     Цикл — for (int32 Index = 0; Index < Actions.Num(); Index++)
423       Вызывает Array::Copy( Actions[Index].Slice(StepNum, EpisodeStepNum), EpisodeBuffer.ActionArrays[Index][InstanceIdx].Slice(0, EpisodeBuffer.EpisodeStepNums[InstanceIdx]))
428     Цикл — for (int32 Index = 0; Index < ActionModifiers.Num(); Index++)
430       Вызывает Array::Copy( ActionModifiers[Index].Slice(StepNum, EpisodeStepNum), EpisodeBuffer.ActionModifierArrays[Index][InstanceIdx].Slice(0, EpisodeBuffer.EpisodeStepNums[InstanceIdx]))
435     Цикл — for (int32 Index = 0; Index < MemoryStates.Num(); Index++)
437       Вызывает Array::Copy( MemoryStates[Index].Slice(StepNum, EpisodeStepNum), EpisodeBuffer.MemoryStateArrays[Index][InstanceIdx].Slice(0, EpisodeBuffer.EpisodeStepNums[InstanceIdx]))
440       Вызывает Array::Copy( EpisodeFinalMemoryStates[Index][EpisodeNum], InEpisodeFinalMemoryStates[Index][InstanceIdx])
445     Цикл — for (int32 Index = 0; Index < Rewards.Num(); Index++)
447       Вызывает Array::Copy( Rewards[Index].Slice(StepNum, EpisodeStepNum), EpisodeBuffer.RewardArrays[Index][InstanceIdx].Slice(0, EpisodeBuffer.EpisodeStepNums[InstanceIdx]))
453     Записывает в EpisodeStarts[EpisodeNum] значение StepNum
454     Записывает в EpisodeLengths[EpisodeNum] значение EpisodeStepNum
455     Записывает в EpisodeCompletionModes[EpisodeNum] значение InEpisodeCompletionModes[InstanceIdx]
458     Операция — EpisodeNum++
459     Обновляет StepNum операцией += с EpisodeStepNum
462     Переходит к следующей итерации — continue;
466   Если (bAddTruncatedEpisodeWhenFull && EpisodeNum < MaxEpisodeNum && StepNum < MaxStepNum)
468     Объявляет — const int32 PartialStepNum = MaxStepNum - StepNum;
469     Вызывает check(PartialStepNum > 0 && PartialStepNum < EpisodeStepNum)
473     Цикл — for (int32 Index = 0; Index < Observations.Num(); Index++)
475       Вызывает Array::Copy( Observations[Index].Slice(StepNum, PartialStepNum), EpisodeBuffer.ObservationArrays[Index][InstanceIdx].Slice(0, PartialStepNum))
478       Вызывает Array::Copy( EpisodeFinalObservations[Index][EpisodeNum], InEpisodeFinalObservations[Index][InstanceIdx])
483     Цикл — for (int32 Index = 0; Index < Actions.Num(); Index++)
485       Вызывает Array::Copy( Actions[Index].Slice(StepNum, PartialStepNum), EpisodeBuffer.ActionArrays[Index][InstanceIdx].Slice(0, PartialStepNum))
490     Цикл — for (int32 Index = 0; Index < ActionModifiers.Num(); Index++)
492       Вызывает Array::Copy( ActionModifiers[Index].Slice(StepNum, PartialStepNum), EpisodeBuffer.ActionModifierArrays[Index][InstanceIdx].Slice(0, PartialStepNum))
497     Цикл — for (int32 Index = 0; Index < MemoryStates.Num(); Index++)
499       Вызывает Array::Copy( MemoryStates[Index].Slice(StepNum, PartialStepNum), EpisodeBuffer.MemoryStateArrays[Index][InstanceIdx].Slice(0, PartialStepNum))
502       Вызывает Array::Copy( EpisodeFinalMemoryStates[Index][EpisodeNum], InEpisodeFinalMemoryStates[Index][InstanceIdx])
507     Цикл — for (int32 Index = 0; Index < Rewards.Num(); Index++)
509       Вызывает Array::Copy( Rewards[Index].Slice(StepNum, PartialStepNum), EpisodeBuffer.RewardArrays[Index][InstanceIdx].Slice(0, PartialStepNum))
515     Записывает в EpisodeStarts[EpisodeNum] значение StepNum
516     Записывает в EpisodeLengths[EpisodeNum] значение PartialStepNum
517     Записывает в EpisodeCompletionModes[EpisodeNum] значение ECompletionMode::Truncated
520     Операция — EpisodeNum++
521     Обновляет StepNum операцией += с PartialStepNum
525   Возвращает true
528 Возвращает (EpisodeNum == MaxEpisodeNum) || (StepNum == MaxStepNum)
```

<a id="sym-255760"></a>

## UE::Learning::FReplayBuffer::AddRecords

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 531 · function

```
void UE::Learning::FReplayBuffer::AddRecords(const int32 InEpisodeNum,const int32 InStepNum,const int32 ObservationSchemaId,const int32 ObservationNum,const int32 ActionSchemaId,const int32 ActionNum,const TLearningArrayView<1,const int32> RecordedEpisodeStarts,const TLearningArrayView<1,const int32> RecordedEpisodeLengths,const TLearningArrayView<2,const float> RecordedObservations,const TLearningArrayView<2,const float> RecordedActions)
```

AST · строки 531–572

```
543 Записывает в bHasCompletions значение false
544 Записывает в bHasFinalObservations значение false
545 Записывает в bHasFinalMemoryStates значение false
547 Записывает в MaxEpisodeNum значение InEpisodeNum
548 Записывает в EpisodeNum значение InEpisodeNum
550 Записывает в MaxStepNum значение InStepNum
551 Записывает в StepNum значение InStepNum
553 Вызывает EpisodeStarts.SetNumUninitialized({ InEpisodeNum })
554 Вызывает UE::Learning::Array::Copy(EpisodeStarts, RecordedEpisodeStarts)
556 Вызывает EpisodeLengths.SetNumUninitialized({ InEpisodeNum })
557 Вызывает UE::Learning::Array::Copy(EpisodeLengths, RecordedEpisodeLengths)
559 Вызывает Observations.Empty()
560 Вызывает ObservationNames.Add("Observations")
561 Вызывает ObservationSchemaIds.Add(ObservationSchemaId)
562 Объявляет — TLearningArray<2, float>& NewObservation = Observations.AddDefaulted_GetRef();
563 Вызывает NewObservation.SetNumUninitialized({ InStepNum, ObservationNum })
564 Вызывает UE::Learning::Array::Copy(NewObservation, RecordedObservations)
566 Вызывает Actions.Empty()
567 Вызывает ActionNames.Add("Actions")
568 Вызывает ActionSchemaIds.Add(ActionSchemaId)
569 Объявляет — TLearningArray<2, float>& NewAction = Actions.AddDefaulted_GetRef();
570 Вызывает NewAction.SetNumUninitialized({ InStepNum, ActionNum })
571 Вызывает UE::Learning::Array::Copy(NewAction, RecordedActions)
```

<a id="sym-255761"></a>

## UE::Learning::FReplayBuffer::HasCompletions

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 574 · function

```
bool UE::Learning::FReplayBuffer::HasCompletions() const
```

AST · строки 574–577

```
576 Возвращает bHasCompletions
```

<a id="sym-255762"></a>

## UE::Learning::FReplayBuffer::HasFinalObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 579 · function

```
bool UE::Learning::FReplayBuffer::HasFinalObservations() const
```

AST · строки 579–582

```
581 Возвращает bHasFinalObservations
```

<a id="sym-255763"></a>

## UE::Learning::FReplayBuffer::HasFinalMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 584 · function

```
bool UE::Learning::FReplayBuffer::HasFinalMemoryStates() const
```

AST · строки 584–587

```
586 Возвращает bHasFinalMemoryStates
```

<a id="sym-255764"></a>

## UE::Learning::FReplayBuffer::GetMaxEpisodeNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 589 · function

```
int32 UE::Learning::FReplayBuffer::GetMaxEpisodeNum() const
```

AST · строки 589–592

```
591 Возвращает MaxEpisodeNum
```

<a id="sym-255765"></a>

## UE::Learning::FReplayBuffer::GetMaxStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 594 · function

```
int32 UE::Learning::FReplayBuffer::GetMaxStepNum() const
```

AST · строки 594–597

```
596 Возвращает MaxStepNum
```

<a id="sym-255766"></a>

## UE::Learning::FReplayBuffer::GetEpisodeNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 599 · function

```
int32 UE::Learning::FReplayBuffer::GetEpisodeNum() const
```

AST · строки 599–602

```
601 Возвращает EpisodeNum
```

<a id="sym-255767"></a>

## UE::Learning::FReplayBuffer::GetStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 604 · function

```
int32 UE::Learning::FReplayBuffer::GetStepNum() const
```

AST · строки 604–607

```
606 Возвращает StepNum
```

<a id="sym-255768"></a>

## UE::Learning::FReplayBuffer::GetEpisodeStarts

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 609 · function

```
const TLearningArrayView<1,const int32> UE::Learning::FReplayBuffer::GetEpisodeStarts() const
```

Возвращает результат EpisodeStarts.Slice с аргументами 0, EpisodeNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 609–612

```
611 Возвращает EpisodeStarts.Slice(0, EpisodeNum)
```

<a id="sym-255769"></a>

## UE::Learning::FReplayBuffer::GetEpisodeLengths

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 614 · function

```
const TLearningArrayView<1,const int32> UE::Learning::FReplayBuffer::GetEpisodeLengths() const
```

Возвращает результат EpisodeLengths.Slice с аргументами 0, EpisodeNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 614–617

```
616 Возвращает EpisodeLengths.Slice(0, EpisodeNum)
```

<a id="sym-255770"></a>

## UE::Learning::FReplayBuffer::GetEpisodeCompletionModes

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 619 · function

```
const TLearningArrayView<1,const ECompletionMode> UE::Learning::FReplayBuffer::GetEpisodeCompletionModes() const
```

Возвращает результат EpisodeCompletionModes.Slice с аргументами 0, EpisodeNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 619–622

```
621 Возвращает EpisodeCompletionModes.Slice(0, EpisodeNum)
```

<a id="sym-255771"></a>

## UE::Learning::FReplayBuffer::GetObservationsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 624 · function

```
int32 UE::Learning::FReplayBuffer::GetObservationsNum() const
```

Возвращает результат Observations.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает Observations.Num()
```

<a id="sym-255772"></a>

## UE::Learning::FReplayBuffer::GetObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 629 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetObservations(const int32 Index) const
```

AST · строки 629–632

```
631 Возвращает Observations[Index].Slice(0, StepNum)
```

<a id="sym-255773"></a>

## UE::Learning::FReplayBuffer::GetEpisodeFinalObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 634 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetEpisodeFinalObservations(const int32 Index) const
```

AST · строки 634–637

```
636 Возвращает EpisodeFinalObservations[Index].Slice(0, EpisodeNum)
```

<a id="sym-255774"></a>

## UE::Learning::FReplayBuffer::GetActionsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 639 · function

```
int32 UE::Learning::FReplayBuffer::GetActionsNum() const
```

Возвращает результат Actions.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 639–642

```
641 Возвращает Actions.Num()
```

<a id="sym-255775"></a>

## UE::Learning::FReplayBuffer::GetActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 644 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetActions(const int32 Index) const
```

AST · строки 644–647

```
646 Возвращает Actions[Index].Slice(0, StepNum)
```

<a id="sym-255776"></a>

## UE::Learning::FReplayBuffer::GetActionModifiersNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 649 · function

```
int32 UE::Learning::FReplayBuffer::GetActionModifiersNum() const
```

Возвращает результат ActionModifiers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 649–652

```
651 Возвращает ActionModifiers.Num()
```

<a id="sym-255777"></a>

## UE::Learning::FReplayBuffer::GetActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 654 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetActionModifiers(const int32 Index) const
```

AST · строки 654–657

```
656 Возвращает ActionModifiers[Index].Slice(0, StepNum)
```

<a id="sym-255778"></a>

## UE::Learning::FReplayBuffer::GetMemoryStatesNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 659 · function

```
int32 UE::Learning::FReplayBuffer::GetMemoryStatesNum() const
```

Возвращает результат MemoryStates.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 659–662

```
661 Возвращает MemoryStates.Num()
```

<a id="sym-255779"></a>

## UE::Learning::FReplayBuffer::GetMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 664 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetMemoryStates(const int32 Index) const
```

AST · строки 664–667

```
666 Возвращает MemoryStates[Index].Slice(0, StepNum)
```

<a id="sym-255780"></a>

## UE::Learning::FReplayBuffer::GetEpisodeFinalMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 669 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetEpisodeFinalMemoryStates(const int32 Index) const
```

AST · строки 669–672

```
671 Возвращает EpisodeFinalMemoryStates[Index].Slice(0, EpisodeNum)
```

<a id="sym-255781"></a>

## UE::Learning::FReplayBuffer::GetRewardsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 674 · function

```
int32 UE::Learning::FReplayBuffer::GetRewardsNum() const
```

Возвращает результат Rewards.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 674–677

```
676 Возвращает Rewards.Num()
```

<a id="sym-255782"></a>

## UE::Learning::FReplayBuffer::GetRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 679 · function

```
const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetRewards(const int32 Index) const
```

AST · строки 679–682

```
681 Возвращает Rewards[Index].Slice(0, StepNum)
```

<a id="sym-255783"></a>

## UE::Learning::FReplayBuffer::AsJsonConfig

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 684 · function

```
TSharedRef<FJsonObject> UE::Learning::FReplayBuffer::AsJsonConfig(const int32 ReplayBufferId) const
```

AST · строки 684–772

```
686 Объявляет — TSharedRef<FJsonObject> ConfigObject = MakeShared<FJsonObject>();
688 Вызывает ConfigObject->SetNumberField(TEXT("Id"), ReplayBufferId)
691 Вызывает ConfigObject->SetNumberField(TEXT("MaxEpisodeNum"), MaxEpisodeNum)
692 Вызывает ConfigObject->SetNumberField(TEXT("MaxStepNum"), MaxStepNum)
694 Вызывает ConfigObject->SetBoolField(TEXT("HasCompletions"), HasCompletions())
695 Вызывает ConfigObject->SetBoolField(TEXT("HasFinalObservations"), HasFinalObservations())
696 Вызывает ConfigObject->SetBoolField(TEXT("HasFinalMemoryStates"), HasFinalMemoryStates())
699 Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationObjects;
700 Цикл — for(int32 Index = 0; Index < Observations.Num(); Index++)
702   Объявляет — TSharedPtr<FJsonObject> BufferObject = MakeShared<FJsonObject>();
703   Вызывает BufferObject->SetNumberField(TEXT("Id"), Index)
704   Вызывает BufferObject->SetStringField(TEXT("Name"), ObservationNames[Index].ToString())
705   Вызывает BufferObject->SetNumberField(TEXT("SchemaId"), ObservationSchemaIds[Index])
706   Вызывает BufferObject->SetNumberField(TEXT("VectorDimensionNum"), Observations[Index].Num<1>())
708   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(BufferObject);
709   Вызывает ObservationObjects.Add(JsonValue)
711 Вызывает ConfigObject->SetArrayField(TEXT("Observations"), ObservationObjects)
714 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionObjects;
715 Цикл — for (int32 Index = 0; Index < Actions.Num(); Index++)
717   Объявляет — TSharedPtr<FJsonObject> BufferObject = MakeShared<FJsonObject>();
718   Вызывает BufferObject->SetNumberField(TEXT("Id"), Index)
719   Вызывает BufferObject->SetStringField(TEXT("Name"), ActionNames[Index].ToString())
720   Вызывает BufferObject->SetNumberField(TEXT("SchemaId"), ActionSchemaIds[Index])
721   Вызывает BufferObject->SetNumberField(TEXT("VectorDimensionNum"), Actions[Index].Num<1>())
723   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(BufferObject);
724   Вызывает ActionObjects.Add(JsonValue)
726 Вызывает ConfigObject->SetArrayField(TEXT("Actions"), ActionObjects)
729 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionModifierObjects;
730 Цикл — for (int32 Index = 0; Index < ActionModifiers.Num(); Index++)
732   Объявляет — TSharedPtr<FJsonObject> BufferObject = MakeShared<FJsonObject>();
733   Вызывает BufferObject->SetNumberField(TEXT("Id"), Index)
734   Вызывает BufferObject->SetStringField(TEXT("Name"), ActionModifierNames[Index].ToString())
735   Вызывает BufferObject->SetNumberField(TEXT("SchemaId"), ActionModifierSchemaIds[Index])
736   Вызывает BufferObject->SetNumberField(TEXT("VectorDimensionNum"), ActionModifiers[Index].Num<1>())
738   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(BufferObject);
739   Вызывает ActionModifierObjects.Add(JsonValue)
741 Вызывает ConfigObject->SetArrayField(TEXT("ActionModifiers"), ActionModifierObjects)
744 Объявляет — TArray<TSharedPtr<FJsonValue>> MemoryStateObjects;
745 Цикл — for (int32 Index = 0; Index < MemoryStates.Num(); Index++)
747   Объявляет — TSharedPtr<FJsonObject> BufferObject = MakeShared<FJsonObject>();
748   Вызывает BufferObject->SetNumberField(TEXT("Id"), Index)
749   Вызывает BufferObject->SetStringField(TEXT("Name"), MemoryStateNames[Index].ToString())
750   Вызывает BufferObject->SetNumberField(TEXT("VectorDimensionNum"), MemoryStates[Index].Num<1>())
752   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(BufferObject);
753   Вызывает MemoryStateObjects.Add(JsonValue)
755 Вызывает ConfigObject->SetArrayField(TEXT("MemoryStates"), MemoryStateObjects)
758 Объявляет — TArray<TSharedPtr<FJsonValue>> RewardObjects;
759 Цикл — for (int32 Index = 0; Index < Rewards.Num(); Index++)
761   Объявляет — TSharedPtr<FJsonObject> BufferObject = MakeShared<FJsonObject>();
762   Вызывает BufferObject->SetNumberField(TEXT("Id"), Index)
763   Вызывает BufferObject->SetStringField(TEXT("Name"), RewardNames[Index].ToString())
764   Вызывает BufferObject->SetNumberField(TEXT("VectorDimensionNum"), Rewards[Index].Num<1>())
766   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(BufferObject);
767   Вызывает RewardObjects.Add(JsonValue)
769 Вызывает ConfigObject->SetArrayField(TEXT("Rewards"), RewardObjects)
771 Возвращает ConfigObject
```

<a id="sym-255784"></a>

## UE::Learning::Experience::GatherExperienceUntilReplayBufferFull

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExperience.cpp, строка 776 · function

```
void UE::Learning::Experience::GatherExperienceUntilReplayBufferFull(FReplayBuffer & ReplayBuffer,FEpisodeBuffer & EpisodeBuffer,FResetInstanceBuffer & ResetBuffer,const TArrayView<const TLearningArrayView<2,const float>> ObservationVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> ActionVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> PreEvaluationMemoryStateVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> MemoryStateVectorBuffers,const TArrayView<const TLearningArrayView<1,const float>> RewardBuffers,TLearningArrayView<1,ECompletionMode> CompletionBuffer,TLearningArrayView<1,ECompletionMode> EpisodeCompletionBuffer,TLearningArrayView<1,ECompletionMode> AllCompletionBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> ObservationFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> PolicyFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> ActionFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> UpdateFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> RewardFunctions,const TFunctionRef<void (const FIndexSet Instances)> CompletionFunction,const FIndexSet Instances)
```

AST · строки 776–889

```
797 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::Experience::GatherExperienceUntilReplayBufferFull)
800 Вызывает ReplayBuffer.Reset()
801 Вызывает EpisodeBuffer.Reset(Instances)
802 Вызывает ResetFunction(Instances)
804 Цикл с условием — while (true)
807   Цикл — for (int32 Index = 0; Index < ObservationFunctions.Num(); Index++)
809     Объявляет — ObservationFunctions[Index](Instances);
810     Вызывает EpisodeBuffer.PushObservations(Index, ObservationVectorBuffers[Index], Instances)
814   Цикл — for (int32 Index = 0; Index < PolicyFunctions.Num(); Index++)
816     Объявляет — PolicyFunctions[Index](Instances);
817     Вызывает EpisodeBuffer.PushMemoryStates(Index, PreEvaluationMemoryStateVectorBuffers[Index], Instances)
821   Цикл — for (int32 Index = 0; Index < ActionFunctions.Num(); Index++)
823     Объявляет — ActionFunctions[Index](Instances);
824     Вызывает EpisodeBuffer.PushActions(Index, ActionVectorBuffers[Index], Instances)
828   Цикл — for (int32 Index = 0; Index < UpdateFunctions.Num(); Index++)
830     Объявляет — UpdateFunctions[Index](Instances);
834   Цикл — for (int32 Index = 0; Index < RewardFunctions.Num(); Index++)
836     Объявляет — RewardFunctions[Index](Instances);
837     Вызывает EpisodeBuffer.PushRewards(Index, RewardBuffers[Index], Instances)
840   Вызывает EpisodeBuffer.IncrementEpisodeStepNums(Instances)
843   Вызывает CompletionFunction(Instances)
845   Вызывает Completion::EvaluateEndOfEpisodeCompletions( EpisodeCompletionBuffer, EpisodeBuffer.GetEpisodeStepNums(), EpisodeBuffer.GetMaxStepNum(), Instances)
851   Перебор — for (const int32 Instance : Instances)
853     Записывает в AllCompletionBuffer[Instance] значение Completion::Or(CompletionBuffer[Instance], EpisodeCompletionBuffer[Instance])
856   Вызывает ResetBuffer.SetResetInstancesFromCompletions(AllCompletionBuffer, Instances)
858   Если (ResetBuffer.GetResetInstanceNum() == 0)
860     Переходит к следующей итерации — continue;
864   Цикл — for (int32 Index = 0; Index < ObservationFunctions.Num(); Index++)
866     Вызывает ObservationFunctions[Index](ResetBuffer.GetResetInstances())
871   Если (ReplayBuffer.AddEpisodes( AllCompletionBuffer, ObservationVectorBuffers, MemoryStateVectorBuffers, EpisodeBuffer, ResetBuffer.GetResetInstances()))
878     Завершает вызов без значения
882   Вызывает ResetBuffer.SetResetInstancesFromCompletions(EpisodeCompletionBuffer, Instances)
883   Вызывает EpisodeBuffer.Reset(ResetBuffer.GetResetInstances())
886   Вызывает ResetBuffer.SetResetInstancesFromCompletions(CompletionBuffer, Instances)
887   Вызывает ResetFunction(ResetBuffer.GetResetInstances())
```

<a id="sym-255785"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::FSharedMemoryTrainerServerProcess

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 31 · function

```
UE::Learning::FSharedMemoryTrainerServerProcess::FSharedMemoryTrainerServerProcess(const FString & TaskName,const FString & CustomTrainerPath,const FString & TrainerFileName,const FString & PythonExecutablePath,const FString & PythonContentPath,const FString & InIntermediatePath,const FString & NneCpuContentPath,const float InTimeout,const ESubprocessFlags TrainingProcessFlags,const ELogSetting LogSettings)
```

AST · строки 31–96

```
43 Вызывает check(FPaths::FileExists(PythonExecutablePath))
44 Вызывает check(FPaths::DirectoryExists(PythonContentPath))
46 Записывает в Timeout значение InTimeout
47 Записывает в IntermediatePath значение InIntermediatePath
49 Записывает в Controls значение SharedMemory::Allocate<1, volatile int32>({ SharedMemoryTraining::GetControlNum() })
53 Вызывает Array::Zero(Controls.View)
56 Записывает в Controls.View[(uint8)SharedMemoryTraining::EControls::NetworkId] значение -1
57 Записывает в Controls.View[(uint8)SharedMemoryTraining::EControls::ReplayBufferId] значение -1
59 Объявляет — const FString TimeStamp = FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S"));
60 Объявляет — const FString TrainerType = TEXT("SharedMemory");
63 Объявляет — int32 TaskId = 0;
64 Цикл с условием — while (true)
66   Объявляет — FString CandidatePath = InIntermediatePath / TaskName + FString::FromInt(TaskId) / TEXT("Configs");
67   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
68   Если (!PlatformFile.DirectoryExists(*CandidatePath))
70     Вызывает PlatformFile.CreateDirectory(*CandidatePath)
71     Записывает в ConfigPath значение CandidatePath
72     Выходит из ближайшего цикла или switch — break;
75   Операция — TaskId++
78 Объявляет — IFileManager& FileManager = IFileManager::Get();
80 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("\"%s\" \"%s\" -p \"%s\" -m \"%s\" \"%s\" --nne-cpu-path \"%s\" SharedMemory \"%s\" -g \"%s\""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*(PythonContentPath / TEXT("train.py"))), *TaskName, *FileManager.ConvertToAbsolutePathForExternalAppForRead(*CustomTrainerPath), *TrainerFileName, LogSettings == ELogSetting::Normal ? TEXT("-l") : TEXT(""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*NneCpuContentPath), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*(InIntermediatePath / TaskName + FString::FromInt(TaskId))), *Controls.GetPlatformGuidString());
90 Объявляет — bool bLaunched = TrainingProcess.Launch( FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonExecutablePath), CommandLineArguments, TrainingProcessFlags);
95 Вызывает ensure(bLaunched)
```

<a id="sym-255786"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 98 · function

```
bool UE::Learning::FSharedMemoryTrainerServerProcess::IsRunning() const
```

Возвращает результат TrainingProcess.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает TrainingProcess.IsRunning()
```

<a id="sym-255787"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 103 · function

```
bool UE::Learning::FSharedMemoryTrainerServerProcess::Wait()
```

AST · строки 103–120

```
105 Объявляет — const float SleepTime = 0.001f;
106 Объявляет — float WaitTime = 0.0f;
108 Цикл с условием — while (TrainingProcess.Update())
110   Вызывает FPlatformProcess::Sleep(SleepTime)
111   Обновляет WaitTime операцией += с SleepTime
113   Если (WaitTime > Timeout)
115     Возвращает false
119 Возвращает true
```

<a id="sym-255788"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 122 · function

```
void UE::Learning::FSharedMemoryTrainerServerProcess::Terminate()
```

Передаёт управление TrainingProcess.Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает TrainingProcess.Terminate()
```

<a id="sym-255789"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetControlsSharedMemoryArrayView

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 127 · function

```
TSharedMemoryArrayView<1,volatile int32> UE::Learning::FSharedMemoryTrainerServerProcess::GetControlsSharedMemoryArrayView() const
```

AST · строки 127–130

```
129 Возвращает Controls
```

<a id="sym-255790"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetIntermediatePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 132 · function

```
const FString & UE::Learning::FSharedMemoryTrainerServerProcess::GetIntermediatePath() const
```

Границы Ctags · строки 132–135

```
134 Возвращает IntermediatePath
```

<a id="sym-255791"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetConfigPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 137 · function

```
const FString & UE::Learning::FSharedMemoryTrainerServerProcess::GetConfigPath() const
```

Границы Ctags · строки 137–140

```
139 Возвращает ConfigPath
```

<a id="sym-255792"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetTrainingSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 142 · function

```
FSubprocess * UE::Learning::FSharedMemoryTrainerServerProcess::GetTrainingSubprocess()
```

Применяет унарный оператор & к TrainingProcess и возвращает результат.

AST · строки 142–145

```
144 Возвращает &TrainingProcess
```

<a id="sym-255793"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 147 · function

```
void UE::Learning::FSharedMemoryTrainerServerProcess::Deallocate()
```

AST · строки 147–153

```
149 Если (Controls.Region != nullptr)
151   Вызывает SharedMemory::Deallocate(Controls)
```

<a id="sym-255794"></a>

## UE::Learning::FSharedMemoryTrainer::FSharedMemoryExperienceContainer::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 155 · function

```
void UE::Learning::FSharedMemoryTrainer::FSharedMemoryExperienceContainer::Deallocate()
```

Границы Ctags · строки 155–198

```
157 Если (EpisodeStarts.Region != nullptr)
159   Вызывает SharedMemory::Deallocate(EpisodeStarts)
160   Вызывает SharedMemory::Deallocate(EpisodeLengths)
161   Вызывает SharedMemory::Deallocate(EpisodeCompletionModes)
163   Перебор — for(TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : EpisodeFinalObservations)
165     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
168   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : EpisodeFinalMemoryStates)
170     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
173   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : Observations)
175     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
178   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : Actions)
180     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
183   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : ActionModifiers)
185     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
188   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : MemoryStates)
190     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
193   Перебор — for (TSharedMemoryArrayView<2, float>& SharedMemoryArrayView : Rewards)
195     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
```

<a id="sym-255795"></a>

## UE::Learning::FSharedMemoryTrainer::FSharedMemoryTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 200 · function

```
UE::Learning::FSharedMemoryTrainer::FSharedMemoryTrainer(const FString & InTaskName,const TSharedPtr<FSharedMemoryTrainerServerProcess> & ExternalTrainerProcess,const bool bUseExternalTrainingProcess,const FGuid ControlsGuid,const FString & InConfigPath,const FString & InIntermediatePath,const float InTimeout)
```

AST с фрагментами · строки 200–240

```
209 Записывает в TaskName значение InTaskName
210 Записывает в Timeout значение InTimeout
211 Записывает в bUseExternalTrainer значение bUseExternalTrainingProcess
213 Если (ExternalTrainerProcess)
215   Записывает в TrainingProcess значение ExternalTrainerProcess
216   Записывает в ConfigPath значение ExternalTrainerProcess->GetConfigPath()
217   Записывает в IntermediatePath значение ExternalTrainerProcess->GetIntermediatePath()
218   Записывает в Controls значение ExternalTrainerProcess->GetControlsSharedMemoryArrayView()
220 Иначе
220   Если (!bUseExternalTrainingProcess)
222     Вызывает UE_LOGF(LogLearning, Error, "ExternalTrainerProcess was null, but attach to existing trainer process was false. Either pass in external trainer process or set bUseExternalTrainingProcess to true in the settings (along with associated settings).")
225   Иначе
227     Записывает в Controls значение SharedMemory::Map<1, volatile int32>(ControlsGuid, { SharedMemoryTraining::GetControlNum() })
231     Вызывает Array::Zero(Controls.View)
234     Записывает в Controls.View[(uint8)SharedMemoryTraining::EControls::NetworkId] значение -1
235     Записывает в Controls.View[(uint8)SharedMemoryTraining::EControls::ReplayBufferId] значение -1
237     Записывает в ConfigPath значение InConfigPath
238     Записывает в IntermediatePath значение InIntermediatePath
```

<a id="sym-255796"></a>

## UE::Learning::FSharedMemoryTrainer::~FSharedMemoryTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 242 · function

```
UE::Learning::FSharedMemoryTrainer::~FSharedMemoryTrainer()
```

Передаёт управление Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает Terminate()
```

<a id="sym-255797"></a>

## UE::Learning::FSharedMemoryTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 247 · function

```
bool UE::Learning::FSharedMemoryTrainer::IsValid()
```

AST · строки 247–250

```
249 Возвращает bUseExternalTrainer || TrainingProcess != nullptr
```

<a id="sym-255798"></a>

## UE::Learning::FSharedMemoryTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 252 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::Wait()
```

AST · строки 252–255

```
254 Возвращает ETrainerResponse::Success
```

<a id="sym-255799"></a>

## UE::Learning::FSharedMemoryTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 257 · function

```
bool UE::Learning::FSharedMemoryTrainer::HasNetworkOrCompleted()
```

Возвращает результат SharedMemoryTraining::HasNetworkOrCompleted с аргументами Controls.View. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает SharedMemoryTraining::HasNetworkOrCompleted(Controls.View)
```

<a id="sym-255800"></a>

## UE::Learning::FSharedMemoryTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 262 · function

```
void UE::Learning::FSharedMemoryTrainer::Terminate()
```

Передаёт управление Deallocate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает Deallocate()
```

<a id="sym-255801"></a>

## UE::Learning::FSharedMemoryTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 267 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendStop()
```

AST · строки 267–271

```
269 Вызывает checkf(Controls.Region, TEXT("SendStop: Controls Shared Memory Region is nullptr"))
270 Возвращает SharedMemoryTraining::SendStop(Controls.View)
```

<a id="sym-255802"></a>

## UE::Learning::FSharedMemoryTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 273 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings)
```

AST · строки 273–393

```
279 Объявляет — IFileManager& FileManager = IFileManager::Get();
282 Вызывает TrainerConfigObject->SetStringField(TEXT("TempDirectory"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*IntermediatePath))
284 Объявляет — TSharedRef<FJsonObject> SharedMemoryConfigObject = MakeShared<FJsonObject>();
286 Объявляет — TArray<TSharedPtr<FJsonValue>> NetworkGuidsArray;
287 Цикл — for(int32 Index = 0; Index < NeuralNetworkSharedMemoryArrayViews.Num(); Index++)
289   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
290   Вызывает JsonObject->SetNumberField(TEXT("NetworkId"), Index)
291   Вызывает JsonObject->SetStringField(TEXT("Guid"), *NeuralNetworkSharedMemoryArrayViews[Index].GetPlatformGuidString())
293   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(JsonObject);
294   Вызывает NetworkGuidsArray.Add(JsonValue)
296 Вызывает SharedMemoryConfigObject->SetArrayField(TEXT("NetworkGuids"), NetworkGuidsArray)
298 Объявляет — TArray<TSharedPtr<FJsonValue>> ExperienceContainerObjectsArray;
299 Перебор — for (const FSharedMemoryExperienceContainer& SharedMemoryExperienceContainer : SharedMemoryExperienceContainers)
301   Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
302   Вызывает JsonObject->SetStringField(TEXT("EpisodeStartsGuid"), *SharedMemoryExperienceContainer.EpisodeStarts.GetPlatformGuidString())
303   Вызывает JsonObject->SetStringField(TEXT("EpisodeLengthsGuid"), *SharedMemoryExperienceContainer.EpisodeLengths.GetPlatformGuidString())
304   Вызывает JsonObject->SetStringField(TEXT("EpisodeCompletionModesGuid"), *SharedMemoryExperienceContainer.EpisodeCompletionModes.GetPlatformGuidString())
306   Объявляет — TArray<TSharedPtr<FJsonValue>> EpisodeFinalObservationsGuidsArray;
307   Перебор — for (const TSharedMemoryArrayView<2, float>& EpisodeFinalObservations : SharedMemoryExperienceContainer.EpisodeFinalObservations)
309     Вызывает EpisodeFinalObservationsGuidsArray.Add(MakeShared<FJsonValueString>(*EpisodeFinalObservations.GetPlatformGuidString()))
312   Вызывает JsonObject->SetArrayField(TEXT("EpisodeFinalObservationsGuids"), EpisodeFinalObservationsGuidsArray)
314   Объявляет — TArray<TSharedPtr<FJsonValue>> EpisodeFinalMemoryStatesGuidsArray;
315   Перебор — for (const TSharedMemoryArrayView<2, float>& EpisodeFinalMemoryStates : SharedMemoryExperienceContainer.EpisodeFinalMemoryStates)
317     Вызывает EpisodeFinalMemoryStatesGuidsArray.Add(MakeShared<FJsonValueString>(*EpisodeFinalMemoryStates.GetPlatformGuidString()))
320   Вызывает JsonObject->SetArrayField(TEXT("EpisodeFinalMemoryStatesGuids"), EpisodeFinalMemoryStatesGuidsArray)
322   Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationsGuidsArray;
323   Перебор — for (const TSharedMemoryArrayView<2, float>& Observations : SharedMemoryExperienceContainer.Observations)
325     Вызывает ObservationsGuidsArray.Add(MakeShared<FJsonValueString>(*Observations.GetPlatformGuidString()))
328   Вызывает JsonObject->SetArrayField(TEXT("ObservationsGuids"), ObservationsGuidsArray)
330   Объявляет — TArray<TSharedPtr<FJsonValue>> ActionsGuidsArray;
331   Перебор — for (const TSharedMemoryArrayView<2, float>& Actions : SharedMemoryExperienceContainer.Actions)
333     Вызывает ActionsGuidsArray.Add(MakeShared<FJsonValueString>(*Actions.GetPlatformGuidString()))
336   Вызывает JsonObject->SetArrayField(TEXT("ActionsGuids"), ActionsGuidsArray)
338   Объявляет — TArray<TSharedPtr<FJsonValue>> ActionModifiersGuidsArray;
339   Перебор — for (const TSharedMemoryArrayView<2, float>& ActionModifiers : SharedMemoryExperienceContainer.ActionModifiers)
341     Вызывает ActionModifiersGuidsArray.Add(MakeShared<FJsonValueString>(*ActionModifiers.GetPlatformGuidString()))
344   Вызывает JsonObject->SetArrayField(TEXT("ActionModifiersGuids"), ActionModifiersGuidsArray)
347   Объявляет — TArray<TSharedPtr<FJsonValue>> MemoryStatesGuidsArray;
348   Перебор — for (const TSharedMemoryArrayView<2, float>& MemoryStates : SharedMemoryExperienceContainer.MemoryStates)
350     Вызывает MemoryStatesGuidsArray.Add(MakeShared<FJsonValueString>(*MemoryStates.GetPlatformGuidString()))
353   Вызывает JsonObject->SetArrayField(TEXT("MemoryStatesGuids"), MemoryStatesGuidsArray)
355   Объявляет — TArray<TSharedPtr<FJsonValue>> RewardsGuidsArray;
356   Перебор — for (const TSharedMemoryArrayView<2, float>& Rewards : SharedMemoryExperienceContainer.Rewards)
358     Вызывает RewardsGuidsArray.Add(MakeShared<FJsonValueString>(*Rewards.GetPlatformGuidString()))
361   Вызывает JsonObject->SetArrayField(TEXT("RewardsGuids"), RewardsGuidsArray)
363   Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(JsonObject);
364   Вызывает ExperienceContainerObjectsArray.Add(JsonValue)
366 Вызывает SharedMemoryConfigObject->SetArrayField(TEXT("ReplayBuffers"), ExperienceContainerObjectsArray)
369 Объявляет — FString SharedMemoryConfigString;
370 Объявляет — TSharedRef<TJsonWriter<>> SharedMemoryJsonWriter = TJsonWriterFactory<>::Create(&SharedMemoryConfigString, 0);
371 Вызывает FJsonSerializer::Serialize(SharedMemoryConfigObject, SharedMemoryJsonWriter, true)
372 Вызывает FFileHelper::SaveStringToFile(SharedMemoryConfigString, *(ConfigPath / FString::Printf(TEXT("shared-memory-%s.json"), *Controls.GetPlatformGuidString())))
375 Перебор — for (const auto& Pair : ModelConfigObject->Values)
377   Вызывает DataConfigObject->SetField(Pair.Key, Pair.Value)
380 Объявляет — FString DataConfigString;
381 Объявляет — TSharedRef<TJsonWriter<>> DataJsonWriter = TJsonWriterFactory<>::Create(&DataConfigString, 0);
382 Вызывает FJsonSerializer::Serialize(DataConfigObject, DataJsonWriter, true)
383 Вызывает FFileHelper::SaveStringToFile(DataConfigString, *(ConfigPath / "data-config.json"))
385 Объявляет — FString TrainerConfigString;
386 Объявляет — TSharedRef<TJsonWriter<>> TrainerJsonWriter = TJsonWriterFactory<>::Create(&TrainerConfigString, 0);
387 Вызывает FJsonSerializer::Serialize(TrainerConfigObject, TrainerJsonWriter, true)
388 Вызывает FFileHelper::SaveStringToFile(TrainerConfigString, *(ConfigPath / "trainer-config.json"))
390 Вызывает UE_LOGF(LogLearning, Display, "Wrote Config Files to %ls. Sending Config Signal...", *ConfigPath)
392 Возвращает SharedMemoryTraining::SendConfigSignal(Controls.View, LogSettings)
```

<a id="sym-255803"></a>

## UE::Learning::FSharedMemoryTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 395 · function

```
int32 UE::Learning::FSharedMemoryTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

AST · строки 395–400

```
397 Объявляет — const int32 NetworkId = NeuralNetworkSharedMemoryArrayViews.Num();
398 Вызывает NeuralNetworkSharedMemoryArrayViews.Add(SharedMemory::Allocate<1, uint8>({ Network.GetSnapshotByteNum() }))
399 Возвращает NetworkId
```

<a id="sym-255804"></a>

## UE::Learning::FSharedMemoryTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 402 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 402–423

```
408 Вызывает checkf(Controls.Region, TEXT("ReceiveNetwork: Controls Shared Memory Region is nullptr"))
409 Если (!ensureMsgf(NeuralNetworkSharedMemoryArrayViews.Num() >= NetworkId, TEXT("Network %d has not been added. Call AddNetwork prior to ReceiveNetwork."), NetworkId))
411   Возвращает ETrainerResponse::Unexpected
414 Возвращает SharedMemoryTraining::RecvNetwork( Controls.View, NetworkId, OutNetwork, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NeuralNetworkSharedMemoryArrayViews[NetworkId].View, Timeout, NetworkLock, LogSettings)
```

<a id="sym-255805"></a>

## UE::Learning::FSharedMemoryTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 425 · function

```
TArray<ETrainerResponse> UE::Learning::FSharedMemoryTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks,const ELogSetting LogSettings)
```

AST · строки 425–455

```
431 Вызывает checkf(Controls.Region, TEXT("ReceiveNetworks: Controls Shared Memory Region is nullptr"))
432 Вызывает check(NetworkIds.Num() == Networks.Num())
434 Объявляет — TArray<ETrainerResponse> Responses;
435 Вызывает Responses.Init(ETrainerResponse::Unexpected, NetworkIds.Num())
437 Цикл — for (int32 i = 0; i < NetworkIds.Num(); ++i)
439   Если (!ensureMsgf(NeuralNetworkSharedMemoryArrayViews.Num() >= NetworkIds[i], TEXT("Network %d has not been added. Call AddNetwork prior to ReceiveNetwork."), NetworkIds[i]))
441     Возвращает Responses
444   Записывает в Responses[i] значение SharedMemoryTraining::RecvNetwork( Controls.View, NetworkIds[i], *Networks[i], TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NeuralNetworkSharedMemoryArrayViews[NetworkIds[i]].View, Timeout, NetworkLocks.IsValidIndex(i) ? NetworkLocks[i] : nullptr, LogSettings)
454 Возвращает Responses
```

<a id="sym-255806"></a>

## UE::Learning::FSharedMemoryTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 457 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 457–478

```
463 Вызывает checkf(Controls.Region, TEXT("SendNetwork: Controls Shared Memory Region is nullptr"))
464 Если (!ensureMsgf(NeuralNetworkSharedMemoryArrayViews.Num() >= NetworkId, TEXT("Network %d has not been added. Call AddNetwork prior to SendNetwork."), NetworkId))
466   Возвращает ETrainerResponse::Unexpected
469 Возвращает SharedMemoryTraining::SendNetwork( Controls.View, NetworkId, NeuralNetworkSharedMemoryArrayViews[NetworkId].View, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, Network, Timeout, NetworkLock, LogSettings)
```

<a id="sym-255807"></a>

## UE::Learning::FSharedMemoryTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 480 · function

```
int32 UE::Learning::FSharedMemoryTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

AST · строки 480–543

```
482 Объявляет — FSharedMemoryExperienceContainer ExperienceContainer;
484 Записывает в ExperienceContainer.EpisodeStarts значение SharedMemory::Allocate<1, int32>({ ReplayBuffer.GetMaxEpisodeNum() })
485 Записывает в ExperienceContainer.EpisodeLengths значение SharedMemory::Allocate<1, int32>({ ReplayBuffer.GetMaxEpisodeNum() })
487 Если (ReplayBuffer.HasCompletions())
489   Записывает в ExperienceContainer.EpisodeCompletionModes значение SharedMemory::Allocate<1, ECompletionMode>({ ReplayBuffer.GetMaxEpisodeNum() })
492 Если (ReplayBuffer.HasFinalObservations())
494   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
496     Объявляет — const int32 DimNum = ReplayBuffer.GetEpisodeFinalObservations(Index).Num<1>();
497     Вызывает ExperienceContainer.EpisodeFinalObservations.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxEpisodeNum(), DimNum }))
501 Если (ReplayBuffer.HasFinalMemoryStates())
503   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
505     Объявляет — const int32 DimNum = ReplayBuffer.GetEpisodeFinalMemoryStates(Index).Num<1>();
506     Вызывает ExperienceContainer.EpisodeFinalMemoryStates.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxEpisodeNum(), DimNum }))
510 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
512   Объявляет — const int32 DimNum = ReplayBuffer.GetObservations(Index).Num<1>();
513   Вызывает ExperienceContainer.Observations.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxStepNum(), DimNum }))
516 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionsNum(); Index++)
518   Объявляет — const int32 DimNum = ReplayBuffer.GetActions(Index).Num<1>();
519   Вызывает ExperienceContainer.Actions.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxStepNum(), DimNum }))
522 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionModifiersNum(); Index++)
524   Объявляет — const int32 DimNum = ReplayBuffer.GetActionModifiers(Index).Num<1>();
525   Вызывает ExperienceContainer.ActionModifiers.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxStepNum(), DimNum }))
528 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
530   Объявляет — const int32 DimNum = ReplayBuffer.GetMemoryStates(Index).Num<1>();
531   Вызывает ExperienceContainer.MemoryStates.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxStepNum(), DimNum }))
534 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetRewardsNum(); Index++)
536   Объявляет — const int32 DimNum = ReplayBuffer.GetRewards(Index).Num<1>();
537   Вызывает ExperienceContainer.Rewards.Add(SharedMemory::Allocate<2, float>({ ReplayBuffer.GetMaxStepNum(), DimNum }))
540 Объявляет — const int32 ReplayBufferId = SharedMemoryExperienceContainers.Num();
541 Вызывает SharedMemoryExperienceContainers.Add(ExperienceContainer)
542 Возвращает ReplayBufferId
```

<a id="sym-255808"></a>

## UE::Learning::FSharedMemoryTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 545 · function

```
ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings)
```

AST · строки 545–613

```
547 Вызывает checkf(Controls.Region, TEXT("SendReplayBuffer: Controls Shared Memory Region is nullptr"))
548 Если (!ensureMsgf(SharedMemoryExperienceContainers.Num() >= ReplayBufferId, TEXT("ReplayBuffer %d has not been added. Call AddReplayBuffer prior to SendReplayBuffer."), ReplayBufferId))
550   Возвращает ETrainerResponse::Unexpected
553 Объявляет — TArray<TLearningArrayView<2, float>> EpisodeFinalObservations;
554 Перебор — for (TSharedMemoryArrayView<2, float>& EpisodeFinalObs : SharedMemoryExperienceContainers[ReplayBufferId].EpisodeFinalObservations)
556   Вызывает EpisodeFinalObservations.Add(EpisodeFinalObs.View)
559 Объявляет — TArray<TLearningArrayView<2, float>> EpisodeFinalMemoryStates;
560 Перебор — for (TSharedMemoryArrayView<2, float>& EpisodeFinalMems : SharedMemoryExperienceContainers[ReplayBufferId].EpisodeFinalMemoryStates)
562   Вызывает EpisodeFinalMemoryStates.Add(EpisodeFinalMems.View)
565 Объявляет — TArray<TLearningArrayView<2, float>> Observations;
566 Перебор — for (TSharedMemoryArrayView<2, float>& Obs : SharedMemoryExperienceContainers[ReplayBufferId].Observations)
568   Вызывает Observations.Add(Obs.View)
571 Объявляет — TArray<TLearningArrayView<2, float>> Actions;
572 Перебор — for (TSharedMemoryArrayView<2, float>& Acts : SharedMemoryExperienceContainers[ReplayBufferId].Actions)
574   Вызывает Actions.Add(Acts.View)
577 Объявляет — TArray<TLearningArrayView<2, float>> ActionModifiers;
578 Перебор — for (TSharedMemoryArrayView<2, float>& Mods : SharedMemoryExperienceContainers[ReplayBufferId].ActionModifiers)
580   Вызывает ActionModifiers.Add(Mods.View)
583 Объявляет — TArray<TLearningArrayView<2, float>> MemoryStates;
584 Перебор — for (TSharedMemoryArrayView<2, float>& Mems : SharedMemoryExperienceContainers[ReplayBufferId].MemoryStates)
586   Вызывает MemoryStates.Add(Mems.View)
589 Объявляет — TArray<TLearningArrayView<2, float>> Rewards;
590 Перебор — for (TSharedMemoryArrayView<2, float>& Rews : SharedMemoryExperienceContainers[ReplayBufferId].Rewards)
592   Вызывает Rewards.Add(Rews.View)
595 Объявляет — TLearningArrayView<1, ECompletionMode> EmptyCompletionsArray;
596 Возвращает SharedMemoryTraining::SendExperience( SharedMemoryExperienceContainers[ReplayBufferId].EpisodeStarts.View, SharedMemoryExperienceContainers[ReplayBufferId].EpisodeLengths.View, ReplayBuffer.HasCompletions() ? SharedMemoryExperienceContainers[ReplayBufferId].EpisodeCompletionModes.View : EmptyCompletionsArray, EpisodeFinalObservations, EpisodeFinalMemoryStates, Observations, Actions, ActionModifiers, MemoryStates, Rewards, Controls.View, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, ReplayBufferId, ReplayBuffer, Timeout, LogSettings)
```

<a id="sym-255809"></a>

## UE::Learning::FSharedMemoryTrainer::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 615 · function

```
void UE::Learning::FSharedMemoryTrainer::Deallocate()
```

AST · строки 615–631

```
617 Перебор — for (TSharedMemoryArrayView<1, uint8>& SharedMemoryArrayView : NeuralNetworkSharedMemoryArrayViews)
619   Если (SharedMemoryArrayView.Region != nullptr)
621     Вызывает SharedMemory::Deallocate(SharedMemoryArrayView)
624 Вызывает NeuralNetworkSharedMemoryArrayViews.Empty()
626 Перебор — for (FSharedMemoryExperienceContainer& SharedMemoryExperienceContainer : SharedMemoryExperienceContainers)
628   Вызывает SharedMemoryExperienceContainer.Deallocate()
630 Вызывает SharedMemoryExperienceContainers.Empty()
```

<a id="sym-255810"></a>

## UE::Learning::FSocketTrainerServerProcess::FSocketTrainerServerProcess

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 633 · function

```
UE::Learning::FSocketTrainerServerProcess::FSocketTrainerServerProcess(const FString & TaskName,const FString & CustomTrainerPath,const FString & TrainerFileName,const FString & PythonExecutablePath,const FString & PythonContentPath,const FString & IntermediatePath,const FString & NneCpuContentPath,const TCHAR * IpAddress,const uint32 Port,const float InTimeout,const ESubprocessFlags TrainingProcessFlags,const ELogSetting LogSettings)
```

AST · строки 633–677

```
647 Записывает в Timeout значение InTimeout
649 Вызывает check(FPaths::FileExists(PythonExecutablePath))
650 Вызывает check(FPaths::DirectoryExists(PythonContentPath))
652 Объявляет — IFileManager& FileManager = IFileManager::Get();
654 Объявляет — const FString CommandLineArguments = FString::Printf(TEXT("\"%s\" \"%s\" -p \"%s\" -m \"%s\" \"%s\" --nne-cpu-path \"%s\" Socket \"%s:%i\" \"%s\""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*(PythonContentPath / TEXT("train.py"))), *TaskName, *FileManager.ConvertToAbsolutePathForExternalAppForRead(*CustomTrainerPath), *TrainerFileName, LogSettings == ELogSetting::Normal ? TEXT("-l") : TEXT(""), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*NneCpuContentPath), IpAddress, Port, *FileManager.ConvertToAbsolutePathForExternalAppForRead(*IntermediatePath));
665 Объявляет — bool bLaunched = TrainingProcess.Launch( FileManager.ConvertToAbsolutePathForExternalAppForRead(*PythonExecutablePath), CommandLineArguments, TrainingProcessFlags);
670 Вызывает ensure(bLaunched)
672 Если (PLATFORM_MAC)
675   Вызывает FPlatformProcess::Sleep(1.0f)
```

<a id="sym-255811"></a>

## UE::Learning::FSocketTrainerServerProcess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 679 · function

```
bool UE::Learning::FSocketTrainerServerProcess::IsRunning() const
```

Возвращает результат TrainingProcess.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 679–682

```
681 Возвращает TrainingProcess.IsRunning()
```

<a id="sym-255812"></a>

## UE::Learning::FSocketTrainerServerProcess::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 684 · function

```
bool UE::Learning::FSocketTrainerServerProcess::Wait()
```

AST · строки 684–701

```
686 Объявляет — const float SleepTime = 0.001f;
687 Объявляет — float WaitTime = 0.0f;
689 Цикл с условием — while (TrainingProcess.Update())
691   Вызывает FPlatformProcess::Sleep(SleepTime)
692   Обновляет WaitTime операцией += с SleepTime
694   Если (WaitTime > Timeout)
696     Возвращает false
700 Возвращает true
```

<a id="sym-255813"></a>

## UE::Learning::FSocketTrainerServerProcess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 703 · function

```
void UE::Learning::FSocketTrainerServerProcess::Terminate()
```

Передаёт управление TrainingProcess.Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 703–706

```
705 Вызывает TrainingProcess.Terminate()
```

<a id="sym-255814"></a>

## UE::Learning::FSocketTrainerServerProcess::GetTrainingSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 708 · function

```
FSubprocess * UE::Learning::FSocketTrainerServerProcess::GetTrainingSubprocess()
```

Применяет унарный оператор & к TrainingProcess и возвращает результат.

AST · строки 708–711

```
710 Возвращает &TrainingProcess
```

<a id="sym-255815"></a>

## UE::Learning::FSocketTrainer::FSocketTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 713 · function

```
UE::Learning::FSocketTrainer::FSocketTrainer(ETrainerResponse & OutResponse,const TSharedPtr<FSocketTrainerServerProcess> & ExternalTrainerProcess,const bool bUseExternalTrainerProcess,const TCHAR * IpAddressOrHostname,const uint32 Port,const float InTimeout,const bool IsHostname)
```

AST · строки 713–787

```
722 Записывает в Timeout значение InTimeout
723 Записывает в bUseExternalTrainer значение bUseExternalTrainerProcess
725 Если (ExternalTrainerProcess)
727   Записывает в TrainingProcess значение ExternalTrainerProcess
730 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
731 Вызывает checkf(SocketSubsystem, TEXT("Could not get socket subsystem"))
733 Объявляет — TSharedRef<FInternetAddr> Address = SocketSubsystem->CreateInternetAddr();
734 Вызывает Address->SetPort(Port)
736 Если (IsHostname)
738   Объявляет — FResolveInfo* ResolveInfo = SocketSubsystem->GetHostByName(TCHAR_TO_ANSI(IpAddressOrHostname));
740   Объявляет — const float SleepTime = 0.001f;
741   Объявляет — float WaitTime = 0.0f;
742   Цикл с условием — while (!ResolveInfo->IsComplete())
744     Вызывает FPlatformProcess::Sleep(SleepTime)
745     Обновляет WaitTime операцией += с SleepTime
747     Если (WaitTime > Timeout)
749       Вызывает UE_LOGF(LogLearning, Warning, "Timed-out waiting for DNS...")
750       Выходит из ближайшего цикла или switch — break;
754   Если (ResolveInfo->IsComplete() && ResolveInfo->GetErrorCode() == 0)
756     Объявляет — uint32 Ip;
757     Объявляет — const FInternetAddr& ResolvedAddress = ResolveInfo->GetResolvedAddress();
758     Вызывает ResolvedAddress.GetIp(Ip)
759     Вызывает Address->SetIp(Ip)
761   Иначе
763     Вызывает UE_LOGF(LogLearning, Error, "Unable to resolve hostname %ls. Error code %d...", IpAddressOrHostname, ResolveInfo->GetErrorCode())
764     Записывает в OutResponse значение ETrainerResponse::Unexpected
765     Завершает вызов без значения
768 Иначе
770   Объявляет — bool bIsValid = false;
771   Вызывает Address->SetIp(IpAddressOrHostname, bIsValid)
773   Если (!bIsValid)
775     Вызывает UE_LOGF(LogLearning, Error, "Invalid Ip Address \"%ls\"...", IpAddressOrHostname)
776     Записывает в OutResponse значение ETrainerResponse::Unexpected
777     Завершает вызов без значения
781 Записывает в Socket значение FTcpSocketBuilder(TEXT("LearningTrainerSocket")).AsBlocking().Build()
782 Записывает в OutResponse значение SocketTraining::WaitForConnection( *Socket, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, *Address, Timeout)
```

<a id="sym-255816"></a>

## UE::Learning::FSocketTrainer::~FSocketTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 789 · function

```
UE::Learning::FSocketTrainer::~FSocketTrainer()
```

Передаёт управление Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 789–792

```
791 Вызывает Terminate()
```

<a id="sym-255817"></a>

## UE::Learning::FSocketTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 794 · function

```
bool UE::Learning::FSocketTrainer::IsValid()
```

AST · строки 794–797

```
796 Возвращает bUseExternalTrainer || TrainingProcess != nullptr
```

<a id="sym-255818"></a>

## UE::Learning::FSocketTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 799 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::Wait()
```

AST · строки 799–802

```
801 Возвращает ETrainerResponse::Success
```

<a id="sym-255819"></a>

## UE::Learning::FSocketTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 804 · function

```
bool UE::Learning::FSocketTrainer::HasNetworkOrCompleted()
```

AST · строки 804–807

```
806 Возвращает SocketTraining::HasNetworkOrCompleted(*Socket, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr)
```

<a id="sym-255820"></a>

## UE::Learning::FSocketTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 809 · function

```
void UE::Learning::FSocketTrainer::Terminate()
```

AST · строки 809–816

```
811 Если (Socket)
813   Вызывает Socket->Close()
814   Записывает в Socket значение nullptr
```

<a id="sym-255821"></a>

## UE::Learning::FSocketTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 818 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::SendStop()
```

AST · строки 818–827

```
820 Если (!Socket)
822   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
823   Возвращает ETrainerResponse::Unexpected
826 Возвращает SocketTraining::SendStop(*Socket, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, Timeout)
```

<a id="sym-255822"></a>

## UE::Learning::FSocketTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 829 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings)
```

AST · строки 829–860

```
836 Если (!Socket)
838   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
839   Возвращает ETrainerResponse::Unexpected
843 Перебор — for (const auto& Pair : ModelConfigObject->Values)
845   Вызывает DataConfigObject->SetField(Pair.Key, Pair.Value)
848 Вызывает DataConfigObject->SetObjectField(TEXT("TrainerSettings"), TrainerConfigObject)
850 Объявляет — FString ConfigString;
851 Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&ConfigString, 0);
852 Вызывает FJsonSerializer::Serialize(DataConfigObject, JsonWriter, true)
854 Возвращает SocketTraining::SendConfig( *Socket, ConfigString, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, Timeout, LogSettings)
```

<a id="sym-255823"></a>

## UE::Learning::FSocketTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 862 · function

```
int32 UE::Learning::FSocketTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

AST · строки 862–868

```
864 Объявляет — const int32 NetworkId = NetworkBuffers.Num();
865 Вызывает NetworkBuffers.Add(TLearningArray<1, uint8>())
866 Вызывает NetworkBuffers[NetworkId].SetNumUninitialized({Network.GetSnapshotByteNum()})
867 Возвращает NetworkId
```

<a id="sym-255824"></a>

## UE::Learning::FSocketTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 870 · function

```
TArray<ETrainerResponse> UE::Learning::FSocketTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks,const ELogSetting LogSettings)
```

AST · строки 870–918

```
876 Вызывает check(NetworkIds.Num() == Networks.Num())
878 Объявляет — TArray<ETrainerResponse> Responses;
879 Вызывает Responses.Init(ETrainerResponse::Unexpected, NetworkIds.Num())
881 Если (!Socket)
883   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
884   Возвращает Responses
887 Цикл — for (int32 i = 0; i < NetworkIds.Num(); i++)
889   Если (!ensureMsgf(NetworkBuffers.Num() >= NetworkIds[i], TEXT("Network %d has not been added. Call AddNetwork prior to ReceiveNetwork."), NetworkIds[i]))
891     Записывает в Responses[i] значение ETrainerResponse::Unexpected
892     Переходит к следующей итерации — continue;
895   Записывает в Responses[i] значение SocketTraining::RecvNetwork( *Socket, NetworkIds[i], NetworksVersion, *Networks[i], TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NetworkBuffers[NetworkIds[i]], Timeout, NetworkLocks.IsValidIndex(i) ? NetworkLocks[i] : nullptr, LogSettings)
907 Если (!Responses.Contains(ETrainerResponse::Completed))
909   Объявляет — bool bAllSuccess = Algo::AllOf(Responses, [](const ETrainerResponse& Response) { return Response == ETrainerResponse::Success; });
912   Если (bAllSuccess)
914     Возвращает ReceiveQueuedNetworks(NetworkIds, Networks, NetworkLocks, LogSettings)
917 Возвращает Responses
```

<a id="sym-255825"></a>

## UE::Learning::FSocketTrainer::ReceiveNetworks::__anon581205390102

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 909 · function

```
UE::Learning::FSocketTrainer::ReceiveNetworks::__anon581205390102(const ETrainerResponse& Response)
```

Лямбда AST · строки 909–911

```
909 Захват лямбды — []
910 Возвращает Response == ETrainerResponse::Success
```

<a id="sym-255826"></a>

## UE::Learning::FSocketTrainer::ReceiveQueuedNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 920 · function

```
TArray<ETrainerResponse> UE::Learning::FSocketTrainer::ReceiveQueuedNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks,const ELogSetting LogSettings)
```

AST · строки 920–985

```
926 Вызывает check(NetworkIds.Num() == Networks.Num())
928 Объявляет — TArray<ETrainerResponse> Responses;
929 Вызывает Responses.Init(ETrainerResponse::Unexpected, NetworkIds.Num())
931 Если (!Socket)
933   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
934   Возвращает Responses
937 Вызывает UE_LOGF(LogLearning, Display, "Checking if there is any newer networks... Current version: %d", NetworksVersion)
939 Цикл — for (int32 i = 0; i < NetworkIds.Num(); i++)
941   Если (!ensureMsgf(NetworkBuffers.Num() >= NetworkIds[i], TEXT("Network %d has not been added. Call AddNetwork prior to ReceiveNetwork."), NetworkIds[i]))
943     Записывает в Responses[i] значение ETrainerResponse::Unexpected
944     Переходит к следующей итерации — continue;
948   Объявляет — const float SignalTimeout = 0.0f;
949   Объявляет — ETrainerResponse Response = SocketTraining::RecvNetwork( *Socket, NetworkIds[i], NetworksVersion, *Networks[i], TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NetworkBuffers[NetworkIds[i]], Timeout, NetworkLocks.IsValidIndex(i) ? NetworkLocks[i] : nullptr, LogSettings, SignalTimeout);
962   Если (i == 0 && Response == ETrainerResponse::NetworkSignalTimeout)
964     Вызывает UE_LOGF(LogLearning, Display, "Using the most updated networks version: %d", NetworksVersion)
965     Вызывает Responses.Init(ETrainerResponse::Success, NetworkIds.Num())
966     Возвращает Responses
969   Записывает в Responses[i] значение Response
972 Если (!Responses.Contains(ETrainerResponse::Completed))
974   Объявляет — bool bAllSuccess = Algo::AllOf(Responses, [](const ETrainerResponse& Response) { return Response == ETrainerResponse::Success; });
979   Если (bAllSuccess)
981     Возвращает ReceiveQueuedNetworks(NetworkIds, Networks, NetworkLocks, LogSettings)
984 Возвращает Responses
```

<a id="sym-255827"></a>

## UE::Learning::FSocketTrainer::ReceiveQueuedNetworks::__anon581205390202

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 974 · function

```
UE::Learning::FSocketTrainer::ReceiveQueuedNetworks::__anon581205390202(const ETrainerResponse& Response)
```

Лямбда AST · строки 974–976

```
974 Захват лямбды — []
975 Возвращает Response == ETrainerResponse::Success
```

<a id="sym-255828"></a>

## UE::Learning::FSocketTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 987 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 987–1014

```
993 Если (!Socket)
995   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
996   Возвращает ETrainerResponse::Unexpected
999 Если (!ensureMsgf(NetworkBuffers.Num() >= NetworkId, TEXT("Network %d has not been added. Call AddNetwork prior to ReceiveNetwork."), NetworkId))
1001   Возвращает ETrainerResponse::Unexpected
1004 Возвращает SocketTraining::RecvNetwork( *Socket, NetworkId, NetworksVersion, OutNetwork, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NetworkBuffers[NetworkId], Timeout, NetworkLock, LogSettings)
```

<a id="sym-255829"></a>

## UE::Learning::FSocketTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1016 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 1016–1042

```
1022 Если (!Socket)
1024   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
1025   Возвращает ETrainerResponse::Unexpected
1028 Если (!ensureMsgf(NetworkBuffers.Num() >= NetworkId, TEXT("Network %d has not been added. Call AddNetwork prior to SendNetwork."), NetworkId))
1030   Возвращает ETrainerResponse::Unexpected
1033 Возвращает SocketTraining::SendNetwork( *Socket, NetworkBuffers[NetworkId], TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, NetworkId, Network, Timeout, NetworkLock, LogSettings)
```

<a id="sym-255830"></a>

## UE::Learning::FSocketTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1044 · function

```
int32 UE::Learning::FSocketTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

AST · строки 1044–1048

```
1046 Операция — LastReplayBufferId++
1047 Возвращает LastReplayBufferId
```

<a id="sym-255831"></a>

## UE::Learning::FSocketTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1050 · function

```
ETrainerResponse UE::Learning::FSocketTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings)
```

AST · строки 1050–1071

```
1052 Если (!Socket)
1054   Вызывает UE_LOGF(LogLearning, Error, "Training socket is nullptr")
1055   Возвращает ETrainerResponse::Unexpected
1058 Если (!ensureMsgf(ReplayBufferId <= LastReplayBufferId, TEXT("ReplayBuffer %d has not been added. Call AddReplayBuffer prior to SendReplayBuffer."), ReplayBufferId))
1060   Возвращает ETrainerResponse::Unexpected
1063 Возвращает SocketTraining::SendExperience( *Socket, NetworksVersion, ReplayBufferId, ReplayBuffer, TrainingProcess.IsValid() ? TrainingProcess->GetTrainingSubprocess() : nullptr, Timeout, LogSettings)
```

<a id="sym-255832"></a>

## UE::Learning::FFileTrainer::FFileTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1073 · function

```
UE::Learning::FFileTrainer::FFileTrainer(const FString & InIntermediatePath,ETrainerExportFlags InExportFlags)
```

AST · строки 1073–1078

```
1075 Записывает в IntermediatePath значение InIntermediatePath
1076 Записывает в FileSaveDirectory значение IntermediatePath / TEXT("TrainingMaterials") / FDateTime::Now().ToString(TEXT("%Y%m%d%H%M%S"))
1077 Записывает в ExportFlags значение InExportFlags
```

<a id="sym-255833"></a>

## UE::Learning::FFileTrainer::~FFileTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1080 · function

```
UE::Learning::FFileTrainer::~FFileTrainer()
```

AST · строки 1080–1080

```
1080 Пустое тело функции.
```

<a id="sym-255834"></a>

## UE::Learning::FFileTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1082 · function

```
ETrainerResponse UE::Learning::FFileTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings)
```

AST · строки 1082–1126

```
1088 Объявляет — IFileManager& FileManager = IFileManager::Get();
1091 Вызывает TrainerConfigObject->SetStringField(TEXT("TempDirectory"), *FileManager.ConvertToAbsolutePathForExternalAppForRead(*IntermediatePath))
1093 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1095 Если (EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::ReplayBuffers))
1097   Объявляет — const FString ReplayBuffersDir = FileSaveDirectory / TEXT("ReplayBuffers");
1098   Вызывает PlatformFile.CreateDirectoryTree(*ReplayBuffersDir)
1099   Объявляет — FString DataConfigString;
1100   Объявляет — TSharedRef<TJsonWriter<>> DataJsonWriter = TJsonWriterFactory<>::Create(&DataConfigString, 0);
1101   Вызывает FJsonSerializer::Serialize(DataConfigObject, DataJsonWriter, true)
1102   Вызывает FFileHelper::SaveStringToFile(DataConfigString, *(ReplayBuffersDir / "data-config.json"))
1105 Если (EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::Networks))
1107   Объявляет — const FString NetworksDir = FileSaveDirectory / TEXT("Networks");
1108   Вызывает PlatformFile.CreateDirectoryTree(*NetworksDir)
1109   Объявляет — FString ModelConfigString;
1110   Объявляет — TSharedRef<TJsonWriter<>> ModelJsonWriter = TJsonWriterFactory<>::Create(&ModelConfigString, 0);
1111   Вызывает FJsonSerializer::Serialize(ModelConfigObject, ModelJsonWriter, true)
1112   Вызывает FFileHelper::SaveStringToFile(ModelConfigString, *(NetworksDir / "model-config.json"))
1115 Если (EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::TrainerConfig))
1117   Объявляет — FString TrainerConfigString;
1118   Объявляет — TSharedRef<TJsonWriter<>> TrainerJsonWriter = TJsonWriterFactory<>::Create(&TrainerConfigString, 0);
1119   Вызывает FJsonSerializer::Serialize(TrainerConfigObject, TrainerJsonWriter, true)
1120   Вызывает FFileHelper::SaveStringToFile(TrainerConfigString, *(FileSaveDirectory / "trainer-config.json"))
1123 Вызывает UE_LOGF(LogLearning, Display, "FileTrainer: wrote config files to %ls.", *IntermediatePath)
1125 Возвращает ETrainerResponse::Success
```

<a id="sym-255835"></a>

## UE::Learning::FFileTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1128 · function

```
int32 UE::Learning::FFileTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

AST · строки 1128–1133

```
1130 Объявляет — const int32 Id = NetworksCount;
1131 Операция — NetworksCount++
1132 Возвращает Id
```

<a id="sym-255836"></a>

## UE::Learning::FFileTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1135 · function

```
ETrainerResponse UE::Learning::FFileTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 1135–1187

```
1141 Если (!EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::Networks))
1143   Возвращает ETrainerResponse::Success
1146 Если (!ensureMsgf(NetworksCount > NetworkId, TEXT("Network %d has not been added. Call AddNetwork prior to SendNetwork."), NetworkId))
1148   Возвращает ETrainerResponse::Unexpected
1151 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
1152 Объявляет — const FString NetworksDir = FileSaveDirectory / TEXT("Networks");
1153 Вызывает FileManager.CreateDirectoryTree(*NetworksDir)
1155 Объявляет — const int32 ByteNum = Network.GetSnapshotByteNum();
1156 Объявляет — TLearningArray<1, uint8> Snapshot;
1157 Вызывает Snapshot.SetNumUninitialized({ ByteNum })
1159 Объявляет — FScopeNullableReadLock ScopeLock(NetworkLock);
1160 Вызывает Network.SaveToSnapshot(MakeArrayView(Snapshot.GetData(), Snapshot.Num()))
1162 Объявляет — const FString Base = FString::Printf(TEXT("network_%d"), NetworkId);
1163 Объявляет — const FString BinPath = NetworksDir / (Base + TEXT(".bin"));
1164 Объявляет — const FString TmpPath = BinPath + TEXT(".tmp");
1166 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*TmpPath));
1167 Если (!FileWriter)
1169   Возвращает ETrainerResponse::Unexpected
1172 Вызывает FileWriter->Serialize(Snapshot.GetData(), Snapshot.Num())
1173 Вызывает FileWriter->Close()
1175 Если (!FileManager.MoveFile(*BinPath, *TmpPath))
1177   Вызывает FileManager.DeleteFile(*TmpPath)
1178   Возвращает ETrainerResponse::Unexpected
1181 Если (LogSettings != ELogSetting::Silent)
1183   Вызывает UE_LOGF(LogLearning, Display, "FileTrainer: saved network %d snapshot to %ls", NetworkId, *BinPath)
1186 Возвращает ETrainerResponse::Success
```

<a id="sym-255837"></a>

## UE::Learning::FFileTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1189 · function

```
int32 UE::Learning::FFileTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

AST · строки 1189–1193

```
1191 Объявляет — const int32 Id = ReplayBufferCount++;
1192 Возвращает Id
```

<a id="sym-255838"></a>

## UE::Learning::FFileTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningExternalTrainer.cpp, строка 1195 · function

```
ETrainerResponse UE::Learning::FFileTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings)
```

AST · строки 1195–1254

```
1197 Если (!EnumHasAnyFlags(ExportFlags, ETrainerExportFlags::ReplayBuffers))
1199   Возвращает ETrainerResponse::Success
1202 Если (ReplayBufferId < 0)
1204   Возвращает ETrainerResponse::Unexpected
1207 Объявляет — IPlatformFile& FileManager = FPlatformFileManager::Get().GetPlatformFile();
1208 Вызывает FileManager.CreateDirectoryTree(*FileSaveDirectory)
1210 Объявляет — const FString BinPath = FileSaveDirectory / TEXT("ReplayBuffers") / FString::Printf(TEXT("replaybuffer_%d.bin"), ReplayBufferId);
1211 Объявляет — const FString TempPath = BinPath + TEXT(".tmp");
1213 Объявляет — TUniquePtr<FArchive> FileWriter(IFileManager::Get().CreateFileWriter(*TempPath));
1214 Если (!FileWriter)
1216   Возвращает ETrainerResponse::Unexpected
1219 Вызывает FileWriter->Serialize((void*)&ReplayBufferId, sizeof(int32))
1221 Объявляет — const int32 EpisodeNum = ReplayBuffer.GetEpisodeNum();
1222 Вызывает FileWriter->Serialize((void*)&EpisodeNum, sizeof(int32))
1224 Объявляет — const int32 StepNum = ReplayBuffer.GetStepNum();
1225 Вызывает FileWriter->Serialize((void*)&StepNum, sizeof(int32))
1227 Вызывает FileWriter->Serialize((void*)ReplayBuffer.GetEpisodeStarts().GetData(), sizeof(int32) * ReplayBuffer.GetEpisodeStarts().Num())
1228 Вызывает FileWriter->Serialize((void*)ReplayBuffer.GetEpisodeLengths().GetData(), sizeof(int32) * ReplayBuffer.GetEpisodeLengths().Num())
1230 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
1232   Вызывает FileWriter->Serialize((void*)ReplayBuffer.GetObservations(Index).GetData(), ReplayBuffer.GetObservations(Index).Num() * sizeof(float))
1235 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionsNum(); Index++)
1237   Вызывает FileWriter->Serialize((void*)ReplayBuffer.GetActions(Index).GetData(), ReplayBuffer.GetActions(Index).Num() * sizeof(float))
1240 Вызывает FileWriter->Close()
1242 Если (!FileManager.MoveFile(*BinPath, *TempPath))
1244   Вызывает FileManager.DeleteFile(*TempPath)
1245   Возвращает ETrainerResponse::Unexpected
1248 Если (LogSettings != ELogSetting::Silent)
1250   Вызывает UE_LOGF(LogLearning, Display, "FileTrainer: wrote replay buffer (%d eps, %d steps) to %ls", ReplayBuffer.GetEpisodeNum(), ReplayBuffer.GetStepNum(), *BinPath)
1253 Возвращает ETrainerResponse::Success
```

<a id="sym-255839"></a>

## ULearningSocketPPOTrainerServerCommandlet::ULearningSocketPPOTrainerServerCommandlet

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningPPOTrainer.cpp, строка 32 · function

```
ULearningSocketPPOTrainerServerCommandlet::ULearningSocketPPOTrainerServerCommandlet(const FObjectInitializer & ObjectInitializer)
```

AST · строки 32–34

```
33 Инициализирует — : Super(ObjectInitializer)
34 Пустое тело функции.
```

<a id="sym-255840"></a>

## ULearningSocketPPOTrainerServerCommandlet::Main

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningPPOTrainer.cpp, строка 36 · function

```
int32 ULearningSocketPPOTrainerServerCommandlet::Main(const FString & Commandline)
```

AST · строки 36–115

```
38 Вызывает UE_LOGF(LogLearning, Display, "Running PPO Training Server Commandlet...")
40 Ветка препроцессора — #if WITH_EDITOR
41   Объявляет — TArray<FString> Tokens;
42   Объявляет — TArray<FString> Switches;
43   Объявляет — TMap<FString, FString> Params;
45   Вызывает UCommandlet::ParseCommandLine(*Commandline, Tokens, Switches, Params)
47   Объявляет — const FString* PythonExecutiblePathParam = Params.Find(TEXT("PythonExecutiblePath"));
48   Объявляет — const FString* PythonContentPathParam = Params.Find(TEXT("PythonContentPath"));
49   Объявляет — const FString* IntermediatePathParam = Params.Find(TEXT("IntermediatePath"));
50   Объявляет — const FString* IpAddressParam = Params.Find(TEXT("IpAddress"));
51   Объявляет — const FString* PortParam = Params.Find(TEXT("Port"));
52   Объявляет — const FString* LogSettingsParam = Params.Find(TEXT("LogSettings"));
54   Объявляет — const FString PythonExecutiblePath = PythonExecutiblePathParam ? *PythonExecutiblePathParam : UE::Learning::Trainer::GetPythonExecutablePath(FPaths::ProjectIntermediateDir());
55   Объявляет — const FString PythonContentPath = PythonContentPathParam ? *PythonContentPathParam : UE::Learning::Trainer::GetPythonContentPath(FPaths::EngineDir());
56   Объявляет — const FString IntermediatePath = IntermediatePathParam ? *IntermediatePathParam : UE::Learning::Trainer::GetIntermediatePath(FPaths::ProjectIntermediateDir());
58   Объявляет — const TCHAR* IpAddress = IpAddressParam ? *(*IpAddressParam) : UE::Learning::Trainer::DefaultIp;
59   Объявляет — const uint32 Port = PortParam ? FCString::Atoi(*(*PortParam)) : UE::Learning::Trainer::DefaultPort;
61   Объявляет — UE::Learning::ELogSetting LogSettings = UE::Learning::ELogSetting::Normal;
62   Если (LogSettingsParam)
64     Если (*LogSettingsParam == TEXT("Normal"))
66       Записывает в LogSettings значение UE::Learning::ELogSetting::Normal
68     Иначе
68       Если (*LogSettingsParam == TEXT("Silent"))
70         Записывает в LogSettings значение UE::Learning::ELogSetting::Silent
72       Иначе
74         Вызывает checkNoEntry()
75         Возвращает 1
79   Объявляет — const FString* NneCpuPathParam = Params.Find(TEXT("NneCpuPath"));
80   Объявляет — const FString NneCpuContentPath = NneCpuPathParam ? *NneCpuPathParam : UE::Learning::Trainer::GetNneCpuContentPath();
82   Вызывает UE_LOGF(LogLearning, Display, "---  PPO Training Server Arguments ---")
83   Вызывает UE_LOGF(LogLearning, Display, "PythonExecutiblePath: %ls", *PythonExecutiblePath)
84   Вызывает UE_LOGF(LogLearning, Display, "PythonContentPath: %ls", *PythonContentPath)
85   Вызывает UE_LOGF(LogLearning, Display, "IntermediatePath: %ls", *IntermediatePath)
86   Вызывает UE_LOGF(LogLearning, Display, "NneCpuContentPath: %ls", *NneCpuContentPath)
87   Вызывает UE_LOGF(LogLearning, Display, "IpAddress: %ls", IpAddress)
88   Вызывает UE_LOGF(LogLearning, Display, "Port: %i", Port)
89   Вызывает UE_LOGF(LogLearning, Display, "LogSettings: %ls", LogSettings == UE::Learning::ELogSetting::Normal ? TEXT("Normal") : TEXT("Silent"))
91   Объявляет — UE::Learning::FSocketTrainerServerProcess ServerProcess( TEXT("Training"), UE::Learning::Trainer::GetProjectPythonContentPath(), TEXT("learning_core.train_ppo"), PythonExecutiblePath, PythonContentPath, IntermediatePath, NneCpuContentPath, IpAddress, Port, UE::Learning::Trainer::DefaultTimeout, UE::Learning::ESubprocessFlags::None, LogSettings);
105   Цикл с условием — while (ServerProcess.IsRunning())
107     Вызывает FPlatformProcess::Sleep(0.01f)
110   Ветка препроцессора — #else
111     Вызывает checkNoEntry()
114 Возвращает 0
```

<a id="sym-255841"></a>

## UE::Learning::PPOTrainer::Train

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningPPOTrainer.cpp, строка 119 · function

```
ETrainerResponse UE::Learning::PPOTrainer::Train(IExternalTrainer * ExternalTrainer,FReplayBuffer & ReplayBuffer,FEpisodeBuffer & EpisodeBuffer,FResetInstanceBuffer & ResetBuffer,ULearningNeuralNetworkData & PolicyNetwork,ULearningNeuralNetworkData & CriticNetwork,ULearningNeuralNetworkData & EncoderNetwork,ULearningNeuralNetworkData & DecoderNetwork,TLearningArrayView<2,float> ObservationVectorBuffer,TLearningArrayView<2,float> ActionVectorBuffer,TLearningArrayView<2,float> PreEvaluationMemoryStateVectorBuffer,TLearningArrayView<2,float> MemoryStateVectorBuffer,TLearningArrayView<1,float> RewardBuffer,TLearningArrayView<1,ECompletionMode> CompletionBuffer,TLearningArrayView<1,ECompletionMode> EpisodeCompletionBuffer,TLearningArrayView<1,ECompletionMode> AllCompletionBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TFunctionRef<void (const FIndexSet Instances)> ObservationFunction,const TFunctionRef<void (const FIndexSet Instances)> PolicyFunction,const TFunctionRef<void (const FIndexSet Instances)> ActionFunction,const TFunctionRef<void (const FIndexSet Instances)> UpdateFunction,const TFunctionRef<void (const FIndexSet Instances)> RewardFunction,const TFunctionRef<void (const FIndexSet Instances)> CompletionFunction,const FIndexSet Instances,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement,const FPPOTrainerTrainingSettings & TrainerSettings,TAtomic<bool> * bRequestTrainingStopSignal,FRWLock * PolicyNetworkLock,FRWLock * CriticNetworkLock,FRWLock * EncoderNetworkLock,FRWLock * DecoderNetworkLock,TAtomic<bool> * bPolicyNetworkUpdatedSignal,TAtomic<bool> * bCriticNetworkUpdatedSignal,TAtomic<bool> * bEncoderNetworkUpdatedSignal,TAtomic<bool> * bDecoderNetworkUpdatedSignal,const ELogSetting LogSettings)
```

AST · строки 119–556

```
160 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Learning::PPOTrainer::Train)
162 Объявляет — ETrainerResponse Response = ETrainerResponse::Success;
164 Если (LogSettings != ELogSetting::Silent)
166   Вызывает UE_LOGF(LogLearning, Display, "Sending initial Policy...")
169 Объявляет — const int32 PolicyNetworkId = ExternalTrainer->AddNetwork(PolicyNetwork);
170 Объявляет — const int32 CriticNetworkId = ExternalTrainer->AddNetwork(CriticNetwork);
171 Объявляет — const int32 EncoderNetworkId = ExternalTrainer->AddNetwork(EncoderNetwork);
172 Объявляет — const int32 DecoderNetworkId = ExternalTrainer->AddNetwork(DecoderNetwork);
173 Объявляет — const int32 ReplayBufferId = ExternalTrainer->AddReplayBuffer(ReplayBuffer);
175 Объявляет — const int32 ObservationVectorDimensionNum = ReplayBuffer.GetObservations(0).Num<1>();
176 Объявляет — const int32 ActionVectorDimensionNum = ReplayBuffer.GetActions(0).Num<1>();
177 Объявляет — const int32 MemoryStateVectorDimensionNum = ReplayBuffer.GetMemoryStates(0).Num<1>();
180 Объявляет — TSharedRef<FJsonObject> DataConfigObject = MakeShared<FJsonObject>();
182 Объявляет — const int32 ObservationSchemaId = 0;
183 Объявляет — const int32 ActionSchemaId = 0;
186 Объявляет — TArray<TSharedPtr<FJsonValue>> ReplayBufferObjects;
187 Объявляет — TSharedRef<FJsonValueObject> ReplayBufferJsonValue = MakeShared<FJsonValueObject>(ReplayBuffer.AsJsonConfig(ReplayBufferId));
188 Вызывает ReplayBufferObjects.Add(ReplayBufferJsonValue)
189 Вызывает DataConfigObject->SetArrayField(TEXT("ReplayBuffers"), ReplayBufferObjects)
192 Объявляет — TSharedPtr<FJsonObject> SchemasObject = MakeShared<FJsonObject>();
195 Объявляет — TArray<TSharedPtr<FJsonValue>> ObservationSchemaObjects;
198 Объявляет — TSharedPtr<FJsonObject> ObservationSchemaObject = MakeShared<FJsonObject>();
199 Вызывает ObservationSchemaObject->SetNumberField(TEXT("Id"), ObservationSchemaId)
200 Вызывает ObservationSchemaObject->SetStringField(TEXT("Name"), "Default")
201 Вызывает ObservationSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertObservationSchemaToJSON(ObservationSchema, ObservationSchemaElement))
204 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ObservationSchemaObject);
205 Вызывает ObservationSchemaObjects.Add(JsonValue)
207 Вызывает SchemasObject->SetArrayField(TEXT("Observations"), ObservationSchemaObjects)
210 Объявляет — TArray<TSharedPtr<FJsonValue>> ActionSchemaObjects;
213 Объявляет — TSharedPtr<FJsonObject> ActionSchemaObject = MakeShared<FJsonObject>();
214 Вызывает ActionSchemaObject->SetNumberField(TEXT("Id"), ActionSchemaId)
215 Вызывает ActionSchemaObject->SetStringField(TEXT("Name"), "Default")
216 Вызывает ActionSchemaObject->SetObjectField(TEXT("Schema"), UE::Learning::Trainer::ConvertActionSchemaToJSON(ActionSchema, ActionSchemaElement))
219 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(ActionSchemaObject);
220 Вызывает ActionSchemaObjects.Add(JsonValue)
222 Вызывает SchemasObject->SetArrayField(TEXT("Actions"), ActionSchemaObjects)
224 Вызывает DataConfigObject->SetObjectField(TEXT("Schemas"), SchemasObject)
227 Объявляет — TSharedRef<FJsonObject> ModelConfigObject = MakeShared<FJsonObject>();
229 Объявляет — TArray<TSharedPtr<FJsonValue>> NetworkObjects;
233 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
234 Вызывает NetworkObject->SetNumberField(TEXT("Id"), PolicyNetworkId)
235 Вызывает NetworkObject->SetStringField(TEXT("Name"), "Policy")
236 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), PolicyNetwork.GetSnapshotByteNum())
238 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
239 Вызывает NetworkObjects.Add(JsonValue)
244 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
245 Вызывает NetworkObject->SetNumberField(TEXT("Id"), CriticNetworkId)
246 Вызывает NetworkObject->SetStringField(TEXT("Name"), "Critic")
247 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), CriticNetwork.GetSnapshotByteNum())
248 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
250 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
251 Вызывает NetworkObjects.Add(JsonValue)
256 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
257 Вызывает NetworkObject->SetNumberField(TEXT("Id"), EncoderNetworkId)
258 Вызывает NetworkObject->SetStringField(TEXT("Name"), "Encoder")
259 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), EncoderNetwork.GetSnapshotByteNum())
260 Вызывает NetworkObject->SetNumberField(TEXT("InputSchemaId"), ObservationSchemaId)
262 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
263 Вызывает NetworkObjects.Add(JsonValue)
268 Объявляет — TSharedPtr<FJsonObject> NetworkObject = MakeShared<FJsonObject>();
269 Вызывает NetworkObject->SetNumberField(TEXT("Id"), DecoderNetworkId)
270 Вызывает NetworkObject->SetStringField(TEXT("Name"), "Decoder")
271 Вызывает NetworkObject->SetNumberField(TEXT("MaxByteNum"), DecoderNetwork.GetSnapshotByteNum())
272 Вызывает NetworkObject->SetNumberField(TEXT("OutputSchemaId"), ActionSchemaId)
274 Объявляет — TSharedRef<FJsonValueObject> JsonValue = MakeShared<FJsonValueObject>(NetworkObject);
275 Вызывает NetworkObjects.Add(JsonValue)
278 Вызывает ModelConfigObject->SetArrayField(TEXT("Networks"), NetworkObjects)
281 Объявляет — TSharedRef<FJsonObject> TrainingConfigObject = MakeShared<FJsonObject>();
283 Вызывает TrainingConfigObject->SetStringField(TEXT("TaskName"), TEXT("Training"))
284 Вызывает TrainingConfigObject->SetStringField(TEXT("TrainerMethod"), TEXT("PPO"))
285 Вызывает TrainingConfigObject->SetStringField(TEXT("TimeStamp"), *FDateTime::Now().ToFormattedString(TEXT("%Y-%m-%d_%H-%M-%S")))
287 Вызывает TrainingConfigObject->SetNumberField(TEXT("IterationNum"), TrainerSettings.IterationNum)
288 Вызывает TrainingConfigObject->SetNumberField(TEXT("LearningRatePolicy"), TrainerSettings.LearningRatePolicy)
289 Вызывает TrainingConfigObject->SetNumberField(TEXT("LearningRateCritic"), TrainerSettings.LearningRateCritic)
290 Вызывает TrainingConfigObject->SetNumberField(TEXT("LearningRateDecay"), TrainerSettings.LearningRateDecay)
291 Вызывает TrainingConfigObject->SetNumberField(TEXT("WeightDecay"), TrainerSettings.WeightDecay)
292 Вызывает TrainingConfigObject->SetNumberField(TEXT("PolicyBatchSize"), TrainerSettings.PolicyBatchSize)
293 Вызывает TrainingConfigObject->SetNumberField(TEXT("CriticBatchSize"), TrainerSettings.CriticBatchSize)
294 Вызывает TrainingConfigObject->SetNumberField(TEXT("PolicyWindow"), TrainerSettings.PolicyWindow)
295 Вызывает TrainingConfigObject->SetNumberField(TEXT("IterationsPerGather"), TrainerSettings.IterationsPerGather)
296 Вызывает TrainingConfigObject->SetNumberField(TEXT("CriticWarmupIterations"), TrainerSettings.CriticWarmupIterations)
297 Вызывает TrainingConfigObject->SetNumberField(TEXT("EpsilonClip"), TrainerSettings.EpsilonClip)
298 Вызывает TrainingConfigObject->SetNumberField(TEXT("ActionSurrogateWeight"), TrainerSettings.ActionSurrogateWeight)
299 Вызывает TrainingConfigObject->SetNumberField(TEXT("ActionRegularizationWeight"), TrainerSettings.ActionRegularizationWeight)
300 Вызывает TrainingConfigObject->SetNumberField(TEXT("ActionEntropyWeight"), TrainerSettings.ActionEntropyWeight)
301 Вызывает TrainingConfigObject->SetNumberField(TEXT("ReturnRegularizationWeight"), TrainerSettings.ReturnRegularizationWeight)
302 Вызывает TrainingConfigObject->SetNumberField(TEXT("GaeLambda"), TrainerSettings.GaeLambda)
303 Вызывает TrainingConfigObject->SetBoolField(TEXT("AdvantageNormalization"), TrainerSettings.bAdvantageNormalization)
304 Вызывает TrainingConfigObject->SetNumberField(TEXT("AdvantageMin"), TrainerSettings.AdvantageMin)
305 Вызывает TrainingConfigObject->SetNumberField(TEXT("AdvantageMax"), TrainerSettings.AdvantageMax)
306 Вызывает TrainingConfigObject->SetBoolField(TEXT("UseGradNormMaxClipping"), TrainerSettings.bUseGradNormMaxClipping)
307 Вызывает TrainingConfigObject->SetNumberField(TEXT("GradNormMax"), TrainerSettings.GradNormMax)
308 Вызывает TrainingConfigObject->SetNumberField(TEXT("TrimEpisodeStartStepNum"), TrainerSettings.TrimEpisodeStartStepNum)
309 Вызывает TrainingConfigObject->SetNumberField(TEXT("TrimEpisodeEndStepNum"), TrainerSettings.TrimEpisodeEndStepNum)
310 Вызывает TrainingConfigObject->SetNumberField(TEXT("Seed"), TrainerSettings.Seed)
311 Вызывает TrainingConfigObject->SetNumberField(TEXT("DiscountFactor"), TrainerSettings.DiscountFactor)
312 Вызывает TrainingConfigObject->SetStringField(TEXT("Device"), UE::Learning::Trainer::GetDeviceString(TrainerSettings.Device))
313 Вызывает TrainingConfigObject->SetBoolField(TEXT("UseTensorBoard"), TrainerSettings.bUseTensorboard)
314 Вызывает TrainingConfigObject->SetBoolField(TEXT("SaveSnapshots"), TrainerSettings.bSaveSnapshots)
316 Вызывает ExternalTrainer->SendConfigs(DataConfigObject, ModelConfigObject, TrainingConfigObject, LogSettings)
318 Записывает в Response значение ExternalTrainer->SendNetwork(PolicyNetworkId, PolicyNetwork, PolicyNetworkLock)
320 Если (Response != ETrainerResponse::Success)
322   Если (LogSettings != ELogSetting::Silent)
324     Вызывает UE_LOGF(LogLearning, Error, "Error sending initial policy to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
327   Вызывает ExternalTrainer->Terminate()
328   Возвращает Response
333 Если (LogSettings != ELogSetting::Silent)
335   Вызывает UE_LOGF(LogLearning, Display, "Sending initial Critic...")
338 Записывает в Response значение ExternalTrainer->SendNetwork(CriticNetworkId, CriticNetwork, CriticNetworkLock)
340 Если (Response != ETrainerResponse::Success)
342   Если (LogSettings != ELogSetting::Silent)
344     Вызывает UE_LOGF(LogLearning, Error, "Error sending initial critic to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
347   Вызывает ExternalTrainer->Terminate()
348   Возвращает Response
353 Если (LogSettings != ELogSetting::Silent)
355   Вызывает UE_LOGF(LogLearning, Display, "Sending initial Encoder...")
358 Записывает в Response значение ExternalTrainer->SendNetwork(EncoderNetworkId, EncoderNetwork, EncoderNetworkLock)
360 Если (Response != ETrainerResponse::Success)
362   Если (LogSettings != ELogSetting::Silent)
364     Вызывает UE_LOGF(LogLearning, Error, "Error sending initial encoder to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
367   Вызывает ExternalTrainer->Terminate()
368   Возвращает Response
373 Если (LogSettings != ELogSetting::Silent)
375   Вызывает UE_LOGF(LogLearning, Display, "Sending initial Decoder...")
378 Записывает в Response значение ExternalTrainer->SendNetwork(DecoderNetworkId, DecoderNetwork, DecoderNetworkLock)
380 Если (Response != ETrainerResponse::Success)
382   Если (LogSettings != ELogSetting::Silent)
384     Вызывает UE_LOGF(LogLearning, Error, "Error sending initial decoder to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
387   Вызывает ExternalTrainer->Terminate()
388   Возвращает Response
392 Цикл с условием — while (true)
394   Если (bRequestTrainingStopSignal && (*bRequestTrainingStopSignal))
396     Записывает в *bRequestTrainingStopSignal значение false
398     Если (LogSettings != ELogSetting::Silent)
400       Вызывает UE_LOGF(LogLearning, Display, "Stopping Training...")
403     Записывает в Response значение ExternalTrainer->SendStop()
405     Если (Response != ETrainerResponse::Success)
407       Если (LogSettings != ELogSetting::Silent)
409         Вызывает UE_LOGF(LogLearning, Error, "Error sending stop signal to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
412       Вызывает ExternalTrainer->Terminate()
413       Возвращает Response
416     Выходит из ближайшего цикла или switch — break;
418   Иначе
420     Вызывает Experience::GatherExperienceUntilReplayBufferFull( ReplayBuffer, EpisodeBuffer, ResetBuffer, { ObservationVectorBuffer }, { ActionVectorBuffer}, { PreEvaluationMemoryStateVectorBuffer }, { MemoryStateVectorBuffer }, { RewardBuffer }, CompletionBuffer, EpisodeCompletionBuffer, AllCompletionBuffer, ResetFunction, { ObservationFunction }, { PolicyFunction }, { ActionFunction }, { UpdateFunction }, { RewardFunction }, CompletionFunction, Instances)
441     Записывает в Response значение ExternalTrainer->SendReplayBuffer(ReplayBufferId, ReplayBuffer)
443     Если (Response != ETrainerResponse::Success)
445       Если (LogSettings != ELogSetting::Silent)
447         Вызывает UE_LOGF(LogLearning, Error, "Error sending replay buffer to trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
450       Вызывает ExternalTrainer->Terminate()
451       Возвращает Response
457   Записывает в Response значение ExternalTrainer->ReceiveNetwork(PolicyNetworkId, PolicyNetwork, PolicyNetworkLock)
459   Если (Response == ETrainerResponse::Completed)
461     Если (LogSettings != ELogSetting::Silent)
463       Вызывает UE_LOGF(LogLearning, Display, "Trainer completed training.")
465     Выходит из ближайшего цикла или switch — break;
467   Иначе
467     Если (Response != ETrainerResponse::Success)
469       Если (LogSettings != ELogSetting::Silent)
471         Вызывает UE_LOGF(LogLearning, Error, "Error receiving policy from trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
473       Выходит из ближайшего цикла или switch — break;
476   Если (bPolicyNetworkUpdatedSignal)
478     Записывает в *bPolicyNetworkUpdatedSignal значение true
483   Записывает в Response значение ExternalTrainer->ReceiveNetwork(CriticNetworkId, CriticNetwork, CriticNetworkLock)
485   Если (Response != ETrainerResponse::Success)
487     Если (LogSettings != ELogSetting::Silent)
489       Вызывает UE_LOGF(LogLearning, Error, "Error receiving critic from trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
491     Выходит из ближайшего цикла или switch — break;
494   Если (bCriticNetworkUpdatedSignal)
496     Записывает в *bCriticNetworkUpdatedSignal значение true
501   Записывает в Response значение ExternalTrainer->ReceiveNetwork(EncoderNetworkId, EncoderNetwork, EncoderNetworkLock)
503   Если (Response != ETrainerResponse::Success)
505     Если (LogSettings != ELogSetting::Silent)
507       Вызывает UE_LOGF(LogLearning, Error, "Error receiving encoder from trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
509     Выходит из ближайшего цикла или switch — break;
512   Если (bEncoderNetworkUpdatedSignal)
514     Записывает в *bEncoderNetworkUpdatedSignal значение true
519   Записывает в Response значение ExternalTrainer->ReceiveNetwork(DecoderNetworkId, DecoderNetwork, DecoderNetworkLock)
521   Если (Response != ETrainerResponse::Success)
523     Если (LogSettings != ELogSetting::Silent)
525       Вызывает UE_LOGF(LogLearning, Error, "Error receiving decoder from trainer: %ls. Check log for errors.", Trainer::GetResponseString(Response))
527     Выходит из ближайшего цикла или switch — break;
530   Если (bDecoderNetworkUpdatedSignal)
532     Записывает в *bDecoderNetworkUpdatedSignal значение true
538 Записывает в Response значение ExternalTrainer->Wait()
540 Если (Response != ETrainerResponse::Success)
542   Если (LogSettings != ELogSetting::Silent)
544     Вызывает UE_LOGF(LogLearning, Error, "Error waiting for trainer to exit: %ls. Check log for errors.", Trainer::GetResponseString(Response))
548 Вызывает ExternalTrainer->Terminate()
550 Если (LogSettings != ELogSetting::Silent)
552   Вызывает UE_LOGF(LogLearning, Display, "Training Task Done!")
555 Возвращает ETrainerResponse::Success
```

<a id="sym-255842"></a>

## UE::Learning::SharedMemoryTraining::GetControlNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 14 · function

```
uint8 UE::Learning::SharedMemoryTraining::GetControlNum()
```

AST · строки 14–17

```
16 Возвращает (uint8)EControls::ControlNum
```

<a id="sym-255843"></a>

## UE::Learning::SharedMemoryTraining::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 19 · function

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendStop(TLearningArrayView<1,volatile int32> Controls)
```

AST · строки 19–23

```
21 Записывает в Controls[(uint8)EControls::StopSignal] значение true
22 Возвращает ETrainerResponse::Success
```

<a id="sym-255844"></a>

## UE::Learning::SharedMemoryTraining::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 25 · function

```
bool UE::Learning::SharedMemoryTraining::HasNetworkOrCompleted(TLearningArrayView<1,volatile int32> Controls)
```

AST · строки 25–28

```
27 Возвращает Controls[(uint8)EControls::NetworkSignal] || Controls[(uint8)EControls::CompleteSignal]
```

<a id="sym-255845"></a>

## UE::Learning::SharedMemoryTraining::SendConfigSignal

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 30 · function

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendConfigSignal(TLearningArrayView<1,volatile int32> Controls,const ELogSetting LogSettings)
```

AST · строки 30–42

```
34 Если (LogSettings != ELogSetting::Silent)
36   Вызывает UE_LOGF(LogLearning, Display, "Sending config signal...")
39 Записывает в Controls[(uint8)EControls::ConfigSignal] значение true
41 Возвращает ETrainerResponse::Success
```

<a id="sym-255846"></a>

## UE::Learning::SharedMemoryTraining::RecvNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 44 · function

```
ETrainerResponse UE::Learning::SharedMemoryTraining::RecvNetwork(TLearningArrayView<1,volatile int32> Controls,const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FSubprocess * Process,const TLearningArrayView<1,const uint8> NetworkData,const float Timeout,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 44–128

```
54 Объявляет — const float SleepTime = 0.001f;
55 Объявляет — float WaitTime = 0.0f;
58 Цикл с условием — while (!Controls[(uint8)EControls::NetworkSignal])
61   Если (Controls[(uint8)EControls::CompleteSignal])
64     Записывает в Controls[(uint8)EControls::CompleteSignal] значение false
65     Возвращает ETrainerResponse::Completed
69   Если (Process && !Process->Update())
71     Возвращает ETrainerResponse::Unexpected
75   Если (WaitTime > Timeout)
77     Возвращает ETrainerResponse::Timeout
81   Если (Controls[(uint8)EControls::PingSignal])
83     Записывает в Controls[(uint8)EControls::PingSignal] значение false
84     Записывает в WaitTime значение 0.0f
88   Вызывает FPlatformProcess::Sleep(SleepTime)
89   Обновляет WaitTime операцией += с SleepTime
92 Если (LogSettings != ELogSetting::Silent)
94   Вызывает UE_LOGF(LogLearning, Display, "Pulling network...")
98 Объявляет — bool bSuccess = false;
100 Объявляет — FScopeNullableWriteLock ScopeLock(NetworkLock);
102 Вызывает checkf(Controls[(uint8)EControls::NetworkId] == NetworkId, TEXT("Received unexpected NetworkId!"))
104 Если (NetworkData.Num() != OutNetwork.GetSnapshotByteNum())
106   Вызывает UE_LOGF(LogLearning, Error, "Error receiving network. Incorrect buffer size. Buffer is %lli bytes, expected %i.", NetworkData.Num(), OutNetwork.GetSnapshotByteNum())
107   Записывает в bSuccess значение false
109 Иначе
111   Если (!OutNetwork.LoadFromSnapshot(MakeArrayView(NetworkData.GetData(), NetworkData.Num())))
113     Вызывает UE_LOGF(LogLearning, Error, "Error receiving network. Invalid Format.")
114     Записывает в bSuccess значение false
116   Иначе
118     Записывает в bSuccess значение true
124 Записывает в Controls[(uint8)EControls::NetworkId] значение -1
125 Записывает в Controls[(uint8)EControls::NetworkSignal] значение false
127 Возвращает bSuccess ? ETrainerResponse::Success : ETrainerResponse::Unexpected
```

<a id="sym-255847"></a>

## UE::Learning::SharedMemoryTraining::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 130 · function

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendNetwork(TLearningArrayView<1,volatile int32> Controls,const int32 NetworkId,TLearningArrayView<1,uint8> NetworkData,FSubprocess * Process,const ULearningNeuralNetworkData & Network,const float Timeout,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 130–196

```
140 Объявляет — const float SleepTime = 0.001f;
141 Объявляет — float WaitTime = 0.0f;
144 Цикл с условием — while (!Controls[(uint8)EControls::NetworkSignal])
147   Если (Process && !Process->Update())
149     Возвращает ETrainerResponse::Unexpected
153   Если (WaitTime > Timeout)
155     Возвращает ETrainerResponse::Timeout
159   Если (Controls[(uint8)EControls::PingSignal])
161     Записывает в Controls[(uint8)EControls::PingSignal] значение false
162     Записывает в WaitTime значение 0.0f
166   Вызывает FPlatformProcess::Sleep(SleepTime)
167   Обновляет WaitTime операцией += с SleepTime
170 Если (LogSettings != ELogSetting::Silent)
172   Вызывает UE_LOGF(LogLearning, Display, "Pushing network...")
176 Объявляет — bool bSuccess = false;
178 Объявляет — FScopeNullableReadLock ScopeLock(NetworkLock);
179 Если (NetworkData.Num() != Network.GetSnapshotByteNum())
181   Вызывает UE_LOGF(LogLearning, Error, "Error sending network. Incorrect buffer size. Buffer is %lli bytes, expected %i.", NetworkData.Num(), Network.GetSnapshotByteNum())
182   Записывает в bSuccess значение false
184 Иначе
186   Вызывает Network.SaveToSnapshot(MakeArrayView(NetworkData.GetData(), NetworkData.Num()))
187   Записывает в bSuccess значение true
192 Записывает в Controls[(uint8)EControls::NetworkId] значение NetworkId
193 Записывает в Controls[(uint8)EControls::NetworkSignal] значение false
195 Возвращает bSuccess ? ETrainerResponse::Success : ETrainerResponse::Unexpected
```

<a id="sym-255848"></a>

## UE::Learning::SharedMemoryTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.cpp, строка 198 · function

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendExperience(TLearningArrayView<1,int32> EpisodeStarts,TLearningArrayView<1,int32> EpisodeLengths,TLearningArrayView<1,ECompletionMode> EpisodeCompletionModes,TArrayView<TLearningArrayView<2,float>> EpisodeFinalObservations,TArrayView<TLearningArrayView<2,float>> EpisodeFinalMemoryStates,TArrayView<TLearningArrayView<2,float>> Observations,TArrayView<TLearningArrayView<2,float>> Actions,TArrayView<TLearningArrayView<2,float>> ActionModifiers,TArrayView<TLearningArrayView<2,float>> MemoryStates,TArrayView<TLearningArrayView<2,float>> Rewards,TLearningArrayView<1,volatile int32> Controls,FSubprocess * Process,const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const float Timeout,const ELogSetting LogSettings)
```

AST · строки 198–311

```
216 Объявляет — const float SleepTime = 0.001f;
217 Объявляет — float WaitTime = 0.0f;
220 Цикл с условием — while (Controls[(uint8)EControls::ExperienceSignal])
223   Если (Process && !Process->Update())
225     Возвращает ETrainerResponse::Unexpected
229   Если (WaitTime > Timeout)
231     Возвращает ETrainerResponse::Timeout
235   Если (Controls[(uint8)EControls::PingSignal])
237     Записывает в Controls[(uint8)EControls::PingSignal] значение false
238     Записывает в WaitTime значение 0.0f
242   Вызывает FPlatformProcess::Sleep(SleepTime)
243   Обновляет WaitTime операцией += с SleepTime
246 Если (LogSettings != ELogSetting::Silent)
248   Вызывает UE_LOGF(LogLearning, Display, "Pushing Experience...")
251 Объявляет — const int32 EpisodeNum = ReplayBuffer.GetEpisodeNum();
252 Объявляет — const int32 StepNum = ReplayBuffer.GetStepNum();
255 Вызывает Array::Copy(EpisodeStarts.Slice(0, EpisodeNum), ReplayBuffer.GetEpisodeStarts())
256 Вызывает Array::Copy(EpisodeLengths.Slice(0, EpisodeNum), ReplayBuffer.GetEpisodeLengths())
258 Если (ReplayBuffer.HasCompletions())
260   Вызывает Array::Copy(EpisodeCompletionModes.Slice(0, EpisodeNum), ReplayBuffer.GetEpisodeCompletionModes())
263 Если (ReplayBuffer.HasFinalObservations())
265   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
267     Вызывает Array::Copy(EpisodeFinalObservations[Index].Slice(0, EpisodeNum), ReplayBuffer.GetEpisodeFinalObservations(Index))
271 Если (ReplayBuffer.HasFinalMemoryStates())
273   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
275     Вызывает Array::Copy(EpisodeFinalMemoryStates[Index].Slice(0, EpisodeNum), ReplayBuffer.GetEpisodeFinalMemoryStates(Index))
279 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
281   Вызывает Array::Copy(Observations[Index].Slice(0, StepNum), ReplayBuffer.GetObservations(Index))
284 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionsNum(); Index++)
286   Вызывает Array::Copy(Actions[Index].Slice(0, StepNum), ReplayBuffer.GetActions(Index))
289 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionModifiersNum(); Index++)
291   Вызывает Array::Copy(ActionModifiers[Index].Slice(0, StepNum), ReplayBuffer.GetActionModifiers(Index))
294 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
296   Вызывает Array::Copy(MemoryStates[Index].Slice(0, StepNum), ReplayBuffer.GetMemoryStates(Index))
299 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetRewardsNum(); Index++)
301   Вызывает Array::Copy(Rewards[Index].Slice(0, StepNum), ReplayBuffer.GetRewards(Index))
305 Записывает в Controls[(uint8)EControls::ExperienceEpisodeNum] значение EpisodeNum
306 Записывает в Controls[(uint8)EControls::ExperienceStepNum] значение StepNum
307 Записывает в Controls[(uint8)EControls::ReplayBufferId] значение ReplayBufferId
308 Записывает в Controls[(uint8)EControls::ExperienceSignal] значение true
310 Возвращает ETrainerResponse::Success
```

<a id="sym-255849"></a>

## UE::Learning::SharedMemoryTraining::GetControlNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 32 · prototype

```
uint8 UE::Learning::SharedMemoryTraining::GetControlNum()
```

[Разбор связанной реализации](symbols-0256.md#sym-255842)

<a id="sym-255850"></a>

## UE::Learning::SharedMemoryTraining::SendConfigSignal

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 34 · prototype

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendConfigSignal(TLearningArrayView<1,volatile int32> Controls,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255845)

<a id="sym-255851"></a>

## UE::Learning::SharedMemoryTraining::RecvNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 38 · prototype

```
ETrainerResponse UE::Learning::SharedMemoryTraining::RecvNetwork(TLearningArrayView<1,volatile int32> Controls,const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FSubprocess * Process,const TLearningArrayView<1,const uint8> NetworkData,const float Timeout=Trainer::DefaultTimeout,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255846)

<a id="sym-255852"></a>

## UE::Learning::SharedMemoryTraining::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 48 · prototype

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendStop(TLearningArrayView<1,volatile int32> Controls)
```

[Разбор связанной реализации](symbols-0256.md#sym-255843)

<a id="sym-255853"></a>

## UE::Learning::SharedMemoryTraining::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 51 · prototype

```
bool UE::Learning::SharedMemoryTraining::HasNetworkOrCompleted(TLearningArrayView<1,volatile int32> Controls)
```

[Разбор связанной реализации](symbols-0256.md#sym-255844)

<a id="sym-255854"></a>

## UE::Learning::SharedMemoryTraining::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 53 · prototype

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendNetwork(TLearningArrayView<1,volatile int32> Controls,const int32 NetworkId,TLearningArrayView<1,uint8> NetworkData,FSubprocess * Process,const ULearningNeuralNetworkData & Network,const float Timeout=Trainer::DefaultTimeout,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255847)

<a id="sym-255855"></a>

## UE::Learning::SharedMemoryTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSharedMemoryTraining.h, строка 63 · prototype

```
ETrainerResponse UE::Learning::SharedMemoryTraining::SendExperience(TLearningArrayView<1,int32> EpisodeStarts,TLearningArrayView<1,int32> EpisodeLengths,TLearningArrayView<1,ECompletionMode> EpisodeCompletionModes,TArrayView<TLearningArrayView<2,float>> EpisodeFinalObservations,TArrayView<TLearningArrayView<2,float>> EpisodeFinalMemoryStates,TArrayView<TLearningArrayView<2,float>> Observations,TArrayView<TLearningArrayView<2,float>> Actions,TArrayView<TLearningArrayView<2,float>> ActionModifiers,TArrayView<TLearningArrayView<2,float>> MemoryStates,TArrayView<TLearningArrayView<2,float>> Rewards,TLearningArrayView<1,volatile int32> Controls,FSubprocess * Process,const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const float Timeout=Trainer::DefaultTimeout,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255848)

<a id="sym-255856"></a>

## UE::Learning::SocketTraining::WaitForConnection

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 14 · function

```
ETrainerResponse UE::Learning::SocketTraining::WaitForConnection(FSocket & Socket,FSubprocess * Process,const FInternetAddr & Addr,const float Timeout)
```

AST · строки 14–38

```
16 Объявляет — float WaitTime = 0.0f;
17 Объявляет — const float SleepTime = 0.001f;
19 Цикл с условием — while (!Process || Process->Update())
21   Если (Socket.Connect(Addr))
23     Возвращает ETrainerResponse::Success
25   Иначе
27     Вызывает FPlatformProcess::Sleep(SleepTime)
28     Обновляет WaitTime операцией += с SleepTime
30     Если (WaitTime > Timeout)
32       Возвращает ETrainerResponse::Timeout
37 Возвращает ETrainerResponse::Unexpected
```

<a id="sym-255857"></a>

## UE::Learning::SocketTraining::RecvWithTimeout

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 40 · function

```
ETrainerResponse UE::Learning::SocketTraining::RecvWithTimeout(FSocket & Socket,FSubprocess * Process,uint8 * Bytes,const int32 ByteNum,const float Timeout)
```

AST · строки 40–71

```
42 Объявляет — float WaitTime = 0.0f;
44 Объявляет — int32 BytesRead = 0;
45 Объявляет — int32 TotalBytesRead = 0;
47 Цикл с условием — while (!Process || Process->Update())
49   Если (Socket.Wait(ESocketWaitConditions::WaitForRead, FTimespan(10000)))
51     Если (Socket.Recv(Bytes + TotalBytesRead, ByteNum - TotalBytesRead, BytesRead))
53       Обновляет TotalBytesRead операцией += с BytesRead
55       Если (TotalBytesRead == ByteNum)
57         Возвращает ETrainerResponse::Success
62   Обновляет WaitTime операцией += с 0.001f
64   Если (WaitTime > Timeout)
66     Возвращает ETrainerResponse::Timeout
70 Возвращает ETrainerResponse::Unexpected
```

<a id="sym-255858"></a>

## UE::Learning::SocketTraining::RecvNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 73 · function

```
ETrainerResponse UE::Learning::SocketTraining::RecvNetwork(FSocket & Socket,const int32 NetworkId,int32 & OutNetworkVersion,ULearningNeuralNetworkData & OutNetwork,FSubprocess * Process,TLearningArrayView<1,uint8> OutNetworkBuffer,const float Timeout,FRWLock * NetworkLock,const ELogSetting LogSettings,const float SignalTimeout)
```

AST с фрагментами · строки 73–149

```
85 Вызывает check(OutNetworkBuffer.Num() == OutNetwork.GetSnapshotByteNum())
87 Объявляет — uint8 Signal = (uint8)ESignal::Invalid;
88 Объявляет — ETrainerResponse Response = ETrainerResponse::Unexpected;
90 Цикл с условием — while (true)
92   Записывает в Response значение RecvWithTimeout(Socket, Process, &Signal, 1, SignalTimeout)
93   Если (Response == ETrainerResponse::Timeout)
93     Возвращает ETrainerResponse::NetworkSignalTimeout
94   Если (Response != ETrainerResponse::Success)
94     Возвращает Response
96   Если (Signal == (uint8)ESignal::RecvComplete)
98     Возвращает ETrainerResponse::Completed
101   Если (Signal == (uint8)ESignal::RecvPing)
103     Переходит к следующей итерации — continue;
106   Если (Signal != (uint8)ESignal::RecvNetwork)
108     Возвращает ETrainerResponse::Unexpected
111   Выходит из ближайшего цикла или switch — break;
114 Объявляет — int32 Id = -1;
115 Записывает в Response значение RecvWithTimeout(Socket, Process, (uint8*)&Id, sizeof(int32), Timeout)
116 Если (Response != ETrainerResponse::Success)
116   Возвращает Response
117 Обновляет checkf(Id == NetworkId, TEXT("Received unexpected network id!")) операцией Response = с RecvWithTimeout(Socket, Process, (uint8*)&OutNetworkVersion, sizeof(int32), Timeout)
120 Если (Response != ETrainerResponse::Success)
120   Возвращает Response
122 Записывает в Response значение RecvWithTimeout(Socket, Process, OutNetworkBuffer.GetData(), OutNetworkBuffer.Num(), Timeout)
123 Если (Response != ETrainerResponse::Success)
123   Возвращает Response
125 Объявляет — bool bSuccess = false;
127 Объявляет — FScopeNullableWriteLock ScopeLock(NetworkLock);
129 Если (OutNetworkBuffer.Num() != OutNetwork.GetSnapshotByteNum())
131   Вызывает UE_LOGF(LogLearning, Error, "Error receiving network. Incorrect buffer size. Buffer is %lli bytes, expected %i.", OutNetworkBuffer.Num(), OutNetwork.GetSnapshotByteNum())
132   Записывает в bSuccess значение false
134 Иначе
136   Если (!OutNetwork.LoadFromSnapshot(MakeArrayView(OutNetworkBuffer.GetData(), OutNetworkBuffer.Num())))
138     Вызывает UE_LOGF(LogLearning, Error, "Error receiving network. Invalid Format.")
139     Записывает в bSuccess значение false
141   Иначе
143     Записывает в bSuccess значение true
148 Возвращает bSuccess ? ETrainerResponse::Success : ETrainerResponse::Unexpected
```

<a id="sym-255859"></a>

## UE::Learning::SocketTraining::SendWithTimeout

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 151 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendWithTimeout(FSocket & Socket,FSubprocess * Process,const uint8 * Bytes,const int32 ByteNum,const float Timeout)
```

AST · строки 151–182

```
153 Объявляет — float WaitTime = 0.0f;
155 Объявляет — int32 BytesSent = 0;
156 Объявляет — int32 TotalBytesSent = 0;
158 Цикл с условием — while (!Process || Process->Update())
160   Если (Socket.Wait(ESocketWaitConditions::WaitForWrite, FTimespan(10000)))
162     Если (Socket.Send(Bytes + TotalBytesSent, ByteNum - TotalBytesSent, BytesSent))
164       Обновляет TotalBytesSent операцией += с BytesSent
166       Если (TotalBytesSent == ByteNum)
168         Возвращает ETrainerResponse::Success
173   Обновляет WaitTime операцией += с 0.001f
175   Если (WaitTime > Timeout)
177     Возвращает ETrainerResponse::Timeout
181 Возвращает ETrainerResponse::Unexpected
```

<a id="sym-255860"></a>

## UE::Learning::SocketTraining::SendConfig

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 184 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendConfig(FSocket & Socket,const FString & ConfigString,FSubprocess * Process,const float Timeout,const ELogSetting LogSettings)
```

AST · строки 184–210

```
191 Если (LogSettings != ELogSetting::Silent)
193   Вызывает UE_LOGF(LogLearning, Display, "Sending config...")
196 Объявляет — const uint8 Signal = (uint8)ESignal::SendConfig;
197 Объявляет — ETrainerResponse Response = SendWithTimeout(Socket, Process, &Signal, 1, Timeout);
198 Если (Response != ETrainerResponse::Success)
198   Возвращает Response
200 Объявляет — const FTCHARToUTF8 UTF8String(*ConfigString);
201 Объявляет — const int32 ConfigLength = UTF8String.Length();
203 Записывает в Response значение SendWithTimeout(Socket, Process, (uint8*)&ConfigLength, sizeof(int32), Timeout)
204 Если (Response != ETrainerResponse::Success)
204   Возвращает Response
206 Записывает в Response значение SendWithTimeout(Socket, Process, (uint8*)UTF8String.Get(), UTF8String.Length(), Timeout)
207 Если (Response != ETrainerResponse::Success)
207   Возвращает Response
209 Возвращает ETrainerResponse::Success
```

<a id="sym-255861"></a>

## UE::Learning::SocketTraining::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 212 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendStop(FSocket & Socket,FSubprocess * Process,const float Timeout)
```

AST · строки 212–216

```
214 Объявляет — const uint8 Signal = (uint8)ESignal::SendStop;
215 Возвращает SendWithTimeout(Socket, Process, &Signal, 1, Timeout)
```

<a id="sym-255862"></a>

## UE::Learning::SocketTraining::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 218 · function

```
bool UE::Learning::SocketTraining::HasNetworkOrCompleted(FSocket & Socket,FSubprocess * Process)
```

AST · строки 218–244

```
221 Если (Process && !Process->Update())
223   Возвращает false
226 Объявляет — uint32 PendingDataSize;
227 Объявляет — bool bHasPendingData = Socket.HasPendingData(PendingDataSize);
229 Объявляет — uint8 Signal = (uint8)ESignal::Invalid;
230 Объявляет — int32 BytesRead = 0;
231 Если (bHasPendingData)
233   Вызывает Socket.Recv(&Signal, 1, BytesRead, ESocketReceiveFlags::Type::Peek)
235   Если (Signal == (uint8)ESignal::RecvPing)
238     Вызывает Socket.Recv(&Signal, 1, BytesRead)
239     Возвращает false
243 Возвращает Signal == (uint8)ESignal::RecvComplete || Signal == (uint8)ESignal::RecvNetwork
```

<a id="sym-255863"></a>

## UE::Learning::SocketTraining::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 246 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendNetwork(FSocket & Socket,TLearningArrayView<1,uint8> NetworkBuffer,FSubprocess * Process,const int32 NetworkId,const ULearningNeuralNetworkData & Network,const float Timeout,FRWLock * NetworkLock,const ELogSetting LogSettings)
```

AST · строки 246–287

```
256 Если (LogSettings != ELogSetting::Silent)
258   Вызывает UE_LOGF(LogLearning, Display, "Pushing Network...")
261 Объявляет — bool bSuccess = false;
263 Объявляет — FScopeNullableReadLock ScopeLock(NetworkLock);
264 Если (NetworkBuffer.Num() != Network.GetSnapshotByteNum())
266   Вызывает UE_LOGF(LogLearning, Error, "Error sending network. Incorrect buffer size. Buffer is %lli bytes, expected %i.", NetworkBuffer.Num(), Network.GetSnapshotByteNum())
267   Записывает в bSuccess значение false
269 Иначе
271   Вызывает Network.SaveToSnapshot(MakeArrayView(NetworkBuffer.GetData(), NetworkBuffer.Num()))
272   Записывает в bSuccess значение true
276 Объявляет — const uint8 Signal = (uint8)ESignal::SendNetwork;
277 Объявляет — ETrainerResponse Response = SendWithTimeout(Socket, Process, &Signal, 1, Timeout);
278 Если (Response != ETrainerResponse::Success)
278   Возвращает Response
280 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&NetworkId, sizeof(int32), Timeout)
281 Если (Response != ETrainerResponse::Success)
281   Возвращает Response
283 Записывает в Response значение SendWithTimeout(Socket, Process, NetworkBuffer.GetData(), NetworkBuffer.Num(), Timeout)
284 Если (Response != ETrainerResponse::Success)
284   Возвращает Response
286 Возвращает bSuccess ? Response : ETrainerResponse::Unexpected
```

<a id="sym-255864"></a>

## UE::Learning::SocketTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 289 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendExperience(FSocket & Socket,const int32 NetworksVersion,const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,FSubprocess * Process,const float Timeout,const ELogSetting LogSettings)
```

AST · строки 289–382

```
298 Если (LogSettings != ELogSetting::Silent)
300   Вызывает UE_LOGF(LogLearning, Display, "Pushing Experience...")
303 Объявляет — const uint8 Signal = (uint8)ESignal::SendExperience;
304 Объявляет — ETrainerResponse Response = SendWithTimeout(Socket, Process, &Signal, 1, Timeout);
305 Если (Response != ETrainerResponse::Success)
305   Возвращает Response
307 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&NetworksVersion, sizeof(int32), Timeout)
308 Если (Response != ETrainerResponse::Success)
308   Возвращает Response
310 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&ReplayBufferId, sizeof(int32), Timeout)
311 Если (Response != ETrainerResponse::Success)
311   Возвращает Response
313 Объявляет — const int32 EpisodeNum = ReplayBuffer.GetEpisodeNum();
314 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&EpisodeNum, sizeof(int32), Timeout)
315 Если (Response != ETrainerResponse::Success)
315   Возвращает Response
317 Объявляет — const int32 StepNum = ReplayBuffer.GetStepNum();
318 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&StepNum, sizeof(int32), Timeout)
319 Если (Response != ETrainerResponse::Success)
319   Возвращает Response
321 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetEpisodeStarts().GetData(), ReplayBuffer.GetEpisodeStarts().Num() * sizeof(int32), Timeout)
322 Если (Response != ETrainerResponse::Success)
322   Возвращает Response
324 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetEpisodeLengths().GetData(), ReplayBuffer.GetEpisodeLengths().Num() * sizeof(int32), Timeout)
325 Если (Response != ETrainerResponse::Success)
325   Возвращает Response
327 Если (ReplayBuffer.HasCompletions())
329   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetEpisodeCompletionModes().GetData(), ReplayBuffer.GetEpisodeCompletionModes().Num() * sizeof(ECompletionMode), Timeout)
330   Если (Response != ETrainerResponse::Success)
330     Возвращает Response
333 Если (ReplayBuffer.HasFinalObservations())
335   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
337     Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetEpisodeFinalObservations(Index).GetData(), ReplayBuffer.GetEpisodeFinalObservations(Index).Num() * sizeof(float), Timeout)
338     Если (Response != ETrainerResponse::Success)
338       Возвращает Response
342 Если (ReplayBuffer.HasFinalMemoryStates())
344   Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
346     Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetEpisodeFinalMemoryStates(Index).GetData(), ReplayBuffer.GetEpisodeFinalMemoryStates(Index).Num() * sizeof(float), Timeout)
347     Если (Response != ETrainerResponse::Success)
347       Возвращает Response
351 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetObservationsNum(); Index++)
353   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetObservations(Index).GetData(), ReplayBuffer.GetObservations(Index).Num() * sizeof(float), Timeout)
354   Если (Response != ETrainerResponse::Success)
354     Возвращает Response
357 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionsNum(); Index++)
359   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetActions(Index).GetData(), ReplayBuffer.GetActions(Index).Num() * sizeof(float), Timeout)
360   Если (Response != ETrainerResponse::Success)
360     Возвращает Response
363 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetActionModifiersNum(); Index++)
365   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetActionModifiers(Index).GetData(), ReplayBuffer.GetActionModifiers(Index).Num() * sizeof(float), Timeout)
366   Если (Response != ETrainerResponse::Success)
366     Возвращает Response
369 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetMemoryStatesNum(); Index++)
371   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetMemoryStates(Index).GetData(), ReplayBuffer.GetMemoryStates(Index).Num() * sizeof(float), Timeout)
372   Если (Response != ETrainerResponse::Success)
372     Возвращает Response
375 Цикл — for (int32 Index = 0; Index < ReplayBuffer.GetRewardsNum(); Index++)
377   Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ReplayBuffer.GetRewards(Index).GetData(), ReplayBuffer.GetRewards(Index).Num() * sizeof(float), Timeout)
378   Если (Response != ETrainerResponse::Success)
378     Возвращает Response
381 Возвращает ETrainerResponse::Success
```

<a id="sym-255865"></a>

## UE::Learning::SocketTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.cpp, строка 384 · function

```
ETrainerResponse UE::Learning::SocketTraining::SendExperience(FSocket & Socket,const TLearningArrayView<1,const int32> EpisodeStartsExperience,const TLearningArrayView<1,const int32> EpisodeLengthsExperience,const TLearningArrayView<2,const float> ObservationExperience,const TLearningArrayView<2,const float> ActionExperience,FSubprocess * Process,const float Timeout,const ELogSetting LogSettings)
```

AST · строки 384–425

```
394 Если (LogSettings != ELogSetting::Silent)
396   Вызывает UE_LOGF(LogLearning, Display, "Pushing Experience...")
399 Объявляет — const int32 EpisodeNum = EpisodeStartsExperience.Num<0>();
400 Объявляет — const int32 StepNum = ObservationExperience.Num<0>();
402 Объявляет — const uint8 Signal = (uint8)ESignal::SendExperience;
403 Объявляет — ETrainerResponse Response = SendWithTimeout(Socket, Process, &Signal, 1, Timeout);
404 Если (Response != ETrainerResponse::Success)
404   Возвращает Response
406 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&EpisodeNum, sizeof(int32), Timeout)
407 Если (Response != ETrainerResponse::Success)
407   Возвращает Response
409 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)&StepNum, sizeof(int32), Timeout)
410 Если (Response != ETrainerResponse::Success)
410   Возвращает Response
412 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)EpisodeStartsExperience.GetData(), EpisodeStartsExperience.Num() * sizeof(float), Timeout)
413 Если (Response != ETrainerResponse::Success)
413   Возвращает Response
415 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)EpisodeLengthsExperience.GetData(), EpisodeLengthsExperience.Num() * sizeof(float), Timeout)
416 Если (Response != ETrainerResponse::Success)
416   Возвращает Response
418 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ObservationExperience.GetData(), ObservationExperience.Num() * sizeof(float), Timeout)
419 Если (Response != ETrainerResponse::Success)
419   Возвращает Response
421 Записывает в Response значение SendWithTimeout(Socket, Process, (const uint8*)ActionExperience.GetData(), ActionExperience.Num() * sizeof(float), Timeout)
422 Если (Response != ETrainerResponse::Success)
422   Возвращает Response
424 Возвращает ETrainerResponse::Success
```

<a id="sym-255866"></a>

## UE::Learning::SocketTraining::WaitForConnection

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 29 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::WaitForConnection(FSocket & Socket,FSubprocess * Process,const FInternetAddr & Addr,const float Timeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255856)

<a id="sym-255867"></a>

## UE::Learning::SocketTraining::RecvWithTimeout

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 35 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::RecvWithTimeout(FSocket & Socket,FSubprocess * Process,uint8 * Bytes,const int32 ByteNum,const float Timeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255857)

<a id="sym-255868"></a>

## UE::Learning::SocketTraining::RecvNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 42 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::RecvNetwork(FSocket & Socket,const int32 NetworkId,int32 & OutNetworkVersion,ULearningNeuralNetworkData & OutNetwork,FSubprocess * Process,TLearningArrayView<1,uint8> OutNetworkBuffer,const float Timeout=Trainer::DefaultTimeout,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings,const float SignalTimeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255858)

<a id="sym-255869"></a>

## UE::Learning::SocketTraining::SendWithTimeout

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 54 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendWithTimeout(FSocket & Socket,FSubprocess * Process,const uint8 * Bytes,const int32 ByteNum,const float Timeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255859)

<a id="sym-255870"></a>

## UE::Learning::SocketTraining::SendConfig

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 61 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendConfig(FSocket & Socket,const FString & ConfigString,FSubprocess * Process,const float Timeout=Trainer::DefaultTimeout,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255860)

<a id="sym-255871"></a>

## UE::Learning::SocketTraining::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 68 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendStop(FSocket & Socket,FSubprocess * Process,const float Timeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255861)

<a id="sym-255872"></a>

## UE::Learning::SocketTraining::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 73 · prototype

```
bool UE::Learning::SocketTraining::HasNetworkOrCompleted(FSocket & Socket,FSubprocess * Process)
```

[Разбор связанной реализации](symbols-0256.md#sym-255862)

<a id="sym-255873"></a>

## UE::Learning::SocketTraining::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 77 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendNetwork(FSocket & Socket,TLearningArrayView<1,uint8> NetworkBuffer,FSubprocess * Process,const int32 NetworkId,const ULearningNeuralNetworkData & Network,const float Timeout=Trainer::DefaultTimeout,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255863)

<a id="sym-255874"></a>

## UE::Learning::SocketTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 87 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendExperience(FSocket & Socket,const int32 NetworksVersion,const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,FSubprocess * Process,const float Timeout=Trainer::DefaultTimeout,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255864)

<a id="sym-255875"></a>

## UE::Learning::SocketTraining::SendExperience

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningSocketTraining.h, строка 96 · prototype

```
ETrainerResponse UE::Learning::SocketTraining::SendExperience(FSocket & Socket,const TLearningArrayView<1,const int32> EpisodeStartsExperience,const TLearningArrayView<1,const int32> EpisodeLengthsExperience,const TLearningArrayView<2,const float> ObservationExperience,const TLearningArrayView<2,const float> ActionExperience,FSubprocess * Process,const float Timeout=Trainer::DefaultTimeout,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255865)

<a id="sym-255876"></a>

## UE::Learning::FSubprocess::~FSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 17 · function

```
UE::Learning::FSubprocess::~FSubprocess()
```

Передаёт управление Terminate без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает Terminate()
```

<a id="sym-255877"></a>

## UE::Learning::FSubprocess::Launch

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 22 · function

```
bool UE::Learning::FSubprocess::Launch(const FString & Path,const FString & Params,const ESubprocessFlags Flags)
```

AST · строки 22–39

```
24 Вызывает ensureMsgf(!bIsLaunched, TEXT("Subprocess already launched."))
26 Вызывает Terminate()
28 Объявляет — const bool bCreatePipes = !(Flags & ESubprocessFlags::NoRedirectOutput);
29 Объявляет — const bool bHideWindow = !(Flags & ESubprocessFlags::ShowWindow);
31 Если (bCreatePipes && !FPlatformProcess::CreatePipe(ReadPipe, WritePipe))
33   Возвращает false
36 Записывает в ProcessHandle значение FPlatformProcess::CreateProc(*Path, *Params, false, bHideWindow, bHideWindow, nullptr, 0, *FPaths::RootDir(), WritePipe)
37 Записывает в bIsLaunched значение true
38 Возвращает true
```

<a id="sym-255878"></a>

## UE::Learning::FSubprocess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 41 · function

```
bool UE::Learning::FSubprocess::IsRunning() const
```

AST · строки 41–44

```
43 Возвращает bIsLaunched && FPlatformProcess::IsProcRunning(const_cast<FProcHandle&>(ProcessHandle))
```

<a id="sym-255879"></a>

## UE::Learning::FSubprocess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 46 · function

```
void UE::Learning::FSubprocess::Terminate()
```

AST · строки 46–56

```
48 Если (IsRunning())
50   Вызывает UE_LOGF(LogLearning, Display, "Terminating Subprocess...")
52   Вызывает FPlatformProcess::TerminateProc(ProcessHandle, true)
55 Вызывает Update()
```

<a id="sym-255880"></a>

## UE::Learning::FSubprocess::Update

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 58 · function

```
bool UE::Learning::FSubprocess::Update()
```

AST · строки 58–100

```
61 Если (!bIsLaunched)
63   Возвращает false
67 Обновляет OutputBuffer операцией += с FPlatformProcess::ReadPipe(ReadPipe)
70 Объявляет — int32 LineStartIdx = 0;
71 Цикл — for (int32 Idx = 0; Idx < OutputBuffer.Len(); Idx++)
73   Если (OutputBuffer[Idx] == '\r' || OutputBuffer[Idx] == '\n')
75     Вызывает UE_LOGF(LogLearning, Display, "Subprocess: %ls", *OutputBuffer.Mid(LineStartIdx, Idx - LineStartIdx))
77     Если (OutputBuffer[Idx] == '\r' && Idx + 1 < OutputBuffer.Len() && OutputBuffer[Idx + 1] == '\n')
79       Операция — Idx++
82     Записывает в LineStartIdx значение Idx + 1
87 Вызывает OutputBuffer.MidInline(LineStartIdx, MAX_int32, EAllowShrinking::Yes)
90 Если (!IsRunning())
92   Вызывает FPlatformProcess::ClosePipe(ReadPipe, WritePipe)
93   Записывает в ReadPipe значение nullptr
94   Записывает в WritePipe значение nullptr
95   Записывает в bIsLaunched значение false
96   Возвращает false
99 Возвращает true
```

<a id="sym-255881"></a>

## UE::Learning::Trainer::ConvertObservationSchemaToJSON

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 106 · function

```
TSharedPtr<FJsonObject> UE::Learning::Trainer::ConvertObservationSchemaToJSON(const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

AST · строки 106–332

```
110 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
111 Вызывает Object->SetNumberField(TEXT("VectorSize"), ObservationSchema.GetObservationVectorSize(ObservationSchemaElement))
112 Вызывает Object->SetNumberField(TEXT("EncodedSize"), ObservationSchema.GetEncodedVectorSize(ObservationSchemaElement))
114 Выбор ветви — switch (ObservationSchema.GetType(ObservationSchemaElement))
116   Ветка Observation::EType::Null
118     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Null"))
119     Выходит из ближайшего цикла или switch — break;
122   Ветка Observation::EType::Continuous
124     Объявляет — const Observation::FSchemaContinuousParameters Parameters = ObservationSchema.GetContinuous(ObservationSchemaElement);
125     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Continuous"))
126     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
127     Вызывает Object->SetStringField(TEXT("Normalization"), Observation::GetNormalizationOptionAsString(Parameters.NormalizationOption))
128     Выходит из ближайшего цикла или switch — break;
131   Ветка Observation::EType::DiscreteExclusive
133     Объявляет — const Observation::FSchemaDiscreteExclusiveParameters Parameters = ObservationSchema.GetDiscreteExclusive(ObservationSchemaElement);
135     Вызывает Object->SetStringField(TEXT("Type"), TEXT("DiscreteExclusive"))
136     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
137     Выходит из ближайшего цикла или switch — break;
140   Ветка Observation::EType::DiscreteInclusive
142     Объявляет — const Observation::FSchemaDiscreteInclusiveParameters Parameters = ObservationSchema.GetDiscreteInclusive(ObservationSchemaElement);
144     Вызывает Object->SetStringField(TEXT("Type"), TEXT("DiscreteInclusive"))
145     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
146     Выходит из ближайшего цикла или switch — break;
149   Ветка Observation::EType::NamedDiscreteExclusive
151     Объявляет — const Observation::FSchemaNamedDiscreteExclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteExclusive(ObservationSchemaElement);
153     Вызывает Object->SetStringField(TEXT("Type"), TEXT("NamedDiscreteExclusive"))
155     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames;
156     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
158       Вызывает ElementNames.Add(MakeShared<FJsonValueString>(Parameters.ElementNames[ElementIdx].ToString()))
161     Вызывает Object->SetArrayField(TEXT("ElementNames"), ElementNames)
162     Выходит из ближайшего цикла или switch — break;
165   Ветка Observation::EType::NamedDiscreteInclusive
167     Объявляет — const Observation::FSchemaNamedDiscreteInclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteInclusive(ObservationSchemaElement);
169     Вызывает Object->SetStringField(TEXT("Type"), TEXT("NamedDiscreteInclusive"))
171     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames;
172     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
174       Вызывает ElementNames.Add(MakeShared<FJsonValueString>(Parameters.ElementNames[ElementIdx].ToString()))
177     Вызывает Object->SetArrayField(TEXT("ElementNames"), ElementNames)
178     Выходит из ближайшего цикла или switch — break;
181   Ветка Observation::EType::And
183     Объявляет — const Observation::FSchemaAndParameters Parameters = ObservationSchema.GetAnd(ObservationSchemaElement);
185     Вызывает Object->SetStringField(TEXT("Type"), TEXT("And"))
187     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
188     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
190       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Elements[SubElementIdx]);
191       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
192       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
195     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
196     Выходит из ближайшего цикла или switch — break;
199   Ветка Observation::EType::OrExclusive
201     Объявляет — const Observation::FSchemaOrExclusiveParameters Parameters = ObservationSchema.GetOrExclusive(ObservationSchemaElement);
203     Вызывает Object->SetStringField(TEXT("Type"), TEXT("OrExclusive"))
204     Вызывает Object->SetNumberField(TEXT("EncodingSize"), Parameters.EncodingSize)
206     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
207     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
209       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Elements[SubElementIdx]);
210       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
211       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
214     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
215     Выходит из ближайшего цикла или switch — break;
218   Ветка Observation::EType::OrInclusive
220     Объявляет — const Observation::FSchemaOrInclusiveParameters Parameters = ObservationSchema.GetOrInclusive(ObservationSchemaElement);
222     Вызывает Object->SetStringField(TEXT("Type"), TEXT("OrInclusive"))
223     Вызывает Object->SetNumberField(TEXT("AttentionEncodingSize"), Parameters.AttentionEncodingSize)
224     Вызывает Object->SetNumberField(TEXT("AttentionHeadNum"), Parameters.AttentionHeadNum)
225     Вызывает Object->SetNumberField(TEXT("ValueEncodingSize"), Parameters.ValueEncodingSize)
227     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
228     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
230       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Elements[SubElementIdx]);
231       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
232       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
235     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
236     Выходит из ближайшего цикла или switch — break;
239   Ветка Observation::EType::Array
241     Объявляет — const Observation::FSchemaArrayParameters Parameters = ObservationSchema.GetArray(ObservationSchemaElement);
243     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Array"))
244     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
245     Вызывает Object->SetObjectField(TEXT("Element"), ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Element))
246     Выходит из ближайшего цикла или switch — break;
249   Ветка Observation::EType::Set
251     Объявляет — const Observation::FSchemaSetParameters Parameters = ObservationSchema.GetSet(ObservationSchemaElement);
253     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Set"))
254     Вызывает Object->SetNumberField(TEXT("MaxNum"), Parameters.MaxNum)
255     Вызывает Object->SetNumberField(TEXT("AttentionEncodingSize"), Parameters.AttentionEncodingSize)
256     Вызывает Object->SetNumberField(TEXT("AttentionHeadNum"), Parameters.AttentionHeadNum)
257     Вызывает Object->SetNumberField(TEXT("ValueEncodingSize"), Parameters.ValueEncodingSize)
258     Вызывает Object->SetObjectField(TEXT("Element"), ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Element))
259     Выходит из ближайшего цикла или switch — break;
262   Ветка Observation::EType::Encoding
264     Объявляет — const Observation::FSchemaEncodingParameters Parameters = ObservationSchema.GetEncoding(ObservationSchemaElement);
266     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Encoding"))
267     Вызывает Object->SetNumberField(TEXT("EncodingSize"), Parameters.EncodingSize)
268     Вызывает Object->SetObjectField(TEXT("Element"), ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Element))
269     Выходит из ближайшего цикла или switch — break;
272   Ветка Observation::EType::Conv1d
274     Объявляет — const Observation::FSchemaConv1dParameters Parameters = ObservationSchema.GetConv1d(ObservationSchemaElement);
275     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Conv1d"))
276     Вызывает Object->SetNumberField(TEXT("InputLength"), Parameters.InputLength)
277     Вызывает Object->SetNumberField(TEXT("InChannels"), Parameters.InChannels)
278     Вызывает Object->SetNumberField(TEXT("OutChannels"), Parameters.OutChannels)
279     Вызывает Object->SetNumberField(TEXT("KernelSize"), Parameters.KernelSize)
280     Вызывает Object->SetNumberField(TEXT("Padding"), Parameters.Padding)
281     Вызывает Object->SetNumberField(TEXT("PaddingMode"), (uint32)Parameters.PaddingMode)
282     Вызывает Object->SetObjectField(TEXT("Element"), ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Element))
283     Выходит из ближайшего цикла или switch — break;
286   Ветка Observation::EType::Conv2d
288     Объявляет — const Observation::FSchemaConv2dParameters Parameters = ObservationSchema.GetConv2d(ObservationSchemaElement);
289     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Conv2d"))
290     Вызывает Object->SetNumberField(TEXT("InputHeight"), Parameters.InputHeight)
291     Вызывает Object->SetNumberField(TEXT("InputWidth"), Parameters.InputWidth)
292     Вызывает Object->SetNumberField(TEXT("InChannels"), Parameters.InChannels)
293     Вызывает Object->SetNumberField(TEXT("OutChannels"), Parameters.OutChannels)
294     Вызывает Object->SetNumberField(TEXT("KernelSize"), Parameters.KernelSize)
295     Вызывает Object->SetNumberField(TEXT("Stride"), Parameters.Stride)
296     Вызывает Object->SetNumberField(TEXT("Padding"), Parameters.Padding)
297     Вызывает Object->SetNumberField(TEXT("PaddingMode"), (uint32)Parameters.PaddingMode)
298     Вызывает Object->SetObjectField(TEXT("Element"), ConvertObservationSchemaToJSON(ObservationSchema, Parameters.Element))
299     Выходит из ближайшего цикла или switch — break;
302   Ветка Observation::EType::Sparse
304     Объявляет — const Observation::FSchemaSparseParameters Parameters = ObservationSchema.GetSparse(ObservationSchemaElement);
306     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Sparse"))
307     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
308     Выходит из ближайшего цикла или switch — break;
311   Ветка Observation::EType::NamedSparse
313     Объявляет — const Observation::FSchemaNamedSparseParameters Parameters = ObservationSchema.GetNamedSparse(ObservationSchemaElement);
315     Вызывает Object->SetStringField(TEXT("Type"), TEXT("NamedSparse"))
317     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames;
318     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
320       Вызывает ElementNames.Add(MakeShared<FJsonValueString>(Parameters.ElementNames[ElementIdx].ToString()))
323     Вызывает Object->SetArrayField(TEXT("ElementNames"), ElementNames)
324     Выходит из ближайшего цикла или switch — break;
327   Ветка default
328     Вызывает checkNoEntry()
331 Возвращает Object
```

<a id="sym-255882"></a>

## UE::Learning::Trainer::ConvertActionSchemaToJSON

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 334 · function

```
TSharedPtr<FJsonObject> UE::Learning::Trainer::ConvertActionSchemaToJSON(const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

AST · строки 334–494

```
338 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
339 Вызывает Object->SetNumberField(TEXT("VectorSize"), ActionSchema.GetActionVectorSize(ActionSchemaElement))
340 Вызывает Object->SetNumberField(TEXT("DistributionSize"), ActionSchema.GetActionDistributionVectorSize(ActionSchemaElement))
341 Вызывает Object->SetNumberField(TEXT("EncodedSize"), ActionSchema.GetEncodedVectorSize(ActionSchemaElement))
342 Вызывает Object->SetNumberField(TEXT("ModifierSize"), ActionSchema.GetActionModifierVectorSize(ActionSchemaElement))
344 Выбор ветви — switch (ActionSchema.GetType(ActionSchemaElement))
346   Ветка Action::EType::Null
348     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Null"))
349     Выходит из ближайшего цикла или switch — break;
352   Ветка Action::EType::Continuous
354     Объявляет — const Action::FSchemaContinuousParameters Parameters = ActionSchema.GetContinuous(ActionSchemaElement);
356     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Continuous"))
357     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
358     Вызывает Object->SetStringField(TEXT("Normalization"), Action::GetNormalizationOptionAsString(Parameters.NormalizationOption))
360     Выходит из ближайшего цикла или switch — break;
363   Ветка Action::EType::DiscreteExclusive
365     Объявляет — const Action::FSchemaDiscreteExclusiveParameters Parameters = ActionSchema.GetDiscreteExclusive(ActionSchemaElement);
367     Вызывает Object->SetStringField(TEXT("Type"), TEXT("DiscreteExclusive"))
368     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
369     Выходит из ближайшего цикла или switch — break;
372   Ветка Action::EType::DiscreteInclusive
374     Объявляет — const Action::FSchemaDiscreteInclusiveParameters Parameters = ActionSchema.GetDiscreteInclusive(ActionSchemaElement);
376     Вызывает Object->SetStringField(TEXT("Type"), TEXT("DiscreteInclusive"))
377     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
378     Выходит из ближайшего цикла или switch — break;
381   Ветка Action::EType::NamedDiscreteExclusive
383     Объявляет — const Action::FSchemaNamedDiscreteExclusiveParameters Parameters = ActionSchema.GetNamedDiscreteExclusive(ActionSchemaElement);
385     Вызывает Object->SetStringField(TEXT("Type"), TEXT("NamedDiscreteExclusive"))
387     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames;
388     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
390       Вызывает ElementNames.Add(MakeShared<FJsonValueString>(Parameters.ElementNames[ElementIdx].ToString()))
393     Вызывает Object->SetArrayField(TEXT("ElementNames"), ElementNames)
394     Выходит из ближайшего цикла или switch — break;
397   Ветка Action::EType::NamedDiscreteInclusive
399     Объявляет — const Action::FSchemaNamedDiscreteInclusiveParameters Parameters = ActionSchema.GetNamedDiscreteInclusive(ActionSchemaElement);
401     Вызывает Object->SetStringField(TEXT("Type"), TEXT("NamedDiscreteInclusive"))
403     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames;
404     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
406       Вызывает ElementNames.Add(MakeShared<FJsonValueString>(Parameters.ElementNames[ElementIdx].ToString()))
409     Вызывает Object->SetArrayField(TEXT("ElementNames"), ElementNames)
410     Выходит из ближайшего цикла или switch — break;
413   Ветка Action::EType::And
415     Объявляет — const Action::FSchemaAndParameters Parameters = ActionSchema.GetAnd(ActionSchemaElement);
417     Вызывает Object->SetStringField(TEXT("Type"), TEXT("And"))
419     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
420     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
422       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertActionSchemaToJSON(ActionSchema, Parameters.Elements[SubElementIdx]);
423       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
424       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
427     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
428     Выходит из ближайшего цикла или switch — break;
431   Ветка Action::EType::OrExclusive
433     Объявляет — const Action::FSchemaOrExclusiveParameters Parameters = ActionSchema.GetOrExclusive(ActionSchemaElement);
435     Вызывает Object->SetStringField(TEXT("Type"), TEXT("OrExclusive"))
437     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
438     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
440       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertActionSchemaToJSON(ActionSchema, Parameters.Elements[SubElementIdx]);
441       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
442       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
445     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
446     Выходит из ближайшего цикла или switch — break;
449   Ветка Action::EType::OrInclusive
451     Объявляет — const Action::FSchemaOrInclusiveParameters Parameters = ActionSchema.GetOrInclusive(ActionSchemaElement);
453     Вызывает Object->SetStringField(TEXT("Type"), TEXT("OrInclusive"))
455     Объявляет — TSharedPtr<FJsonObject> SubObject = MakeShared<FJsonObject>();
456     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
458       Объявляет — TSharedPtr<FJsonObject> SubElement = ConvertActionSchemaToJSON(ActionSchema, Parameters.Elements[SubElementIdx]);
459       Вызывает SubElement->SetNumberField(TEXT("Index"), SubElementIdx)
460       Вызывает SubObject->SetObjectField(Parameters.ElementNames[SubElementIdx].ToString(), SubElement)
463     Вызывает Object->SetObjectField(TEXT("Elements"), SubObject)
464     Выходит из ближайшего цикла или switch — break;
467   Ветка Action::EType::Array
469     Объявляет — const Action::FSchemaArrayParameters Parameters = ActionSchema.GetArray(ActionSchemaElement);
471     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Array"))
472     Вызывает Object->SetNumberField(TEXT("Num"), Parameters.Num)
473     Вызывает Object->SetObjectField(TEXT("Element"), ConvertActionSchemaToJSON(ActionSchema, Parameters.Element))
474     Выходит из ближайшего цикла или switch — break;
477   Ветка Action::EType::Encoding
479     Объявляет — const Action::FSchemaEncodingParameters Parameters = ActionSchema.GetEncoding(ActionSchemaElement);
481     Вызывает Object->SetStringField(TEXT("Type"), TEXT("Encoding"))
482     Вызывает Object->SetNumberField(TEXT("EncodingSize"), Parameters.EncodingSize)
483     Вызывает Object->SetNumberField(TEXT("EncodingDepth"), Parameters.LayerNum)
484     Вызывает Object->SetStringField(TEXT("ActivationFunction"), UE::Learning::Action::GetEncodingActivationAsString(Parameters.ActivationFunction))
485     Вызывает Object->SetObjectField(TEXT("Element"), ConvertActionSchemaToJSON(ActionSchema, Parameters.Element))
486     Выходит из ближайшего цикла или switch — break;
489   Ветка default
490     Вызывает checkNoEntry()
493 Возвращает Object
```

<a id="sym-255883"></a>

## UE::Learning::Trainer::IsObservationSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 496 · function

```
bool UE::Learning::Trainer::IsObservationSchemaSubsetCompatible(const FString & SourceJsonString,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

AST · строки 496–507

```
498 Объявляет — TSharedPtr<FJsonObject> JsonObject;
499 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(SourceJsonString);
501 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
503   Возвращает IsObservationSchemaSubsetCompatible(JsonObject.ToSharedRef(), ObservationSchema, ObservationSchemaElement)
506 Возвращает false
```

<a id="sym-255884"></a>

## UE::Learning::Trainer::IsObservationSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 509 · function

```
bool UE::Learning::Trainer::IsObservationSchemaSubsetCompatible(const TSharedRef<FJsonObject> Object,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

AST · строки 509–810

```
511 Если (Object->GetNumberField(TEXT("VectorSize")) < ObservationSchema.GetObservationVectorSize(ObservationSchemaElement) || Object->GetNumberField(TEXT("EncodedSize")) < ObservationSchema.GetEncodedVectorSize(ObservationSchemaElement))
514   Возвращает false
517 Выбор ветви — switch (ObservationSchema.GetType(ObservationSchemaElement))
519   Ветка Observation::EType::Null
521     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("Null")
524   Ветка Observation::EType::Continuous
526     Объявляет — const Observation::FSchemaContinuousParameters Parameters = ObservationSchema.GetContinuous(ObservationSchemaElement);
528     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("Continuous") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
533   Ветка Observation::EType::DiscreteExclusive
535     Объявляет — const Observation::FSchemaDiscreteExclusiveParameters Parameters = ObservationSchema.GetDiscreteExclusive(ObservationSchemaElement);
537     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("DiscreteExclusive") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
542   Ветка Observation::EType::DiscreteInclusive
544     Объявляет — const Observation::FSchemaDiscreteInclusiveParameters Parameters = ObservationSchema.GetDiscreteInclusive(ObservationSchemaElement);
546     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("DiscreteInclusive") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
551   Ветка Observation::EType::NamedDiscreteExclusive
553     Объявляет — const Observation::FSchemaNamedDiscreteExclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteExclusive(ObservationSchemaElement);
555     Если (Object->GetStringField(TEXT("Type")) != TEXT("NamedDiscreteExclusive"))
557       Возвращает false
560     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
561     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
563       Объявляет — bool bFound = false;
564       Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
566         Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
568           Записывает в bFound значение true
569           Выходит из ближайшего цикла или switch — break;
573       Если (!bFound)
575         Возвращает false
579     Возвращает true
582   Ветка Observation::EType::NamedDiscreteInclusive
584     Объявляет — const Observation::FSchemaNamedDiscreteInclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteInclusive(ObservationSchemaElement);
586     Если (Object->GetStringField(TEXT("Type")) != TEXT("NamedDiscreteInclusive"))
588       Возвращает false
591     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
592     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
594       Объявляет — bool bFound = false;
595       Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
597         Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
599           Записывает в bFound значение true
600           Выходит из ближайшего цикла или switch — break;
604       Если (!bFound)
606         Возвращает false
610     Возвращает true
613   Ветка Observation::EType::And
615     Объявляет — const Observation::FSchemaAndParameters Parameters = ObservationSchema.GetAnd(ObservationSchemaElement);
617     Если (Object->GetStringField(TEXT("Type")) != TEXT("And"))
619       Возвращает false
622     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
623     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
625       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
626       Если (SubElement.IsValid())
628         Объявляет — bool bResult = IsObservationSchemaSubsetCompatible(SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[SubElementIdx]);
629         Если (!bResult)
631           Возвращает false
634       Иначе
636         Возвращает false
640     Возвращает true
643   Ветка Observation::EType::OrExclusive
645     Объявляет — const Observation::FSchemaOrExclusiveParameters Parameters = ObservationSchema.GetOrExclusive(ObservationSchemaElement);
647     Если (Object->GetStringField(TEXT("Type")) != TEXT("OrExclusive"))
649       Возвращает false
652     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
653     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
655       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
656       Если (SubElement.IsValid())
658         Объявляет — bool bResult = IsObservationSchemaSubsetCompatible(SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[SubElementIdx]);
659         Если (!bResult)
661           Возвращает false
664       Иначе
666         Возвращает false
670     Возвращает true
673   Ветка Observation::EType::OrInclusive
675     Объявляет — const Observation::FSchemaOrInclusiveParameters Parameters = ObservationSchema.GetOrInclusive(ObservationSchemaElement);
677     Если (Object->GetStringField(TEXT("Type")) != TEXT("OrInclusive"))
679       Возвращает false
682     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
683     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
685       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
686       Если (SubElement.IsValid())
688         Объявляет — bool bResult = IsObservationSchemaSubsetCompatible(SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[SubElementIdx]);
689         Если (!bResult)
691           Возвращает false
694       Иначе
696         Возвращает false
700     Возвращает true
703   Ветка Observation::EType::Array
705     Объявляет — const Observation::FSchemaArrayParameters Parameters = ObservationSchema.GetArray(ObservationSchemaElement);
707     Если (Object->GetStringField(TEXT("Type")) != TEXT("Array") || Object->GetNumberField(TEXT("Num")) != Parameters.Num)
710       Возвращает false
713     Возвращает IsObservationSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
716   Ветка Observation::EType::Set
718     Объявляет — const Observation::FSchemaSetParameters Parameters = ObservationSchema.GetSet(ObservationSchemaElement);
720     Если (Object->GetStringField(TEXT("Type")) != TEXT("Set") || Object->GetNumberField(TEXT("MaxNum")) != Parameters.MaxNum)
723       Возвращает false
726     Возвращает IsObservationSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
729   Ветка Observation::EType::Encoding
731     Объявляет — const Observation::FSchemaEncodingParameters Parameters = ObservationSchema.GetEncoding(ObservationSchemaElement);
733     Если (Object->GetStringField(TEXT("Type")) != TEXT("Encoding"))
735       Возвращает false
738     Возвращает IsObservationSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
741   Ветка Observation::EType::Conv1d
743     Объявляет — const Observation::FSchemaConv1dParameters Parameters = ObservationSchema.GetConv1d(ObservationSchemaElement);
745     Если (Object->GetStringField(TEXT("Type")) != TEXT("Conv1d"))
747       Возвращает false
750     Возвращает IsObservationSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
753   Ветка Observation::EType::Conv2d
755     Объявляет — const Observation::FSchemaConv2dParameters Parameters = ObservationSchema.GetConv2d(ObservationSchemaElement);
757     Если (Object->GetStringField(TEXT("Type")) != TEXT("Conv2d"))
759       Возвращает false
762     Возвращает IsObservationSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
765   Ветка Observation::EType::Sparse
767     Объявляет — const Observation::FSchemaSparseParameters Parameters = ObservationSchema.GetSparse(ObservationSchemaElement);
769     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("Sparse") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
774   Ветка Observation::EType::NamedSparse
776     Объявляет — const Observation::FSchemaNamedSparseParameters Parameters = ObservationSchema.GetNamedSparse(ObservationSchemaElement);
778     Если (Object->GetStringField(TEXT("Type")) != TEXT("NamedSparse"))
780       Возвращает false
783     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
784     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
786       Объявляет — bool bFound = false;
787       Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
789         Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
791           Записывает в bFound значение true
792           Выходит из ближайшего цикла или switch — break;
796       Если (!bFound)
798         Возвращает false
802     Возвращает true
805   Ветка default
806     Вызывает checkNoEntry()
809 Возвращает false
```

<a id="sym-255885"></a>

## UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 812 · function

```
TArray<int32> UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices(const FString & SourceJsonString,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

AST · строки 812–826

```
814 Объявляет — TSharedPtr<FJsonObject> JsonObject;
815 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(SourceJsonString);
817 Объявляет — TArray<int32> Output;
819 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
821   Объявляет — int32 NextIndex = 0;
822   Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Output, JsonObject.ToSharedRef(), ObservationSchema, ObservationSchemaElement)
825 Возвращает Output
```

<a id="sym-255886"></a>

## UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 828 · function

```
void UE::Learning::Trainer::ComputeObservationSchemaSubsetIndices(int32 & NextIndex,TArray<int32> & Indices,const TSharedRef<FJsonObject> Object,const Observation::FSchema & ObservationSchema,const Observation::FSchemaElement & ObservationSchemaElement)
```

AST · строки 828–1120

```
835 Если (Object->GetStringField(TEXT("Type")) == TEXT("Null"))
838   Завершает вызов без значения
840 Если ((Object->GetStringField(TEXT("Type")) != TEXT("Null")) && ObservationSchema.GetType(ObservationSchemaElement) == Observation::EType::Null)
843   Объявляет — int32 VectorSize = Object->GetNumberField(TEXT("VectorSize"));
844   Обновляет NextIndex операцией += с VectorSize
845   Завершает вызов без значения
847 Иначе
847   Если (Object->GetStringField(TEXT("Type")) == TEXT("Continuous"))
849     Объявляет — const Observation::FSchemaContinuousParameters Parameters = ObservationSchema.GetContinuous(ObservationSchemaElement);
851     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
853       Вызывает Indices.Add(NextIndex)
854       Операция — NextIndex++
857     Завершает вызов без значения
859   Иначе
859     Если (Object->GetStringField(TEXT("Type")) == TEXT("DiscreteExclusive"))
861       Объявляет — const Observation::FSchemaDiscreteExclusiveParameters Parameters = ObservationSchema.GetDiscreteExclusive(ObservationSchemaElement);
863       Цикл — for (int32 i = 0; i < Parameters.Num; i++)
865         Вызывает Indices.Add(NextIndex)
866         Операция — NextIndex++
869       Завершает вызов без значения
871     Иначе
871       Если (Object->GetStringField(TEXT("Type")) == TEXT("DiscreteInclusive"))
873         Объявляет — const Observation::FSchemaDiscreteInclusiveParameters Parameters = ObservationSchema.GetDiscreteInclusive(ObservationSchemaElement);
875         Цикл — for (int32 i = 0; i < Parameters.Num; i++)
877           Вызывает Indices.Add(NextIndex)
878           Операция — NextIndex++
881         Завершает вызов без значения
883       Иначе
883         Если (Object->GetStringField(TEXT("Type")) == TEXT("NamedDiscreteExclusive"))
885           Объявляет — const Observation::FSchemaNamedDiscreteExclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteExclusive(ObservationSchemaElement);
887           Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
888           Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
890             Объявляет — bool bFound = false;
891             Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
893               Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
895                 Записывает в bFound значение true
896                 Выходит из ближайшего цикла или switch — break;
900             Если (bFound)
902               Вызывает Indices.Add(NextIndex)
905             Операция — NextIndex++
908           Завершает вызов без значения
910         Иначе
910           Если (Object->GetStringField(TEXT("Type")) == TEXT("NamedDiscreteInclusive"))
912             Объявляет — const Observation::FSchemaNamedDiscreteInclusiveParameters Parameters = ObservationSchema.GetNamedDiscreteInclusive(ObservationSchemaElement);
914             Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
915             Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
917               Объявляет — bool bFound = false;
918               Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
920                 Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
922                   Записывает в bFound значение true
923                   Выходит из ближайшего цикла или switch — break;
927               Если (bFound)
929                 Вызывает Indices.Add(NextIndex)
932               Операция — NextIndex++
935             Завершает вызов без значения
937           Иначе
937             Если (Object->GetStringField(TEXT("Type")) == TEXT("And"))
939               Объявляет — const Observation::FSchemaAndParameters Parameters = ObservationSchema.GetAnd(ObservationSchemaElement);
941               Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
942               Объявляет — TArray<FJsonObject::FStringType> ElementNames;
943               Вызывает SubObject->Values.GetKeys(ElementNames)
945               Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
947                 Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
949                 Объявляет — bool bFound = false;
950                 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
952                   Если (ElementName == Parameters.ElementNames[ElementIdx])
954                     Записывает в bFound значение true
955                     Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[ElementIdx])
956                     Выходит из ближайшего цикла или switch — break;
960                 Если (!bFound)
962                   Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
963                   Обновляет NextIndex операцией += с VectorSize
967               Завершает вызов без значения
969             Иначе
969               Если (Object->GetStringField(TEXT("Type")) == TEXT("OrExclusive"))
971                 Объявляет — const Observation::FSchemaOrExclusiveParameters Parameters = ObservationSchema.GetOrExclusive(ObservationSchemaElement);
973                 Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
974                 Объявляет — TArray<FJsonObject::FStringType> ElementNames;
975                 Вызывает SubObject->Values.GetKeys(ElementNames)
977                 Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
979                   Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
981                   Объявляет — bool bFound = false;
982                   Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
984                     Если (ElementName == Parameters.ElementNames[ElementIdx])
986                       Записывает в bFound значение true
987                       Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[ElementIdx])
988                       Выходит из ближайшего цикла или switch — break;
992                   Если (!bFound)
994                     Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
995                     Обновляет NextIndex операцией += с VectorSize
999                 Завершает вызов без значения
1001               Иначе
1001                 Если (Object->GetStringField(TEXT("Type")) == TEXT("OrInclusive"))
1003                   Объявляет — const Observation::FSchemaOrInclusiveParameters Parameters = ObservationSchema.GetOrInclusive(ObservationSchemaElement);
1005                   Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1006                   Объявляет — TArray<FJsonObject::FStringType> ElementNames;
1007                   Вызывает SubObject->Values.GetKeys(ElementNames)
1009                   Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
1011                     Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
1013                     Объявляет — bool bFound = false;
1014                     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1016                       Если (ElementName == Parameters.ElementNames[ElementIdx])
1018                         Записывает в bFound значение true
1019                         Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ObservationSchema, Parameters.Elements[ElementIdx])
1020                         Выходит из ближайшего цикла или switch — break;
1024                     Если (!bFound)
1026                       Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
1027                       Обновляет NextIndex операцией += с VectorSize
1031                   Завершает вызов без значения
1033                 Иначе
1033                   Если (Object->GetStringField(TEXT("Type")) == TEXT("Array"))
1035                     Объявляет — const Observation::FSchemaArrayParameters Parameters = ObservationSchema.GetArray(ObservationSchemaElement);
1037                     Цикл — for (int i = 0; i < Parameters.Num; i++)
1039                       Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
1042                     Завершает вызов без значения
1044                   Иначе
1044                     Если (Object->GetStringField(TEXT("Type")) == TEXT("Set"))
1046                       Объявляет — const Observation::FSchemaSetParameters Parameters = ObservationSchema.GetSet(ObservationSchemaElement);
1048                       Цикл — for (int i = 0; i < Parameters.MaxNum; i++)
1050                         Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
1053                       Завершает вызов без значения
1055                     Иначе
1055                       Если (Object->GetStringField(TEXT("Type")) == TEXT("Encoding"))
1057                         Объявляет — const Observation::FSchemaEncodingParameters Parameters = ObservationSchema.GetEncoding(ObservationSchemaElement);
1059                         Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
1061                         Завершает вызов без значения
1063                       Иначе
1063                         Если (Object->GetStringField(TEXT("Type")) == TEXT("Conv1d"))
1065                           Объявляет — const Observation::FSchemaConv1dParameters Parameters = ObservationSchema.GetConv1d(ObservationSchemaElement);
1067                           Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
1069                           Завершает вызов без значения
1071                         Иначе
1071                           Если (Object->GetStringField(TEXT("Type")) == TEXT("Conv2d"))
1073                             Объявляет — const Observation::FSchemaConv2dParameters Parameters = ObservationSchema.GetConv2d(ObservationSchemaElement);
1075                             Вызывает ComputeObservationSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ObservationSchema, Parameters.Element)
1077                             Завершает вызов без значения
1079                           Иначе
1079                             Если (Object->GetStringField(TEXT("Type")) == TEXT("Sparse"))
1081                               Объявляет — const Observation::FSchemaSparseParameters Parameters = ObservationSchema.GetSparse(ObservationSchemaElement);
1083                               Цикл — for (int32 i = 0; i < Parameters.Num; i++)
1085                                 Вызывает Indices.Add(NextIndex)
1086                                 Операция — NextIndex++
1089                               Завершает вызов без значения
1091                             Иначе
1091                               Если (Object->GetStringField(TEXT("Type")) == TEXT("NamedSparse"))
1093                                 Объявляет — const Observation::FSchemaNamedSparseParameters Parameters = ObservationSchema.GetNamedSparse(ObservationSchemaElement);
1095                                 Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
1096                                 Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
1098                                   Объявляет — bool bFound = false;
1099                                   Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1101                                     Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
1103                                       Записывает в bFound значение true
1104                                       Выходит из ближайшего цикла или switch — break;
1108                                   Если (bFound)
1110                                     Вызывает Indices.Add(NextIndex)
1113                                   Операция — NextIndex++
1116                                 Завершает вызов без значения
1119 Вызывает checkNoEntry()
```

<a id="sym-255887"></a>

## UE::Learning::Trainer::IsActionSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1122 · function

```
bool UE::Learning::Trainer::IsActionSchemaSubsetCompatible(const FString & SourceJsonString,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

AST · строки 1122–1133

```
1124 Объявляет — TSharedPtr<FJsonObject> JsonObject;
1125 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(SourceJsonString);
1127 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
1129   Возвращает IsActionSchemaSubsetCompatible(JsonObject.ToSharedRef(), ActionSchema, ActionSchemaElement)
1132 Возвращает false
```

<a id="sym-255888"></a>

## UE::Learning::Trainer::IsActionSchemaSubsetCompatible

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1135 · function

```
bool UE::Learning::Trainer::IsActionSchemaSubsetCompatible(const TSharedRef<FJsonObject> Object,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

AST · строки 1135–1362

```
1137 Если (Object->GetNumberField(TEXT("VectorSize")) < ActionSchema.GetActionVectorSize(ActionSchemaElement) || Object->GetNumberField(TEXT("EncodedSize")) < ActionSchema.GetEncodedVectorSize(ActionSchemaElement))
1140   Возвращает false
1143 Выбор ветви — switch (ActionSchema.GetType(ActionSchemaElement))
1145   Ветка Action::EType::Null
1147     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("Null")
1150   Ветка Action::EType::Continuous
1152     Объявляет — const Action::FSchemaContinuousParameters Parameters = ActionSchema.GetContinuous(ActionSchemaElement);
1154     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("Continuous") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
1159   Ветка Action::EType::DiscreteExclusive
1161     Объявляет — const Action::FSchemaDiscreteExclusiveParameters Parameters = ActionSchema.GetDiscreteExclusive(ActionSchemaElement);
1163     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("DiscreteExclusive") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
1168   Ветка Action::EType::DiscreteInclusive
1170     Объявляет — const Action::FSchemaDiscreteInclusiveParameters Parameters = ActionSchema.GetDiscreteInclusive(ActionSchemaElement);
1172     Возвращает Object->GetStringField(TEXT("Type")) == TEXT("DiscreteInclusive") && Object->GetNumberField(TEXT("Num")) == Parameters.Num
1177   Ветка Action::EType::NamedDiscreteExclusive
1179     Объявляет — const Action::FSchemaNamedDiscreteExclusiveParameters Parameters = ActionSchema.GetNamedDiscreteExclusive(ActionSchemaElement);
1181     Если (Object->GetStringField(TEXT("Type")) != TEXT("NamedDiscreteExclusive"))
1183       Возвращает false
1186     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
1187     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1189       Объявляет — bool bFound = false;
1190       Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
1192         Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
1194           Записывает в bFound значение true
1195           Выходит из ближайшего цикла или switch — break;
1199       Если (!bFound)
1201         Возвращает false
1205     Возвращает true
1208   Ветка Action::EType::NamedDiscreteInclusive
1210     Объявляет — const Action::FSchemaNamedDiscreteInclusiveParameters Parameters = ActionSchema.GetNamedDiscreteInclusive(ActionSchemaElement);
1212     Если (Object->GetStringField(TEXT("Type")) != TEXT("NamedDiscreteInclusive"))
1214       Возвращает false
1217     Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
1218     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1220       Объявляет — bool bFound = false;
1221       Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
1223         Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
1225           Записывает в bFound значение true
1226           Выходит из ближайшего цикла или switch — break;
1230       Если (!bFound)
1232         Возвращает false
1236     Возвращает true
1239   Ветка Action::EType::And
1241     Объявляет — const Action::FSchemaAndParameters Parameters = ActionSchema.GetAnd(ActionSchemaElement);
1243     Если (Object->GetStringField(TEXT("Type")) != TEXT("And"))
1245       Возвращает false
1248     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1249     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
1251       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
1252       Если (SubElement.IsValid())
1254         Объявляет — bool bResult = IsActionSchemaSubsetCompatible(SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[SubElementIdx]);
1255         Если (!bResult)
1257           Возвращает false
1260       Иначе
1262         Возвращает false
1266     Возвращает true
1269   Ветка Action::EType::OrExclusive
1271     Объявляет — const Action::FSchemaOrExclusiveParameters Parameters = ActionSchema.GetOrExclusive(ActionSchemaElement);
1273     Если (Object->GetStringField(TEXT("Type")) != TEXT("OrExclusive"))
1275       Возвращает false
1278     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1279     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
1281       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
1282       Если (SubElement.IsValid())
1284         Объявляет — bool bResult = IsActionSchemaSubsetCompatible(SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[SubElementIdx]);
1285         Если (!bResult)
1287           Возвращает false
1290       Иначе
1292         Возвращает false
1296     Возвращает true
1299   Ветка Action::EType::OrInclusive
1301     Объявляет — const Action::FSchemaOrInclusiveParameters Parameters = ActionSchema.GetOrInclusive(ActionSchemaElement);
1303     Если (Object->GetStringField(TEXT("Type")) != TEXT("OrInclusive"))
1305       Возвращает false
1308     Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1309     Цикл — for (int32 SubElementIdx = 0; SubElementIdx < Parameters.Elements.Num(); SubElementIdx++)
1311       Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(Parameters.ElementNames[SubElementIdx].ToString());
1312       Если (SubElement.IsValid())
1314         Объявляет — bool bResult = IsActionSchemaSubsetCompatible(SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[SubElementIdx]);
1315         Если (!bResult)
1317           Возвращает false
1320       Иначе
1322         Возвращает false
1326     Возвращает true
1329   Ветка Action::EType::Array
1331     Объявляет — const Action::FSchemaArrayParameters Parameters = ActionSchema.GetArray(ActionSchemaElement);
1333     Если (Object->GetStringField(TEXT("Type")) != TEXT("Array") || Object->GetNumberField(TEXT("Num")) != Parameters.Num)
1336       Возвращает false
1339     Возвращает IsActionSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ActionSchema, Parameters.Element)
1342   Ветка Action::EType::Encoding
1344     Объявляет — const Action::FSchemaEncodingParameters Parameters = ActionSchema.GetEncoding(ActionSchemaElement);
1346     Если (Object->GetStringField(TEXT("Type")) != TEXT("Encoding") || Object->GetNumberField(TEXT("EncodingSize")) != Parameters.EncodingSize || Object->GetNumberField(TEXT("EncodingDepth")) != Parameters.LayerNum || Object->GetStringField(TEXT("ActivationFunction")) != UE::Learning::Action::GetEncodingActivationAsString(Parameters.ActivationFunction))
1351       Возвращает false
1354     Возвращает IsActionSchemaSubsetCompatible(Object->GetObjectField(TEXT("Element")).ToSharedRef(), ActionSchema, Parameters.Element)
1357   Ветка default
1358     Вызывает checkNoEntry()
1361 Возвращает false
```

<a id="sym-255889"></a>

## UE::Learning::Trainer::ComputeActionSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1364 · function

```
TArray<int32> UE::Learning::Trainer::ComputeActionSchemaSubsetIndices(const FString & SourceJsonString,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

AST · строки 1364–1378

```
1366 Объявляет — TSharedPtr<FJsonObject> JsonObject;
1367 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(SourceJsonString);
1369 Объявляет — TArray<int32> Output;
1371 Если (FJsonSerializer::Deserialize(Reader, JsonObject) && JsonObject.IsValid())
1373   Объявляет — int32 NextIndex = 0;
1374   Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Output, JsonObject.ToSharedRef(), ActionSchema, ActionSchemaElement)
1377 Возвращает Output
```

<a id="sym-255890"></a>

## UE::Learning::Trainer::ComputeActionSchemaSubsetIndices

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1380 · function

```
void UE::Learning::Trainer::ComputeActionSchemaSubsetIndices(int32 & NextIndex,TArray<int32> & Indices,const TSharedRef<FJsonObject> Object,const Action::FSchema & ActionSchema,const Action::FSchemaElement & ActionSchemaElement)
```

AST · строки 1380–1603

```
1383 Если (Object->GetStringField(TEXT("Type")) == TEXT("Null"))
1386   Завершает вызов без значения
1388 Если ((Object->GetStringField(TEXT("Type")) != TEXT("Null")) && ActionSchema.GetType(ActionSchemaElement) == Action::EType::Null)
1391   Объявляет — int32 VectorSize = Object->GetNumberField(TEXT("VectorSize"));
1392   Обновляет NextIndex операцией += с VectorSize
1393   Завершает вызов без значения
1395 Иначе
1395   Если (Object->GetStringField(TEXT("Type")) == TEXT("Continuous"))
1397     Объявляет — const Action::FSchemaContinuousParameters Parameters = ActionSchema.GetContinuous(ActionSchemaElement);
1399     Цикл — for (int32 i = 0; i < Parameters.Num; i++)
1401       Вызывает Indices.Add(NextIndex)
1402       Операция — NextIndex++
1405     Завершает вызов без значения
1407   Иначе
1407     Если (Object->GetStringField(TEXT("Type")) == TEXT("DiscreteExclusive"))
1409       Объявляет — const Action::FSchemaDiscreteExclusiveParameters Parameters = ActionSchema.GetDiscreteExclusive(ActionSchemaElement);
1411       Цикл — for (int32 i = 0; i < Parameters.Num; i++)
1413         Вызывает Indices.Add(NextIndex)
1414         Операция — NextIndex++
1417       Завершает вызов без значения
1419     Иначе
1419       Если (Object->GetStringField(TEXT("Type")) == TEXT("DiscreteInclusive"))
1421         Объявляет — const Action::FSchemaDiscreteInclusiveParameters Parameters = ActionSchema.GetDiscreteInclusive(ActionSchemaElement);
1423         Цикл — for (int32 i = 0; i < Parameters.Num; i++)
1425           Вызывает Indices.Add(NextIndex)
1426           Операция — NextIndex++
1429         Завершает вызов без значения
1431       Иначе
1431         Если (Object->GetStringField(TEXT("Type")) == TEXT("NamedDiscreteExclusive"))
1433           Объявляет — const Action::FSchemaNamedDiscreteExclusiveParameters Parameters = ActionSchema.GetNamedDiscreteExclusive(ActionSchemaElement);
1435           Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
1436           Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
1438             Объявляет — bool bFound = false;
1439             Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1441               Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
1443                 Записывает в bFound значение true
1444                 Выходит из ближайшего цикла или switch — break;
1448             Если (bFound)
1450               Вызывает Indices.Add(NextIndex)
1453             Операция — NextIndex++
1456           Завершает вызов без значения
1458         Иначе
1458           Если (Object->GetStringField(TEXT("Type")) == TEXT("NamedDiscreteInclusive"))
1460             Объявляет — const Action::FSchemaNamedDiscreteInclusiveParameters Parameters = ActionSchema.GetNamedDiscreteInclusive(ActionSchemaElement);
1462             Объявляет — TArray<TSharedPtr<FJsonValue>> ElementNames = Object->GetArrayField(TEXT("ElementNames"));
1463             Перебор — for (const TSharedPtr<FJsonValue>& ElementName : ElementNames)
1465               Объявляет — bool bFound = false;
1466               Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1468                 Если (ElementName->Type == EJson::String && ElementName->AsString() == Parameters.ElementNames[ElementIdx].ToString())
1470                   Записывает в bFound значение true
1471                   Выходит из ближайшего цикла или switch — break;
1475               Если (bFound)
1477                 Вызывает Indices.Add(NextIndex)
1480               Операция — NextIndex++
1483             Завершает вызов без значения
1485           Иначе
1485             Если (Object->GetStringField(TEXT("Type")) == TEXT("And"))
1487               Объявляет — const Action::FSchemaAndParameters Parameters = ActionSchema.GetAnd(ActionSchemaElement);
1489               Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1490               Объявляет — TArray<FJsonObject::FStringType> ElementNames;
1491               Вызывает SubObject->Values.GetKeys(ElementNames)
1493               Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
1495                 Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
1497                 Объявляет — bool bFound = false;
1498                 Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1500                   Если (ElementName == Parameters.ElementNames[ElementIdx])
1502                     Записывает в bFound значение true
1503                     Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[ElementIdx])
1504                     Выходит из ближайшего цикла или switch — break;
1508                 Если (!bFound)
1510                   Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
1511                   Обновляет NextIndex операцией += с VectorSize
1515               Завершает вызов без значения
1517             Иначе
1517               Если (Object->GetStringField(TEXT("Type")) == TEXT("OrExclusive"))
1519                 Объявляет — const Action::FSchemaOrExclusiveParameters Parameters = ActionSchema.GetOrExclusive(ActionSchemaElement);
1521                 Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1522                 Объявляет — TArray<FJsonObject::FStringType> ElementNames;
1523                 Вызывает SubObject->Values.GetKeys(ElementNames)
1525                 Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
1527                   Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
1529                   Объявляет — bool bFound = false;
1530                   Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1532                     Если (ElementName == Parameters.ElementNames[ElementIdx])
1534                       Записывает в bFound значение true
1535                       Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[ElementIdx])
1536                       Выходит из ближайшего цикла или switch — break;
1540                   Если (!bFound)
1542                     Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
1543                     Обновляет NextIndex операцией += с VectorSize
1547                 Завершает вызов без значения
1549               Иначе
1549                 Если (Object->GetStringField(TEXT("Type")) == TEXT("OrInclusive"))
1551                   Объявляет — const Action::FSchemaOrInclusiveParameters Parameters = ActionSchema.GetOrInclusive(ActionSchemaElement);
1553                   Объявляет — TSharedPtr<FJsonObject> SubObject = Object->GetObjectField(TEXT("Elements"));
1554                   Объявляет — TArray<FJsonObject::FStringType> ElementNames;
1555                   Вызывает SubObject->Values.GetKeys(ElementNames)
1557                   Перебор — for (const FJsonObject::FStringType& ElementName : ElementNames)
1559                     Объявляет — TSharedPtr<FJsonObject> SubElement = SubObject->GetObjectField(ElementName);
1561                     Объявляет — bool bFound = false;
1562                     Цикл — for (int32 ElementIdx = 0; ElementIdx < Parameters.ElementNames.Num(); ElementIdx++)
1564                       Если (ElementName == Parameters.ElementNames[ElementIdx])
1566                         Записывает в bFound значение true
1567                         Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Indices, SubElement.ToSharedRef(), ActionSchema, Parameters.Elements[ElementIdx])
1568                         Выходит из ближайшего цикла или switch — break;
1572                     Если (!bFound)
1574                       Объявляет — int32 VectorSize = SubElement->GetNumberField(TEXT("VectorSize"));
1575                       Обновляет NextIndex операцией += с VectorSize
1579                   Завершает вызов без значения
1581                 Иначе
1581                   Если (Object->GetStringField(TEXT("Type")) == TEXT("Array"))
1583                     Объявляет — const Action::FSchemaArrayParameters Parameters = ActionSchema.GetArray(ActionSchemaElement);
1585                     Цикл — for (int i = 0; i < Parameters.Num; i++)
1587                       Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ActionSchema, Parameters.Element)
1590                     Завершает вызов без значения
1592                   Иначе
1592                     Если (Object->GetStringField(TEXT("Type")) == TEXT("Encoding"))
1594                       Объявляет — const Action::FSchemaEncodingParameters Parameters = ActionSchema.GetEncoding(ActionSchemaElement);
1596                       Вызывает ComputeActionSchemaSubsetIndices(NextIndex, Indices, Object->GetObjectField(TEXT("Element")).ToSharedRef(), ActionSchema, Parameters.Element)
1598                       Завершает вызов без значения
1602 Вызывает checkNoEntry()
```

<a id="sym-255891"></a>

## UE::Learning::Trainer::GetDeviceString

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1605 · function

```
const TCHAR * UE::Learning::Trainer::GetDeviceString(const ETrainerDevice Device)
```

AST · строки 1605–1613

```
1607 Выбор ветви — switch (Device)
1609   Ветка ETrainerDevice::GPU
1609     Возвращает TEXT("GPU")
1610   Ветка ETrainerDevice::CPU
1610     Возвращает TEXT("CPU")
1611   Ветка default
1611     Вызывает checkNoEntry()
1611     Возвращает TEXT("Unknown")
```

<a id="sym-255892"></a>

## UE::Learning::Trainer::GetResponseString

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1615 · function

```
const TCHAR * UE::Learning::Trainer::GetResponseString(const ETrainerResponse Response)
```

AST · строки 1615–1626

```
1617 Выбор ветви — switch (Response)
1619   Ветка ETrainerResponse::Success
1619     Возвращает TEXT("Success")
1620   Ветка ETrainerResponse::Unexpected
1620     Возвращает TEXT("Unexpected communication received")
1621   Ветка ETrainerResponse::Completed
1621     Возвращает TEXT("Training completed")
1622   Ветка ETrainerResponse::Stopped
1622     Возвращает TEXT("Training stopped")
1623   Ветка ETrainerResponse::Timeout
1623     Возвращает TEXT("Communication timeout")
1624   Ветка default
1624     Вызывает checkNoEntry()
1624     Возвращает TEXT("Unknown")
```

<a id="sym-255893"></a>

## UE::Learning::Trainer::DiscountFactorFromHalfLife

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1628 · function

```
float UE::Learning::Trainer::DiscountFactorFromHalfLife(const float HalfLife,const float DeltaTime)
```

AST · строки 1628–1631

```
1630 Возвращает FMath::Pow(0.5f, DeltaTime / FMath::Max(HalfLife, UE_SMALL_NUMBER))
```

<a id="sym-255894"></a>

## UE::Learning::Trainer::DiscountFactorFromHalfLifeSteps

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1633 · function

```
float UE::Learning::Trainer::DiscountFactorFromHalfLifeSteps(const int32 HalfLifeSteps)
```

AST · строки 1633–1638

```
1635 Вызывает checkf(HalfLifeSteps >= 1, TEXT("Number of HalfLifeSteps should be at least 1 but got %i"), HalfLifeSteps)
1637 Возвращает FMath::Pow(0.5f, 1.0f / FMath::Max(HalfLifeSteps, 1))
```

<a id="sym-255895"></a>

## UE::Learning::Trainer::GetPythonExecutablePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1640 · function

```
FString UE::Learning::Trainer::GetPythonExecutablePath(const FString & IntermediateDir)
```

AST · строки 1640–1645

```
1642 Вызывает checkf(PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_LINUX, TEXT("Python only supported on Windows, Mac, and Linux."))
1644 Возвращает IntermediateDir / TEXT("PipInstall") / (PLATFORM_WINDOWS ? TEXT("Scripts/python.exe") : TEXT("bin/python3"))
```

<a id="sym-255896"></a>

## UE::Learning::Trainer::GetSitePackagesPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1647 · function

```
FString UE::Learning::Trainer::GetSitePackagesPath(const FString & EngineDir)
```

AST · строки 1647–1652

```
1649 Вызывает checkf(PLATFORM_WINDOWS || PLATFORM_MAC || PLATFORM_LINUX, TEXT("Python only supported on Windows, Mac, and Linux."))
1651 Возвращает EngineDir / TEXT("Plugins/Experimental/PythonFoundationPackages/Content/Python/Lib") / FPlatformMisc::GetUBTPlatform() / TEXT("site-packages")
```

<a id="sym-255897"></a>

## UE::Learning::Trainer::GetPythonContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1654 · function

```
FString UE::Learning::Trainer::GetPythonContentPath(const FString & EngineDir)
```

AST · строки 1654–1657

```
1656 Возвращает EngineDir / TEXT("Plugins/Experimental/LearningCore/Content/Python/")
```

<a id="sym-255898"></a>

## UE::Learning::Trainer::GetProjectPythonContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1659 · function

```
FString UE::Learning::Trainer::GetProjectPythonContentPath()
```

AST · строки 1659–1662

```
1661 Возвращает FPaths::ProjectContentDir() / TEXT("Python/")
```

<a id="sym-255899"></a>

## UE::Learning::Trainer::GetNneCpuContentPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1664 · function

```
FString UE::Learning::Trainer::GetNneCpuContentPath()
```

AST · строки 1664–1674

```
1666 Объявляет — TSharedPtr<IPlugin> NNERuntimeBasicCpuPlugin = IPluginManager::Get().FindEnabledPlugin(TEXT("NNERuntimeBasicCpu"));
1667 Если (NNERuntimeBasicCpuPlugin.IsValid())
1669   Возвращает FPaths::Combine(NNERuntimeBasicCpuPlugin->GetContentDir(), TEXT("Python"))
1672 Вызывает UE_LOGF(LogLearning, Error, "GetNneCpuContentPath: NNERuntimeBasicCpu plugin not found")
1673 Возвращает FString()
```

<a id="sym-255900"></a>

## UE::Learning::Trainer::GetIntermediatePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTrainer.cpp, строка 1676 · function

```
FString UE::Learning::Trainer::GetIntermediatePath(const FString & IntermediateDir)
```

AST · строки 1676–1679

```
1678 Возвращает IntermediateDir / TEXT("LearningCore")
```

<a id="sym-255901"></a>

## FLearningTrainingModule::StartupModule

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTraining.cpp, строка 5 · function

```
void FLearningTrainingModule::StartupModule()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-255902"></a>

## FLearningTrainingModule::ShutdownModule

Plugins/Experimental/LearningCore/Source/LearningTraining/Private/LearningTraining.cpp, строка 9 · function

```
void FLearningTrainingModule::ShutdownModule()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-255903"></a>

## UE::Learning::FEpisodeBuffer::Resize

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 35 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::Resize(const int32 InMaxInstanceNum,const int32 InMaxStepNum)
```

[Разбор связанной реализации](symbols-0256.md#sym-255735)

Комментарий исходника

```
Resize the experience buffer

@param InMaxInstanceNum				Maximum number of instances
@param InMaxStepNum					Maximum number of steps in an episode
```

<a id="sym-255904"></a>

## UE::Learning::FEpisodeBuffer::Reset

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 40 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::Reset(const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255736)

Комментарий исходника

```
Reset the buffer for the given set of instances
```

<a id="sym-255905"></a>

## UE::Learning::FEpisodeBuffer::AddObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 45 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::AddObservations(const FName & Name,const int32 SchemaId,const int32 Size)
```

[Разбор связанной реализации](symbols-0256.md#sym-255737)

<a id="sym-255906"></a>

## UE::Learning::FEpisodeBuffer::PushObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 47 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushObservations(const int32 ObservationId,const TLearningArrayView<2,const float> InObservations,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255738)

<a id="sym-255907"></a>

## UE::Learning::FEpisodeBuffer::GetObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 49 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetObservations(const int32 ObservationId,const int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255739)

<a id="sym-255908"></a>

## UE::Learning::FEpisodeBuffer::AddActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 54 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::AddActions(const FName & Name,const int32 SchemaId,const int32 Size)
```

[Разбор связанной реализации](symbols-0256.md#sym-255740)

<a id="sym-255909"></a>

## UE::Learning::FEpisodeBuffer::PushActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 56 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushActions(const int32 ActionId,const TLearningArrayView<2,const float> InActions,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255741)

<a id="sym-255910"></a>

## UE::Learning::FEpisodeBuffer::GetActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 58 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetActions(const int32 ActionId,const int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255742)

<a id="sym-255911"></a>

## UE::Learning::FEpisodeBuffer::AddActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 63 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::AddActionModifiers(const FName & Name,const int32 SchemaId,const int32 Size)
```

[Разбор связанной реализации](symbols-0256.md#sym-255743)

<a id="sym-255912"></a>

## UE::Learning::FEpisodeBuffer::PushActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 65 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushActionModifiers(const int32 ActionModifierId,const TLearningArrayView<2,const float> InActionModifiers,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255744)

<a id="sym-255913"></a>

## UE::Learning::FEpisodeBuffer::GetActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 67 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetActionModifiers(const int32 ActiActionModifierIdnId,const int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255745)

<a id="sym-255914"></a>

## UE::Learning::FEpisodeBuffer::AddMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 72 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::AddMemoryStates(const FName & Name,const int32 Size)
```

[Разбор связанной реализации](symbols-0256.md#sym-255746)

<a id="sym-255915"></a>

## UE::Learning::FEpisodeBuffer::PushMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 74 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushMemoryStates(const int32 MemoryStateId,const TLearningArrayView<2,const float> InMemoryStates,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255747)

<a id="sym-255916"></a>

## UE::Learning::FEpisodeBuffer::GetMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 76 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetMemoryStates(const int32 MemoryStateId,const int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255748)

<a id="sym-255917"></a>

## UE::Learning::FEpisodeBuffer::AddRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 81 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::AddRewards(const FName & Name,const int32 Size)
```

[Разбор связанной реализации](symbols-0256.md#sym-255749)

<a id="sym-255918"></a>

## UE::Learning::FEpisodeBuffer::PushRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 84 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushRewards(const int32 RewardId,const TLearningArrayView<1,const float> InRewards,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255750)

Комментарий исходника

```
Convenience overload for pushing rewards from a Training Environment
```

<a id="sym-255919"></a>

## UE::Learning::FEpisodeBuffer::PushRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 86 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::PushRewards(const int32 RewardId,const TLearningArrayView<2,const float> InRewards,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255751)

<a id="sym-255920"></a>

## UE::Learning::FEpisodeBuffer::GetRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 88 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FEpisodeBuffer::GetRewards(const int32 RewardId,const int32 InstanceIdx) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255752)

<a id="sym-255921"></a>

## UE::Learning::FEpisodeBuffer::IncrementEpisodeStepNums

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 93 · prototype

```
UE_API void UE::Learning::FEpisodeBuffer::IncrementEpisodeStepNums(const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255753)

<a id="sym-255922"></a>

## UE::Learning::FEpisodeBuffer::GetEpisodeStepNums

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 95 · prototype

```
UE_API const TLearningArrayView<1,const int32> UE::Learning::FEpisodeBuffer::GetEpisodeStepNums() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255754)

<a id="sym-255923"></a>

## UE::Learning::FEpisodeBuffer::GetMaxInstanceNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 97 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::GetMaxInstanceNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255755)

<a id="sym-255924"></a>

## UE::Learning::FEpisodeBuffer::GetMaxStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 98 · prototype

```
UE_API int32 UE::Learning::FEpisodeBuffer::GetMaxStepNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255756)

<a id="sym-255925"></a>

## UE::Learning::FReplayBuffer::Resize

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 151 · prototype

```
UE_API void UE::Learning::FReplayBuffer::Resize(const FEpisodeBuffer & EpisodeBuffer,const int32 InMaxEpisodeNum=2048,const int32 InMaxStepNum=16384)
```

[Разбор связанной реализации](symbols-0256.md#sym-255757)

Комментарий исходника

```
Resizes the replay buffer.

@param EpisodeBuffer		Determines the dimensionality of the various arrays
@param MaxEpisodeNum		Maximum number of episodes to be stored in the buffer
@param MaxStepNum			Maximum number of steps to be stored in the buffer
```

<a id="sym-255926"></a>

## UE::Learning::FReplayBuffer::Reset

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 159 · prototype

```
UE_API void UE::Learning::FReplayBuffer::Reset()
```

[Разбор связанной реализации](symbols-0256.md#sym-255758)

Комментарий исходника

```
Reset the replay buffer. Does not free memory - just resets episode and sample num to zero.
```

<a id="sym-255927"></a>

## UE::Learning::FReplayBuffer::AddEpisodes

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 173 · prototype

```
UE_API bool UE::Learning::FReplayBuffer::AddEpisodes(const TLearningArrayView<1,const ECompletionMode> InEpisodeCompletionModes,const TArrayView<const TLearningArrayView<2,const float>> InEpisodeFinalObservations,const TArrayView<const TLearningArrayView<2,const float>> InEpisodeFinalMemoryStates,const FEpisodeBuffer & EpisodeBuffer,const FIndexSet Instances,const bool bAddTruncatedEpisodeWhenFull=true)
```

[Разбор связанной реализации](symbols-0256.md#sym-255759)

Комментарий исходника

```
Add a set of episodes to the replay buffer

@param InEpisodeCompletionModes		Array of completion modes for each instance of shape (InstanceNum)
@param InEpisodeFinalObservations		Array of final observations for each instance of shape (InstanceNum, ObservationVectorDimNum)
@param InEpisodeFinalMemoryStates		Array of final memory states (post-evaluation) for each instance of shape (InstanceNum, MemoryStateVectorDimNum)
@param EpisodeBuffer					Episode buffer to add experience from
@param Instances						Instances to add
@param bAddTruncatedEpisodeWhenFull	When enabled, this will add a truncated, partial episode to the buffer when full

@returns								True when the replay buffer is full
```

<a id="sym-255928"></a>

## UE::Learning::FReplayBuffer::AddRecords

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 188 · prototype

```
UE_API void UE::Learning::FReplayBuffer::AddRecords(const int32 InEpisodeNum,const int32 InMaxStepNum,const int32 ObservationSchemaId,const int32 ObservationNum,const int32 ActionSchemaId,const int32 ActionNum,const TLearningArrayView<1,const int32> RecordedEpisodeStarts,const TLearningArrayView<1,const int32> RecordedEpisodeLengths,const TLearningArrayView<2,const float> RecordedObservations,const TLearningArrayView<2,const float> RecordedActions)
```

[Разбор связанной реализации](symbols-0256.md#sym-255760)

Комментарий исходника

```
Alternate way to add data from records generated via imitation learning. Does the resizing needed.

Putting this in place until we have more time later to rewrite how imitation learning stores data. At this
time, it seems logical to have the data records be implemented in terms of EpisodeBuffer(s), in which case
this method may no longer be needed.
```

<a id="sym-255929"></a>

## UE::Learning::FReplayBuffer::HasCompletions

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 200 · prototype

```
UE_API bool UE::Learning::FReplayBuffer::HasCompletions() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255761)

<a id="sym-255930"></a>

## UE::Learning::FReplayBuffer::HasFinalObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 202 · prototype

```
UE_API bool UE::Learning::FReplayBuffer::HasFinalObservations() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255762)

<a id="sym-255931"></a>

## UE::Learning::FReplayBuffer::HasFinalMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 204 · prototype

```
UE_API bool UE::Learning::FReplayBuffer::HasFinalMemoryStates() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255763)

<a id="sym-255932"></a>

## UE::Learning::FReplayBuffer::GetMaxEpisodeNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 206 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetMaxEpisodeNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255764)

<a id="sym-255933"></a>

## UE::Learning::FReplayBuffer::GetMaxStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 207 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetMaxStepNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255765)

<a id="sym-255934"></a>

## UE::Learning::FReplayBuffer::GetEpisodeNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 208 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetEpisodeNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255766)

<a id="sym-255935"></a>

## UE::Learning::FReplayBuffer::GetStepNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 209 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetStepNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255767)

<a id="sym-255936"></a>

## UE::Learning::FReplayBuffer::GetEpisodeStarts

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 211 · prototype

```
UE_API const TLearningArrayView<1,const int32> UE::Learning::FReplayBuffer::GetEpisodeStarts() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255768)

<a id="sym-255937"></a>

## UE::Learning::FReplayBuffer::GetEpisodeLengths

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 212 · prototype

```
UE_API const TLearningArrayView<1,const int32> UE::Learning::FReplayBuffer::GetEpisodeLengths() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255769)

<a id="sym-255938"></a>

## UE::Learning::FReplayBuffer::GetEpisodeCompletionModes

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 213 · prototype

```
UE_API const TLearningArrayView<1,const ECompletionMode> UE::Learning::FReplayBuffer::GetEpisodeCompletionModes() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255770)

<a id="sym-255939"></a>

## UE::Learning::FReplayBuffer::GetObservationsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 215 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetObservationsNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255771)

<a id="sym-255940"></a>

## UE::Learning::FReplayBuffer::GetObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 216 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetObservations(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255772)

<a id="sym-255941"></a>

## UE::Learning::FReplayBuffer::GetEpisodeFinalObservations

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 217 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetEpisodeFinalObservations(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255773)

<a id="sym-255942"></a>

## UE::Learning::FReplayBuffer::GetActionsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 219 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetActionsNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255774)

<a id="sym-255943"></a>

## UE::Learning::FReplayBuffer::GetActions

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 220 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetActions(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255775)

<a id="sym-255944"></a>

## UE::Learning::FReplayBuffer::GetActionModifiersNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 222 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetActionModifiersNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255776)

<a id="sym-255945"></a>

## UE::Learning::FReplayBuffer::GetActionModifiers

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 223 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetActionModifiers(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255777)

<a id="sym-255946"></a>

## UE::Learning::FReplayBuffer::GetMemoryStatesNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 225 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetMemoryStatesNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255778)

<a id="sym-255947"></a>

## UE::Learning::FReplayBuffer::GetMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 226 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetMemoryStates(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255779)

<a id="sym-255948"></a>

## UE::Learning::FReplayBuffer::GetEpisodeFinalMemoryStates

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 227 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetEpisodeFinalMemoryStates(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255780)

<a id="sym-255949"></a>

## UE::Learning::FReplayBuffer::GetRewardsNum

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 229 · prototype

```
UE_API int32 UE::Learning::FReplayBuffer::GetRewardsNum() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255781)

<a id="sym-255950"></a>

## UE::Learning::FReplayBuffer::GetRewards

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 230 · prototype

```
UE_API const TLearningArrayView<2,const float> UE::Learning::FReplayBuffer::GetRewards(const int32 Index) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255782)

<a id="sym-255951"></a>

## UE::Learning::FReplayBuffer::AsJsonConfig

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 232 · prototype

```
UE_API TSharedRef<FJsonObject> UE::Learning::FReplayBuffer::AsJsonConfig(const int32 ReplayBufferId) const
```

[Разбор связанной реализации](symbols-0256.md#sym-255783)

<a id="sym-255952"></a>

## UE::Learning::Experience::GatherExperienceUntilReplayBufferFull

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExperience.h, строка 296 · prototype

```
UE_API void UE::Learning::Experience::GatherExperienceUntilReplayBufferFull(FReplayBuffer & ReplayBuffer,FEpisodeBuffer & EpisodeBuffer,FResetInstanceBuffer & ResetBuffer,const TArrayView<const TLearningArrayView<2,const float>> ObservationVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> ActionVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> PreEvaluationMemoryStateVectorBuffers,const TArrayView<const TLearningArrayView<2,const float>> MemoryStateVectorBuffers,const TArrayView<const TLearningArrayView<1,const float>> RewardBuffers,TLearningArrayView<1,ECompletionMode> CompletionBuffer,TLearningArrayView<1,ECompletionMode> EpisodeCompletionBuffer,TLearningArrayView<1,ECompletionMode> AllCompletionBuffer,const TFunctionRef<void (const FIndexSet Instances)> ResetFunction,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> ObservationFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> PolicyFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> ActionFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> UpdateFunctions,const TArrayView<const TFunctionRef<void (const FIndexSet Instances)>> RewardFunctions,const TFunctionRef<void (const FIndexSet Instances)> CompletionFunction,const FIndexSet Instances)
```

[Разбор связанной реализации](symbols-0256.md#sym-255784)

Комментарий исходника

```
Resets, and then runs experience gathering until the provided replay buffer is full

@param ReplayBuffer							Replay Buffer
@param EpisodeBuffer							Episode Buffer
@param ResetBuffer							Reset Buffer
@param ObservationVectorBuffers				Buffers to read/write observation vectors into
@param ActionVectorBuffers					Buffers to read/write action vectors into
@param PreEvaluationMemoryStateVectorBuffers	Buffers to read/write pre-evaluation memory state vectors into
@param MemoryStateVectorBuffers				Buffers to read/write (post-evaluation) memory state vectors into
@param RewardBuffers							Buffers to read/write rewards into
@param CompletionBuffer						Buffer to read/write completions into
@param EpisodeCompletionBuffer				Additional buffer to record completions from full episode buffers
@param AllCompletionBuffer					Additional buffer to record all completions from full episodes and normal completions
@param ResetFunction							Function to run for resetting the environment
@param ObservationFunctions					Functions to run for evaluating observations
@param PolicyFunctions						Functions to run generating actions from observations
@param ActionFunctions						Functions to run for evaluating actions
@param UpdateFunctions						Functions to run for updating the environment
@param RewardFunctions						Functions to run for evaluating rewards
@param CompletionFunction						Function to run for evaluating completions
@param Instances								Set of instances to gather experience for
```

<a id="sym-255953"></a>

## UE::Learning::IExternalTrainer::~IExternalTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 29 · prototype

```
UE::Learning::IExternalTrainer::~IExternalTrainer()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-255954"></a>

## UE::Learning::IExternalTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 32 · prototype

```
bool UE::Learning::IExternalTrainer::IsValid()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255955"></a>

## UE::Learning::IExternalTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 35 · prototype

```
void UE::Learning::IExternalTrainer::Terminate()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255956"></a>

## UE::Learning::IExternalTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 38 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::SendStop()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255957"></a>

## UE::Learning::IExternalTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 46 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::Wait()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255958"></a>

## UE::Learning::IExternalTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 49 · prototype

```
bool UE::Learning::IExternalTrainer::HasNetworkOrCompleted()
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255959"></a>

## UE::Learning::IExternalTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 60 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255960"></a>

## UE::Learning::IExternalTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 73 · prototype

```
int32 UE::Learning::IExternalTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255961"></a>

## UE::Learning::IExternalTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 85 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255962"></a>

## UE::Learning::IExternalTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 101 · prototype

```
TArray<ETrainerResponse> UE::Learning::IExternalTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks=TArray<FRWLock * > (),const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255963"></a>

## UE::Learning::IExternalTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 117 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255964"></a>

## UE::Learning::IExternalTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 130 · prototype

```
int32 UE::Learning::IExternalTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255965"></a>

## UE::Learning::IExternalTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 142 · prototype

```
ETrainerResponse UE::Learning::IExternalTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-255966"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::FSharedMemoryTrainerServerProcess

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 169 · prototype

```
UE_API UE::Learning::FSharedMemoryTrainerServerProcess::FSharedMemoryTrainerServerProcess(const FString & TaskName,const FString & CustomTrainerPath,const FString & TrainerFileName,const FString & PythonExecutablePath,const FString & PythonContentPath,const FString & InIntermediatePath,const FString & NneCpuContentPath,const float InTimeout=Trainer::DefaultTimeout,const ESubprocessFlags TrainingProcessFlags=ESubprocessFlags::None,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0256.md#sym-255785)

Комментарий исходника

```
Creates a training server as a subprocess using shared memory for communication. This will no-op if this UE
process has a non-zero "LearningProcessIdx".

@param TaskName					The name of this training task (used to disambiguate filenames, etc.)
@param CustomTrainerPath			Path to check for custom trainer files
@param TrainerFileName			The name of the training file to use
@param PythonExecutablePath		Path to the python executable used for training. In general should be the
								python shipped with Unreal Editor.
@param PythonContentPath			Path to the Python Content folder provided by the Learning plugin
@param InIntermediatePath			Path to the intermediate folder to write temporary files, logs, and
								snapshots to
@param TrainingProcessFlags		Training server subprocess flags
@param LogSettings				Logging settings to use
```

<a id="sym-255967"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 182 · prototype

```
UE_API bool UE::Learning::FSharedMemoryTrainerServerProcess::IsRunning() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255786)

Комментарий исходника

```
Check if the server process is still running.
```

<a id="sym-255968"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 190 · prototype

```
UE_API bool UE::Learning::FSharedMemoryTrainerServerProcess::Wait()
```

[Разбор связанной реализации](symbols-0256.md#sym-255787)

Комментарий исходника

```
Wait for the server process to end

@param Timeout		Timeout to wait in seconds
@returns				true if successful, otherwise false if it times out
```

<a id="sym-255969"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 193 · prototype

```
UE_API void UE::Learning::FSharedMemoryTrainerServerProcess::Terminate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255788)

Комментарий исходника

```
Terminate the server process.
```

<a id="sym-255970"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetControlsSharedMemoryArrayView

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 196 · prototype

```
UE_API TSharedMemoryArrayView<1,volatile int32> UE::Learning::FSharedMemoryTrainerServerProcess::GetControlsSharedMemoryArrayView() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255789)

Комментарий исходника

```
Get the Controls shared memory array view.
```

<a id="sym-255971"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetIntermediatePath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 199 · prototype

```
UE_API const FString & UE::Learning::FSharedMemoryTrainerServerProcess::GetIntermediatePath() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255790)

Комментарий исходника

```
Get the intermediate path.
```

<a id="sym-255972"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetConfigPath

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 202 · prototype

```
UE_API const FString & UE::Learning::FSharedMemoryTrainerServerProcess::GetConfigPath() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255791)

Комментарий исходника

```
Get the config path.
```

<a id="sym-255973"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::GetTrainingSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 205 · prototype

```
UE_API FSubprocess * UE::Learning::FSharedMemoryTrainerServerProcess::GetTrainingSubprocess()
```

[Разбор связанной реализации](symbols-0256.md#sym-255792)

Комментарий исходника

```
Get the training subprocess.
```

<a id="sym-255974"></a>

## UE::Learning::FSharedMemoryTrainerServerProcess::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 210 · prototype

```
UE_API void UE::Learning::FSharedMemoryTrainerServerProcess::Deallocate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255793)

Комментарий исходника

```
Free and deallocate all shared memory.
```

<a id="sym-255975"></a>

## UE::Learning::FSharedMemoryTrainer::FSharedMemoryExperienceContainer::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 244 · prototype

```
void UE::Learning::FSharedMemoryTrainer::FSharedMemoryExperienceContainer::Deallocate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255794)

Комментарий исходника

```
Free and deallocate all shared memory.
```

<a id="sym-255976"></a>

## UE::Learning::FSharedMemoryTrainer::FSharedMemoryTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 258 · prototype

```
UE_API UE::Learning::FSharedMemoryTrainer::FSharedMemoryTrainer(const FString & InTaskName,const TSharedPtr<FSharedMemoryTrainerServerProcess> & ExternalTrainerProcess,const bool bUseExternalTrainingProcess=false,const FGuid ControlsGuid=FGuid (),const FString & InConfigPath=FString (),const FString & InIntermediatePath=FString (),const float InTimeout=Trainer::DefaultTimeout)
```

[Разбор связанной реализации](symbols-0256.md#sym-255795)

Комментарий исходника

```
Creates a new SharedMemory trainer

@param InTaskName						Unique name for this training task - used to avoid config filename conflicts
@param ExternalTrainerProcess			Shared memory used for communicating status to the trainer server process
@param bUseExternalTrainingProcess	If true, attach to existing external training process.
@param ControlsGuid					If bUseExternalTrainingProcess is true, attach to this controls memory.
@param InConfigPath					The path to write the config to.
@param InIntermediatePath				The Intermediate Path - for writing temporary files.
@param InTimeout						Timeout to wait in seconds for connection and initial data transfer
```

<a id="sym-255977"></a>

## UE::Learning::FSharedMemoryTrainer::~FSharedMemoryTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 267 · prototype

```
UE_API UE::Learning::FSharedMemoryTrainer::~FSharedMemoryTrainer()
```

[Разбор связанной реализации](symbols-0256.md#sym-255796)

<a id="sym-255978"></a>

## UE::Learning::FSharedMemoryTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 269 · prototype

```
UE_API bool UE::Learning::FSharedMemoryTrainer::IsValid()
```

[Разбор связанной реализации](symbols-0256.md#sym-255797)

<a id="sym-255979"></a>

## UE::Learning::FSharedMemoryTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 271 · prototype

```
UE_API void UE::Learning::FSharedMemoryTrainer::Terminate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255800)

<a id="sym-255980"></a>

## UE::Learning::FSharedMemoryTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 273 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendStop()
```

[Разбор связанной реализации](symbols-0256.md#sym-255801)

<a id="sym-255981"></a>

## UE::Learning::FSharedMemoryTrainer::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 275 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::Wait()
```

[Разбор связанной реализации](symbols-0256.md#sym-255798)

<a id="sym-255982"></a>

## UE::Learning::FSharedMemoryTrainer::HasNetworkOrCompleted

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 277 · prototype

```
UE_API bool UE::Learning::FSharedMemoryTrainer::HasNetworkOrCompleted()
```

[Разбор связанной реализации](symbols-0256.md#sym-255799)

<a id="sym-255983"></a>

## UE::Learning::FSharedMemoryTrainer::SendConfigs

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 279 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendConfigs(const TSharedRef<FJsonObject> & DataConfigObject,const TSharedRef<FJsonObject> & ModelConfigObject,const TSharedRef<FJsonObject> & TrainerConfigObject,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255802)

<a id="sym-255984"></a>

## UE::Learning::FSharedMemoryTrainer::AddNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 285 · prototype

```
UE_API int32 UE::Learning::FSharedMemoryTrainer::AddNetwork(const ULearningNeuralNetworkData & Network)
```

[Разбор связанной реализации](symbols-0256.md#sym-255803)

<a id="sym-255985"></a>

## UE::Learning::FSharedMemoryTrainer::ReceiveNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 287 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::ReceiveNetwork(const int32 NetworkId,ULearningNeuralNetworkData & OutNetwork,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255804)

<a id="sym-255986"></a>

## UE::Learning::FSharedMemoryTrainer::ReceiveNetworks

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 293 · prototype

```
UE_API TArray<ETrainerResponse> UE::Learning::FSharedMemoryTrainer::ReceiveNetworks(const TArray<int32> & NetworkIds,TArray<TObjectPtr<ULearningNeuralNetworkData>> Networks,TArray<FRWLock * > NetworkLocks=TArray<FRWLock * > (),const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255805)

<a id="sym-255987"></a>

## UE::Learning::FSharedMemoryTrainer::SendNetwork

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 299 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendNetwork(const int32 NetworkId,const ULearningNeuralNetworkData & Network,FRWLock * NetworkLock=nullptr,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255806)

<a id="sym-255988"></a>

## UE::Learning::FSharedMemoryTrainer::AddReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 305 · prototype

```
UE_API int32 UE::Learning::FSharedMemoryTrainer::AddReplayBuffer(const FReplayBuffer & ReplayBuffer)
```

[Разбор связанной реализации](symbols-0256.md#sym-255807)

<a id="sym-255989"></a>

## UE::Learning::FSharedMemoryTrainer::SendReplayBuffer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 307 · prototype

```
UE_API ETrainerResponse UE::Learning::FSharedMemoryTrainer::SendReplayBuffer(const int32 ReplayBufferId,const FReplayBuffer & ReplayBuffer,const ELogSetting LogSettings=Trainer::DefaultLogSettings)
```

[Разбор связанной реализации](symbols-0256.md#sym-255808)

<a id="sym-255990"></a>

## UE::Learning::FSharedMemoryTrainer::Deallocate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 315 · prototype

```
UE_API void UE::Learning::FSharedMemoryTrainer::Deallocate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255809)

Комментарий исходника

```
Free and deallocate all shared memory.
```

<a id="sym-255991"></a>

## UE::Learning::FSocketTrainerServerProcess::FSocketTrainerServerProcess

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 352 · prototype

```
UE_API UE::Learning::FSocketTrainerServerProcess::FSocketTrainerServerProcess(const FString & TaskName,const FString & CustomTrainerPath,const FString & TrainerFileName,const FString & PythonExecutablePath,const FString & PythonContentPath,const FString & IntermediatePath,const FString & NneCpuContentPath,const TCHAR * IpAddress=Trainer::DefaultIp,const uint32 Port=Trainer::DefaultPort,const float InTimeout=Trainer::DefaultTimeout,const ESubprocessFlags TrainingProcessFlags=ESubprocessFlags::None,const ELogSetting LogSettings=ELogSetting::Normal)
```

[Разбор связанной реализации](symbols-0256.md#sym-255810)

Комментарий исходника

```
Creates a training server as a subprocess

@param TaskName					The name of this training task
@param CustomTrainerPath			Path to check for custom trainer files
@param TrainerFileName			The name of the training file to use
@param PythonExecutablePath		Path to the python executable used for training. In general should be the python shipped with Unreal Editor.
@param PythonContentPath			Path to the Python Content folder provided by the Learning plugin
@param IntermediatePath			Path to the intermediate folder to write temporary files, logs, and snapshots to
@param IpAddress					Ip address to bind the listening socket to. For a local server you will want to use 127.0.0.1
@param Port						Port to use for the listening socket.
@param TrainingProcessFlags		Training server subprocess flags
@param LogSettings				Logging settings to use
```

<a id="sym-255992"></a>

## UE::Learning::FSocketTrainerServerProcess::IsRunning

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 369 · prototype

```
UE_API bool UE::Learning::FSocketTrainerServerProcess::IsRunning() const
```

[Разбор связанной реализации](symbols-0256.md#sym-255811)

Комментарий исходника

```
Check if the server process is still running
```

<a id="sym-255993"></a>

## UE::Learning::FSocketTrainerServerProcess::Wait

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 377 · prototype

```
UE_API bool UE::Learning::FSocketTrainerServerProcess::Wait()
```

[Разбор связанной реализации](symbols-0256.md#sym-255812)

Комментарий исходника

```
Wait for the server process to end

@param Timeout		Timeout to wait in seconds
@returns				true if successful, otherwise false if it times out
```

<a id="sym-255994"></a>

## UE::Learning::FSocketTrainerServerProcess::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 382 · prototype

```
UE_API void UE::Learning::FSocketTrainerServerProcess::Terminate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255813)

Комментарий исходника

```
Terminate the server process
```

<a id="sym-255995"></a>

## UE::Learning::FSocketTrainerServerProcess::GetTrainingSubprocess

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 385 · prototype

```
UE_API FSubprocess * UE::Learning::FSocketTrainerServerProcess::GetTrainingSubprocess()
```

[Разбор связанной реализации](symbols-0256.md#sym-255814)

Комментарий исходника

```
Get the training subprocess.
```

<a id="sym-255996"></a>

## UE::Learning::FSocketTrainer::FSocketTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 410 · prototype

```
UE_API UE::Learning::FSocketTrainer::FSocketTrainer(ETrainerResponse & OutResponse,const TSharedPtr<FSocketTrainerServerProcess> & ExternalTrainerProcess,const bool bUseExternalTrainerProcess,const TCHAR * IpAddressOrHostname=Trainer::DefaultIp,const uint32 Port=Trainer::DefaultPort,const float InTimeout=Trainer::DefaultTimeout,const bool IsHostname=false)
```

[Разбор связанной реализации](symbols-0256.md#sym-255815)

Комментарий исходника

```
Creates a new Socket trainer

@param OutResponse				Response to the initial connection
@param ExternalTrainerProcess		The external trainer process
@param IpAddress					Server Ip address
@param Port						Server Port
@param Timeout					Timeout to wait in seconds for connection and initial data transfer
```

<a id="sym-255997"></a>

## UE::Learning::FSocketTrainer::~FSocketTrainer

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 419 · prototype

```
UE_API UE::Learning::FSocketTrainer::~FSocketTrainer()
```

[Разбор связанной реализации](symbols-0256.md#sym-255816)

<a id="sym-255998"></a>

## UE::Learning::FSocketTrainer::IsValid

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 421 · prototype

```
UE_API bool UE::Learning::FSocketTrainer::IsValid()
```

[Разбор связанной реализации](symbols-0256.md#sym-255817)

<a id="sym-255999"></a>

## UE::Learning::FSocketTrainer::Terminate

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 423 · prototype

```
UE_API void UE::Learning::FSocketTrainer::Terminate()
```

[Разбор связанной реализации](symbols-0256.md#sym-255820)

<a id="sym-256000"></a>

## UE::Learning::FSocketTrainer::SendStop

Plugins/Experimental/LearningCore/Source/LearningTraining/Public/LearningExternalTrainer.h, строка 425 · prototype

```
UE_API ETrainerResponse UE::Learning::FSocketTrainer::SendStop()
```

[Разбор связанной реализации](symbols-0256.md#sym-255821)

