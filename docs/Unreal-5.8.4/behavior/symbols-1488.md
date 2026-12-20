# Записи 1487001–1488000

[По модулям](README.md) · [Предыдущий том](symbols-1487.md) · [Следующий том](symbols-1489.md)

<a id="sym-1487001"></a>

## UEPushModelPrivate::GetNumWordsInBitArray

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelUtils.h, строка 14 · function

```
const int32 UEPushModelPrivate::GetNumWordsInBitArray(const TBitArray<> & BitArray)
```

AST · строки 14–17

```
16 Возвращает (BitArray.Num() + 31) >> 5
```

<a id="sym-1487002"></a>

## UEPushModelPrivate::ResetBitArray

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelUtils.h, строка 19 · function

```
void UEPushModelPrivate::ResetBitArray(TBitArray<> & ToReset)
```

AST · строки 19–22

```
21 Вызывает FMemory::Memzero(ToReset.GetData(), GetNumWordsInBitArray(ToReset) * 4)
```

<a id="sym-1487003"></a>

## UEPushModelPrivate::SetBitArray

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelUtils.h, строка 24 · function

```
void UEPushModelPrivate::SetBitArray(TBitArray<> & ToSet)
```

AST · строки 24–27

```
26 Вызывает FMemory::Memset(ToSet.GetData(), 0xFF, GetNumWordsInBitArray(ToSet) * 4)
```

<a id="sym-1487004"></a>

## UEPushModelPrivate::BitwiseOrBitArrays

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelUtils.h, строка 29 · function

```
void UEPushModelPrivate::BitwiseOrBitArrays(const TBitArray<> & MaskBitArray,TBitArray<> & ResultBitArray)
```

AST · строки 29–41

```
31 Вызывает check(MaskBitArray.Num() == ResultBitArray.Num())
33 Объявляет — const uint32* InWords = MaskBitArray.GetData();
34 Объявляет — uint32* OutWords = ResultBitArray.GetData();
35 Объявляет — const int32 NumWords = GetNumWordsInBitArray(MaskBitArray);
37 Цикл — for (int32 i = 0; i < NumWords; ++i)
39   Обновляет OutWords[i] операцией |= с InWords[i]
```

<a id="sym-1487005"></a>

## UEPushModelPrivate::AreAnyBitsSet

Source/Runtime/Net/Core/Private/Net/Core/PushModel/Types/PushModelUtils.h, строка 43 · function

```
bool UEPushModelPrivate::AreAnyBitsSet(const TBitArray<> & BitArray)
```

AST · строки 43–57

```
45 Объявляет — const int32 NumWords = GetNumWordsInBitArray(BitArray);
46 Объявляет — const uint32* const Words = BitArray.GetData();
48 Цикл — for (int32 i = 0; i < NumWords; ++i)
50   Если (Words[i] != 0)
52     Возвращает true
56 Возвращает false
```

<a id="sym-1487006"></a>

## UE::Net::Private::GetBitsNeeded

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 13 · function

```
uint32 UE::Net::Private::GetBitsNeeded(const int32 Value)
```

AST · строки 13–17

```
15 Объявляет — const uint32 MassagedValue = uint32(Value ^ (Value >> 31U));
16 Возвращает 33U - static_cast<uint32>(FPlatformMath::CountLeadingZeros(MassagedValue))
```

<a id="sym-1487007"></a>

## UE::Net::Private::GetBitsNeeded

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 20 · function

```
uint32 UE::Net::Private::GetBitsNeeded(const int64 Value)
```

AST · строки 20–24

```
22 Объявляет — const uint64 MassagedValue = uint64(Value ^ (Value >> 63U));
23 Возвращает 65U - static_cast<uint32>(FPlatformMath::CountLeadingZeros64(MassagedValue))
```

<a id="sym-1487008"></a>

## UE::Net::Private::RoundFloatToInt

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 27 · function

```
int32 UE::Net::Private::RoundFloatToInt(float F)
```

AST · строки 27–30

```
29 Возвращает int32(F + FPlatformMath::Sign(F)*0.5f)
```

<a id="sym-1487009"></a>

## UE::Net::Private::RoundFloatToInt

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 32 · function

```
int64 UE::Net::Private::RoundFloatToInt(double F)
```

AST · строки 32–35

```
34 Возвращает int64(F + FPlatformMath::Sign(F)*0.5)
```

<a id="sym-1487010"></a>

## UE::Net::Private::WriteQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 38 · function

```
bool UE::Net::Private::WriteQuantizedVector(const int32 Scale,const T & Value,FArchive & Ar)
```

AST · строки 38–108

```
40 Операция — using ScalarType = decltype(T::X);
41 Объявляет — constexpr SIZE_T ScalarTypeSize = sizeof(ScalarType);
42 Операция — using IntType = typename TSignedIntType<ScalarTypeSize>::Type;
44 Операция — static_assert(ScalarTypeSize == 4U || ScalarTypeSize == 8U, "Unknown floating point type.");
47 Объявляет — constexpr uint32 MaxExponentForScaling = ScalarTypeSize == 4 ? 23U : 52U;
48 Объявляет — constexpr ScalarType MaxValueToScale = ScalarType(IntType(1) << MaxExponentForScaling);
51 Объявляет — constexpr uint32 MaxExponentAfterScaling = ScalarTypeSize == 4 ? 30U : 62U;
52 Объявляет — constexpr ScalarType MaxScaledValue = ScalarType(IntType(1) << MaxExponentAfterScaling);
56 Если (Value.ContainsNaN())
58   Вызывает logOrEnsureNanError(TEXT("%s"), TEXT("WriteQuantizedVector: Value isn't finite. Clearing for safety."))
59   Вызывает WriteQuantizedVector(Scale, T{0,0,0}, Ar)
60   Возвращает false
63 Объявляет — const ScalarType Factor = IntCastChecked<int16>(Scale);
64 Объявляет — T ScaledValue;
65 Записывает в ScaledValue.X значение Value.X*Factor
66 Записывает в ScaledValue.Y значение Value.Y*Factor
67 Записывает в ScaledValue.Z значение Value.Z*Factor
70 Если (ScaledValue.GetAbsMax() < MaxScaledValue)
72   Объявляет — const bool bUseScaledValue = Value.GetAbsMin() < MaxValueToScale;
74   Объявляет — IntType X;
75   Объявляет — IntType Y;
76   Объявляет — IntType Z;
77   Если (bUseScaledValue)
79     Записывает в X значение RoundFloatToInt(ScaledValue.X)
80     Записывает в Y значение RoundFloatToInt(ScaledValue.Y)
81     Записывает в Z значение RoundFloatToInt(ScaledValue.Z)
83   Иначе
85     Записывает в X значение RoundFloatToInt(Value.X)
86     Записывает в Y значение RoundFloatToInt(Value.Y)
87     Записывает в Z значение RoundFloatToInt(Value.Z)
90   Объявляет — const uint32 ComponentBitCount = FPlatformMath::Max(GetBitsNeeded(X), FPlatformMath::Max(GetBitsNeeded(Y), GetBitsNeeded(Z)));
91   Объявляет — uint32 ComponentBitCountAndScaleInfo = (bUseScaledValue ? (1U << 6U) : 0U) | ComponentBitCount;
92   Вызывает Ar.SerializeInt(ComponentBitCountAndScaleInfo, 1U << 7U)
94   Вызывает Ar.SerializeBits(&X, ComponentBitCount)
95   Вызывает Ar.SerializeBits(&Y, ComponentBitCount)
96   Вызывает Ar.SerializeBits(&Z, ComponentBitCount)
98 Иначе
101   Объявляет — constexpr uint32 ComponentBitCount = 0;
102   Объявляет — uint32 ComponentBitCountAndTypeInfo = (ScalarTypeSize == 8U ? (1U << 6U) : 0U) | ComponentBitCount;
103   Вызывает Ar.SerializeInt(ComponentBitCountAndTypeInfo, 1U << 7U)
104   Вызывает Ar.SerializeBits(const_cast<T*>(&Value), ScalarTypeSize*8U*3U)
107 Возвращает true
```

<a id="sym-1487011"></a>

## UE::Net::Private::ReadQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 111 · function

```
bool UE::Net::Private::ReadQuantizedVector(const int32 Scale,T & Value,FArchive & Ar)
```

AST · строки 111–188

```
113 Операция — using ScalarType = decltype(T::X);
114 Объявляет — constexpr SIZE_T ScalarTypeSize = sizeof(ScalarType);
115 Операция — static_assert(ScalarTypeSize == 4 || ScalarTypeSize == 8, "Unknown floating point type.");
116 Операция — using IntType = typename TSignedIntType<ScalarTypeSize>::Type;
118 Объявляет — uint32 ComponentBitCountAndExtraInfo = 0;
119 Вызывает Ar.SerializeInt(ComponentBitCountAndExtraInfo, 1U << 7U)
120 Объявляет — const uint32 ComponentBitCount = ComponentBitCountAndExtraInfo & 63U;
121 Объявляет — const uint32 ExtraInfo = ComponentBitCountAndExtraInfo >> 6U;
123 Если (ComponentBitCount > 0U)
125   Объявляет — int64 X = 0;
126   Объявляет — int64 Y = 0;
127   Объявляет — int64 Z = 0;
129   Вызывает Ar.SerializeBits(&X, ComponentBitCount)
130   Вызывает Ar.SerializeBits(&Y, ComponentBitCount)
131   Вызывает Ar.SerializeBits(&Z, ComponentBitCount)
134   Объявляет — const uint64 SignBit = (1ULL << (ComponentBitCount - 1U));
135   Записывает в X значение (X ^ SignBit) - SignBit
136   Записывает в Y значение (Y ^ SignBit) - SignBit
137   Записывает в Z значение (Z ^ SignBit) - SignBit
139   Объявляет — T TempValue;
140   Записывает в TempValue.X значение ScalarType(X)
141   Записывает в TempValue.Y значение ScalarType(Y)
142   Записывает в TempValue.Z значение ScalarType(Z)
145   Если (ExtraInfo)
147     Записывает в Value значение TempValue/ScalarType(Scale)
149   Иначе
151     Записывает в Value значение TempValue
154   Возвращает true
156 Иначе
158   Объявляет — const uint32 ReceivedScalarTypeSize = ExtraInfo ? 8U : 4U;
159   Если (ReceivedScalarTypeSize == 8U)
161     Объявляет — FVector3d TempValue;
162     Вызывает Ar.SerializeBits(&TempValue, 8U*8U*3U)
163     Если (TempValue.ContainsNaN())
165       Вызывает logOrEnsureNanError(TEXT("%s"), TEXT("ReadQuantizedVector: Value isn't finite. Clearing for safety."))
166       Записывает в Value значение T{0,0,0}
167       Возвращает false
170     Записывает в Value значение T(TempValue)
171     Возвращает true
173   Иначе
175     Объявляет — FVector3f TempValue;
176     Вызывает Ar.SerializeBits(&TempValue, 4U*8U*3U)
177     Если (TempValue.ContainsNaN())
179       Вызывает logOrEnsureNanError(TEXT("%s"), TEXT("ReadQuantizedVector: Value isn't finite. Clearing for safety."))
180       Записывает в Value значение T{0,0,0}
181       Возвращает false
184     Записывает в Value значение T(TempValue)
185     Возвращает true
```

<a id="sym-1487012"></a>

## UE::Net::Private::QuantizeVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 191 · function

```
T UE::Net::Private::QuantizeVector(const int32 Scale,const T & Value)
```

AST · строки 191–261

```
193 Операция — using ScalarType = decltype(T::X);
194 Объявляет — constexpr SIZE_T ScalarTypeSize = sizeof(ScalarType);
195 Операция — using IntType = typename TSignedIntType<ScalarTypeSize>::Type;
197 Операция — static_assert(ScalarTypeSize == 4U || ScalarTypeSize == 8U, "Unknown floating point type.");
200 Объявляет — constexpr uint32 MaxExponentForScaling = ScalarTypeSize == 4 ? 23U : 52U;
201 Объявляет — constexpr ScalarType MaxValueToScale = ScalarType(IntType(1) << MaxExponentForScaling);
204 Объявляет — constexpr uint32 MaxExponentAfterScaling = ScalarTypeSize == 4 ? 30U : 62U;
205 Объявляет — constexpr ScalarType MaxScaledValue = ScalarType(IntType(1) << MaxExponentAfterScaling);
209 Если (Value.ContainsNaN())
211   Вызывает logOrEnsureNanError(TEXT("%s"), TEXT("QuantizeVector: Value isn't finite. Clearing for safety."))
212   Возвращает T{ 0,0,0 }
215 Объявляет — const ScalarType Factor = IntCastChecked<int16>(Scale);
216 Объявляет — T ScaledValue;
217 Записывает в ScaledValue.X значение Value.X * Factor
218 Записывает в ScaledValue.Y значение Value.Y * Factor
219 Записывает в ScaledValue.Z значение Value.Z * Factor
222 Если (ScaledValue.GetAbsMax() < MaxScaledValue)
224   Объявляет — const bool bUseScaledValue = Value.GetAbsMin() < MaxValueToScale;
227   Объявляет — IntType X;
228   Объявляет — IntType Y;
229   Объявляет — IntType Z;
230   Если (bUseScaledValue)
232     Записывает в X значение RoundFloatToInt(ScaledValue.X)
233     Записывает в Y значение RoundFloatToInt(ScaledValue.Y)
234     Записывает в Z значение RoundFloatToInt(ScaledValue.Z)
236   Иначе
238     Записывает в X значение RoundFloatToInt(Value.X)
239     Записывает в Y значение RoundFloatToInt(Value.Y)
240     Записывает в Z значение RoundFloatToInt(Value.Z)
244   Объявляет — T TempValue;
245   Записывает в TempValue.X значение ScalarType(X)
246   Записывает в TempValue.Y значение ScalarType(Y)
247   Записывает в TempValue.Z значение ScalarType(Z)
250   Если (bUseScaledValue)
252     Возвращает TempValue / ScalarType(Scale)
254   Иначе
256     Возвращает TempValue
260 Возвращает Value
```

<a id="sym-1487013"></a>

## UE::Net::WriteQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 268 · function

```
bool UE::Net::WriteQuantizedVector(int32 Scale,const FVector3d & Value,FArchive & Ar)
```

Возвращает результат Private::WriteQuantizedVector с аргументами Scale, Value, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 268–271

```
270 Возвращает Private::WriteQuantizedVector(Scale, Value, Ar)
```

<a id="sym-1487014"></a>

## UE::Net::ReadQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 273 · function

```
bool UE::Net::ReadQuantizedVector(int32 Scale,FVector3d & Value,FArchive & Ar)
```

Возвращает результат Private::ReadQuantizedVector с аргументами Scale, Value, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает Private::ReadQuantizedVector(Scale, Value, Ar)
```

<a id="sym-1487015"></a>

## UE::Net::QuantizeVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 278 · function

```
FVector3d UE::Net::QuantizeVector(const int32 Scale,const FVector3d & Value)
```

Возвращает результат Private::QuantizeVector с аргументами Scale, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает Private::QuantizeVector(Scale, Value)
```

<a id="sym-1487016"></a>

## UE::Net::WriteQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 283 · function

```
bool UE::Net::WriteQuantizedVector(int32 Scale,const FVector3f & Value,FArchive & Ar)
```

Возвращает результат Private::WriteQuantizedVector с аргументами Scale, Value, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 283–286

```
285 Возвращает Private::WriteQuantizedVector(Scale, Value, Ar)
```

<a id="sym-1487017"></a>

## UE::Net::ReadQuantizedVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 288 · function

```
bool UE::Net::ReadQuantizedVector(int32 Scale,FVector3f & Value,FArchive & Ar)
```

Возвращает результат Private::ReadQuantizedVector с аргументами Scale, Value, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 288–291

```
290 Возвращает Private::ReadQuantizedVector(Scale, Value, Ar)
```

<a id="sym-1487018"></a>

## UE::Net::QuantizeVector

Source/Runtime/Net/Core/Private/Net/Core/Serialization/QuantizedVectorSerialization.cpp, строка 293 · function

```
FVector3f UE::Net::QuantizeVector(const int32 Scale,const FVector3f & Value)
```

Возвращает результат Private::QuantizeVector с аргументами Scale, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 293–296

```
295 Возвращает Private::QuantizeVector(Scale, Value)
```

<a id="sym-1487019"></a>

## FNetTraceInternal::GetNextNameId

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 89 · prototype

```
UE::Net::FNetDebugNameId FNetTraceInternal::GetNextNameId()
```

Комментарий исходника

```
Get next NameId used to track what we already have traced
```

<a id="sym-1487020"></a>

## FNetTraceInternal::GetCurrentTraceId

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 91 · prototype

```
uint32 FNetTraceInternal::GetCurrentTraceId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1487021"></a>

## FNetTraceInternal::GetThreadBufferUniquePtr

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 93 · prototype

```
TUniquePtr<FNetTraceInternal::FThreadBuffer> & FNetTraceInternal::GetThreadBufferUniquePtr()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487026)

<a id="sym-1487022"></a>

## FNetTraceInternal::GetThreadBuffer

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 94 · prototype

```
FThreadBuffer & FNetTraceInternal::GetThreadBuffer()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487027)

<a id="sym-1487023"></a>

## FGameInstanceContainer::FindOrAdd

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 112 · function

```
FNetTraceInternal::FGameInstance & FGameInstanceContainer::FindOrAdd(const uint32 GameInstanceId)
```

Границы Ctags · строки 112–117

```
114 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstances.FindOrAdd(GameInstanceId);
115 Записывает в GameInstance.Id значение GameInstanceId
116 Возвращает GameInstance
```

<a id="sym-1487024"></a>

## FGameInstanceContainer::GetGameInstances

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 119 · function

```
const MapType & FGameInstanceContainer::GetGameInstances() const
```

Границы Ctags · строки 119–122

```
121 Возвращает GameInstances
```

<a id="sym-1487025"></a>

## FGameInstanceContainer::Remove

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 124 · function

```
void FGameInstanceContainer::Remove(uint32 GameInstanceId)
```

Передаёт управление GameInstances.Remove с аргументами GameInstanceId. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает GameInstances.Remove(GameInstanceId)
```

<a id="sym-1487026"></a>

## FNetTraceInternal::GetThreadBufferUniquePtr

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 137 · function

```
TUniquePtr<FNetTraceInternal::FThreadBuffer> & FNetTraceInternal::GetThreadBufferUniquePtr()
```

Границы Ctags · строки 137–141

```
139 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(TUniquePtr<FNetTraceInternal::FThreadBuffer>, ThreadBuffer)
140 Возвращает ThreadBuffer
```

<a id="sym-1487027"></a>

## FNetTraceInternal::GetThreadBuffer

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 143 · function

```
FNetTraceInternal::FThreadBuffer & FNetTraceInternal::GetThreadBuffer()
```

Границы Ctags · строки 143–158

```
145 Объявляет — TUniquePtr<FNetTraceInternal::FThreadBuffer>& ThreadBuffer = GetThreadBufferUniquePtr();
146 Объявляет — FNetTraceInternal::FThreadBuffer* ThreadBufferPtr = ThreadBuffer.Get();
147 Объявляет — uint32 TraceId = GetCurrentTraceId();
148 Если (!ThreadBufferPtr || ThreadBufferPtr->TraceId != TraceId)
150   Записывает в ThreadBuffer значение MakeUnique<FNetTraceInternal::FThreadBuffer>()
151   Записывает в ThreadBufferPtr значение ThreadBuffer.Get()
152   Записывает в ThreadBufferPtr->TraceId значение TraceId
155 Вызывает check(ThreadBufferPtr)
157 Возвращает *ThreadBufferPtr
```

<a id="sym-1487028"></a>

## FNetTraceInternal::GetNextNameId

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 160 · function

```
UE_AUTORTFM_ALWAYS_OPEN UE::Net::FNetDebugNameId FNetTraceInternal::GetNextNameId()
```

Границы Ctags · строки 160–163

```
162 Возвращает NextNameId++
```

<a id="sym-1487029"></a>

## FNetTraceInternal::GetCurrentTraceId

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 165 · function

```
UE_AUTORTFM_ALWAYS_OPEN uint32 FNetTraceInternal::GetCurrentTraceId()
```

AST · строки 165–168

```
167 Возвращает CurrentTraceId
```

<a id="sym-1487030"></a>

## FNetTrace::SetupInstanceForNetTraceId

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 170 · function

```
void FNetTrace::SetupInstanceForNetTraceId(uint32 InNetTraceId)
```

Передаёт управление GameInstanceContainer.FindOrAdd с аргументами InNetTraceId. Сам вызов записан как отдельная инструкция.

AST · строки 170–173

```
172 Вызывает GameInstanceContainer.FindOrAdd(InNetTraceId)
```

<a id="sym-1487031"></a>

## FNetTrace::OnTraceConnected

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 175 · function

```
void FNetTrace::OnTraceConnected()
```

AST · строки 175–201

```
177 Операция — ++CurrentTraceId
180 Вызывает FNetTraceInternal::Reporter::ReportInitEvent(FNetTraceInternal::NetTraceVersion)
182 Перебор — for (const TPair<uint32, FNetTraceInternal::FGameInstance>& InstanceIter : GameInstanceContainer.GetGameInstances())
184   Объявляет — const uint32 GameInstanceId = InstanceIter.Key;
185   Объявляет — const FNetTraceInternal::FGameInstance& GameInstance = InstanceIter.Value;
187   Вызывает FNetTraceInternal::Reporter::ReportInstanceUpdated(GameInstanceId, GameInstance.bIsServer, *GameInstance.Name)
189   Перебор — for (const TPair<uint32, FNetTraceInternal::FConnection>& ConnectionIter : GameInstance.Connections)
191     Объявляет — const uint32 ConnectionId = ConnectionIter.Key;
192     Объявляет — const FNetTraceInternal::FConnection& Connection = ConnectionIter.Value;
194     Вызывает FNetTraceInternal::Reporter::ReportConnectionCreated(GameInstanceId, ConnectionId)
195     Вызывает FNetTraceInternal::Reporter::ReportConnectionUpdated(GameInstanceId, ConnectionId, *Connection.Address, *Connection.OwningActor)
196     Вызывает FNetTraceInternal::Reporter::ReportConnectionStateUpdated(GameInstanceId, ConnectionId, Connection.State)
197   Операция — ;
200 Вызывает OnNetTraceStarted.Broadcast()
```

<a id="sym-1487032"></a>

## FNetTrace::OnTraceStopped

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 203 · function

```
void FNetTrace::OnTraceStopped(FTraceAuxiliary::EConnectionType,const FString &)
```

AST · строки 203–210

```
205 Объявляет — TUniquePtr<FNetTraceInternal::FThreadBuffer>& ThreadBufferUniquePtr = FNetTraceInternal::GetThreadBufferUniquePtr();
206 Если (ThreadBufferUniquePtr)
208   Вызывает ThreadBufferUniquePtr.Reset()
```

<a id="sym-1487033"></a>

## FNetTrace::SetTraceVerbosity

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 212 · function

```
void FNetTrace::SetTraceVerbosity(uint32 Verbosity)
```

AST · строки 212–250

```
214 Объявляет — const uint32 NewVerbosity = FMath::Min(Verbosity, (uint32)UE_NET_TRACE_COMPILETIME_VERBOSITY);
217 Если (!GetTraceVerbosity() && NewVerbosity)
219   Вызывает UE::Trace::ToggleChannel(TEXT("NetChannel"), true)
220   Вызывает UE::Trace::ToggleChannel(TEXT("FrameChannel"), true)
222   Если (UE::Trace::IsTracing())
224     Вызывает OnTraceConnected()
227   Записывает в OnTraceConnectedHandle значение FTraceAuxiliary::OnConnection.AddLambda([]() { // OnConnection will be called from a worker thread ExecuteOnGameThread(TEXT("FNetTrace::OnTraceConnected"), []() { FNetTrace::OnTraceConnected(); }); })
235   Записывает в OnTraceStoppedHandle значение FTraceAuxiliary::OnTraceStopped.AddStatic(&FNetTrace::OnTraceStopped)
237 Иначе
237   Если (GetTraceVerbosity() && !NewVerbosity)
239     Вызывает UE::Trace::ToggleChannel(TEXT("NetChannel"), false)
241     Если (UE::Trace::IsTracing())
243       Вызывает OnTraceStopped(FTraceAuxiliary::EConnectionType::None, TEXT(""))
245     Вызывает FTraceAuxiliary::OnConnection.Remove(OnTraceConnectedHandle)
246     Вызывает FTraceAuxiliary::OnTraceStopped.Remove(OnTraceStoppedHandle)
249 Записывает в GNetTraceRuntimeVerbosity значение NewVerbosity
```

<a id="sym-1487034"></a>

## FNetTrace::SetTraceVerbosity::__anonaca0fae00102

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 228 · function

```
FNetTrace::SetTraceVerbosity::__anonaca0fae00102()
```

Лямбда AST · строки 228–234

```
227 Захват лямбды — []
230 Вызывает ExecuteOnGameThread(TEXT("FNetTrace::OnTraceConnected"), []() { FNetTrace::OnTraceConnected(); })
```

<a id="sym-1487035"></a>

## FNetTrace::SetTraceVerbosity::__anonaca0fae00102::__anonaca0fae00202

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 231 · function

```
FNetTrace::SetTraceVerbosity::__anonaca0fae00102::__anonaca0fae00202()
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — []
232 Вызывает FNetTrace::OnTraceConnected()
```

<a id="sym-1487036"></a>

## FNetTrace::TraceEndSession

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 252 · function

```
void FNetTrace::TraceEndSession(uint32 GameInstanceId)
```

AST · строки 252–260

```
254 Вызывает GameInstanceContainer.Remove(GameInstanceId)
256 Если (GNetTraceRuntimeVerbosity)
258   Вызывает FNetTraceInternal::Reporter::ReportInstanceDestroyed(GameInstanceId)
```

<a id="sym-1487037"></a>

## FNetTrace::TraceInstanceUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 262 · function

```
void FNetTrace::TraceInstanceUpdated(uint32 GameInstanceId,bool bIsServer,const TCHAR * Name)
```

AST · строки 262–272

```
264 Объявляет — FNetTraceInternal::FGameInstance& Instance = GameInstanceContainer.FindOrAdd(GameInstanceId);
265 Записывает в Instance.Name значение Name
266 Записывает в Instance.bIsServer значение bIsServer
268 Если (GNetTraceRuntimeVerbosity)
270   Вызывает FNetTraceInternal::Reporter::ReportInstanceUpdated(GameInstanceId, bIsServer, Name)
```

<a id="sym-1487038"></a>

## FNetTrace::CreateTraceCollector

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 274 · function

```
FNetTraceCollector * FNetTrace::CreateTraceCollector()
```

AST · строки 274–285

```
276 Если (!GNetTraceRuntimeVerbosity)
278   Возвращает nullptr
282 Объявляет — FNetTraceCollector* Collector = new FNetTraceCollector();
284 Возвращает Collector
```

<a id="sym-1487039"></a>

## FNetTrace::DestroyTraceCollector

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 287 · function

```
void FNetTrace::DestroyTraceCollector(FNetTraceCollector * Collector)
```

AST · строки 287–294

```
289 Если (Collector)
292   Операция — delete Collector
```

<a id="sym-1487040"></a>

## FNetTrace::FoldTraceCollector

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 296 · function

```
void FNetTrace::FoldTraceCollector(FNetTraceCollector * DstCollector,const FNetTraceCollector * SrcCollector,uint32 Offset,uint32 LevelOffset)
```

AST · строки 296–332

```
298 Если (DstCollector && SrcCollector && DstCollector != SrcCollector)
301   Вызывает check(SrcCollector->BunchEventCount == 0 && SrcCollector->CurrentNestingLevel == 0)
304   Объявляет — const uint32 Level = DstCollector->CurrentNestingLevel + LevelOffset;
307   Если (SrcCollector->EventCount + DstCollector->EventCount > (uint32)DstCollector->Events.Num())
309     Вызывает DstCollector->Events.SetNumUninitialized(SrcCollector->EventCount + DstCollector->EventCount, EAllowShrinking::No)
312   Если (SrcCollector->EventCount + DstCollector->EventCount <= (uint32)DstCollector->Events.Num())
314     Объявляет — uint32 DstEventIndex = DstCollector->EventCount;
315     Объявляет — FNetTracePacketContentEvent* DstEventData = DstCollector->Events.GetData();
316     Перебор — for (const FNetTracePacketContentEvent& SrcEvent : MakeArrayView(SrcCollector->Events.GetData(), SrcCollector->EventCount))
318       Объявляет — FNetTracePacketContentEvent& DstEvent = DstEventData[DstEventIndex];
320       Записывает в DstEvent значение SrcEvent
321       Обновляет DstEvent.StartPos операцией += с Offset
322       Обновляет DstEvent.EndPos операцией += с Offset
323       Обновляет DstEvent.NestingLevel операцией += с Level
324       Операция — ++DstEventIndex
327     Обновляет DstCollector->EventCount операцией += с SrcCollector->EventCount
329     Вызывает DstCollector->ReferencedObjectIds.Append(SrcCollector->ReferencedObjectIds)
```

<a id="sym-1487041"></a>

## FNetTrace::PushStreamOffset

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 334 · function

```
void FNetTrace::PushStreamOffset(FNetTraceCollector * Collector,uint32 Offset)
```

AST · строки 334–344

```
336 Если (ensure(Collector->OffsetStackLevel < (FNetTraceCollector::MaxNestingLevel - 1U)))
338   Объявляет — const uint32 OffsetStackLevel = Collector->OffsetStackLevel;
341   Записывает в Collector->OffsetStack[OffsetStackLevel + 1] значение Collector->OffsetStack[OffsetStackLevel] + Offset
342   Операция — ++Collector->OffsetStackLevel
```

<a id="sym-1487042"></a>

## FNetTrace::PopStreamOffset

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 346 · function

```
void FNetTrace::PopStreamOffset(FNetTraceCollector * Collector)
```

AST · строки 346–352

```
348 Если (ensure(Collector->OffsetStackLevel > 0U))
350   Операция — --Collector->OffsetStackLevel
```

<a id="sym-1487043"></a>

## FNetTrace::BeginPacketContentEvent

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 354 · function

```
uint32 FNetTrace::BeginPacketContentEvent(FNetTraceCollector & Collector,ENetTracePacketContentEventType EventType,uint32 Pos)
```

AST · строки 354–384

```
356 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
357   Вызывает check(Collector.CurrentNestingLevel < (FNetTraceCollector::MaxNestingLevel - 1U))
360 Объявляет — const uint32 EventCount = Collector.EventCount;
362 Объявляет — const uint32 EventIndex = EventCount;
363 Если (EventIndex + 1U >= (uint32)Collector.Events.Num())
365   Вызывает Collector.Events.SetNumUninitialized(EventIndex + 1U, EAllowShrinking::No)
368 Объявляет — FNetTracePacketContentEvent& Event = Collector.Events.GetData()[EventIndex];
371 Обновляет Pos операцией += с Collector.OffsetStack[Collector.OffsetStackLevel]
373 Записывает в Event.StartPos значение Pos
374 Записывает в Event.EndPos значение 0U
375 Записывает в Event.EventType значение (uint8)EventType
376 Записывает в Event.NestingLevel значение Collector.CurrentNestingLevel
378 Записывает в Collector.NestingStack[Collector.CurrentNestingLevel] значение Collector.EventCount
380 Операция — ++Collector.CurrentNestingLevel
381 Операция — ++Collector.EventCount
383 Возвращает EventIndex
```

<a id="sym-1487044"></a>

## FNetTrace::EndPacketContentEvent

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 386 · function

```
void FNetTrace::EndPacketContentEvent(FNetTraceCollector & Collector,uint32 EventIndex,uint32 Pos)
```

AST · строки 386–409

```
388 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
389   Вызывает check(EventIndex != FNetTrace::InvalidEventIndex)
390   Вызывает check(EventIndex < (uint32)Collector.Events.Num())
393 Объявляет — FNetTracePacketContentEvent& Event = Collector.Events.GetData()[EventIndex];
395 Объявляет — const uint32 EventNestingLevel = Event.NestingLevel;
396 Вызывает check(EventNestingLevel < Collector.CurrentNestingLevel)
399 Обновляет Pos операцией += с Collector.OffsetStack[Collector.OffsetStackLevel]
402 Записывает в Event.EndPos значение Pos
403 Если (Pos <= Event.StartPos)
406   Записывает в Collector.EventCount значение Collector.NestingStack[EventNestingLevel]
408 Операция — --Collector.CurrentNestingLevel
```

<a id="sym-1487045"></a>

## FNetTrace::TracePacketContentEvent

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 411 · function

```
void FNetTrace::TracePacketContentEvent(FNetTraceCollector & Collector,UE::Net::FNetDebugNameId InNetTraceNameId,uint32 StartPos,uint32 EndPos,uint32 Verbosity)
```

AST · строки 411–422

```
413 Если (FNetTrace::GetTraceVerbosity() >= Verbosity)
415   Объявляет — const uint32 EventIndex = BeginPacketContentEvent(Collector, ENetTracePacketContentEventType::NameId, StartPos);
417   Объявляет — FNetTracePacketContentEvent& Event = Collector.Events.GetData()[EventIndex];
418   Записывает в Event.DebugNameId значение InNetTraceNameId
420   Вызывает EndPacketContentEvent(Collector, EventIndex, EndPos)
```

<a id="sym-1487046"></a>

## FNetTrace::BeginBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 424 · function

```
void FNetTrace::BeginBunch(FNetTraceCollector & Collector)
```

AST · строки 424–432

```
426 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
427   Вызывает check(Collector.PendingBunchEventIndex == ~0U)
428   Вызывает check(Collector.CurrentNestingLevel == 0U)
431 Записывает в Collector.PendingBunchEventIndex значение Collector.EventCount
```

<a id="sym-1487047"></a>

## FNetTrace::DiscardBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 434 · function

```
void FNetTrace::DiscardBunch(FNetTraceCollector & Collector)
```

AST · строки 434–446

```
436 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
437   Вызывает check(Collector.PendingBunchEventIndex != ~0U)
438   Вызывает check(Collector.EventCount >= Collector.PendingBunchEventIndex)
439   Вызывает check(Collector.CurrentNestingLevel == 0U)
443 Записывает в Collector.EventCount значение Collector.PendingBunchEventIndex
444 Записывает в Collector.CurrentNestingLevel значение 0U
445 Записывает в Collector.PendingBunchEventIndex значение ~0U
```

<a id="sym-1487048"></a>

## FNetTrace::EndBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 448 · function

```
void FNetTrace::EndBunch(FNetTraceCollector & DstCollector,UE::Net::FNetDebugNameId BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceBunchInfo & BunchInfo)
```

AST · строки 448–501

```
450 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
451   Вызывает check(DstCollector.PendingBunchEventIndex != ~0U)
452   Вызывает check(DstCollector.EventCount >= DstCollector.PendingBunchEventIndex)
455   Вызывает check(DstCollector.CurrentNestingLevel == 0U)
459 Объявляет — const uint32 BunchEventIndex = DstCollector.EventCount;
460 Если (BunchEventIndex + 2U >= (uint32)DstCollector.Events.Num())
462   Вызывает DstCollector.Events.SetNumUninitialized(BunchEventIndex + 2U, EAllowShrinking::No)
466 Объявляет — const uint32 BunchEventCount = DstCollector.EventCount - DstCollector.PendingBunchEventIndex;
468 Объявляет — FNetTracePacketContentEvent* BunchEvent = &DstCollector.Events.GetData()[BunchEventIndex];
471 Записывает в BunchEvent->DebugNameId значение BunchName
472 Записывает в BunchEvent->StartPos значение StartPos
473 Записывает в BunchEvent->EndPos значение BunchBits
474 Записывает в BunchEvent->EventType значение (uint8)ENetTracePacketContentEventType::BunchEvent
475 Записывает в BunchEvent->NestingLevel значение 0U
478 Записывает в DstCollector.LastBunchEventIndex значение BunchEventIndex
482 Операция — ++DstCollector.EventCount
485 Объявляет — FNetTracePacketContentEvent* BunchHeaderEvent = &DstCollector.Events.GetData()[BunchEventIndex + 1];
488 Записывает в BunchHeaderEvent->BunchInfo значение BunchInfo
491 Записывает в BunchHeaderEvent->StartPos значение BunchEventCount
494 Записывает в BunchHeaderEvent->EndPos значение HeaderBits
495 Записывает в BunchHeaderEvent->EventType значение (uint8)ENetTracePacketContentEventType::BunchHeaderEvent
496 Записывает в BunchHeaderEvent->NestingLevel значение 0U
498 Записывает в DstCollector.PendingBunchEventIndex значение ~0U
499 Операция — ++DstCollector.BunchEventCount
500 Операция — ++DstCollector.EventCount
```

<a id="sym-1487049"></a>

## FNetTrace::TraceBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 503 · function

```
void FNetTrace::TraceBunch(FNetTraceCollector & DstCollector,const FNetTraceBunchInfo & BunchInfo,FName BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceCollector * BunchCollector)
```

AST · строки 503–512

```
505 Если (&DstCollector != BunchCollector)
507   Вызывает FNetTrace::BeginBunch(DstCollector)
508   Вызывает FNetTrace::FoldTraceCollector(&DstCollector, BunchCollector, 0U)
511 Вызывает FNetTrace::EndBunch(DstCollector, TraceName(BunchName), StartPos, HeaderBits, BunchBits, BunchInfo)
```

<a id="sym-1487050"></a>

## FNetTrace::TraceBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 514 · function

```
void FNetTrace::TraceBunch(FNetTraceCollector & DstCollector,const FNetTraceBunchInfo & BunchInfo,const TCHAR * BunchName,uint32 StartPos,uint32 HeaderBits,uint32 BunchBits,const FNetTraceCollector * BunchCollector)
```

AST · строки 514–523

```
516 Если (&DstCollector != BunchCollector)
518   Вызывает FNetTrace::BeginBunch(DstCollector)
519   Вызывает FNetTrace::FoldTraceCollector(&DstCollector, BunchCollector, 0U)
522 Вызывает FNetTrace::EndBunch(DstCollector, TraceName(BunchName), StartPos, HeaderBits, BunchBits, BunchInfo)
```

<a id="sym-1487051"></a>

## FNetTrace::PopSendBunch

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 525 · function

```
void FNetTrace::PopSendBunch(FNetTraceCollector & Collector)
```

AST · строки 525–545

```
527 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
528   Вызывает check(Collector.CurrentNestingLevel == 0U)
529   Вызывает check(Collector.BunchEventCount > 0)
530   Вызывает check(Collector.EventCount > Collector.LastBunchEventIndex + 1U)
533 Объявляет — const uint32 BunchEventIndex = Collector.LastBunchEventIndex;
534 Объявляет — const uint32 BunchEventHeaderIndex = BunchEventIndex + 1U;
536 Объявляет — FNetTracePacketContentEvent& BunchHeaderEvent = Collector.Events[BunchEventHeaderIndex];
538 Ветка препроцессора — #if UE_NET_TRACE_VALIDATE
539   Вызывает check(BunchHeaderEvent.EndPos != 0U)
540   Вызывает check(BunchHeaderEvent.EventType == (uint8)ENetTracePacketContentEventType::BunchHeaderEvent)
544 Записывает в BunchHeaderEvent.EndPos значение 0U
```

<a id="sym-1487052"></a>

## GetOrCreateDebugNameIdInLocalMap

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 547 · function

```
UE::Net::FNetDebugNameId & GetOrCreateDebugNameIdInLocalMap(const UE::Net::FNetDebugName * DebugNamePtr,FNetTraceInternal::FThreadBuffer & InThreadBuffer)
```

Границы Ctags · строки 547–557

```
549 Объявляет — UE::Net::FNetDebugNameId* NameIdPtr = InThreadBuffer.DebugNameToNameIdMap.Find(DebugNamePtr);
550 Если (!NameIdPtr)
552   Записывает в NameIdPtr значение &(InThreadBuffer.DebugNameToNameIdMap.Add(DebugNamePtr, FNetTrace::TraceName(DebugNamePtr->Name)))
555 Вызывает check(NameIdPtr)
556 Возвращает *NameIdPtr
```

<a id="sym-1487053"></a>

## TraceExistingObject

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 559 · function

```
void TraceExistingObject(FNetTraceInternal::FGameInstance & GameInstance,const TMap<uint64,FNetTraceInternal::FNetObject> & Objects,TSet<uint64> & ObjectsTraced,uint64 NetObjectId)
```

AST · строки 559–601

```
561 Если (!ObjectsTraced.Contains(NetObjectId))
564   Объявляет — const FNetTraceInternal::FNetObject* NetObject = Objects.Find(NetObjectId);
565   Объявляет — FNetTraceInternal::FNetObject CachedNetObject;
566   Если (!NetObject)
568     Объявляет — UE::TScopeLock CondScopeLock(NewObjectsCS);
569     Объявляет — const FNetTraceInternal::FNetObject* TempNetObjectPtr = GameInstance.SharedNewObjects.Find(NetObjectId);
570     Если (TempNetObjectPtr)
573       Записывает в CachedNetObject значение *TempNetObjectPtr
574       Записывает в NetObject значение &CachedNetObject
578   Если (NetObject)
580     Вызывает ObjectsTraced.Add(NetObjectId)
582     Если (NetObject->DebugName)
584       Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
585       Объявляет — const UE::Net::FNetDebugNameId DebugNameId = GetOrCreateDebugNameIdInLocalMap(NetObject->DebugName, LocalThreadBuffer);
587       Вызывает FNetTraceInternal::Reporter::ReportObjectExists(GameInstance.Id, NetObjectId, DebugNameId, NetObject->TypeIdentifier, NetObject->OwnerId)
589     Иначе
591       Вызывает FNetTraceInternal::Reporter::ReportObjectExists(GameInstance.Id, NetObjectId, FNetTrace::TraceName(NetObject->Name), NetObject->TypeIdentifier, NetObject->OwnerId)
594     Если (NetObject->ParentNetObjectId != uint64(-1))
596       Вызывает TraceExistingObject(GameInstance, Objects, ObjectsTraced, NetObject->ParentNetObjectId)
597       Вызывает FNetTraceInternal::Reporter::ReportSubObject(GameInstance.Id, NetObject->ParentNetObjectId, NetObjectId)
```

<a id="sym-1487054"></a>

## FNetTrace::TraceCollectedEvents

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 603 · function

```
void FNetTrace::TraceCollectedEvents(FNetTraceCollector & Collector,uint32 GameInstanceId,uint32 ConnectionId,ENetTracePacketType PacketType)
```

AST · строки 603–623

```
605 Объявляет — FNetTracePacketInfo PacketInfo;
606 Записывает в PacketInfo.ConnectionId значение (uint16)ConnectionId
607 Записывает в PacketInfo.GameInstanceId значение GameInstanceId
608 Записывает в PacketInfo.PacketSequenceNumber значение 0
609 Записывает в PacketInfo.PacketType значение PacketType
611 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
612 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
613 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
614 Перебор — for (uint64 NetObjectId : Collector.ReferencedObjectIds)
616   Вызывает TraceExistingObject(GameInstance, GameInstance.Objects, ObjectTraceData.ObjectsTraced, NetObjectId)
620 Вызывает FNetTraceInternal::Reporter::ReportPacketContent(Collector.Events.GetData(), Collector.EventCount, PacketInfo)
622 Вызывает Collector.Reset()
```

<a id="sym-1487055"></a>

## FNetTrace::TracePacketDropped

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 625 · function

```
void FNetTrace::TracePacketDropped(uint32 GameInstanceId,uint32 ConnectionId,uint32 PacketSequenceNumber,ENetTracePacketType PacketType)
```

AST · строки 625–637

```
627 Если (GNetTraceRuntimeVerbosity)
629   Объявляет — FNetTracePacketInfo PacketInfo;
630   Записывает в PacketInfo.ConnectionId значение (uint16)ConnectionId
631   Записывает в PacketInfo.GameInstanceId значение GameInstanceId
632   Записывает в PacketInfo.PacketSequenceNumber значение PacketSequenceNumber
633   Записывает в PacketInfo.PacketType значение PacketType
635   Вызывает FNetTraceInternal::Reporter::ReportPacketDropped(PacketInfo)
```

<a id="sym-1487056"></a>

## FNetTrace::TracePacket

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 639 · function

```
void FNetTrace::TracePacket(uint32 GameInstanceId,uint32 ConnectionId,uint32 PacketSequenceNumber,uint32 PacketBits,ENetTracePacketType PacketType)
```

AST · строки 639–653

```
641 Если (GNetTraceRuntimeVerbosity)
643   Объявляет — FNetTracePacketInfo PacketInfo;
644   Записывает в PacketInfo.ConnectionId значение (uint16)ConnectionId
645   Записывает в PacketInfo.GameInstanceId значение GameInstanceId
646   Записывает в PacketInfo.PacketSequenceNumber значение PacketSequenceNumber
647   Записывает в PacketInfo.PacketType значение PacketType
651   Вызывает FNetTraceInternal::Reporter::ReportPacket(PacketInfo, PacketBits)
```

<a id="sym-1487057"></a>

## FNetTrace::TraceObjectCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 655 · function

```
void FNetTrace::TraceObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,const UE::Net::FNetDebugName * DebugName,uint64 TypeIdentifier,uint32 OwnerId)
```

AST · строки 655–679

```
657 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
660 Объявляет — UE::TScopeLock NewObjectsScopeLock(NewObjectsCS);
661 Вызывает GameInstance.SharedNewObjects.Emplace(NetObjectId, { .Name = NAME_None, .DebugName = DebugName, .TypeIdentifier = TypeIdentifier, .ParentNetObjectId = uint64(-1), .OwnerId = OwnerId })
664 Если (!GNetTraceRuntimeVerbosity)
666   Завершает вызов без значения
669 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
670 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
672 Вызывает ObjectTraceData.ObjectsTraced.Add(NetObjectId)
674 Если (DebugName->DebugNameId == 0U)
676   Записывает в DebugName->DebugNameId значение FNetTrace::TraceName(DebugName->Name)
678 Вызывает FNetTraceInternal::Reporter::ReportObjectCreated(GameInstanceId, NetObjectId, DebugName->DebugNameId, TypeIdentifier, OwnerId)
```

<a id="sym-1487058"></a>

## FNetTrace::TraceObjectCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 681 · function

```
void FNetTrace::TraceObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,const FName ObjectName,uint64 TypeIdentifier,uint32 OwnerId)
```

AST · строки 681–700

```
683 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
685 Объявляет — UE::TScopeLock NewObjectsScopeLock(NewObjectsCS);
686 Вызывает GameInstance.SharedNewObjects.Emplace(NetObjectId, { .Name = ObjectName, .DebugName = nullptr, .TypeIdentifier = TypeIdentifier, .ParentNetObjectId = uint64(-1), .OwnerId = OwnerId })
689 Если (!GNetTraceRuntimeVerbosity)
691   Завершает вызов без значения
694 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
695 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
697 Вызывает ObjectTraceData.ObjectsTraced.Add(NetObjectId)
699 Вызывает FNetTraceInternal::Reporter::ReportObjectCreated(GameInstanceId, NetObjectId, FNetTrace::TraceName(ObjectName), TypeIdentifier, OwnerId)
```

<a id="sym-1487059"></a>

## FNetTrace::TraceObjectDestroyed

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 702 · function

```
void FNetTrace::TraceObjectDestroyed(uint32 GameInstanceId,uint64 NetObjectId)
```

AST · строки 702–716

```
704 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
705 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
706 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
708 Вызывает GameInstance.Objects.Remove(NetObjectId)
710 Если (GNetTraceRuntimeVerbosity)
712   Вызывает ObjectTraceData.ObjectsTraced.Remove(NetObjectId)
714   Вызывает FNetTraceInternal::Reporter::ReportObjectDestroyed(GameInstanceId, NetObjectId)
```

<a id="sym-1487060"></a>

## FNetTrace::TraceConnectionCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 718 · function

```
void FNetTrace::TraceConnectionCreated(uint32 GameInstanceId,uint32 ConnectionId)
```

AST · строки 718–727

```
721 Вызывает GameInstanceContainer.FindOrAdd(GameInstanceId).Connections.FindOrAdd(ConnectionId)
723 Если (GNetTraceRuntimeVerbosity)
725   Вызывает FNetTraceInternal::Reporter::ReportConnectionCreated(GameInstanceId, ConnectionId)
```

<a id="sym-1487061"></a>

## FNetTrace::TraceConnectionStateUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 729 · function

```
void FNetTrace::TraceConnectionStateUpdated(uint32 GameInstanceId,uint32 ConnectionId,uint8 ConnectionStateValue)
```

AST · строки 729–737

```
731 Записывает в GameInstanceContainer.FindOrAdd(GameInstanceId).Connections.FindOrAdd(ConnectionId).State значение ConnectionStateValue
733 Если (GNetTraceRuntimeVerbosity)
735   Вызывает FNetTraceInternal::Reporter::ReportConnectionStateUpdated(GameInstanceId, ConnectionId, ConnectionStateValue)
```

<a id="sym-1487062"></a>

## FNetTrace::TraceConnectionUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 739 · function

```
void FNetTrace::TraceConnectionUpdated(uint32 GameInstanceId,uint32 ConnectionId,const TCHAR * AddressString,const TCHAR * OwningActor)
```

AST · строки 739–749

```
741 Объявляет — FNetTraceInternal::FConnection& Connection = GameInstanceContainer.FindOrAdd(GameInstanceId).Connections.FindOrAdd(ConnectionId);
742 Записывает в Connection.Address значение AddressString
743 Записывает в Connection.OwningActor значение OwningActor
745 Если (GNetTraceRuntimeVerbosity)
747   Вызывает FNetTraceInternal::Reporter::ReportConnectionUpdated(GameInstanceId, ConnectionId, AddressString, OwningActor)
```

<a id="sym-1487063"></a>

## FNetTrace::TraceConnectionClosed

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 751 · function

```
void FNetTrace::TraceConnectionClosed(uint32 GameInstanceId,uint32 ConnectionId)
```

AST · строки 751–757

```
753 Если (GNetTraceRuntimeVerbosity)
755   Вызывает FNetTraceInternal::Reporter::ReportConnectionClosed(GameInstanceId, ConnectionId)
```

<a id="sym-1487064"></a>

## FNetTrace::TracePacketStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 759 · function

```
void FNetTrace::TracePacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

AST · строки 759–765

```
761 Если (GNetTraceRuntimeVerbosity)
763   Вызывает FNetTraceInternal::Reporter::ReportPacketStatsCounter(GameInstanceId, ConnectionId, CounterNameId, StatValue)
```

<a id="sym-1487065"></a>

## FNetTrace::TracePacketStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 767 · function

```
void FNetTrace::TracePacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,const UE::Net::FNetDebugName * CounterName,uint32 StatValue)
```

AST · строки 767–773

```
769 Если (GNetTraceRuntimeVerbosity)
771   Вызывает FNetTraceInternal::Reporter::ReportPacketStatsCounter(GameInstanceId, ConnectionId, CounterName->DebugNameId, StatValue)
```

<a id="sym-1487066"></a>

## FNetTrace::TraceFrameStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 775 · function

```
void FNetTrace::TraceFrameStatsCounter(uint32 GameInstanceId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

AST · строки 775–781

```
777 Если (GNetTraceRuntimeVerbosity)
779   Вызывает FNetTraceInternal::Reporter::ReportFrameStatsCounter(GameInstanceId, CounterNameId, StatValue)
```

<a id="sym-1487067"></a>

## FNetTrace::TraceFrameStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 783 · function

```
void FNetTrace::TraceFrameStatsCounter(uint32 GameInstanceId,const UE::Net::FNetDebugName * CounterName,uint32 StatValue)
```

AST · строки 783–789

```
785 Если (GNetTraceRuntimeVerbosity)
787   Вызывает FNetTraceInternal::Reporter::ReportFrameStatsCounter(GameInstanceId, CounterName->DebugNameId, StatValue)
```

<a id="sym-1487068"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 791 · function

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(const TCHAR * Name)
```

AST · строки 791–817

```
793 Если ((GNetTraceRuntimeVerbosity == 0U) | (Name == nullptr))
795   Возвращает 0U
799 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
802 Объявляет — const uint64 HashedName = CityHash64((const char*)Name, FCString::Strlen(Name) * sizeof(TCHAR));
803 Если (const UE::Net::FNetDebugNameId* FoundNameId = LocalThreadBuffer.DynamicNameHashToNameIdMap.Find(HashedName))
805   Возвращает *FoundNameId
807 Иначе
809   Объявляет — const UE::Net::FNetDebugNameId NameId = FNetTraceInternal::GetNextNameId();
810   Вызывает LocalThreadBuffer.DynamicNameHashToNameIdMap.Add(HashedName, NameId)
812   Объявляет — FTCHARToUTF8 Converter(Name);
813   Вызывает FNetTraceInternal::Reporter::ReportAnsiName(NameId, Converter.Length() + 1, (const char*)Converter.Get())
815   Возвращает NameId
```

<a id="sym-1487069"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 819 · function

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(FName Name)
```

AST · строки 819–847

```
821 Объявляет — using namespace UE::Net;
823 Если ((GNetTraceRuntimeVerbosity == 0U) || Name.IsNone())
825   Возвращает 0U
829 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
831 Если (const FNetDebugNameId* FoundNameId = LocalThreadBuffer.DynamicFNameToNameIdMap.Find(Name))
833   Возвращает *FoundNameId
835 Иначе
837   Объявляет — const FNetDebugNameId NameId = FNetTraceInternal::GetNextNameId();
838   Вызывает LocalThreadBuffer.DynamicFNameToNameIdMap.Add(Name, NameId)
840   Объявляет — TCHAR Buffer[FName::StringBufferSize];
841   Объявляет — uint32 NameLen = Name.ToString(Buffer);
842   Объявляет — FTCHARToUTF8 Converter(Buffer);
843   Вызывает FNetTraceInternal::Reporter::ReportAnsiName(NameId, Converter.Length() + 1, (const char*)Converter.Get())
845   Возвращает NameId
```

<a id="sym-1487070"></a>

## FNetTrace::TraceName

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 849 · function

```
UE::Net::FNetDebugNameId FNetTrace::TraceName(const UE::Net::FNetDebugName * DebugName)
```

AST · строки 849–867

```
851 Если ((GNetTraceRuntimeVerbosity == 0U) | (DebugName == nullptr))
853   Возвращает 0U
856 Если (DebugName->DebugNameId == 0U)
858   Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
859   Объявляет — UE::Net::FNetDebugNameId NameId = GetOrCreateDebugNameIdInLocalMap(DebugName, LocalThreadBuffer);
861   Возвращает NameId
863 Иначе
865   Возвращает DebugName->DebugNameId
```

<a id="sym-1487071"></a>

## FNetTrace::TraceObjectPolled

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 869 · function

```
void FNetTrace::TraceObjectPolled(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles,bool bIsWaste)
```

AST · строки 869–879

```
872 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
873 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
874 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
876 Вызывает TraceExistingObject(GameInstance, GameInstance.Objects, ObjectTraceData.ObjectsTraced, NetObjectId)
878 Вызывает FNetTraceInternal::Reporter::ReportObjectPolled(GameInstanceId, NetObjectId, Cycles, bIsWaste)
```

<a id="sym-1487072"></a>

## FNetTrace::TraceObjectQuantized

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 881 · function

```
void FNetTrace::TraceObjectQuantized(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

AST · строки 881–891

```
884 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
885 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
886 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
888 Вызывает TraceExistingObject(GameInstance, GameInstance.Objects, ObjectTraceData.ObjectsTraced, NetObjectId)
890 Вызывает FNetTraceInternal::Reporter::ReportObjectQuantized(GameInstanceId, NetObjectId, Cycles)
```

<a id="sym-1487073"></a>

## FNetTrace::TraceObjectWritten

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 893 · function

```
void FNetTrace::TraceObjectWritten(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

AST · строки 893–903

```
896 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
897 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
898 Объявляет — FNetTraceInternal::FObjectTraceCounter& ObjectTraceData = LocalThreadBuffer.GameInstanceToObjectTraceCounterMap.FindOrAdd(GameInstanceId);
900 Вызывает TraceExistingObject(GameInstance, GameInstance.Objects, ObjectTraceData.ObjectsTraced, NetObjectId)
902 Вызывает FNetTraceInternal::Reporter::ReportObjectWritten(GameInstanceId, NetObjectId, Cycles)
```

<a id="sym-1487074"></a>

## FNetTrace::TraceSubObject

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 905 · function

```
void FNetTrace::TraceSubObject(uint32 GameInstanceId,uint64 ParentNetObjectId,uint64 SubObjectNetObjectId)
```

AST · строки 905–918

```
907 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
908 Объявляет — FNetTraceInternal::FThreadBuffer& LocalThreadBuffer = FNetTraceInternal::GetThreadBuffer();
909 Если (FNetTraceInternal::FNetObject* SubObject = GameInstance.Objects.Find(SubObjectNetObjectId))
911   Записывает в SubObject->ParentNetObjectId значение ParentNetObjectId
914 Если (GNetTraceRuntimeVerbosity)
916   Вызывает FNetTraceInternal::Reporter::ReportSubObject(GameInstanceId, ParentNetObjectId, SubObjectNetObjectId)
```

<a id="sym-1487075"></a>

## FNetTrace::FinishConnectionTick

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 920 · function

```
void FNetTrace::FinishConnectionTick(const uint32 GameInstanceId)
```

AST · строки 920–934

```
922 Объявляет — FNetTraceInternal::FGameInstance& GameInstance = GameInstanceContainer.FindOrAdd(GameInstanceId);
925 Перебор — for (const TPair<uint64, FNetTraceInternal::FNetObject>& KVP : GameInstance.SharedNewObjects)
927   Если (!GameInstance.Objects.Find(KVP.Key))
929     Вызывает GameInstance.Objects.Add(KVP.Key, { .Name = KVP.Value.Name, .DebugName = KVP.Value.DebugName, .TypeIdentifier = KVP.Value.TypeIdentifier, .ParentNetObjectId = KVP.Value.ParentNetObjectId, .OwnerId = KVP.Value.OwnerId })
933 Вызывает GameInstance.SharedNewObjects.Empty()
```

<a id="sym-1487076"></a>

## __anonaca0fae00302

Source/Runtime/Net/Core/Private/Net/Core/Trace/NetTraceInternal.cpp, строка 941 · function

```
__anonaca0fae00302(const TArray<FString>& Args)
```

Лямбда AST · строки 941–948

```
940 Захват лямбды — []
942 Если (Args.Num() == 0)
944   Завершает вызов без значения
947 Вызывает FNetTrace::SetTraceVerbosity(FCString::Atoi(*Args[0]))
```

<a id="sym-1487077"></a>

## UE::Net::FPersistentNetDebugNames::FPersistentNetDebugNames

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 23 · prototype

```
UE::Net::FPersistentNetDebugNames::FPersistentNetDebugNames(uint32 InitialCapacity=512)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487082)

<a id="sym-1487078"></a>

## UE::Net::FPersistentNetDebugNames::CreatePersistentNetDebugName

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 27 · prototype

```
bool UE::Net::FPersistentNetDebugNames::CreatePersistentNetDebugName(const TCHAR * Name,uint32 Length,const FNetDebugName * & OutDebugName)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487086)

Комментарий исходника

```
Create persistent name
returns true if this was a new name and false if it already existed
```

<a id="sym-1487079"></a>

## UE::Net::FPersistentNetDebugNames::Get

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 29 · prototype

```
FPersistentNetDebugNames & UE::Net::FPersistentNetDebugNames::Get()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487083)

<a id="sym-1487080"></a>

## UE::Net::FPersistentNetDebugNames::ResetNameIds

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 30 · prototype

```
void UE::Net::FPersistentNetDebugNames::ResetNameIds()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487084)

<a id="sym-1487081"></a>

## UE::Net::FPersistentNetDebugNames::TearDown

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 31 · prototype

```
void UE::Net::FPersistentNetDebugNames::TearDown()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487085)

<a id="sym-1487082"></a>

## UE::Net::FPersistentNetDebugNames::FPersistentNetDebugNames

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 40 · function

```
UE::Net::FPersistentNetDebugNames::FPersistentNetDebugNames(uint32 InitialCapacity)
```

AST · строки 40–45

```
41 Инициализирует — : Allocator() , bIsInitialized(false)
44 Вызывает PersistentNames.Reserve(InitialCapacity)
```

<a id="sym-1487083"></a>

## UE::Net::FPersistentNetDebugNames::Get

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 47 · function

```
FPersistentNetDebugNames & UE::Net::FPersistentNetDebugNames::Get()
```

Границы Ctags · строки 47–63

```
49 Объявляет — static FPersistentNetDebugNames Singleton;
51 Если (!Singleton.bIsInitialized)
53   Вызывает FCoreDelegates::OnExit.AddStatic(&TearDown)
54   Записывает в Singleton.bIsInitialized значение true
56   Ветка препроцессора — #if UE_NET_TRACE_ENABLED
57     Записывает в Private::ReliabilityNetDebugNames[0] значение UE::Net::CreatePersistentNetDebugName(TEXT("Unreliable"))
58     Записывает в Private::ReliabilityNetDebugNames[1] значение UE::Net::CreatePersistentNetDebugName(TEXT("Reliable"))
62 Возвращает Singleton
```

<a id="sym-1487084"></a>

## UE::Net::FPersistentNetDebugNames::ResetNameIds

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 65 · function

```
void UE::Net::FPersistentNetDebugNames::ResetNameIds()
```

AST · строки 65–76

```
67 Объявляет — FPersistentNetDebugNames& Singleton = Get();
69 Объявляет — UE::TScopeLock Lock(Singleton.CriticalSection);
71 Перебор — for (const auto& Iter : Singleton.PersistentNames)
73   Записывает в Iter.Value->DebugNameId значение 0
```

<a id="sym-1487085"></a>

## UE::Net::FPersistentNetDebugNames::TearDown

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 78 · function

```
void UE::Net::FPersistentNetDebugNames::TearDown()
```

AST · строки 78–83

```
80 Объявляет — FPersistentNetDebugNames& Singleton = Get();
81 Вызывает Singleton.PersistentNames.Empty()
82 Вызывает Singleton.Allocator.Flush()
```

<a id="sym-1487086"></a>

## UE::Net::FPersistentNetDebugNames::CreatePersistentNetDebugName

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 85 · function

```
bool UE::Net::FPersistentNetDebugNames::CreatePersistentNetDebugName(const TCHAR * Name,uint32 Length,const FNetDebugName * & OutDebugName)
```

AST · строки 85–119

```
87 Объявляет — const uint32 NameSize = Length * sizeof(TCHAR);
90 Объявляет — const uint64 HashedName = CityHash64((const char*)Name, NameSize);
92 Объявляет — FNetDebugName* PersistentName = nullptr;
94 Объявляет — UE::TScopeLock Lock(CriticalSection);
95 Объявляет — const FNetDebugName** Entry = PersistentNames.Find(HashedName);
96 Если (Entry)
98   Записывает в OutDebugName значение *Entry
99   Возвращает false
101 Иначе
104   Объявляет — uint8* PersistentBuffer = (uint8*)Allocator.Alloc(sizeof(FNetDebugName) + NameSize + sizeof(TCHAR), alignof(FNetDebugName));
106   Записывает в PersistentName значение (FNetDebugName*)PersistentBuffer
107   Записывает в PersistentName->Name значение (TCHAR*)(PersistentBuffer + sizeof(FNetDebugName))
108   Записывает в PersistentName->DebugNameId значение 0U
110   Вызывает PersistentNames.Add(HashedName, PersistentName)
114 Вызывает FCString::Strncpy((TCHAR*)PersistentName->Name, Name, Length + 1)
116 Записывает в OutDebugName значение PersistentName
118 Возвращает true
```

<a id="sym-1487087"></a>

## UE::Net::GetReliabilityNetDebugName

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 121 · function

```
FNetDebugName const * UE::Net::GetReliabilityNetDebugName(bool bIsReliable)
```

AST · строки 121–124

```
123 Возвращает Private::ReliabilityNetDebugNames[bIsReliable ? 1 : 0]
```

<a id="sym-1487088"></a>

## UE::Net::CreatePersistentNetDebugName

Source/Runtime/Net/Core/Private/Net/Core/Trace/PersistentNetDebugNames.cpp, строка 126 · function

```
const FNetDebugName * UE::Net::CreatePersistentNetDebugName(const TCHAR * Name,uint32 NameLen)
```

AST · строки 126–132

```
128 Объявляет — const FNetDebugName* DebugName;
129 Вызывает FPersistentNetDebugNames::Get().CreatePersistentNetDebugName(Name, NameLen, DebugName)
131 Возвращает DebugName
```

<a id="sym-1487089"></a>

## UE_TRACE_EVENT_BEGIN

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 20 · function

```
UE_TRACE_EVENT_BEGIN(NetTrace,InitEvent)
```

Границы Ctags · строки 20–163

```
159 Операция — UE_TRACE_LOG(NetTrace, InitEvent, NetChannel) << InitEvent.Timestamp(FPlatformTime::Cycles64()) << InitEvent.NetTraceVersion(NetTraceVersion) << InitEvent.NetTraceReporterVersion(NetTraceReporterVersion)
```

<a id="sym-1487090"></a>

## FNetTraceReporter::ReportInstanceUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 165 · function

```
void FNetTraceReporter::ReportInstanceUpdated(uint32 GameInstanceId,bool bIsServer,const TCHAR * Name)
```

AST · строки 165–171

```
167 Операция — UE_TRACE_LOG(NetTrace, InstanceUpdatedEvent, NetChannel) << InstanceUpdatedEvent.GameInstanceId((uint8)GameInstanceId) << InstanceUpdatedEvent.bIsServer(bIsServer) << InstanceUpdatedEvent.Name(Name)
```

<a id="sym-1487091"></a>

## FNetTraceReporter::ReportInstanceDestroyed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 173 · function

```
void FNetTraceReporter::ReportInstanceDestroyed(uint32 GameInstanceId)
```

AST · строки 173–177

```
175 Операция — UE_TRACE_LOG(NetTrace, InstanceDestroyedEvent, NetChannel) << InstanceDestroyedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487092"></a>

## FNetTraceReporter::ReportAnsiName

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 179 · function

```
void FNetTraceReporter::ReportAnsiName(UE::Net::FNetDebugNameId NameId,uint32 NameSize,const char * Name)
```

AST · строки 179–184

```
181 Операция — UE_TRACE_LOG(NetTrace, NameEvent, NetChannel, NameSize * sizeof(char)) << NameEvent.NameId(NameId) << NameEvent.Name(Name, NameSize)
```

<a id="sym-1487093"></a>

## FNetTraceReporter::ReportPacketDropped

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 186 · function

```
void FNetTraceReporter::ReportPacketDropped(const FNetTracePacketInfo & PacketInfo)
```

AST · строки 186–194

```
188 Операция — UE_TRACE_LOG(NetTrace, PacketDroppedEvent, NetChannel) << PacketDroppedEvent.Timestamp(FPlatformTime::Cycles64()) << PacketDroppedEvent.SequenceNumber(PacketInfo.PacketSequenceNumber) << PacketDroppedEvent.ConnectionId(PacketInfo.ConnectionId) << PacketDroppedEvent.GameInstanceId((uint8)PacketInfo.GameInstanceId) << PacketDroppedEvent.PacketType((uint8)PacketInfo.PacketType)
```

<a id="sym-1487094"></a>

## FNetTraceReporter::ReportPacket

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 196 · function

```
void FNetTraceReporter::ReportPacket(const FNetTracePacketInfo & PacketInfo,uint32 PacketBits)
```

AST · строки 196–205

```
198 Операция — UE_TRACE_LOG(NetTrace, PacketEvent, NetChannel) << PacketEvent.Timestamp(FPlatformTime::Cycles64()) << PacketEvent.PacketBits(PacketBits) << PacketEvent.SequenceNumber(PacketInfo.PacketSequenceNumber) << PacketEvent.ConnectionId(PacketInfo.ConnectionId) << PacketEvent.GameInstanceId((uint8)PacketInfo.GameInstanceId) << PacketEvent.PacketType((uint8)PacketInfo.PacketType)
```

<a id="sym-1487095"></a>

## FNetTraceReporter::ReportPacketContent

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 207 · function

```
void FNetTraceReporter::ReportPacketContent(FNetTracePacketContentEvent * Events,uint32 EventCount,const FNetTracePacketInfo & PacketInfo)
```

AST · строки 207–320

```
210 Объявляет — const uint32 BufferSize = 3096u;
211 Объявляет — const uint32 MaxEncodedEventSize = 20u;
212 Объявляет — const uint32 FlushBufferThreshold = BufferSize - MaxEncodedEventSize;
214 Объявляет — uint8 Buffer[BufferSize];
215 Объявляет — uint8* BufferPtr = Buffer;
217 Объявляет — uint64 LastOffset = 0u;
219 Объявляет — auto FlushPacketContentBuffer = [](const FNetTracePacketInfo& InPacketInfo, const uint8* InBuffer, uint32 Count) { UE_TRACE_LOG(NetTrace, PacketContentEvent, NetChannel) << PacketContentEvent.ConnectionId(InPacketInfo.ConnectionId) << PacketContentEvent.GameInstanceId((uint8)InPacketInfo.GameInstanceId) << PacketContentEvent.PacketType((uint8)InPacketInfo.PacketType) << PacketContentEvent.Data(InBuffer, Count); };
228 Перебор — for (const FNetTracePacketContentEvent& CurrentEvent : MakeArrayView(Events, EventCount))
231   Если ((BufferPtr - Buffer) > FlushBufferThreshold)
233     Вызывает FlushPacketContentBuffer(PacketInfo, Buffer, (uint32)(BufferPtr - Buffer))
234     Записывает в BufferPtr значение Buffer
235     Записывает в LastOffset значение 0
241   Записывает в *(BufferPtr++) значение CurrentEvent.EventType
243   Выбор ветви — switch (ENetTracePacketContentEventType(CurrentEvent.EventType))
245     Ветка ENetTracePacketContentEventType::Object
248       Записывает в *(BufferPtr++) значение CurrentEvent.NestingLevel
250       Вызывает FTraceUtils::Encode7bit(CurrentEvent.ObjectId, BufferPtr)
253       Объявляет — const uint64 StartPos = CurrentEvent.StartPos;
256       Вызывает FTraceUtils::Encode7bit(StartPos - LastOffset, BufferPtr)
257       Записывает в LastOffset значение StartPos
260       Вызывает FTraceUtils::Encode7bit(CurrentEvent.EndPos - StartPos, BufferPtr)
262       Выходит из ближайшего цикла или switch — break;
263     Ветка ENetTracePacketContentEventType::NameId
266       Записывает в *(BufferPtr++) значение CurrentEvent.NestingLevel
268       Вызывает FTraceUtils::Encode7bit(CurrentEvent.DebugNameId, BufferPtr)
271       Объявляет — const uint64 StartPos = CurrentEvent.StartPos;
274       Вызывает FTraceUtils::Encode7bit(StartPos - LastOffset, BufferPtr)
275       Записывает в LastOffset значение StartPos
278       Вызывает FTraceUtils::Encode7bit(CurrentEvent.EndPos - StartPos, BufferPtr)
280       Выходит из ближайшего цикла или switch — break;
281     Ветка ENetTracePacketContentEventType::BunchEvent
284       Объявляет — const uint32 EventId = CurrentEvent.DebugNameId;
285       Вызывает FTraceUtils::Encode7bit(EventId, BufferPtr)
288       Объявляет — const uint32 BunchSize = CurrentEvent.EndPos;
289       Вызывает FTraceUtils::Encode7bit(BunchSize, BufferPtr)
292       Записывает в LastOffset значение 0U
294       Выходит из ближайшего цикла или switch — break;
295     Ветка ENetTracePacketContentEventType::BunchHeaderEvent
297       Объявляет — const uint32 BunchEventCount = CurrentEvent.StartPos;
298       Объявляет — const uint32 HeaderSize = CurrentEvent.EndPos;
301       Вызывает FTraceUtils::Encode7bit(BunchEventCount, BufferPtr)
304       Вызывает FTraceUtils::Encode7bit(HeaderSize, BufferPtr)
306       Если (HeaderSize)
308         Вызывает FTraceUtils::Encode7bit(CurrentEvent.BunchInfo.Value, BufferPtr)
311       Выходит из ближайшего цикла или switch — break;
315 Если (BufferPtr > Buffer)
317   Вызывает FlushPacketContentBuffer(PacketInfo, Buffer, (uint32)(BufferPtr - Buffer))
318   Записывает в BufferPtr значение Buffer
```

<a id="sym-1487096"></a>

## FNetTraceReporter::ReportPacketContent::__anon312ce78b0102

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 220 · function

```
FNetTraceReporter::ReportPacketContent::__anon312ce78b0102(const FNetTracePacketInfo& InPacketInfo, const uint8* InBuffer, uint32 Count)
```

Лямбда AST · строки 220–226

```
219 Захват лямбды — []
221 Операция — UE_TRACE_LOG(NetTrace, PacketContentEvent, NetChannel) << PacketContentEvent.ConnectionId(InPacketInfo.ConnectionId) << PacketContentEvent.GameInstanceId((uint8)InPacketInfo.GameInstanceId) << PacketContentEvent.PacketType((uint8)InPacketInfo.PacketType) << PacketContentEvent.Data(InBuffer, Count)
```

<a id="sym-1487097"></a>

## FNetTraceReporter::ReportConnectionCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 322 · function

```
void FNetTraceReporter::ReportConnectionCreated(uint32 GameInstanceId,uint32 ConnectionId)
```

AST · строки 322–327

```
324 Операция — UE_TRACE_LOG(NetTrace, ConnectionCreatedEvent, NetChannel) << ConnectionCreatedEvent.ConnectionId((uint16)ConnectionId) << ConnectionCreatedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487098"></a>

## FNetTraceReporter::ReportConnectionStateUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 329 · function

```
void FNetTraceReporter::ReportConnectionStateUpdated(uint32 GameInstanceId,uint32 ConnectionId,uint8 ConnectionStateValue)
```

AST · строки 329–335

```
331 Операция — UE_TRACE_LOG(NetTrace, ConnectionStateUpdatedEvent, NetChannel) << ConnectionStateUpdatedEvent.ConnectionId((uint16)ConnectionId) << ConnectionStateUpdatedEvent.GameInstanceId((uint8)GameInstanceId) << ConnectionStateUpdatedEvent.ConnectionStateValue(ConnectionStateValue)
```

<a id="sym-1487099"></a>

## FNetTraceReporter::ReportConnectionUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 337 · function

```
void FNetTraceReporter::ReportConnectionUpdated(uint32 GameInstanceId,uint32 ConnectionId,const TCHAR * AddressString,const TCHAR * OwningActor)
```

AST · строки 337–344

```
339 Операция — UE_TRACE_LOG(NetTrace, ConnectionUpdatedEvent, NetChannel) << ConnectionUpdatedEvent.GameInstanceId((uint8)GameInstanceId) << ConnectionUpdatedEvent.ConnectionId((uint16)ConnectionId) << ConnectionUpdatedEvent.Name(OwningActor) << ConnectionUpdatedEvent.Address(AddressString)
```

<a id="sym-1487100"></a>

## FNetTraceReporter::ReportConnectionClosed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 346 · function

```
void FNetTraceReporter::ReportConnectionClosed(uint32 GameInstanceId,uint32 ConnectionId)
```

AST · строки 346–351

```
348 Операция — UE_TRACE_LOG(NetTrace, ConnectionClosedEvent, NetChannel) << ConnectionClosedEvent.ConnectionId((uint16)ConnectionId) << ConnectionClosedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487101"></a>

## FNetTraceReporter::ReportPacketStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 353 · function

```
void FNetTraceReporter::ReportPacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

AST · строки 353–360

```
355 Операция — UE_TRACE_LOG(NetTrace, PacketStatsCounterEvent, NetChannel) << PacketStatsCounterEvent.StatsValue(StatValue) << PacketStatsCounterEvent.NameId(CounterNameId) << PacketStatsCounterEvent.ConnectionId((uint16)ConnectionId) << PacketStatsCounterEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487102"></a>

## FNetTraceReporter::ReportFrameStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 362 · function

```
void FNetTraceReporter::ReportFrameStatsCounter(uint32 GameInstanceId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

AST · строки 362–369

```
364 Операция — UE_TRACE_LOG(NetTrace, FrameStatsCounterEvent, NetChannel) << FrameStatsCounterEvent.Timestamp(FPlatformTime::Cycles64()) << FrameStatsCounterEvent.StatsValue(StatValue) << FrameStatsCounterEvent.NameId(CounterNameId) << FrameStatsCounterEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487103"></a>

## FNetTraceReporter::ReportObjectCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 371 · function

```
void FNetTraceReporter::ReportObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,UE::Net::FNetDebugNameId NameId,uint64 TypeIdentifier,uint32 OwnerId)
```

AST · строки 371–379

```
373 Операция — UE_TRACE_LOG(NetTrace, ObjectCreatedEvent, NetChannel) << ObjectCreatedEvent.TypeId(TypeIdentifier) << ObjectCreatedEvent.ObjectId(NetObjectId) << ObjectCreatedEvent.OwnerId(OwnerId) << ObjectCreatedEvent.NameId(NameId) << ObjectCreatedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487104"></a>

## FNetTraceReporter::ReportObjectExists

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 381 · function

```
void FNetTraceReporter::ReportObjectExists(uint32 GameInstanceId,uint64 NetObjectId,UE::Net::FNetDebugNameId NameId,uint64 TypeIdentifier,uint32 OwnerId)
```

AST · строки 381–389

```
383 Операция — UE_TRACE_LOG(NetTrace, ObjectExistsEvent, NetChannel) << ObjectExistsEvent.TypeId(TypeIdentifier) << ObjectExistsEvent.ObjectId(NetObjectId) << ObjectExistsEvent.OwnerId(OwnerId) << ObjectExistsEvent.NameId(NameId) << ObjectExistsEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487105"></a>

## FNetTraceReporter::ReportObjectDestroyed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 391 · function

```
void FNetTraceReporter::ReportObjectDestroyed(uint32 GameInstanceId,uint64 NetObjectId)
```

AST · строки 391–396

```
393 Операция — UE_TRACE_LOG(NetTrace, ObjectDestroyedEvent, NetChannel) << ObjectDestroyedEvent.ObjectId(NetObjectId) << ObjectDestroyedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487106"></a>

## FNetTraceReporter::ReportObjectPolled

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 398 · function

```
void FNetTraceReporter::ReportObjectPolled(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles,bool bIsWaste)
```

AST · строки 398–405

```
400 Операция — UE_TRACE_LOG(NetTrace, ObjectPolledEvent, NetChannel) << ObjectPolledEvent.ObjectId(NetObjectId) << ObjectPolledEvent.Cycles(Cycles) << ObjectPolledEvent.bIsWaste(bIsWaste) << ObjectPolledEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487107"></a>

## FNetTraceReporter::ReportObjectQuantized

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 407 · function

```
void FNetTraceReporter::ReportObjectQuantized(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

AST · строки 407–413

```
409 Операция — UE_TRACE_LOG(NetTrace, ObjectQuantizedEvent, NetChannel) << ObjectQuantizedEvent.ObjectId(NetObjectId) << ObjectQuantizedEvent.Cycles(Cycles) << ObjectQuantizedEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487108"></a>

## FNetTraceReporter::ReportObjectWritten

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 415 · function

```
void FNetTraceReporter::ReportObjectWritten(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

AST · строки 415–421

```
417 Операция — UE_TRACE_LOG(NetTrace, ObjectWrittenEvent, NetChannel) << ObjectWrittenEvent.ObjectId(NetObjectId) << ObjectWrittenEvent.Cycles(Cycles) << ObjectWrittenEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487109"></a>

## FNetTraceReporter::ReportSubObject

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.cpp, строка 423 · function

```
void FNetTraceReporter::ReportSubObject(uint32 GameInstanceId,uint64 ParentObjectId,uint64 SubObjectId)
```

AST · строки 423–429

```
425 Операция — UE_TRACE_LOG(NetTrace, SubObjectEvent, NetChannel) << SubObjectEvent.ParentObjectId(ParentObjectId) << SubObjectEvent.SubObjectId(SubObjectId) << SubObjectEvent.GameInstanceId((uint8)GameInstanceId)
```

<a id="sym-1487110"></a>

## FNetTraceReporter::ReportInitEvent

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 13 · prototype

```
void FNetTraceReporter::ReportInitEvent(uint32 NetTraceVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487111"></a>

## FNetTraceReporter::ReportPacketContent

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 14 · prototype

```
void FNetTraceReporter::ReportPacketContent(FNetTracePacketContentEvent * Events,uint32 EventCount,const FNetTracePacketInfo & PacketInfo)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487095)

<a id="sym-1487112"></a>

## FNetTraceReporter::ReportPacketDropped

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 15 · prototype

```
void FNetTraceReporter::ReportPacketDropped(const FNetTracePacketInfo & PacketInfo)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487093)

<a id="sym-1487113"></a>

## FNetTraceReporter::ReportPacket

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 16 · prototype

```
void FNetTraceReporter::ReportPacket(const FNetTracePacketInfo & PacketInfo,uint32 PacketBits)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487094)

<a id="sym-1487114"></a>

## FNetTraceReporter::ReportAnsiName

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 17 · prototype

```
void FNetTraceReporter::ReportAnsiName(UE::Net::FNetDebugNameId NameId,uint32 NameSize,const char * Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487092)

<a id="sym-1487115"></a>

## FNetTraceReporter::ReportObjectCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 18 · prototype

```
void FNetTraceReporter::ReportObjectCreated(uint32 GameInstanceId,uint64 NetObjectId,UE::Net::FNetDebugNameId NameId,uint64 TypeIdentifier,uint32 OwnerId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487103)

<a id="sym-1487116"></a>

## FNetTraceReporter::ReportObjectExists

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 19 · prototype

```
void FNetTraceReporter::ReportObjectExists(uint32 GameInstanceId,uint64 NetObjectId,UE::Net::FNetDebugNameId NameId,uint64 TypeIdentifier,uint32 OwnerId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487104)

<a id="sym-1487117"></a>

## FNetTraceReporter::ReportObjectDestroyed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 20 · prototype

```
void FNetTraceReporter::ReportObjectDestroyed(uint32 GameInstanceId,uint64 NetObjectId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487105)

<a id="sym-1487118"></a>

## FNetTraceReporter::ReportConnectionCreated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 21 · prototype

```
void FNetTraceReporter::ReportConnectionCreated(uint32 GameInstanceId,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487097)

<a id="sym-1487119"></a>

## FNetTraceReporter::ReportConnectionStateUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 22 · prototype

```
void FNetTraceReporter::ReportConnectionStateUpdated(uint32 GameInstanceId,uint32 ConnectionId,uint8 ConnectionStateValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487098)

<a id="sym-1487120"></a>

## FNetTraceReporter::ReportConnectionUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 23 · prototype

```
void FNetTraceReporter::ReportConnectionUpdated(uint32 GameInstanceId,uint32 ConnectionId,const TCHAR * AddressString,const TCHAR * OwningActor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487099)

<a id="sym-1487121"></a>

## FNetTraceReporter::ReportConnectionClosed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 24 · prototype

```
void FNetTraceReporter::ReportConnectionClosed(uint32 GameInstanceId,uint32 ConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487100)

<a id="sym-1487122"></a>

## FNetTraceReporter::ReportPacketStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 25 · prototype

```
void FNetTraceReporter::ReportPacketStatsCounter(uint32 GameInstanceId,uint32 ConnectionId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487101)

<a id="sym-1487123"></a>

## FNetTraceReporter::ReportFrameStatsCounter

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 26 · prototype

```
void FNetTraceReporter::ReportFrameStatsCounter(uint32 GameInstanceId,UE::Net::FNetDebugNameId CounterNameId,uint32 StatValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487102)

<a id="sym-1487124"></a>

## FNetTraceReporter::ReportInstanceUpdated

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 27 · prototype

```
void FNetTraceReporter::ReportInstanceUpdated(uint32 GameInstanceId,bool bIsServer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487090)

<a id="sym-1487125"></a>

## FNetTraceReporter::ReportInstanceDestroyed

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 28 · prototype

```
void FNetTraceReporter::ReportInstanceDestroyed(uint32 GameInstanceId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487091)

<a id="sym-1487126"></a>

## FNetTraceReporter::ReportObjectPolled

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 29 · prototype

```
void FNetTraceReporter::ReportObjectPolled(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles,bool bIsWaste)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487106)

<a id="sym-1487127"></a>

## FNetTraceReporter::ReportObjectQuantized

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 30 · prototype

```
void FNetTraceReporter::ReportObjectQuantized(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487107)

<a id="sym-1487128"></a>

## FNetTraceReporter::ReportObjectWritten

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 31 · prototype

```
void FNetTraceReporter::ReportObjectWritten(uint32 GameInstanceId,uint64 NetObjectId,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487108)

<a id="sym-1487129"></a>

## FNetTraceReporter::ReportSubObject

Source/Runtime/Net/Core/Private/Net/Core/Trace/Reporters/NetTraceReporter.h, строка 32 · prototype

```
void FNetTraceReporter::ReportSubObject(uint32 GameInstanceId,uint64 ParentObjectId,uint64 SubObjectId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487109)

<a id="sym-1487130"></a>

## DEFINE_STAT

Source/Runtime/Net/Core/Private/Net/Serialization/FastArraySerializer.cpp, строка 6 · prototype

```
DEFINE_STAT(STAT_NetSerializeFastArray)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1487131"></a>

## DEFINE_STAT

Source/Runtime/Net/Core/Private/Net/Serialization/FastArraySerializer.cpp, строка 7 · prototype

```
DEFINE_STAT(STAT_NetSerializeFastArray_BuildMap)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1487132"></a>

## DEFINE_STAT

Source/Runtime/Net/Core/Private/Net/Serialization/FastArraySerializer.cpp, строка 8 · prototype

```
DEFINE_STAT(STAT_NetSerializeFastArray_DeltaStruct)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1487133"></a>

## FFastArraySerializer::FFastArraySerializer

Source/Runtime/Net/Core/Private/Net/Serialization/FastArraySerializer.cpp, строка 24 · function

```
FFastArraySerializer::FFastArraySerializer()
```

AST · строки 24–36

```
25 Инициализирует — : IDCounter(0) , ArrayReplicationKey(0) #if WITH_PUSH_MODEL , OwningObject(nullptr) , RepIndex(INDEX_NONE) #endif // WITH_PUSH_MODEL , CachedNumItems(INDEX_NONE) , CachedNumItemsToConsiderForWriting(INDEX_NONE) , DeltaFlags(EFastArraySerializerDeltaFlags::None)
35 Вызывает SetDeltaSerializationEnabled(true)
```

<a id="sym-1487134"></a>

## FFastArraySerializer::~FFastArraySerializer

Source/Runtime/Net/Core/Private/Net/Serialization/FastArraySerializer.cpp, строка 38 · prototype

```
FFastArraySerializer::~FFastArraySerializer()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487135"></a>

## FNetAnalyticsData::FNetAnalyticsData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 127 · prototype

```
FNetAnalyticsData::FNetAnalyticsData()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486695)

Комментарий исходника

```
Default constructor
```

<a id="sym-1487136"></a>

## FNetAnalyticsData::~FNetAnalyticsData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 128 · prototype

```
FNetAnalyticsData::~FNetAnalyticsData()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486696)

<a id="sym-1487137"></a>

## FNetAnalyticsData::SendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 133 · prototype

```
void FNetAnalyticsData::SendAnalytics()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1487138"></a>

## FNetAnalyticsData::InternalSendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 140 · prototype

```
void FNetAnalyticsData::InternalSendAnalytics()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486697)

Комментарий исходника

```
Called by the Net Analytics Aggregator, when ready to send analytics - some implementations don't send immediately
```

<a id="sym-1487139"></a>

## FNetAnalyticsData::NotifyFinalRelease

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 145 · function

```
void FNetAnalyticsData::NotifyFinalRelease()
```

AST · строки 145–147

```
146 Пустое тело функции.
```

<a id="sym-1487140"></a>

## TBasicNetAnalyticsData::CommitAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 169 · function

```
void TBasicNetAnalyticsData::CommitAnalytics(TDataStruct & AnalyticsVars)
```

Передаёт управление AnalyticsVars.CommitAnalytics с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 169–172

```
171 Вызывает AnalyticsVars.CommitAnalytics(*this)
```

<a id="sym-1487141"></a>

## FThreadedNetAnalyticsData::FThreadedNetAnalyticsData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 187 · prototype

```
FThreadedNetAnalyticsData::FThreadedNetAnalyticsData()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486698)

Комментарий исходника

```
Default constructor
```

<a id="sym-1487142"></a>

## FThreadedNetAnalyticsData::InternalSendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 191 · prototype

```
void FThreadedNetAnalyticsData::InternalSendAnalytics()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486699)

<a id="sym-1487143"></a>

## FThreadedNetAnalyticsData::NotifyFinalRelease

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 193 · prototype

```
void FThreadedNetAnalyticsData::NotifyFinalRelease()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486700)

<a id="sym-1487144"></a>

## TThreadedNetAnalyticsData::TThreadedNetAnalyticsData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 224 · function

```
TThreadedNetAnalyticsData::TThreadedNetAnalyticsData()
```

AST · строки 224–227

```
225 Инициализирует — : ThreadLocalData()
226 Пустое тело функции.
```

<a id="sym-1487145"></a>

## TThreadedNetAnalyticsData::GetLocalData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 234 · function

```
TDataStruct * TThreadedNetAnalyticsData::GetLocalData()
```

AST · строки 234–243

```
237 Операция — typedef TMap<FThreadedNetAnalyticsData*, FLocalNetAnalyticsStruct*> FLocalNetAnalyticsStructMap;
238 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(FLocalNetAnalyticsStructMap, LocalNetAnalyticsMap)
240 Объявляет — FLocalNetAnalyticsStruct** FoundVal = LocalNetAnalyticsMap.Find(this);
242 Возвращает (FoundVal != nullptr ? static_cast<TDataStruct*>(*FoundVal) : AddLocalData(LocalNetAnalyticsMap))
```

<a id="sym-1487146"></a>

## TThreadedNetAnalyticsData::AddLocalData

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 253 · function

```
TDataStruct * TThreadedNetAnalyticsData::AddLocalData(TMap<FThreadedNetAnalyticsData *,FLocalNetAnalyticsStruct * > & LocalNetAnalyticsMap)
```

AST · строки 253–287

```
255 Объявляет — TDataStruct* ReturnVal = new TDataStruct();
258 Операция — typedef TMap<TNetAnalyticsDataWeakPtr<FThreadedNetAnalyticsData>, FThreadedNetAnalyticsData*> FThreadedNetAnalyticsDataMap;
259 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(FThreadedNetAnalyticsDataMap, StaleNetAnalyticsTracking)
261 Вызывает LocalNetAnalyticsMap.Add(this, ReturnVal)
262 Вызывает StaleNetAnalyticsTracking.Add(StaticCastSharedRef<FThreadedNetAnalyticsData, FNetAnalyticsData, NetAnalyticsThreadSafety>(AsShared()), this)
263 Вызывает ThreadLocalData.Enqueue(ReturnVal)
267 Вызывает UE_AUTORTFM_DECLARE_THREAD_LOCAL_VAR(uint8, LastNetAnalyticsCounter)
268 Записывает в LastNetAnalyticsCounter значение 0
270 Объявляет — uint8 CurNetAnalyticsCounter = GNetAnalyticsCounter;
272 Если (CurNetAnalyticsCounter != LastNetAnalyticsCounter)
274   Цикл — for (auto It=StaleNetAnalyticsTracking.CreateIterator(); It; ++It)
276     Если (!It.Key().IsValid())
278       Вызывает LocalNetAnalyticsMap.Remove(It.Value())
279       Вызывает It.RemoveCurrent()
283   Записывает в LastNetAnalyticsCounter значение CurNetAnalyticsCounter
286 Возвращает ReturnVal
```

<a id="sym-1487147"></a>

## TThreadedNetAnalyticsData::NotifyFinalRelease

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 289 · function

```
void TThreadedNetAnalyticsData::NotifyFinalRelease()
```

AST · строки 289–301

```
291 Объявляет — TDataStruct* CurAnalyticsData = nullptr;
293 Цикл с условием — while (ThreadLocalData.Dequeue(CurAnalyticsData))
295   Вызывает CurAnalyticsData->CommitAnalytics(*this)
297   Операция — delete CurAnalyticsData
300 Вызывает FThreadedNetAnalyticsData::NotifyFinalRelease()
```

<a id="sym-1487148"></a>

## FNetAnalyticsDataDeleter::operator ()

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 315 · function

```
void FNetAnalyticsDataDeleter::operator ()(FNetAnalyticsData * Data)
```

AST · строки 315–323

```
317 Если (Data->Aggregator != nullptr)
319   Вызывает Data->NotifyFinalRelease()
322 Операция — delete Data
```

<a id="sym-1487149"></a>

## FNetAnalyticsAggregator::FNetAnalyticsAggregator

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 336 · prototype

```
FNetAnalyticsAggregator::FNetAnalyticsAggregator(TSharedPtr<IAnalyticsProvider> InProvider,FName InNetDriverName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486701)

Комментарий исходника

```
Base constructor
```

<a id="sym-1487150"></a>

## FNetAnalyticsAggregator::FNetAnalyticsAggregator

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 338 · prototype

```
FNetAnalyticsAggregator::FNetAnalyticsAggregator()
```

Явное объявление · строки 338–338

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487151"></a>

## FNetAnalyticsAggregator::Init

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 343 · prototype

```
void FNetAnalyticsAggregator::Init()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486702)

Комментарий исходника

```
Initialize the net analytics aggregator
```

<a id="sym-1487152"></a>

## FNetAnalyticsAggregator::InitConfig

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 348 · prototype

```
void FNetAnalyticsAggregator::InitConfig()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486703)

Комментарий исходника

```
Initialize the net analytics aggregator config - must support hotfixing
```

<a id="sym-1487153"></a>

## FNetAnalyticsAggregator::AppendGameInstanceAttributes

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 353 · prototype

```
void FNetAnalyticsAggregator::AppendGameInstanceAttributes(TArray<FAnalyticsEventAttribute> & OutAttributes)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486707)

Комментарий исходника

```
Adds game and engine specific attributes to the passed in array.
```

<a id="sym-1487154"></a>

## FNetAnalyticsAggregator::SendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 359 · prototype

```
void FNetAnalyticsAggregator::SendAnalytics()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486705)

Комментарий исходника

```
Tells the analytics data holders to finish aggregating their analytics data, and to dispatch it.
Only called once, at NetDriver shutdown.
```

<a id="sym-1487155"></a>

## FNetAnalyticsAggregator::RegisterAnalyticsData_Internal

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 373 · prototype

```
TNetAnalyticsDataPtr<> FNetAnalyticsAggregator::RegisterAnalyticsData_Internal(TNetAnalyticsDataRef<> InData,const FName & InDataName,FString InTypeName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486704)

Комментарий исходника

```
Use REGISTER_NET_ANALYTICS instead. Internal function, which registers a net analytics data holder, with an associated key name,
and does type checking to ensure there have been no mixups with the data holder type.

NOTE: May return nullptr! Analytics can be selectively enabled/disabled, based on the specified analytics data name.

@param InData		The analytics data shared reference to be registered
@param InDataName	The name given for referencing the analytics data
@param InTypeName	Compile-time derived type name for the analytics data - for type checking
@return				Returns the newly added analytics data shared reference
```

<a id="sym-1487156"></a>

## FNetAnalyticsAggregator::GetAnalyticsProvider

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 377 · function

```
const TSharedPtr<IAnalyticsProvider> & FNetAnalyticsAggregator::GetAnalyticsProvider()
```

Границы Ctags · строки 377–380

```
379 Возвращает AnalyticsProvider
```

<a id="sym-1487157"></a>

## FNetAnalyticsAggregator::GetNetDriverName

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 383 · function

```
FName FNetAnalyticsAggregator::GetNetDriverName() const
```

AST · строки 383–386

```
385 Возвращает NetDriverName
```

<a id="sym-1487158"></a>

## FNetAnalyticsAggregator::SetAnalyticsAppender

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetAnalytics.h, строка 391 · prototype

```
void FNetAnalyticsAggregator::SetAnalyticsAppender(FAnalyticsAppender AppenderFunction)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486706)

<a id="sym-1487159"></a>

## UE::Net::TSampleProducer::CSampleConsumer::Requires

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 34 · prototype

```
decltype(A.AddSample (0.0)) UE::Net::TSampleProducer::CSampleConsumer::Requires(T & A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487160"></a>

## UE::Net::TSampleProducer::CPeekMeasurements::Requires

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 42 · prototype

```
decltype(A.PeekMeasurement (0.0,0.0)) UE::Net::TSampleProducer::CPeekMeasurements::Requires(T & A)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487161"></a>

## UE::Net::TSampleProducer::SetConsumer

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 55 · function

```
void UE::Net::TSampleProducer::SetConsumer(ConsumerType * InConsumer)
```

Выполняет присваивание Consumer из InConsumer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–58

```
57 Записывает в Consumer значение InConsumer
```

<a id="sym-1487162"></a>

## UE::Net::TSampleProducer::OutputSample

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 66 · function

```
void UE::Net::TSampleProducer::OutputSample(double Value)
```

AST · строки 66–72

```
68 Если (Consumer != nullptr)
70   Вызывает Consumer->AddSample(Value)
```

<a id="sym-1487163"></a>

## UE::Net::TSampleProducer::PeekMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 81 · function

```
void UE::Net::TSampleProducer::PeekMeasurement(double TimeVal,double Value)
```

AST · строки 81–87

```
83 Если (Consumer != nullptr)
85   Вызывает Consumer->PeekMeasurement(TimeVal, Value)
```

<a id="sym-1487164"></a>

## UE::Net::TSampleProducer::PeekMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 90 · function

```
void UE::Net::TSampleProducer::PeekMeasurement(double TimeVal,double Value)
```

AST · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-1487165"></a>

## UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 128 · prototype

```
UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase()
```

Явное объявление · строки 128–128

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487166"></a>

## UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 129 · prototype

```
UE::Net::FBinnedMovingValueBase::FBinnedMovingValueBase(const TArrayView<FBin> InBins,double InTimePerBin,EBinnedValueMode InMode)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486710)

<a id="sym-1487167"></a>

## UE::Net::FBinnedMovingValueBase::AddMeasurement_Implementation

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 138 · prototype

```
void UE::Net::FBinnedMovingValueBase::AddMeasurement_Implementation(double TimeVal,double Value,TOptional<double> & OutSample)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486712)

Комментарий исходника

```
Internal implementation for AddMeasurement, which outputs a sample if the bins have filled and rolled back over to FirstBinIndex.

@param TimeVal		The time value associated with the measurement, for time-based binning
@param Value			The measurement value
@param OutSample		Outputs a sample, if all bins have filled and rolled back over to FirstBinIndex
```

<a id="sym-1487168"></a>

## UE::Net::FBinnedMovingValueBase::GetSample

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 146 · prototype

```
double UE::Net::FBinnedMovingValueBase::GetSample() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486713)

Комментарий исходника

```
Gets a sample of the calculated moving value, based on current bin data.

@return	Outputs the calculated sample value
```

<a id="sym-1487169"></a>

## UE::Net::FBinnedMovingValueBase::Reset

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 151 · prototype

```
void UE::Net::FBinnedMovingValueBase::Reset()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486711)

Комментарий исходника

```
Resets the accumulated bin/sample data.
```

<a id="sym-1487170"></a>

## UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 154 · prototype

```
void UE::Net::FBinnedMovingValueBase::ResetNewAndSkippedBins(int32 BinIdx,TOptional<double> & OutSample)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486714)

<a id="sym-1487171"></a>

## UE::Net::TBinnedMovingValue::TBinnedMovingValue

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 207 · function

```
UE::Net::TBinnedMovingValue::TBinnedMovingValue(double TimePerBin)
```

AST · строки 207–210

```
208 Инициализирует — : FBinnedMovingValueBase(MakeArrayView(Bins, NumBins), TimePerBin, InMode)
209 Пустое тело функции.
```

<a id="sym-1487172"></a>

## UE::Net::TBinnedMovingValue::AddMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 218 · function

```
void UE::Net::TBinnedMovingValue::AddMeasurement(double TimeVal,double Value)
```

AST · строки 218–229

```
220 Объявляет — TOptional<double> FinalSample;
222 Вызывает TSampleProducer<ConsumerType>::PeekMeasurement(TimeVal, Value)
223 Вызывает AddMeasurement_Implementation(TimeVal, Value, FinalSample)
225 Если (FinalSample.IsSet())
227   Вызывает this->OutputSample(FinalSample.GetValue())
```

<a id="sym-1487173"></a>

## UE::Net::TBinnedMovingValue::Flush

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 239 · function

```
void UE::Net::TBinnedMovingValue::Flush()
```

AST · строки 239–242

```
241 Вызывает this->OutputSample(GetSample())
```

<a id="sym-1487174"></a>

## UE::Net::TBinnedDeltaMovingValue::AddMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 277 · function

```
void UE::Net::TBinnedDeltaMovingValue::AddMeasurement(double TimeVal,double Value)
```

AST · строки 277–285

```
279 Если (LastValue != std::numeric_limits<double>::min())
281   Вызывает Super::AddMeasurement(TimeVal, (Value - LastValue))
284 Записывает в LastValue значение Value
```

<a id="sym-1487175"></a>

## UE::Net::TBinnedDeltaMovingValue::Reset

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 290 · function

```
void UE::Net::TBinnedDeltaMovingValue::Reset()
```

AST · строки 290–295

```
292 Вызывает Super::Reset()
294 Записывает в LastValue значение std::numeric_limits<double>::min()
```

<a id="sym-1487176"></a>

## TBinParms::NumBins

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 334 · function

```
int32 TBinParms::NumBins(int32 InNumBins)
```

AST · строки 334–337

```
336 Возвращает InNumBins
```

<a id="sym-1487177"></a>

## TBinParms::TimePerBin

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 339 · function

```
double TBinParms::TimePerBin(double InBinSize)
```

AST · строки 339–342

```
341 Возвращает InBinSize
```

<a id="sym-1487178"></a>

## UE::Net::FSampleMinMaxAvg::AddSample_Internal

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 375 · prototype

```
void UE::Net::FSampleMinMaxAvg::AddSample_Internal(double Value)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486716)

<a id="sym-1487179"></a>

## UE::Net::FSampleMinMaxAvg::Reset

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 381 · prototype

```
void UE::Net::FSampleMinMaxAvg::Reset()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486717)

Комментарий исходника

```
Resets the accumulated sample data
```

<a id="sym-1487180"></a>

## UE::Net::FSampleMinMaxAvg::GetMin

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 388 · function

```
double UE::Net::FSampleMinMaxAvg::GetMin() const
```

AST · строки 388–391

```
390 Возвращает ((MinValue == std::numeric_limits<double>::max()) ? 0.0 : MinValue)
```

<a id="sym-1487181"></a>

## UE::Net::FSampleMinMaxAvg::GetMax

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 398 · function

```
double UE::Net::FSampleMinMaxAvg::GetMax() const
```

AST · строки 398–401

```
400 Возвращает ((MaxValue == std::numeric_limits<double>::min()) ? 0.0 : MaxValue)
```

<a id="sym-1487182"></a>

## UE::Net::FSampleMinMaxAvg::GetCurrent

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 408 · function

```
double UE::Net::FSampleMinMaxAvg::GetCurrent() const
```

AST · строки 408–411

```
410 Возвращает CurrentValue
```

<a id="sym-1487183"></a>

## UE::Net::FSampleMinMaxAvg::GetAvg

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 418 · function

```
double UE::Net::FSampleMinMaxAvg::GetAvg() const
```

AST · строки 418–421

```
420 Возвращает TotalCount == 0 ? 0.0 : (TotalSum / static_cast<double>(TotalCount))
```

<a id="sym-1487184"></a>

## UE::Net::FSampleMinMaxAvg::GetSum

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 428 · function

```
double UE::Net::FSampleMinMaxAvg::GetSum() const
```

AST · строки 428–431

```
430 Возвращает TotalSum
```

<a id="sym-1487185"></a>

## UE::Net::FSampleMinMaxAvg::GetSampleCount

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 438 · function

```
int32 UE::Net::FSampleMinMaxAvg::GetSampleCount() const
```

AST · строки 438–441

```
440 Возвращает TotalCount
```

<a id="sym-1487186"></a>

## UE::Net::TSampleMinMaxAvg::AddSample

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 477 · function

```
void UE::Net::TSampleMinMaxAvg::AddSample(double Value)
```

AST · строки 477–490

```
479 Если (Value < MinValue)
481   Записывает в MinValue значение Value
484 Если (Value > MaxValue)
486   Записывает в MaxValue значение Value
489 Вызывает AddSample_Internal(Value)
```

<a id="sym-1487187"></a>

## UE::Net::TSampleMinMaxAvg::AddSample

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 500 · function

```
void UE::Net::TSampleMinMaxAvg::AddSample(double Value)
```

Передаёт управление AddSample_Internal с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 500–503

```
502 Вызывает AddSample_Internal(Value)
```

<a id="sym-1487188"></a>

## UE::Net::TSampleMinMaxAvg::PeekMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 505 · function

```
void UE::Net::TSampleMinMaxAvg::PeekMeasurement(double TimeVal,double Value)
```

AST · строки 505–516

```
507 Если (Value < MinValue)
509   Записывает в MinValue значение Value
512 Если (Value > MaxValue)
514   Записывает в MaxValue значение Value
```

<a id="sym-1487189"></a>

## UE::Net::TSampleMinMaxAvg::AddSample

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 526 · function

```
void UE::Net::TSampleMinMaxAvg::AddSample(double Value)
```

Передаёт управление AddSample_Internal с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает AddSample_Internal(Value)
```

<a id="sym-1487190"></a>

## UE::Net::TSampleMinMaxAvg::PeekMeasurement

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 531 · function

```
void UE::Net::TSampleMinMaxAvg::PeekMeasurement(double TimeVal,double Value)
```

AST · строки 531–558

```
533 Если (UNLIKELY(MinMaxPeriodStart == 0.0))
535   Записывает в MinMaxPeriodStart значение TimeVal
537 Иначе
537   Если ((TimeVal - MinMaxPeriodStart) >= static_cast<double>(MinMaxTimeSeconds))
539     Объявляет — const double NewMinMaxSample = MinMaxPeriodSum / MinMaxPeriodCount;
541     Если (NewMinMaxSample < MinValue)
543       Записывает в MinValue значение NewMinMaxSample
546     Если (NewMinMaxSample > MaxValue)
548       Записывает в MaxValue значение NewMinMaxSample
551     Записывает в MinMaxPeriodStart значение TimeVal
552     Записывает в MinMaxPeriodSum значение 0.0
553     Записывает в MinMaxPeriodCount значение 0
556 Обновляет MinMaxPeriodSum операцией += с Value
557 Операция — MinMaxPeriodCount++
```

<a id="sym-1487191"></a>

## TSampleParms::TimeSeconds

Source/Runtime/Net/Core/Public/Net/Core/Analytics/NetStatsUtils.h, строка 600 · function

```
int32 TSampleParms::TimeSeconds(int32 InTimeSeconds)
```

AST · строки 600–603

```
602 Возвращает InTimeSeconds
```

<a id="sym-1487192"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 22 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FModifyRPCDoSAnalytics,UObject *,TArray<FAnalyticsEventAttribute> &)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FModifyRPCDoSAnalytics,UObject *,TArray<FAnalyticsEventAttribute> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1487193"></a>

## FMaxRPCDoSEscalation::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 61 · function

```
bool FMaxRPCDoSEscalation::operator ==(const FMaxRPCDoSEscalation & A) const
```

AST · строки 61–66

```
63 Возвращает PlayerIP == A.PlayerIP && PlayerUID == A.PlayerUID && MaxSeverityIndex == A.MaxSeverityIndex && MaxSeverityCategory == A.MaxSeverityCategory && MaxAnalyticsSeverityIndex == A.MaxAnalyticsSeverityIndex && MaxAnalyticsSeverityCategory == A.MaxAnalyticsSeverityCategory
```

<a id="sym-1487194"></a>

## FRPCAnalytics::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 113 · function

```
bool FRPCAnalytics::operator ==(const FRPCAnalytics & A) const
```

AST · строки 113–119

```
115 Возвращает RPCName == A.RPCName && MaxCountPerSec == A.MaxCountPerSec && MaxTimePerSec == A.MaxTimePerSec && MaxTimeGameThreadCPU == A.MaxTimeGameThreadCPU && MaxSinglePacketRPCTime == A.MaxSinglePacketRPCTime && SinglePacketRPCCount == A.SinglePacketRPCCount && SinglePacketGameThreadCPU == A.SinglePacketGameThreadCPU && BlockedCount == A.BlockedCount && PlayerIP == A.PlayerIP && PlayerUID == A.PlayerUID
```

<a id="sym-1487195"></a>

## FRPCAnalytics::WithinMinAnalyticsThreshold

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 127 · function

```
bool FRPCAnalytics::WithinMinAnalyticsThreshold() const
```

AST · строки 127–134

```
129 Возвращает MaxCountPerSec > 10 || MaxTimePerSec > 0.0001 || MaxSinglePacketRPCTime > 0.0001 || SinglePacketRPCCount > 10 || BlockedCount > 0
```

<a id="sym-1487196"></a>

## FRPCDoSAnalyticsVars::FRPCDoSAnalyticsVars

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 145 · prototype

```
FRPCDoSAnalyticsVars::FRPCDoSAnalyticsVars()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486719)

Комментарий исходника

```
Default constructor
```

<a id="sym-1487197"></a>

## FRPCDoSAnalyticsVars::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 147 · prototype

```
bool FRPCDoSAnalyticsVars::operator ==(const FRPCDoSAnalyticsVars & A) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486720)

<a id="sym-1487198"></a>

## FRPCDoSAnalyticsVars::CommitAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 149 · prototype

```
void FRPCDoSAnalyticsVars::CommitAnalytics(FRPCDoSAnalyticsVars & AggregatedData)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486721)

<a id="sym-1487199"></a>

## FRPCDoSAnalyticsSender::SendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 192 · function

```
void FRPCDoSAnalyticsSender::SendAnalytics(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data)
```

AST · строки 192–192

```
192 Пустое тело функции.
```

<a id="sym-1487200"></a>

## FRPCDoSAnalyticsSender::FireEvent_ServerRPCDoSEscalation

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 194 · function

```
void FRPCDoSAnalyticsSender::FireEvent_ServerRPCDoSEscalation(FNetAnalyticsAggregator * Aggregator,FRPCDoSAnalyticsData * Data,int32 SeverityIndex,const FString & SeverityCategory,int32 WorstCountPerSec,double WorstTimePerSec,const FString & InPlayerIP,const FString & InPlayerUID,const TArray<FName> & InRPCGroup,double InRPCGroupTime=0.0)
```

AST · строки 194–197

```
197 Пустое тело функции.
```

<a id="sym-1487201"></a>

## FRPCDoSAnalyticsData::SetAnalyticsSender

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 215 · prototype

```
void FRPCDoSAnalyticsData::SetAnalyticsSender(TSharedPtr<FRPCDoSAnalyticsSender> InSender)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486723)

<a id="sym-1487202"></a>

## FRPCDoSAnalyticsData::GetVars

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 217 · prototype

```
FRPCDoSAnalyticsVars * FRPCDoSAnalyticsData::GetVars()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486724)

<a id="sym-1487203"></a>

## FRPCDoSAnalyticsData::SendAnalytics

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 219 · prototype

```
void FRPCDoSAnalyticsData::SendAnalytics()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486725)

<a id="sym-1487204"></a>

## FRPCDoSAnalyticsData::FireEvent_ServerRPCDoSEscalation

Source/Runtime/Net/Core/Public/Net/Core/Analytics/RPCDoSDetectionAnalytics.h, строка 234 · prototype

```
void FRPCDoSAnalyticsData::FireEvent_ServerRPCDoSEscalation(int32 SeverityIndex,const FString & SeverityCategory,int32 WorstCountPerSec,double WorstTimePerSec,const FString & InPlayerIP,const FString & InPlayerUID,const TArray<FName> & InRPCGroup,double InRPCGroupTime=0.0)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486726)

Комментарий исходника

```
Triggers RPC DoS Escalation analytics. This code is separate to the RPC DoS Analytics aggregation,
but is implemented here to keep the RPC DoS analytics in one place.

@param SeverityIndex		The numeric value of the RPC DoS severity category, that the NetDriver escalated to
@param SeverityCategory	The name of the RPC DoS severity category, that the NetDriver escalated to
@param WorstCountPerSec	The worst per second RPC execution count that may have triggered this escalation
@param WorstTimePerSec	The worst per second RPC execution time that may have triggered this escalation (for ranking)
@param InPlayerIP		The IP of the player
@param InPlayerUID		The UID of the player
@apram InRPCGroup		Lists lightweight tracking RPC's contributing to escalation, which couldn't be individually timed
@param InRPCGroupTime	The amount of time the whole RPC group spent executing
```

<a id="sym-1487205"></a>

## UE::Net::FConnectionHandle::FConnectionHandle

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 20 · prototype

```
UE::Net::FConnectionHandle::FConnectionHandle()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487206"></a>

## UE::Net::FConnectionHandle::FConnectionHandle

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 21 · prototype

```
UE::Net::FConnectionHandle::FConnectionHandle(uint32 InParentConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487214)

<a id="sym-1487207"></a>

## UE::Net::FConnectionHandle::FConnectionHandle

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 22 · prototype

```
UE::Net::FConnectionHandle::FConnectionHandle(uint32 InParentConnectionId,uint32 InChildConnectionId)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487215)

<a id="sym-1487208"></a>

## UE::Net::FConnectionHandle::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 24 · prototype

```
bool UE::Net::FConnectionHandle::operator ==(const FConnectionHandle & Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487216)

<a id="sym-1487209"></a>

## UE::Net::FConnectionHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 27 · prototype

```
bool UE::Net::FConnectionHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487217)

Комментарий исходника

```
Returns true if this is a valid handle.
```

<a id="sym-1487210"></a>

## UE::Net::FConnectionHandle::IsParentConnection

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 29 · prototype

```
bool UE::Net::FConnectionHandle::IsParentConnection() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487218)

Комментарий исходника

```
Returns true if the handle is valid and represents a parent connection.
```

<a id="sym-1487211"></a>

## UE::Net::FConnectionHandle::IsChildConnection

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 31 · prototype

```
bool UE::Net::FConnectionHandle::IsChildConnection() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487219)

Комментарий исходника

```
Returns true if the handle is valid and represents a child connection.
```

<a id="sym-1487212"></a>

## UE::Net::FConnectionHandle::GetParentConnectionId

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 34 · prototype

```
uint32 UE::Net::FConnectionHandle::GetParentConnectionId() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487220)

Комментарий исходника

```
Returns the parent connection id for all types of valid handles.
```

<a id="sym-1487213"></a>

## UE::Net::FConnectionHandle::GetChildConnectionId

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 36 · prototype

```
uint32 UE::Net::FConnectionHandle::GetChildConnectionId() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487221)

Комментарий исходника

```
Returns a non-zero ID for a valid child connection handle, zero for parent connections and invalid handles.
```

<a id="sym-1487214"></a>

## UE::Net::FConnectionHandle::FConnectionHandle

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 46 · function

```
UE::Net::FConnectionHandle::FConnectionHandle(uint32 InParentConnectionId)
```

AST · строки 46–50

```
47 Инициализирует — : ParentConnectionId(InParentConnectionId) , ChildConnectionId(0)
49 Пустое тело функции.
```

<a id="sym-1487215"></a>

## UE::Net::FConnectionHandle::FConnectionHandle

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 52 · function

```
UE::Net::FConnectionHandle::FConnectionHandle(uint32 InParentConnectionId,uint32 InChildConnectionId)
```

AST · строки 52–56

```
53 Инициализирует — : ParentConnectionId(InParentConnectionId) , ChildConnectionId(InChildConnectionId)
55 Пустое тело функции.
```

<a id="sym-1487216"></a>

## UE::Net::FConnectionHandle::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 58 · function

```
bool UE::Net::FConnectionHandle::operator ==(const FConnectionHandle & Other) const
```

AST · строки 58–61

```
60 Возвращает ParentConnectionId == Other.ParentConnectionId && ChildConnectionId == Other.ChildConnectionId
```

<a id="sym-1487217"></a>

## UE::Net::FConnectionHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 63 · function

```
bool UE::Net::FConnectionHandle::IsValid() const
```

Результат определяет оператор > для левого операнда ParentConnectionId и правого операнда 0U.

AST · строки 63–66

```
65 Возвращает ParentConnectionId > 0U
```

<a id="sym-1487218"></a>

## UE::Net::FConnectionHandle::IsParentConnection

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 68 · function

```
bool UE::Net::FConnectionHandle::IsParentConnection() const
```

AST · строки 68–71

```
70 Возвращает IsValid() && ChildConnectionId == 0U
```

<a id="sym-1487219"></a>

## UE::Net::FConnectionHandle::IsChildConnection

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 73 · function

```
bool UE::Net::FConnectionHandle::IsChildConnection() const
```

AST · строки 73–76

```
75 Возвращает IsValid() && ChildConnectionId != 0U
```

<a id="sym-1487220"></a>

## UE::Net::FConnectionHandle::GetParentConnectionId

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 78 · function

```
uint32 UE::Net::FConnectionHandle::GetParentConnectionId() const
```

AST · строки 78–81

```
80 Возвращает ParentConnectionId
```

<a id="sym-1487221"></a>

## UE::Net::FConnectionHandle::GetChildConnectionId

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 83 · function

```
uint32 UE::Net::FConnectionHandle::GetChildConnectionId() const
```

AST · строки 83–86

```
85 Возвращает IsValid() ? ChildConnectionId : 0U
```

<a id="sym-1487222"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Core/Public/Net/Core/Connection/ConnectionHandle.h, строка 88 · function

```
uint32 UE::Net::GetTypeHash(const FConnectionHandle & Handle)
```

AST · строки 88–91

```
90 Возвращает ::GetTypeHash((uint64(Handle.ParentConnectionId) << 32U) | uint64(Handle.ChildConnectionId))
```

<a id="sym-1487223"></a>

## FEscalationState::IsDormant

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 208 · prototype

```
bool FEscalationState::IsDormant() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486729)

Комментарий исходника

```
Whether or not this escalation state is a 'dormant' state, which allows the escalation manager to disable ticking
```

<a id="sym-1487224"></a>

## FEscalationState::GetHighestTimePeriod

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 215 · prototype

```
int8 FEscalationState::GetHighestTimePeriod() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486730)

Комментарий исходника

```
Gets the highest counter time period specified by escalation state settings (used for limiting 'CountersPerPeriodHistory' size)

@return		The highest counter time period in the state config settings
```

<a id="sym-1487225"></a>

## FEscalationState::GetAllTimePeriods

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 222 · prototype

```
const TArray<int8> & FEscalationState::GetAllTimePeriods() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486731)

Комментарий исходника

```
Gets all counter time periods specified by the escalation state settings

@return		All of the time periods in the state config settings
```

<a id="sym-1487226"></a>

## FEscalationState::ValidateConfigInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 226 · prototype

```
void FEscalationState::ValidateConfigInternal()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486727)

<a id="sym-1487227"></a>

## FEscalationState::ValidateTimePeriod

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 235 · prototype

```
void FEscalationState::ValidateTimePeriod(int8 & Value,const TCHAR * PropertyName,EValidateTime Requirement=EValidateTime::Optional)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486728)

Комментарий исходника

```
Validate that the specified escalation time period is within thresholds, and clamp it if necessary

@param Value			The time period value to validate
@param PropertyName	The name of the property, for logging
@param Requirement	Whether the time period value must be set, or is optional
```

<a id="sym-1487228"></a>

## FEscalationState::HasHitAnyQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 248 · function

```
bool FEscalationState::HasHitAnyQuota(FHasHitAnyQuotaParms Parms) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 248–251

```
250 Возвращает false
```

<a id="sym-1487229"></a>

## TEscalationStateStatics::GetConfigSection

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 263 · function

```
const TCHAR * TEscalationStateStatics::GetConfigSection()
```

Возвращает результат T::GetConfigSection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 263–266

```
265 Возвращает T::GetConfigSection()
```

<a id="sym-1487230"></a>

## TEscalationStateStatics::GetBaseConfigClass

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 271 · function

```
UClass * TEscalationStateStatics::GetBaseConfigClass()
```

Возвращает результат T::GetBaseConfigClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 271–274

```
273 Возвращает T::GetBaseConfigClass()
```

<a id="sym-1487231"></a>

## UE::Net::FEscalationCounter::ResetCounters

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 319 · function

```
void UE::Net::FEscalationCounter::ResetCounters()
```

AST · строки 319–327

```
321 Записывает в Counter значение 0
322 Записывает в AccumTime значение 0.0
324 Ветка препроцессора — #if ESCALATION_QUOTA_DEBUG
325   Записывает в DebugAccumTime значение 0.0
```

<a id="sym-1487232"></a>

## UE::Net::FEscalationCounter::AccumulateCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 334 · function

```
void UE::Net::FEscalationCounter::AccumulateCounter(const FEscalationCounter & InCounter)
```

AST · строки 334–342

```
336 Обновляет Counter операцией += с InCounter.Counter
337 Обновляет AccumTime операцией += с InCounter.AccumTime
339 Ветка препроцессора — #if ESCALATION_QUOTA_DEBUG
340   Обновляет DebugAccumTime операцией += с InCounter.DebugAccumTime
```

<a id="sym-1487233"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::TStructOnScopeLite

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 392 · function

```
UE::Net::FEscalationManager::TStructOnScopeLite::TStructOnScopeLite(const UStruct * InScriptStruct,uint8 * Data)
```

AST · строки 392–396

```
393 Инициализирует — : FStructOnScope(InScriptStruct, Data)
395 Вызывает check(InScriptStruct->IsChildOf(TBaseStructure<T>::Get()))
```

<a id="sym-1487234"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::Get

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 398 · function

```
T * UE::Net::FEscalationManager::TStructOnScopeLite::Get() const
```

AST · строки 398–401

```
400 Возвращает reinterpret_cast<T*>(SampleStructMemory)
```

<a id="sym-1487235"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::operator ->

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 403 · function

```
T * UE::Net::FEscalationManager::TStructOnScopeLite::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает Get()
```

<a id="sym-1487236"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::operator bool

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 408 · function

```
UE::Net::FEscalationManager::TStructOnScopeLite::operator bool() const
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 408–411

```
410 Возвращает IsValid()
```

<a id="sym-1487237"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 414 · function

```
U * UE::Net::FEscalationManager::TStructOnScopeLite::Cast()
```

AST · строки 414–421

```
416 Если (GetStruct()->IsChildOf(TBaseStructure<U>::Get()))
418   Возвращает reinterpret_cast<U*>(SampleStructMemory)
420 Возвращает nullptr
```

<a id="sym-1487238"></a>

## UE::Net::FEscalationManager::TStructOnScopeLite::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 424 · function

```
const U * UE::Net::FEscalationManager::TStructOnScopeLite::Cast() const
```

AST · строки 424–427

```
426 Возвращает const_cast<TStructOnScopeLite*>(this)->Cast<U>()
```

<a id="sym-1487239"></a>

## UE::Net::FEscalationManager::FEscalationManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 448 · prototype

```
UE::Net::FEscalationManager::FEscalationManager(FEscalationManagerParms Parms)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486733)

<a id="sym-1487240"></a>

## UE::Net::FEscalationManager::InitParms

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 450 · prototype

```
void UE::Net::FEscalationManager::InitParms(FEscalationManagerInitParms Parms)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486734)

<a id="sym-1487241"></a>

## UE::Net::FEscalationManager::FEscalationManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 452 · prototype

```
UE::Net::FEscalationManager::FEscalationManager()
```

Явное объявление · строки 452–452

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487242"></a>

## UE::Net::FEscalationManager::InitConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 459 · prototype

```
void UE::Net::FEscalationManager::InitConfig(FStateConfigParms ConfigParms)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486735)

Комментарий исходника

```
Loads configuration settings using the specified parameters, and initializes severity states

@param ConfigParms	Specifies the parameters for the config section/object
```

<a id="sym-1487243"></a>

## UE::Net::FEscalationManager::UpdateSeverity

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 469 · prototype

```
EEscalateResult UE::Net::FEscalationManager::UpdateSeverity(ESeverityUpdate Update,EEscalateReason Reason,FString ReasonContext=TEXT (""))
```

[Разбор связанной реализации](symbols-1487.md#sym-1486736)

Комментарий исходника

```
Updates the current escalation manager severity state

@param Update			Whether or not we are escalating or de-escalating the severity state
@param Reason			The reason for the escalation change
@param ReasonContext		Additional customizable context for the escalation change
@return					The result of the severity update. Escalation/Deescalation, or NoChange
```

<a id="sym-1487244"></a>

## UE::Net::FEscalationManager::RecalculatePeriodHistory

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 478 · prototype

```
void UE::Net::FEscalationManager::RecalculatePeriodHistory(const TArray<int8> & InTimePeriods,TArrayView<FEscalationCounter> (& OutPerPeriodHistory)[16],int32 StartPerSecHistoryIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486738)

Комментарий исходника

```
Recalculates cached counter history information, after an interval or state change which affects time period tracking.

@param InTimePeriods				The time period values which need caching (e.g. a period of 2 seconds, and a period of 8 seconds).
@param OutPerPeriodHistory		Outputs the recalculated counter cache, for the specified time periods (e.g. elements 1 and 7 only).
@param StartPerSecHistoryIdx		The index in CounterPerSecHistory to start calculating from
```

<a id="sym-1487245"></a>

## UE::Net::FEscalationManager::GetHighestHistoryRequirement

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 481 · prototype

```
int32 UE::Net::FEscalationManager::GetHighestHistoryRequirement() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486739)

<a id="sym-1487246"></a>

## UE::Net::FEscalationManager::ResetAllCounters

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 486 · prototype

```
void UE::Net::FEscalationManager::ResetAllCounters()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486740)

Комментарий исходника

```
Resets all counters - typically when entering dormancy
```

<a id="sym-1487247"></a>

## UE::Net::FEscalationManager::AddNewCounter_Internal

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 488 · prototype

```
int32 UE::Net::FEscalationManager::AddNewCounter_Internal(int32 Count,const TArrayView<FEscalationCounter> & CountersPerPeriodAlloc)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486741)

<a id="sym-1487248"></a>

## UE::Net::FEscalationManager::GetFrameCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 497 · function

```
FEscalationCounter & UE::Net::FEscalationManager::GetFrameCounter(int32 CounterIndex)
```

Границы Ctags · строки 497–502

```
499 Вызывает check(CounterIndex < NumCounters)
501 Возвращает FrameCounters[CounterIndex]
```

<a id="sym-1487249"></a>

## UE::Net::FEscalationManager::CheckQuotas

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 507 · prototype

```
void UE::Net::FEscalationManager::CheckQuotas()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486742)

Комментарий исходника

```
Checks if any escalation quota's have been hit, and if so, updates/escalates the severity state
```

<a id="sym-1487250"></a>

## UE::Net::FEscalationManager::TickRealtime

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 515 · prototype

```
void UE::Net::FEscalationManager::TickRealtime(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486737)

Комментарий исходника

```
Ticks the escalation manager
NOTE: This takes the current time, in seconds, rather than DeltaTime.

@param TimeSeconds	The (can be approximate) current time
```

<a id="sym-1487251"></a>

## UE::Net::FEscalationManager::DoesRequireTick

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 522 · function

```
bool UE::Net::FEscalationManager::DoesRequireTick() const
```

AST · строки 522–525

```
524 Возвращает !IsDormant()
```

<a id="sym-1487252"></a>

## UE::Net::FEscalationManager::IsDormant

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 533 · prototype

```
bool UE::Net::FEscalationManager::IsDormant() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486743)

Комментарий исходника

```
Whether or not the current state is a dormant state, which does not require ticking
```

<a id="sym-1487253"></a>

## UE::Net::FEscalationManager::GetBaseConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 538 · prototype

```
const UEscalationManagerConfig * UE::Net::FEscalationManager::GetBaseConfig() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486744)

Комментарий исходника

```
Returns a reference to the BaseConfig object
```

<a id="sym-1487254"></a>

## UE::Net::FEscalationManager::SetManagerContext

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 543 · prototype

```
void UE::Net::FEscalationManager::SetManagerContext(FString InManagerContext)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486745)

Комментарий исходника

```
Sets a new ManagerContext value
```

<a id="sym-1487255"></a>

## UE::Net::FEscalationManager::SetNotifySeverityUpdate

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 548 · prototype

```
void UE::Net::FEscalationManager::SetNotifySeverityUpdate(FNotifySeverityUpdate && InNotifySeverityUpdate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486746)

Комментарий исходника

```
Sets a new NotifySeverityUpdate value
```

<a id="sym-1487256"></a>

## UE::Net::TEscalationManager::CHasEnumPreallocNum::Requires

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 628 · prototype

```
decltype(T::NumPrealloc) UE::Net::TEscalationManager::CHasEnumPreallocNum::Requires()
```

Реализация для этой записи пока не установлена.

<a id="sym-1487257"></a>

## UE::Net::TEscalationManager::GetCounterNumPrealloc

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 635 · function

```
int32 UE::Net::TEscalationManager::GetCounterNumPrealloc()
```

AST · строки 635–638

```
637 Возвращает FMath::Max((int32)T::NumPrealloc, (int32)T::Max)
```

<a id="sym-1487258"></a>

## UE::Net::TEscalationManager::GetCounterNumPrealloc

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 641 · function

```
int32 UE::Net::TEscalationManager::GetCounterNumPrealloc()
```

AST · строки 641–644

```
643 Возвращает (int32)T::Max
```

<a id="sym-1487259"></a>

## UE::Net::TEscalationManager::TEscalationManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 660 · function

```
UE::Net::TEscalationManager::TEscalationManager()
```

AST · строки 660–681

```
661 Инициализирует — : FEscalationManager( FEscalationManagerParms { TNum, MakeArrayView(RegisteredCountersCacheAlloc, TNumCategories), EscalationStateType::StaticStruct(), (uint8*)&StateAlloc //-V1050 })
668 Операция — static_assert(UE_ARRAY_COUNT(CountersPerPeriodHistory) == 16, "CountersPerPeriodAlloc initialization must match CountersPerPeriodHistory length");
671 Вызывает FrameCountersAlloc.SetNum(TNumPrealloc)
672 Вызывает SecondCountersAlloc.SetNum(TNumPrealloc)
673 Вызывает CountersPerPeriodAlloc.SetNum(TNumPrealloc * UE_ARRAY_COUNT(CountersPerPeriodHistory))
675 Вызывает InitParms( FEscalationManagerInitParms { MakeArrayView(FrameCountersAlloc.GetData(), TNum), MakeArrayView(SecondCountersAlloc.GetData(), TNum), MakeArrayView(CountersPerPeriodAlloc.GetData(), TNum * UE_ARRAY_COUNT(CountersPerPeriodHistory)) })
```

<a id="sym-1487260"></a>

## UE::Net::TEscalationManager::Init

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 688 · function

```
void UE::Net::TEscalationManager::Init(FString ConfigContext)
```

AST · строки 688–694

```
690 Вызывает FEscalationManager::InitConfig({TEscalationStateStatics<EscalationStateType>::GetConfigSection(), ConfigContext, TEscalationStateStatics<EscalationStateType>::GetBaseConfigClass(), EscalationStateType::StaticStruct() })
```

<a id="sym-1487261"></a>

## UE::Net::TEscalationManager::AddNewCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 703 · function

```
int32 UE::Net::TEscalationManager::AddNewCounter(int32 Count=1)
```

AST · строки 703–713

```
705 Вызывает FrameCountersAlloc.AddDefaulted(Count)
706 Вызывает SecondCountersAlloc.AddDefaulted(Count)
707 Вызывает CountersPerPeriodAlloc.AddDefaulted(Count * UE_ARRAY_COUNT(CountersPerPeriodHistory))
709 Записывает в FrameCounters значение MakeArrayView(FrameCountersAlloc)
710 Записывает в SecondCounters значение MakeArrayView(SecondCountersAlloc)
712 Возвращает AddNewCounter_Internal(Count, MakeArrayView(CountersPerPeriodAlloc))
```

<a id="sym-1487262"></a>

## UE::Net::TEscalationManager::RegisterCounterCategory

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 722 · function

```
void UE::Net::TEscalationManager::RegisterCounterCategory(int32 CategoryIndex,int32 CounterIndex)
```

AST · строки 722–731

```
724 Вызывает check(CategoryIndex < UE_ARRAY_COUNT(RegisteredCountersAlloc))
725 Вызывает check(CounterIndex >= 0)
727 Объявляет — TArray<int32, TInlineAllocator<TNumPrealloc>>& CurRegisteredCounters = RegisteredCountersAlloc[CategoryIndex];
729 Вызывает CurRegisteredCounters.AddUnique(CounterIndex)
730 Записывает в RegisteredCounters[CategoryIndex] значение MakeArrayView(CurRegisteredCounters)
```

<a id="sym-1487263"></a>

## UEscalationManagerConfig::LoadStateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/EscalationStates.h, строка 760 · prototype

```
void UEscalationManagerConfig::LoadStateConfig()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486747)

<a id="sym-1487264"></a>

## DECLARE_NETRESULT_ENUM

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetCloseResult.h, строка 398 · prototype

```
DECLARE_NETRESULT_ENUM(ENetCloseResult)
```

[Одноимённые определения макроса](macros.md#macro-344)

<a id="sym-1487265"></a>

## LexToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetCloseResult.h, строка 401 · prototype

```
const TCHAR * LexToString(ENetCloseResult Enum)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486748)

<a id="sym-1487266"></a>

## FromNetworkFailure

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetCloseResult.h, строка 404 · prototype

```
ENetCloseResult FromNetworkFailure(ENetworkFailure::Type Val)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486749)

Комментарий исходника

```
Converts from ENetworkFailure to ENetCloseResult
```

<a id="sym-1487267"></a>

## ToNetworkFailure

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetCloseResult.h, строка 407 · prototype

```
ENetworkFailure::Type ToNetworkFailure(ENetCloseResult Val)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486750)

Комментарий исходника

```
Converts from ENetCloseResult to ENetworkFailure
```

<a id="sym-1487268"></a>

## FromSecurityEvent

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetCloseResult.h, строка 411 · prototype

```
ENetCloseResult FromSecurityEvent(ESecurityEvent::Type Val)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486751)

Комментарий исходника

```
Converts from ESecurityEvent to ENetCloseResult
```

<a id="sym-1487269"></a>

## FNetFaultState::GetConfigSection

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 75 · prototype

```
const TCHAR * FNetFaultState::GetConfigSection()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486754)

<a id="sym-1487270"></a>

## FNetFaultState::GetBaseConfigClass

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 76 · prototype

```
UClass * FNetFaultState::GetBaseConfigClass()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486755)

<a id="sym-1487271"></a>

## FNetFaultState::InitConfigDefaultsInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 80 · prototype

```
EInitStateDefaultsResult FNetFaultState::InitConfigDefaultsInternal()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486756)

<a id="sym-1487272"></a>

## FNetFaultState::ApplyImpliedValuesInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 81 · prototype

```
void FNetFaultState::ApplyImpliedValuesInternal()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486757)

<a id="sym-1487273"></a>

## FNetFaultState::ValidateConfigInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 82 · prototype

```
void FNetFaultState::ValidateConfigInternal()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486758)

<a id="sym-1487274"></a>

## FNetFaultState::HasHitAnyQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 85 · prototype

```
bool FNetFaultState::HasHitAnyQuota(FHasHitAnyQuotaParms Parms) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486759)

<a id="sym-1487275"></a>

## UE::Net::ToInt

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 130 · function

```
uint8 UE::Net::ToInt(ENetFaultCounters CounterVal)
```

AST · строки 130–133

```
132 Возвращает static_cast<uint8>(CounterVal)
```

<a id="sym-1487276"></a>

## UE::Net::ToInt

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 141 · function

```
uint8 UE::Net::ToInt(ENetFaultCounterCategory CategoryVal)
```

AST · строки 141–144

```
143 Возвращает static_cast<uint8>(CategoryVal)
```

<a id="sym-1487277"></a>

## UE::Net::FNetConnectionFaultRecoveryBaseFixLayout::~FNetConnectionFaultRecoveryBaseFixLayout

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 150 · prototype

```
UE::Net::FNetConnectionFaultRecoveryBaseFixLayout::~FNetConnectionFaultRecoveryBaseFixLayout()
```

Явное объявление · строки 150–150

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487278"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::NotifyHandledFault

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 168 · prototype

```
EHandleNetResult UE::Net::FNetConnectionFaultRecoveryBase::NotifyHandledFault(FNetResult && InResult)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486761)

Комментарий исходника

```
(For Counter Categories) Use this to notify fault recovery of a successfully handled fault it should be aware of, within HandleNetResult;
this is required for escalation tracking, if that fault type is registered with a counter category.

@param InResult	The successfully handled result, passed on to fault recovery
@return			Returns whether or not fault recovery handled the fault (this value should be returned by the calling HandleNetResult)
```

<a id="sym-1487279"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::GetFaultManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 176 · function

```
FNetResultManager & UE::Net::FNetConnectionFaultRecoveryBase::GetFaultManager()
```

Границы Ctags · строки 176–179

```
178 Возвращает FaultManager
```

<a id="sym-1487280"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::HandleNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 184 · prototype

```
EHandleNetResult UE::Net::FNetConnectionFaultRecoveryBase::HandleNetResult(FNetCloseResult && InResult)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486760)

Комментарий исходника

```
Convenience Forwarding function for FNetResultManager.HandleNetResult, taking FNetCloseResult/ENetCloseResult
```

<a id="sym-1487281"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::AddNewCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 189 · prototype

```
int32 UE::Net::FNetConnectionFaultRecoveryBase::AddNewCounter(int32 Count=1)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486762)

Комментарий исходника

```
Passthrough for TEscalationManager.AddNewCounter (with caching, NetFaultEscalationManager has not been initialized yet)
```

<a id="sym-1487282"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::GetFrameCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 194 · prototype

```
FEscalationCounter & UE::Net::FNetConnectionFaultRecoveryBase::GetFrameCounter(int32 CounterIndex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486763)

Комментарий исходника

```
Passthrough for FEscalationManager.GetFrameCounter
```

<a id="sym-1487283"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::RegisterCounterCategory

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 199 · prototype

```
void UE::Net::FNetConnectionFaultRecoveryBase::RegisterCounterCategory(ENetFaultCounterCategory Category,int32 CounterIndex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486764)

Комментарий исходника

```
Passthrough for TEscalationManager.RegisterCounterCategory (with caching, NetFaultEscalationManager has not been initialized yet)
```

<a id="sym-1487284"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::InitEscalationManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 203 · function

```
void UE::Net::FNetConnectionFaultRecoveryBase::InitEscalationManager()
```

AST · строки 203–205

```
204 Пустое тело функции.
```

<a id="sym-1487285"></a>

## UE::Net::FNetConnectionFaultRecoveryBase::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetConnectionFaultRecoveryBase.h, строка 223 · function

```
bool UE::Net::FNetConnectionFaultRecoveryBase::operator ==(const FPendingCategoryRegister & A,const FPendingCategoryRegister & B)
```

AST · строки 223–226

```
225 Возвращает A.CategoryIndex == B.CategoryIndex && A.CounterIndex == B.CounterIndex
```

<a id="sym-1487286"></a>

## ENetworkFailure::ToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetEnums.h, строка 53 · function

```
const TCHAR * ENetworkFailure::ToString(ENetworkFailure::Type FailureType)
```

AST · строки 53–81

```
55 Выбор ветви — switch (FailureType)
57   Ветка NetDriverAlreadyExists
58     Возвращает TEXT("NetDriverAlreadyExists")
59   Ветка NetDriverCreateFailure
60     Возвращает TEXT("NetDriverCreateFailure")
61   Ветка NetDriverListenFailure
62     Возвращает TEXT("NetDriverListenFailure")
63   Ветка ConnectionLost
64     Возвращает TEXT("ConnectionLost")
65   Ветка ConnectionTimeout
66     Возвращает TEXT("ConnectionTimeout")
67   Ветка FailureReceived
68     Возвращает TEXT("FailureReceived")
69   Ветка OutdatedClient
70     Возвращает TEXT("OutdatedClient")
71   Ветка OutdatedServer
72     Возвращает TEXT("OutdatedServer")
73   Ветка PendingConnectionFailure
74     Возвращает TEXT("PendingConnectionFailure")
75   Ветка NetGuidMismatch
76     Возвращает TEXT("NetGuidMismatch")
77   Ветка NetChecksumMismatch
78     Возвращает TEXT("NetChecksumMismatch")
80 Возвращает TEXT("Unknown ENetworkFailure error occurred.")
```

<a id="sym-1487287"></a>

## ESecurityEvent::ToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetEnums.h, строка 103 · function

```
const TCHAR * ESecurityEvent::ToString(const ESecurityEvent::Type EnumVal)
```

AST · строки 103–121

```
105 Выбор ветви — switch (EnumVal)
107   Ветка Malformed_Packet
109     Возвращает TEXT("Malformed_Packet")
111   Ветка Invalid_Data
113     Возвращает TEXT("Invalid_Data")
115   Ветка Closed
117     Возвращает TEXT("Closed")
120 Возвращает TEXT("")
```

<a id="sym-1487288"></a>

## UE::Net::ENUM_CLASS_FLAGS

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetEnums.h, строка 137 · prototype

```
UE::Net::ENUM_CLASS_FLAGS(ENetConnectionTraits)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1487289"></a>

## UE::Net::LexToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetEnums.h, строка 160 · function

```
const TCHAR * UE::Net::LexToString(ENetRefHandleError NetRefHandleError)
```

AST · строки 160–189

```
162 Выбор ветви — switch (NetRefHandleError)
164   Ветка ENetRefHandleError::None
166     Возвращает TEXT("None")
167     Выходит из ближайшего цикла или switch — break;
168   Ветка ENetRefHandleError::BitstreamCorrupted
170     Возвращает TEXT("BitstreamCorrupted")
171     Выходит из ближайшего цикла или switch — break;
172   Ветка ENetRefHandleError::ReplicationDisabled
174     Возвращает TEXT("ReplicationDisabled")
175     Выходит из ближайшего цикла или switch — break;
176   Ветка ENetRefHandleError::BlockedByMustBeMapped
178     Возвращает TEXT("BlockedByMustBeMapped")
179     Выходит из ближайшего цикла или switch — break;
180   Ветка ENetRefHandleError::BlockedByCreationParents
182     Возвращает TEXT("BlockedByCreationParents")
183     Выходит из ближайшего цикла или switch — break;
184   Ветка default
186     Возвращает TEXT("missing")
```

<a id="sym-1487290"></a>

## UE::Net::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 32 · prototype

```
TNetResult<T> * UE::Net::Cast(FNetResult * InResult)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487303)

Комментарий исходника

```
Expose FNetResult friend functions for Argument Dependent Lookup
```

<a id="sym-1487291"></a>

## UE::Net::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 35 · prototype

```
const TNetResult<T> * UE::Net::Cast(const FNetResult * InResult)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487304)

<a id="sym-1487292"></a>

## UE::Net::Private::NetResultToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 55 · prototype

```
void UE::Net::Private::NetResultToString(FString & OutResultStr,const TCHAR * LexResult,const FString & ErrorContext,ENetResultString ConversionType)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486766)

<a id="sym-1487293"></a>

## UE::Net::FNetResult::FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 68 · function

```
UE::Net::FNetResult::FNetResult(uint64 InResult,const UEnum * InResultEnumObj)
```

AST · строки 68–73

```
69 Инициализирует — : Result(InResult) , ResultEnumObj(InResultEnumObj) , RawResultEnumObj(InResultEnumObj)
72 Пустое тело функции.
```

<a id="sym-1487294"></a>

## UE::Net::FNetResult::FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 75 · function

```
UE::Net::FNetResult::FNetResult(uint64 InResult,const UEnum * InResultEnumObj,const FString & InErrorContext)
```

AST · строки 75–81

```
76 Инициализирует — : Result(InResult) , ResultEnumObj(InResultEnumObj) , RawResultEnumObj(InResultEnumObj) , ErrorContext(InErrorContext)
80 Пустое тело функции.
```

<a id="sym-1487295"></a>

## UE::Net::FNetResult::FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 83 · function

```
UE::Net::FNetResult::FNetResult(uint64 InResult,const UEnum * InResultEnumObj,FString && InErrorContext)
```

AST · строки 83–89

```
84 Инициализирует — : Result(InResult) , ResultEnumObj(InResultEnumObj) , RawResultEnumObj(InResultEnumObj) , ErrorContext(MoveTemp(InErrorContext))
88 Пустое тело функции.
```

<a id="sym-1487296"></a>

## UE::Net::FNetResult::FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 92 · prototype

```
UE::Net::FNetResult::FNetResult(const FNetResult &)
```

Явное объявление · строки 92–92

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487297"></a>

## UE::Net::FNetResult::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 93 · prototype

```
FNetResult & UE::Net::FNetResult::operator =(const FNetResult &)
```

Явное объявление · строки 93–93

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1487298"></a>

## UE::Net::FNetResult::FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 94 · prototype

```
UE::Net::FNetResult::FNetResult(FNetResult &&)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487299"></a>

## UE::Net::FNetResult::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 95 · prototype

```
FNetResult & UE::Net::FNetResult::operator =(FNetResult &&)
```

Явное объявление · строки 95–95

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1487300"></a>

## UE::Net::FNetResult::~FNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 96 · prototype

```
UE::Net::FNetResult::~FNetResult()
```

Явное объявление · строки 96–96

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487301"></a>

## UE::Net::FNetResult::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 101 · function

```
bool UE::Net::FNetResult::operator ==(const FNetResult & A) const
```

AST · строки 101–105

```
103 Возвращает Result == A.Result && ErrorContext == A.ErrorContext && RawResultEnumObj == A.RawResultEnumObj && NextResult.IsValid() == A.NextResult.IsValid() && (!NextResult.IsValid() || *NextResult == *A.NextResult)
```

<a id="sym-1487302"></a>

## UE::Net::FNetResult::operator !=

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 107 · function

```
bool UE::Net::FNetResult::operator !=(const FNetResult & A) const
```

AST · строки 107–110

```
109 Возвращает !(FNetResult::operator == (A))
```

<a id="sym-1487303"></a>

## UE::Net::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 120 · function

```
TNetResult<T> * UE::Net::Cast(FNetResult * InResult)
```

Границы Ctags · строки 120–130

```
122 Объявляет — TNetResult<T>* ReturnVal = nullptr;
124 Если (InResult != nullptr && InResult->RawResultEnumObj == StaticEnum<T>())
126   Записывает в ReturnVal значение static_cast<TNetResult<T>*>(InResult)
129 Возвращает ReturnVal
```

<a id="sym-1487304"></a>

## UE::Net::Cast

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 139 · function

```
const TNetResult<T> * UE::Net::Cast(const FNetResult * InResult)
```

Границы Ctags · строки 139–149

```
141 Объявляет — const TNetResult<T>* ReturnVal = nullptr;
143 Если (InResult != nullptr && InResult->RawResultEnumObj == StaticEnum<T>())
145   Записывает в ReturnVal значение static_cast<const TNetResult<T>*>(InResult)
148 Возвращает ReturnVal
```

<a id="sym-1487305"></a>

## UE::Net::FNetResult::DynamicToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 158 · prototype

```
FString UE::Net::FNetResult::DynamicToString(ENetResultString ConversionType=ENetResultString::WithoutChain) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486765)

Комментарий исходника

```
Use UEnum reflection to convert result to human readable string (ExportText style). Use ToString instead, when casting is possible.

@param ConversionType	The type of string conversion to perform (e.g. whether or not to include the whole chain of results)
@return					Returns the result converted to a string
```

<a id="sym-1487306"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 160 · function

```
uint32 UE::Net::GetTypeHash(FNetResult const & Hash)
```

AST · строки 160–163

```
162 Возвращает HashCombine(::GetTypeHash((uint64)Hash.Result), ::GetTypeHash(Hash.RawResultEnumObj))
```

<a id="sym-1487307"></a>

## UE::Net::FNetResult::AddChainResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 171 · function

```
void UE::Net::FNetResult::AddChainResult(FNetResult && InResult)
```

AST · строки 171–182

```
173 Объявляет — FNetResult* ChainEnd = this;
176 Цикл с условием — while (ChainEnd->NextResult.IsValid())
178   Записывает в ChainEnd значение ChainEnd->NextResult.Get()
181 Записывает в ChainEnd->NextResult значение MakePimpl<FNetResult, EPimplPtrMode::DeepCopy>(MoveTemp(InResult))
```

<a id="sym-1487308"></a>

## UE::Net::FNetResult::AddChainResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 190 · function

```
void UE::Net::FNetResult::AddChainResult(TNetResult<T> && InResult)
```

AST · строки 190–201

```
192 Объявляет — FNetResult* ChainEnd = this;
195 Цикл с условием — while (ChainEnd->NextResult.IsValid())
197   Записывает в ChainEnd значение ChainEnd->NextResult.Get()
200 Записывает в ChainEnd->NextResult значение MakePimpl<FNetResult, EPimplPtrMode::DeepCopy>(MoveTemp(InResult))
```

<a id="sym-1487309"></a>

## UE::Net::FNetResult::HasChainResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 211 · function

```
bool UE::Net::FNetResult::HasChainResult(ResultEnum A) const
```

AST · строки 211–224

```
213 Цикл — for (FConstIterator It(*this); It; ++It)
215   Объявляет — const TNetResult<ResultEnum>* CurResult = Cast<ResultEnum>(&*It);
217   Если (CurResult != nullptr && static_cast<ResultEnum>(CurResult->Result) == A)
219     Возвращает true
223 Возвращает false
```

<a id="sym-1487310"></a>

## UE::Net::FNetResult::FConstIterator::FConstIterator

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 231 · function

```
UE::Net::FNetResult::FConstIterator::FConstIterator(const FNetResult & InResult)
```

AST · строки 231–234

```
232 Инициализирует — : CurResult(&InResult)
233 Пустое тело функции.
```

<a id="sym-1487311"></a>

## UE::Net::FNetResult::FConstIterator::operator bool

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 236 · function

```
UE::Net::FNetResult::FConstIterator::operator bool() const
```

Результат определяет оператор != для левого операнда CurResult и правого операнда nullptr.

Границы Ctags · строки 236–239

```
238 Возвращает CurResult != nullptr
```

<a id="sym-1487312"></a>

## UE::Net::FNetResult::FConstIterator::operator *

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 241 · function

```
const FNetResult & UE::Net::FNetResult::FConstIterator::operator *() const
```

Границы Ctags · строки 241–246

```
243 Вызывает check(CurResult != nullptr)
245 Возвращает *CurResult
```

<a id="sym-1487313"></a>

## UE::Net::FNetResult::FConstIterator::operator ->

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 248 · function

```
const FNetResult * UE::Net::FNetResult::FConstIterator::operator ->() const
```

AST · строки 248–251

```
250 Возвращает CurResult
```

<a id="sym-1487314"></a>

## UE::Net::FNetResult::FConstIterator::operator ++

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 253 · function

```
void UE::Net::FNetResult::FConstIterator::operator ++()
```

AST · строки 253–259

```
255 Если (CurResult != nullptr)
257   Записывает в CurResult значение CurResult->NextResult.Get()
```

<a id="sym-1487315"></a>

## UE::Net::AddToChainResultPtr

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 289 · function

```
void UE::Net::AddToChainResultPtr(TPimplPtr<FNetResult,EPimplPtrMode::DeepCopy> & ResultPtr,FNetResult && Result)
```

AST · строки 289–299

```
291 Если (ResultPtr.IsValid())
293   Вызывает ResultPtr->AddChainResult(MoveTemp(Result))
295 Иначе
297   Записывает в ResultPtr значение MakePimpl<FNetResult, EPimplPtrMode::DeepCopy>(MoveTemp(Result))
```

<a id="sym-1487316"></a>

## UE::Net::AddToAndConsumeChainResultPtr

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 308 · function

```
FNetResult UE::Net::AddToAndConsumeChainResultPtr(TPimplPtr<FNetResult,EPimplPtrMode::DeepCopy> & ResultPtr,FNetResult && Result)
```

AST · строки 308–319

```
310 Объявляет — const bool bValidResultPtr = ResultPtr.IsValid();
311 Объявляет — FNetResult ReturnVal(bValidResultPtr ? MoveTemp(*ResultPtr) : MoveTemp(Result));
313 Если (bValidResultPtr)
315   Вызывает ReturnVal.AddChainResult(MoveTemp(Result))
318 Возвращает ReturnVal
```

<a id="sym-1487317"></a>

## UE::Net::TNetResult::TNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 342 · function

```
UE::Net::TNetResult::TNetResult(ResultEnum InResult=ResultEnum::Unknown)
```

AST · строки 342–349

```
343 Инициализирует — : FNetResult(static_cast<UnderlyingResultType>(InResult), StaticEnum<ResultEnum>())
345 Если (InResult != ResultEnum::Unknown && InResult != ResultEnum::Success)
347   Записывает в ErrorContext значение DefaultErrorContext(InResult)
```

<a id="sym-1487318"></a>

## UE::Net::TNetResult::TNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 357 · function

```
UE::Net::TNetResult::TNetResult(ResultEnum InResult,const FString & InErrorContext)
```

AST · строки 357–364

```
358 Инициализирует — : FNetResult(static_cast<UnderlyingResultType>(InResult), StaticEnum<ResultEnum>())
360 Если (InResult != ResultEnum::Unknown && InResult != ResultEnum::Success)
362   Записывает в ErrorContext значение (InErrorContext.IsEmpty() ? DefaultErrorContext(InResult) : InErrorContext)
```

<a id="sym-1487319"></a>

## UE::Net::TNetResult::ToString

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 373 · function

```
FString UE::Net::TNetResult::ToString(ENetResultString ConversionType=ENetResultString::WithoutChain) const
```

AST · строки 373–400

```
375 Объявляет — using namespace UE::Net::Private;
377 Объявляет — FString ReturnVal;
378 Объявляет — const bool bIncludeChain = ConversionType == ENetResultString::WithChain;
380 Цикл — for (FConstIterator It(*this); It; ++It)
382   Объявляет — const TCHAR* ResultLex = ToCStr(LexToString(static_cast<ResultEnum>(It->Result)));
384   Если (ConversionType == ENetResultString::ResultEnumOnly)
386     Записывает в ReturnVal значение ResultLex
388   Иначе
390     Вызывает NetResultToString(ReturnVal, ResultLex, It->ErrorContext, ConversionType)
393   Если (!bIncludeChain)
395     Выходит из ближайшего цикла или switch — break;
399 Возвращает ReturnVal
```

<a id="sym-1487320"></a>

## UE::Net::TNetResult::WasSuccessful

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 405 · function

```
bool UE::Net::TNetResult::WasSuccessful() const
```

AST · строки 405–408

```
407 Возвращает static_cast<ResultEnum>(Result) == ResultEnum::Success
```

<a id="sym-1487321"></a>

## UE::Net::TNetResult::GetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 410 · function

```
ResultEnum UE::Net::TNetResult::GetResult() const
```

AST · строки 410–413

```
412 Возвращает static_cast<ResultEnum>(Result)
```

<a id="sym-1487322"></a>

## UE::Net::TNetResult::GetErrorContext

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 415 · function

```
const FString & UE::Net::TNetResult::GetErrorContext() const
```

Границы Ctags · строки 415–418

```
417 Возвращает ErrorContext
```

<a id="sym-1487323"></a>

## UE::Net::TNetResult::HasChainResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 428 · function

```
bool UE::Net::TNetResult::HasChainResult(const TNetResult & A) const
```

AST · строки 428–439

```
430 Цикл — for (FConstIterator It(*this); It; ++It)
432   Если (*It == A)
434     Возвращает true
438 Возвращает false
```

<a id="sym-1487324"></a>

## UE::Net::TNetResult::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 444 · function

```
bool UE::Net::TNetResult::operator ==(ResultEnum A) const
```

AST · строки 444–447

```
446 Возвращает static_cast<ResultEnum>(Result) == A
```

<a id="sym-1487325"></a>

## UE::Net::TNetResult::operator !=

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 449 · function

```
bool UE::Net::TNetResult::operator !=(ResultEnum A) const
```

AST · строки 449–452

```
451 Возвращает !(TNetResult::operator == (A))
```

<a id="sym-1487326"></a>

## UE::Net::TNetResult::DefaultErrorContext

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResult.h, строка 456 · function

```
const TCHAR * UE::Net::TNetResult::DefaultErrorContext(ResultEnum InResult)
```

AST · строки 456–459

```
458 Возвращает (InResult == ResultEnum::Success ? TEXT("") : ToCStr(LexToString(InResult)))
```

<a id="sym-1487327"></a>

## UE::Net::FNetResultManager::FNetResultManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 59 · prototype

```
UE::Net::FNetResultManager::FNetResultManager()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487328"></a>

## UE::Net::FNetResultManager::FNetResultManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 61 · prototype

```
UE::Net::FNetResultManager::FNetResultManager(FNetResultManager &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487329"></a>

## UE::Net::FNetResultManager::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 62 · prototype

```
FNetResultManager & UE::Net::FNetResultManager::operator =(const FNetResultManager &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487330"></a>

## UE::Net::FNetResultManager::FNetResultManager

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 63 · prototype

```
UE::Net::FNetResultManager::FNetResultManager(FNetResultManager &&)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487331"></a>

## UE::Net::FNetResultManager::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 64 · prototype

```
FNetResultManager & UE::Net::FNetResultManager::operator =(FNetResultManager &&)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487332"></a>

## UE::Net::FNetResultManager::AddResultHandler

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 72 · prototype

```
void UE::Net::FNetResultManager::AddResultHandler(TUniquePtr<FNetResultHandler> && InResultHandler,EAddResultHandlerPos Position=EAddResultHandlerPos::Last)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486767)

Комментарий исходника

```
Adds a new result handler to the result manager (owned by the result manager)

@param InResultHandler	The new result handler to be added
@param Position			The position/precedence in the result handler list, to place the new handler
```

<a id="sym-1487333"></a>

## UE::Net::FNetResultManager::AddResultHandlerPtr

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 80 · prototype

```
void UE::Net::FNetResultManager::AddResultHandlerPtr(FNetResultHandler * InResultHandler,EAddResultHandlerPos Position=EAddResultHandlerPos::Last)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486768)

Комментарий исходника

```
Adds a new result handler pointer to the result manager (not owned by the result manager)

@param InResultHandler	The new result handler to be added
@param Position			The position/precedence in the result handler list, to place the new handler
```

<a id="sym-1487334"></a>

## UE::Net::FNetResultManager::HandleNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 90 · prototype

```
EHandleNetResult UE::Net::FNetResultManager::HandleNetResult(FNetResult && InResult)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486769)

Комментарий исходника

```
Takes a net result and passes it around to the result handlers and callbacks until it is handled, or returns 'EHandleNetResult::NotHandled'.

NOTE: InResult is moved when result is Closed/Handled, and not moved when result is NotHandled.

@param InResult		Specifies the result
@return				Whether or not the result has handled or resulted in a close, or went unhandled
```

<a id="sym-1487335"></a>

## UE::Net::FNetResultManager::SetUnhandledResultCallback

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 97 · prototype

```
void UE::Net::FNetResultManager::SetUnhandledResultCallback(FUnhandledResultFunc InCallback)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486770)

Комментарий исходника

```
Sets a callback for handling net results which no result handlers have dealt with

@param InCallback	The callback to use for unhandled results
```

<a id="sym-1487336"></a>

## UE::Net::FNetResultHandler::FNetResultHandler

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 122 · prototype

```
UE::Net::FNetResultHandler::FNetResultHandler()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487337"></a>

## UE::Net::FNetResultHandler::~FNetResultHandler

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 123 · prototype

```
UE::Net::FNetResultHandler::~FNetResultHandler()
```

Явное объявление · строки 123–123

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487338"></a>

## UE::Net::FNetResultHandler::FNetResultHandler

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 125 · prototype

```
UE::Net::FNetResultHandler::FNetResultHandler(const FNetResultHandler &)
```

Явное объявление · строки 125–125

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487339"></a>

## UE::Net::FNetResultHandler::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 126 · prototype

```
FNetResultHandler & UE::Net::FNetResultHandler::operator =(const FNetResultHandler &)
```

Явное объявление · строки 126–126

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487340"></a>

## UE::Net::FNetResultHandler::FNetResultHandler

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 127 · prototype

```
UE::Net::FNetResultHandler::FNetResultHandler(FNetResultHandler &&)
```

Явное объявление · строки 127–127

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487341"></a>

## UE::Net::FNetResultHandler::operator =

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 128 · prototype

```
FNetResultHandler & UE::Net::FNetResultHandler::operator =(FNetResultHandler &&)
```

Явное объявление · строки 128–128

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487342"></a>

## UE::Net::FNetResultHandler::Init

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 134 · function

```
void UE::Net::FNetResultHandler::Init()
```

AST · строки 134–136

```
135 Пустое тело функции.
```

<a id="sym-1487343"></a>

## UE::Net::FNetResultHandler::HandleNetResult

Source/Runtime/Net/Core/Public/Net/Core/Connection/NetResultManager.h, строка 146 · function

```
EHandleNetResult UE::Net::FNetResultHandler::HandleNetResult(FNetResult && InCloseResult)
```

AST · строки 146–149

```
148 Возвращает EHandleNetResult::NotHandled
```

<a id="sym-1487344"></a>

## FRPCDoSCounters::ResetRPCCounters

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 81 · function

```
void FRPCDoSCounters::ResetRPCCounters()
```

AST · строки 81–89

```
83 Записывает в RPCCounter значение 0
84 Записывает в AccumRPCTime значение 0.0
86 Ветка препроцессора — #if RPC_QUOTA_DEBUG
87   Записывает в DebugAccumRPCTime значение 0.0
```

<a id="sym-1487345"></a>

## FRPCDoSCounters::AccumulateCounter

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 96 · function

```
void FRPCDoSCounters::AccumulateCounter(const FRPCDoSCounters & InCounter)
```

AST · строки 96–104

```
98 Обновляет RPCCounter операцией += с InCounter.RPCCounter
99 Обновляет AccumRPCTime операцией += с InCounter.AccumRPCTime
101 Ветка препроцессора — #if RPC_QUOTA_DEBUG
102   Обновляет DebugAccumRPCTime операцией += с InCounter.DebugAccumRPCTime
```

<a id="sym-1487346"></a>

## FRPCTrackingInfo::GetCurrentHistoryIdx

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 145 · function

```
uint8 FRPCTrackingInfo::GetCurrentHistoryIdx() const
```

AST · строки 145–150

```
147 Операция — static_assert(UE_ARRAY_COUNT(PerPeriodHistory) == 16, "PerPeriodHistory must be 16 in size, for GetCurrentHistoryIdx to work.");
149 Возвращает LastTrackedSecondIncrement & 0xF
```

<a id="sym-1487347"></a>

## FRPCDoSState::GENERATED_USTRUCT_BODY

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 172 · prototype

```
FRPCDoSState::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1487348"></a>

## FRPCDoSState::~FRPCDoSState

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 265 · prototype

```
FRPCDoSState::~FRPCDoSState()
```

Явное объявление · строки 265–265

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487349"></a>

## FRPCDoSState::ApplyImpliedValues

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 270 · prototype

```
void FRPCDoSState::ApplyImpliedValues()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486772)

Комментарий исходника

```
Some configuration values are implicitly enabled by other configuration values - this function applies them
```

<a id="sym-1487350"></a>

## FRPCDoSState::HasHitQuota_Count

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 279 · prototype

```
bool FRPCDoSState::HasHitQuota_Count(const FRPCDoSCounters (& PerPeriodHistory)[16],FRPCDoSCounters & InFrameCounter) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486773)

Комментарий исходника

```
Whether or not the specified per-period counters have hit count escalation quota's specified by this state.

@param PerPeriodHistory		The per-period historical counters being compared against
@param InFrameCounter		The current frames counter for factoring-in to comparisons
@return						Whether or not the count escalation quota has been hit
```

<a id="sym-1487351"></a>

## FRPCDoSState::HasHitQuota_Time

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 288 · prototype

```
bool FRPCDoSState::HasHitQuota_Time(const FRPCDoSCounters (& PerPeriodHistory)[16],FRPCDoSCounters & InFrameCounter) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486774)

Комментарий исходника

```
Whether or not the specified per-period counters have hit time escalation quota's specified by this state.

@param PerPeriodHistory		The per-period historical counters being compared against
@param InFrameCounter		The current frames counter for factoring-in to comparisons
@return						Whether or not the time escalation quota has been hit
```

<a id="sym-1487352"></a>

## FRPCDoSStateConfig::GENERATED_USTRUCT_BODY

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 297 · prototype

```
FRPCDoSStateConfig::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1487353"></a>

## FRPCDoSStateConfig::ApplyImpliedValues

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 324 · prototype

```
void FRPCDoSStateConfig::ApplyImpliedValues()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486775)

<a id="sym-1487354"></a>

## FRPCDoSStateConfig::LoadStructConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 334 · prototype

```
bool FRPCDoSStateConfig::LoadStructConfig(const TCHAR * SectionName,const TCHAR * InFilename=nullptr)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486776)

Комментарий исходника

```
Uses reflection to load all struct config variables from the specified ini section.
NOTE: Reflection does not work with multiple inheritance.

@param SectionName	The ini section name containing the struct configuration
@param InFilename	The ini filename to read from
@return				Whether or not the struct config variables were read successfully
```

<a id="sym-1487355"></a>

## FRPCDoSStateConfig::ValidateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 339 · prototype

```
void FRPCDoSStateConfig::ValidateConfig()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486777)

Комментарий исходника

```
Validates loaded struct config variables
```

<a id="sym-1487356"></a>

## FRPCDoSStateConfig::GetHighestTimePeriod

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 346 · prototype

```
int8 FRPCDoSStateConfig::GetHighestTimePeriod() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486779)

Комментарий исходника

```
Gets the highest counter time period specified by RPC DoS state settings (used for limiting 'CounterPerPeriodHistory' size)

@return		The highest counter time period in the state config settings
```

<a id="sym-1487357"></a>

## FRPCDoSStateConfig::GetAllTimePeriods

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 353 · prototype

```
const TArray<int8> & FRPCDoSStateConfig::GetAllTimePeriods() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486780)

Комментарий исходника

```
Gets all counter time periods specified by the RPC DoS state settings

@return		All of the time periods in the state config settings
```

<a id="sym-1487358"></a>

## FRPCDoSStateConfig::ApplyState

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 361 · prototype

```
void FRPCDoSStateConfig::ApplyState(FRPCDoSState & Target)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486781)

Комментарий исходника

```
Applies the loaded config state, to an object implementing RPC DoS State's.
NOTE: Does not use reflection, as this does not work with multiple inheritance.

@param Target	The object implementing FRPCDoSState, to apply the config settings to.
```

<a id="sym-1487359"></a>

## FRPCDoSDetection::Init

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 456 · prototype

```
void FRPCDoSDetection::Init(FName NetDriverName,TSharedPtr<FNetAnalyticsAggregator> & AnalyticsAggregator,TSharedPtr<FRPCDoSAnalyticsSender> AnalyticsSender,FGetRPCDoSAddress && InAddressFunc,FGetRPCDoSPlayerUID && InPlayerUIDFunc,FRPCDoSKickPlayer && InKickPlayerFunc)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486782)

Комментарий исходника

```
Initialize RPC DoS Detection, inputting callbacks for retrieving external information necessary for analytics.

@param NetDriverName			The name of the NetDriver which RPC DoS Detection belongs to (e.g. GameNetDriver)
@param AnalyticsAggregator	Reference to the NetDriver analytics aggregator
@param AnalyticsSender		Reference to the Engine implementation of RPC DoS Analytics sending
@param InAddressFunc			Callback for getting the current NetConnection address.
@param InPlayerUIDFunc		Callback for getting the current NetConnection player UID.
@param InKickPlayerFunc		Callback for kicking the player after a bad enough RPC DoS.
```

<a id="sym-1487360"></a>

## FRPCDoSDetection::InitConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 464 · prototype

```
void FRPCDoSDetection::InitConfig(FName NetDriverName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486783)

Комментарий исходника

```
Initializes configuration settings for RPC DoS Detection - with support for hot reloading

@param NetDriverName		The name of the NetDriver which RPC DoS Detection belongs to (e.g. GameNetDriver)
```

<a id="sym-1487361"></a>

## FRPCDoSDetection::PreTickDispatch

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 472 · prototype

```
void FRPCDoSDetection::PreTickDispatch(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486786)

Комментарий исходника

```
Called prior to the packet-loop TickDispatch

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487362"></a>

## FRPCDoSDetection::PreReceivedPacket

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 479 · function

```
void FRPCDoSDetection::PreReceivedPacket(double TimeSeconds)
```

AST · строки 479–502

```
481 Объявляет — using namespace UE::Net;
483 Ветка препроцессора — #if RPC_DOS_DEV_STATS
484   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
487 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
488   Вызывает ensure(GRPCDoSScopeDebugging == 0 || TickScopePrivate.IsActive())
489   Вызывает ensure(GRPCDoSScopeDebugging == 0 || !SequentialRPCScopePrivate.IsActive())
492 Вызывает PacketScopePrivate.SetActive(true)
494 Объявляет — FPacketScope& PacketScope = GetPacketScope();
496 Записывает в PacketScope.ReceivedPacketStartTime значение TimeSeconds
499 Ветка препроцессора — #if 1 // !RPC_DOS_SCOPE_DEBUG
500   Вызывает SequentialRPCScopePrivate.Reset()
```

<a id="sym-1487363"></a>

## FRPCDoSDetection::NotifyReceivedRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 512 · function

```
ERPCNotifyResult FRPCDoSDetection::NotifyReceivedRPC(UObject * Object,const UFunction * Function,FName FunctionName)
```

AST · строки 512–543

```
514 Объявляет — ERPCNotifyResult Result = ERPCNotifyResult::ExecuteRPC;
516 Ветка препроцессора — #if RPC_DOS_DEV_STATS
517   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
520 Если (bRPCDoSDetection && !bHitchSuspendDetection)
522   Если (!SequentialRPCScopePrivate.IsActive())
524     Вызывает PreSequentialRPC()
527   Если (bRPCTrackingEnabled)
529     Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
531     Записывает в Result значение SequentialRPCScope.CheckRPCTracking(*this, Function, FunctionName)
534   Ветка препроцессора — #if RPC_QUOTA_DEBUG
535     Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
537     Записывает в SequentialRPCScope.DebugReceivedRPCStartTime значение FPlatformTime::Seconds()
542 Возвращает Result
```

<a id="sym-1487364"></a>

## FRPCDoSDetection::LightweightReceivedRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 553 · function

```
void FRPCDoSDetection::LightweightReceivedRPC(const UFunction * Function,FName FunctionName)
```

AST · строки 553–580

```
555 Ветка препроцессора — #if RPC_DOS_DEV_STATS
556   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
559 Если (bRPCDoSDetection && !bHitchSuspendDetection)
561   Если (!SequentialRPCScopePrivate.IsActive())
563     Вызывает PreSequentialRPC()
566   Если (UNLIKELY(ForcedRPCTracking == FunctionName && FMath::FRand() <= ForcedRPCTrackingChance))
568     Вызывает EnableForcedRPCTracking(Function, FunctionName, FPlatformTime::Seconds())
570   Иначе
572     Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
573     Объявляет — FLightweightRPCTracking& LightweightRPCTracking = SequentialRPCScope.LightweightRPCTracking;
574     Объявляет — FLightweightRPCTracking::FLightweightRPCEntry& CurEntry = LightweightRPCTracking.RPC[LightweightRPCTracking.Count++];
576     Записывает в CurEntry.Function значение Function
577     Записывает в CurEntry.Name значение FunctionName
```

<a id="sym-1487365"></a>

## FRPCDoSDetection::PostReceivedRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 585 · function

```
void FRPCDoSDetection::PostReceivedRPC()
```

AST · строки 585–614

```
587 Ветка препроцессора — #if RPC_DOS_DEV_STATS
588   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
591 Ветка препроцессора — #if RPC_QUOTA_DEBUG
593   Объявляет — FPacketScope& PacketScope = GetPacketScope();
595   Записывает в PacketScope.DebugReceivedRPCEndTime значение FPlatformTime::Seconds()
596   Обновляет FrameCounter.DebugAccumRPCTime операцией += с (PacketScope.DebugReceivedRPCEndTime - PacketScope.DebugReceivedRPCStartTime)
600 Если (bRPCDoSDetection && !bHitchSuspendDetection)
602   Объявляет — FTickScope& TickScope = GetTickScope();
603   Объявляет — FPacketScope& PacketScope = GetPacketScope();
604   Объявляет — FSequentialRPCScope& SequentialRPCScope = GetSequentialRPCScope();
606   Операция — TickScope.FrameCounter.RPCCounter++
608   Операция — RPCIntervalCounter++
609   Операция — SequentialRPCScope.ReceivedPacketRPCCount++
610   Записывает в PacketScope.bPacketContainsRPC значение true
612   Вызывает TickScope.CondCheckCountQuota(*this)
```

<a id="sym-1487366"></a>

## FRPCDoSDetection::PostSequentialRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 624 · prototype

```
void FRPCDoSDetection::PostSequentialRPC(EPostSequentialRPCType SequenceType,double TimeSeconds,FRPCDoSCounters * RPCCounter,FRPCTrackingInfo * RPCTrackingInfo)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486787)

Комментарий исходника

```
Called after the same RPC was received once or multiple times sequentially, for optimal timing

@param SequenceType		The type of sequential RPC call (a sequence stopping mid-packet, or at the end of the packet)
@param TimeSeconds		The current time, in seconds (may be approximate)
@param RPCCounter		Cached pointer to the currently active counter, for this RPC
@param RPCTrackingInfo	Cached pointer to the tracking info, for this RPC
```

<a id="sym-1487367"></a>

## FRPCDoSDetection::PostReceivedPacket

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 632 · function

```
void FRPCDoSDetection::PostReceivedPacket(double TimeSeconds)
```

AST · строки 632–653

```
634 Объявляет — using namespace UE::Net;
636 Ветка препроцессора — #if RPC_DOS_DEV_STATS
637   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(RPCDoS_Checks)
640 Если (GetPacketScope().bPacketContainsRPC)
642   Вызывает PostReceivedRPCPacket(TimeSeconds)
645 Записывает в ReceivedPacketEndTime значение TimeSeconds
647 Вызывает PacketScopePrivate.SetActive(false)
649 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
650   Вызывает ensure(GRPCDoSScopeDebugging == 0 || !SequentialRPCScopePrivate.IsActive())
651   Вызывает ensure(GRPCDoSScopeDebugging == 0 || TickScopePrivate.IsActive())
```

<a id="sym-1487368"></a>

## FRPCDoSDetection::PostReceivedRPCPacket

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 661 · prototype

```
void FRPCDoSDetection::PostReceivedRPCPacket(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486788)

Комментарий исходника

```
Called after the current NetConnection receives a packet, when RPC DoS Detection is active and the packet contains an RPC.
NOTE: Timing is approximate - may include multiple-RPC and non-RPC packet processing time - but low cost

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487369"></a>

## FRPCDoSDetection::PostTickDispatch

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 666 · prototype

```
void FRPCDoSDetection::PostTickDispatch()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486792)

Комментарий исходника

```
Called after the packet-loop TickDispatch
```

<a id="sym-1487370"></a>

## FRPCDoSDetection::NotifyClose

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 671 · prototype

```
void FRPCDoSDetection::NotifyClose()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486793)

Комментарий исходника

```
Triggered upon NetConnection Close (for committing analytics)
```

<a id="sym-1487371"></a>

## FRPCDoSDetection::TrackBlockedRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 680 · prototype

```
void FRPCDoSDetection::TrackBlockedRPC(FName RPCName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486789)

Комментарий исходника

```
Tracks a blocked RPC for aggregated logging. Below the log threshold, logs individually.
Above the threshold, accumulates counts for per-tick aggregated logging.

@param RPCName	The name of the RPC that was blocked
```

<a id="sym-1487372"></a>

## FRPCDoSDetection::ShouldMonitorReceivedRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 688 · function

```
bool FRPCDoSDetection::ShouldMonitorReceivedRPC() const
```

AST · строки 688–695

```
690 Ветка препроцессора — #if RPC_QUOTA_DEBUG
691   Возвращает true
694 Возвращает bRPCTrackingEnabled
```

<a id="sym-1487373"></a>

## FRPCDoSDetection::IsRPCDoSDetectionEnabled

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 700 · function

```
bool FRPCDoSDetection::IsRPCDoSDetectionEnabled() const
```

AST · строки 700–703

```
702 Возвращает bRPCDoSDetection
```

<a id="sym-1487374"></a>

## FRPCDoSDetection::SetAddressFunc

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 710 · prototype

```
void FRPCDoSDetection::SetAddressFunc(FGetRPCDoSAddress && InAddressFunc)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486805)

Комментарий исходника

```
Overrides the current AddressFunc

@param InAddressFunc		The new AddressFunc
```

<a id="sym-1487375"></a>

## FRPCDoSDetection::SetPlayerUIDFunc

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 717 · prototype

```
void FRPCDoSDetection::SetPlayerUIDFunc(FGetRPCDoSPlayerUID && InPlayerUIDFunc)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486806)

Комментарий исходника

```
Overrides the current PlayerUIDFunc

@param InPlayerUIDFunc	The new PlayerUIDFunc
```

<a id="sym-1487376"></a>

## FRPCDoSDetection::SetKickPlayerFunc

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 724 · prototype

```
void FRPCDoSDetection::SetKickPlayerFunc(FRPCDoSKickPlayer && InKickPlayerFunc)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486807)

Комментарий исходника

```
Overrides the current KickPlayerFunc

@param InKickPlayerFunc	The new KickPlayerFunc
```

<a id="sym-1487377"></a>

## FRPCDoSDetection::PreSequentialRPC

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 731 · function

```
void FRPCDoSDetection::PreSequentialRPC()
```

AST · строки 731–741

```
733 Объявляет — using namespace UE::Net;
735 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
736   Вызывает ensure(GRPCDoSScopeDebugging == 0 || TickScopePrivate.IsActive())
737   Вызывает ensure(GRPCDoSScopeDebugging == 0 || PacketScopePrivate.IsActive())
740 Вызывает SequentialRPCScopePrivate.SetActive(true)
```

<a id="sym-1487378"></a>

## FRPCDoSDetection::UpdateSeverity_Private

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 749 · prototype

```
void FRPCDoSDetection::UpdateSeverity_Private(ERPCDoSSeverityUpdate Update,ERPCDoSEscalateReason Reason)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486784)

Комментарий исходника

```
Updates the current RPC DoS detection severity state

@param Update	Whether or not we are escalating or de-escalating the severity state
@param Reason	The reason for the escalation change
```

<a id="sym-1487379"></a>

## FRPCDoSDetection::InitState

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 756 · prototype

```
void FRPCDoSDetection::InitState(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486794)

Комментарий исходника

```
Initializes a newly active escalation state

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487380"></a>

## FRPCDoSDetection::CondCheckCountQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 761 · function

```
void FRPCDoSDetection::CondCheckCountQuota()
```

AST · строки 761–773

```
764 Если ((RPCIntervalCounter & 0x3F) == 0)
766   Объявляет — FTickScope& TickScope = GetTickScope();
768   Если (HasHitQuota_Count(CounterPerPeriodHistory, TickScope.FrameCounter))
770     Вызывает TickScope.UpdateSeverity(*this, ERPCDoSSeverityUpdate::Escalate, ERPCDoSEscalateReason::CountLimit)
```

<a id="sym-1487381"></a>

## FRPCDoSDetection::CondCheckTimeQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 780 · function

```
void FRPCDoSDetection::CondCheckTimeQuota(double TimeSeconds)
```

AST · строки 780–793

```
782 Если (TimeSeconds > NextTimeQuotaCheck)
784   Объявляет — FTickScope& TickScope = GetTickScope();
786   Записывает в NextTimeQuotaCheck значение TimeSeconds + TimeQuotaCheckInterval
788   Если (HasHitQuota_Time(CounterPerPeriodHistory, TickScope.FrameCounter))
790     Вызывает TickScope.UpdateSeverity(*this, ERPCDoSSeverityUpdate::Escalate, ERPCDoSEscalateReason::TimeLimit)
```

<a id="sym-1487382"></a>

## FRPCDoSDetection::CheckRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 803 · prototype

```
ERPCNotifyResult FRPCDoSDetection::CheckRPCTracking(const UFunction * Function,FName FunctionName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486795)

Комментарий исходника

```
When RPC monitoring and tracking are enabled, tracks every RPC received.
WARNING: Potentially expensive! RPC DoS Detection should be configured, so that tracking is rarely enabled.

@param Function			The UFunction representing the RPC
@param FunctionName		The cached name of the function
@return					Whether or not to block the RPC
```

<a id="sym-1487383"></a>

## FRPCDoSDetection::RecalculatePeriodHistory

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 812 · prototype

```
void FRPCDoSDetection::RecalculatePeriodHistory(const TArray<int8> & InTimePeriods,FRPCDoSCounters (& OutPerPeriodHistory)[16],int32 StartPerSecHistoryIdx=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486797)

Комментарий исходника

```
Recalculates cached RPC counter history information, after an interval or state change which affects time period tracking.

@param InTimePeriods				The time period values which need caching (e.g. a period of 2 seconds, and a period of 8 seconds).
@param OutPerPeriodHistory		Outputs the recalculated RPC counter cache, for the specified time periods (e.g. elements 1 and 7 only).
@param StartPerSecHistoryIdx		The index in CounterPerSecHistory to start calculating from
```

<a id="sym-1487384"></a>

## FRPCDoSDetection::EnableRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 821 · prototype

```
void FRPCDoSDetection::EnableRPCTracking(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486798)

Комментарий исходника

```
Enables tracking of individual RPC's.

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487385"></a>

## FRPCDoSDetection::EnableForcedRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 830 · prototype

```
void FRPCDoSDetection::EnableForcedRPCTracking(const UFunction * Function,FName FunctionName,double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486799)

Комментарий исходника

```
Enables forced tracking of individual RPC's

@param Function		The function which triggered forced RPC tracking
@param FunctionName	The name of the function which triggered forced RPC tracking
@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487386"></a>

## FRPCDoSDetection::DisableRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 837 · prototype

```
void FRPCDoSDetection::DisableRPCTracking(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486800)

Комментарий исходника

```
Disables tracking of individual RPC's.

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487387"></a>

## FRPCDoSDetection::FindOrAddRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 846 · function

```
FRPCTrackingInfo & FRPCDoSDetection::FindOrAddRPCTracking(const UFunction * InFunc,bool & bOutNewTracking)
```

Границы Ctags · строки 846–860

```
848 Объявляет — TSharedPtr<FRPCTrackingInfo>& SharedResult = RPCTracking.FindOrAdd(InFunc);
850 Если (!SharedResult.IsValid())
852   Записывает в SharedResult значение MakeShared<FRPCTrackingInfo>()
854   Вызывает ActiveRPCTracking.Add({InFunc, SharedResult.Get()})
856   Записывает в bOutNewTracking значение true
859 Возвращает *SharedResult.Get()
```

<a id="sym-1487388"></a>

## FRPCDoSDetection::ClearStaleRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 867 · prototype

```
void FRPCDoSDetection::ClearStaleRPCTracking(double TimeSeconds)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486801)

Комментарий исходника

```
Used to periodically clear stale RPC tracking.

@param TimeSeconds	Cached/approximate timestamp, to save grabbing a new timestamp
```

<a id="sym-1487389"></a>

## FRPCDoSDetection::CachePlayerAddress

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 873 · prototype

```
void FRPCDoSDetection::CachePlayerAddress()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486803)

Комментарий исходника

```
Caches the player address, based on AddressFunc
```

<a id="sym-1487390"></a>

## FRPCDoSDetection::CachePlayerUID

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 878 · prototype

```
void FRPCDoSDetection::CachePlayerUID()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486804)

Комментарий исходника

```
Caches the player UID, based on PlayerUIDFunc
```

<a id="sym-1487391"></a>

## FRPCDoSDetection::GetPlayerAddress

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 885 · function

```
const FString & FRPCDoSDetection::GetPlayerAddress()
```

Границы Ctags · строки 885–888

```
887 Возвращает CachedAddress
```

<a id="sym-1487392"></a>

## FRPCDoSDetection::GetPlayerUID

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 895 · function

```
const FString & FRPCDoSDetection::GetPlayerUID()
```

Границы Ctags · строки 895–898

```
897 Возвращает CachedPlayerUID
```

<a id="sym-1487393"></a>

## FRPCDoSDetection::TScopeBase::SetActive

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 908 · function

```
void FRPCDoSDetection::TScopeBase::SetActive(bool bInVal)
```

AST · строки 908–919

```
910 Объявляет — using namespace UE::Net;
912 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
913   Вызывает ensure(GRPCDoSScopeDebugging == 0 || bScopeActive != bInVal)
916 Записывает в bScopeActive значение bInVal
918 Вызывает Reset()
```

<a id="sym-1487394"></a>

## FRPCDoSDetection::TScopeBase::IsActive

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 922 · function

```
bool FRPCDoSDetection::TScopeBase::IsActive() const
```

AST · строки 922–925

```
924 Возвращает bScopeActive
```

<a id="sym-1487395"></a>

## FRPCDoSDetection::TScopeBase::Reset

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 928 · function

```
void FRPCDoSDetection::TScopeBase::Reset()
```

AST · строки 928–931

```
930 Вызывает static_cast<T*>(this)->Reset()
```

<a id="sym-1487396"></a>

## FRPCDoSDetection::FTickScope::UpdateSeverity

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 943 · function

```
void FRPCDoSDetection::FTickScope::UpdateSeverity(FRPCDoSDetection & This,ERPCDoSSeverityUpdate Update,ERPCDoSEscalateReason Reason)
```

Передаёт управление This.UpdateSeverity_Private с аргументами Update, Reason. Сам вызов записан как отдельная инструкция.

AST · строки 943–946

```
945 Вызывает This.UpdateSeverity_Private(Update, Reason)
```

<a id="sym-1487397"></a>

## FRPCDoSDetection::FTickScope::CondCheckCountQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 949 · function

```
void FRPCDoSDetection::FTickScope::CondCheckCountQuota(FRPCDoSDetection & This)
```

Передаёт управление This.CondCheckCountQuota без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 949–952

```
951 Вызывает This.CondCheckCountQuota()
```

<a id="sym-1487398"></a>

## FRPCDoSDetection::FTickScope::CondCheckTimeQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 955 · function

```
void FRPCDoSDetection::FTickScope::CondCheckTimeQuota(FRPCDoSDetection & This,double TimeSeconds)
```

Передаёт управление This.CondCheckTimeQuota с аргументами TimeSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 955–958

```
957 Вызывает This.CondCheckTimeQuota(TimeSeconds)
```

<a id="sym-1487399"></a>

## FRPCDoSDetection::FTickScope::Reset

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 960 · function

```
void FRPCDoSDetection::FTickScope::Reset()
```

Передаёт управление FrameCounter.ResetRPCCounters без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 960–963

```
962 Вызывает FrameCounter.ResetRPCCounters()
```

<a id="sym-1487400"></a>

## FRPCDoSDetection::GetTickScope

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 975 · function

```
FTickScope & FRPCDoSDetection::GetTickScope()
```

Границы Ctags · строки 975–984

```
977 Объявляет — using namespace UE::Net;
979 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
980   Вызывает ensure(GRPCDoSScopeDebugging == 0 || TickScopePrivate.IsActive())
983 Возвращает TickScopePrivate
```

<a id="sym-1487401"></a>

## FRPCDoSDetection::FPacketScope::Reset

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 999 · function

```
void FRPCDoSDetection::FPacketScope::Reset()
```

AST · строки 999–1003

```
1001 Записывает в bPacketContainsRPC значение false
1002 Записывает в ReceivedPacketStartTime значение 0.0
```

<a id="sym-1487402"></a>

## FRPCDoSDetection::GetPacketScope

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1011 · function

```
FPacketScope & FRPCDoSDetection::GetPacketScope()
```

Границы Ctags · строки 1011–1020

```
1013 Объявляет — using namespace UE::Net;
1015 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
1016   Вызывает ensure(GRPCDoSScopeDebugging == 0 || PacketScopePrivate.IsActive())
1019 Возвращает PacketScopePrivate
```

<a id="sym-1487403"></a>

## FRPCDoSDetection::FSequentialRPCScope::CondCheckCountQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1027 · function

```
void FRPCDoSDetection::FSequentialRPCScope::CondCheckCountQuota(FRPCDoSDetection & This)
```

Передаёт управление This.CondCheckCountQuota без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1029 Вызывает This.CondCheckCountQuota()
```

<a id="sym-1487404"></a>

## FRPCDoSDetection::FSequentialRPCScope::CondCheckTimeQuota

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1033 · function

```
void FRPCDoSDetection::FSequentialRPCScope::CondCheckTimeQuota(FRPCDoSDetection & This,double TimeSeconds)
```

Передаёт управление This.CondCheckTimeQuota с аргументами TimeSeconds. Сам вызов записан как отдельная инструкция.

AST · строки 1033–1036

```
1035 Вызывает This.CondCheckTimeQuota(TimeSeconds)
```

<a id="sym-1487405"></a>

## FRPCDoSDetection::FSequentialRPCScope::CheckRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1039 · function

```
ERPCNotifyResult FRPCDoSDetection::FSequentialRPCScope::CheckRPCTracking(FRPCDoSDetection & This,const UFunction * Function,FName FunctionName)
```

Возвращает результат This.CheckRPCTracking с аргументами Function, FunctionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1039–1042

```
1041 Возвращает This.CheckRPCTracking(Function, FunctionName)
```

<a id="sym-1487406"></a>

## FRPCDoSDetection::FSequentialRPCScope::FindOrAddRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1045 · function

```
FRPCTrackingInfo & FRPCDoSDetection::FSequentialRPCScope::FindOrAddRPCTracking(FRPCDoSDetection & This,const UFunction * InFunc,bool & bOutNewTracking)
```

Возвращает результат This.FindOrAddRPCTracking с аргументами InFunc, bOutNewTracking. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1045–1048

```
1047 Возвращает This.FindOrAddRPCTracking(InFunc, bOutNewTracking)
```

<a id="sym-1487407"></a>

## FRPCDoSDetection::FSequentialRPCScope::Reset

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1050 · function

```
void FRPCDoSDetection::FSequentialRPCScope::Reset()
```

AST · строки 1050–1065

```
1052 Записывает в bReceivedPacketRPCUnique значение true
1053 Записывает в ReceivedPacketRPCCount значение 0
1054 Записывает в LightweightRPCTracking.Count значение 0
1055 Записывает в PostReceivedRPCName значение NAME_None
1056 Записывает в PostReceivedRPCTracking значение nullptr
1057 Записывает в PostReceivedRPCCounter значение nullptr
1058 Записывает в PostReceivedRPCBlockCount значение 0
1059 Записывает в LastReceivedRPCTimeCache значение 0.0
1061 Ветка препроцессора — #if RPC_QUOTA_DEBUG
1062   Записывает в DebugReceivedRPCStartTime значение 0.0
1063   Записывает в DebugReceivedRPCEndTime значение 0.0
```

<a id="sym-1487408"></a>

## FRPCDoSDetection::GetSequentialRPCScope

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1106 · function

```
FSequentialRPCScope & FRPCDoSDetection::GetSequentialRPCScope()
```

Границы Ctags · строки 1106–1115

```
1108 Объявляет — using namespace UE::Net;
1110 Ветка препроцессора — #if RPC_DOS_SCOPE_DEBUG
1111   Вызывает ensure(GRPCDoSScopeDebugging == 0 || SequentialRPCScopePrivate.IsActive())
1114 Возвращает SequentialRPCScopePrivate
```

<a id="sym-1487409"></a>

## FRPCDoSDetection::FlushBlockedRPCLogs

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1256 · prototype

```
void FRPCDoSDetection::FlushBlockedRPCLogs()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486790)

Комментарий исходника

```
Flushes aggregated blocked RPC log data. Called once per tick from PostTickDispatch.
If the per-tick log threshold was reached, prints one aggregated log line and resets counts (not map keys).
```

<a id="sym-1487410"></a>

## FRPCDoSDetection::ResetBlockedRPCTracking

Source/Runtime/Net/Core/Public/Net/Core/Connection/RPCDoSDetection.h, строка 1261 · prototype

```
void FRPCDoSDetection::ResetBlockedRPCTracking()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486791)

Комментарий исходника

```
Fully resets blocked RPC tracking state, including wiping the map. Called on cooldown/de-escalation.
```

<a id="sym-1487411"></a>

## FStateStruct::~FStateStruct

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 142 · prototype

```
FStateStruct::~FStateStruct()
```

Явное объявление · строки 142–142

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487412"></a>

## FStateStruct::GetStateName

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 149 · prototype

```
FString FStateStruct::GetStateName() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486815)

Комментарий исходника

```
Returns the name of this state

@return	The name of this state
```

<a id="sym-1487413"></a>

## FStateStruct::InitConfigDefaults

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 158 · function

```
EInitStateDefaultsResult FStateStruct::InitConfigDefaults()
```

Возвращает результат InitConfigDefaultsInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает InitConfigDefaultsInternal()
```

<a id="sym-1487414"></a>

## FStateStruct::ApplyImpliedValues

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 166 · function

```
void FStateStruct::ApplyImpliedValues()
```

Передаёт управление ApplyImpliedValuesInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает ApplyImpliedValuesInternal()
```

<a id="sym-1487415"></a>

## FStateStruct::ValidateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 174 · function

```
void FStateStruct::ValidateConfig()
```

Передаёт управление ValidateConfigInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 174–177

```
176 Вызывает ValidateConfigInternal()
```

<a id="sym-1487416"></a>

## FStateStruct::InitConfigDefaultsInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 183 · function

```
EInitStateDefaultsResult FStateStruct::InitConfigDefaultsInternal()
```

AST · строки 183–186

```
185 Возвращает EInitStateDefaultsResult::NotInitialized
```

<a id="sym-1487417"></a>

## FStateStruct::ApplyImpliedValuesInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 188 · function

```
void FStateStruct::ApplyImpliedValuesInternal()
```

AST · строки 188–190

```
189 Пустое тело функции.
```

<a id="sym-1487418"></a>

## FStateStruct::ValidateConfigInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 192 · function

```
void FStateStruct::ValidateConfigInternal()
```

AST · строки 192–194

```
193 Пустое тело функции.
```

<a id="sym-1487419"></a>

## UStatePerObjectConfig::Get

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 213 · prototype

```
const UStatePerObjectConfig * UStatePerObjectConfig::Get(FStateConfigParms ConfigParms)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486816)

Комментарий исходника

```
Singleton for getting a named instance of this config section/object

@param ConfigParms	Specifies the parameters for the config section/object to get/create, and how it should be created
@return				Returns a cached or newly created instance of the config section/object
```

<a id="sym-1487420"></a>

## UStatePerObjectConfig::ApplyState

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 222 · prototype

```
void UStatePerObjectConfig::ApplyState(const FStructOnScope & ConfigState,FStateStruct * TargetState)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486818)

Комментарий исходника

```
Applies the specified config state, to an object implementing FStateStruct's.
NOTE: Reflection does not work with multiple inheritance.

@param ConfigState	The configuration state containing the settings to be applied
@param TargetState	The object implementing FStateStruct, to apply the config settings to.
```

<a id="sym-1487421"></a>

## UStatePerObjectConfig::DebugDump

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 229 · prototype

```
void UStatePerObjectConfig::DebugDump() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486822)

Комментарий исходника

```
Debug function which prints the entire state configuration to the log
```

<a id="sym-1487422"></a>

## UStatePerObjectConfig::RegisterStateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 242 · function

```
void UStatePerObjectConfig::RegisterStateConfig(const TArray<FString> & StateNames,TArray<TStructOnScope<U>> & OutStates)
```

AST · строки 242–245

```
244 Вызывает RegisterStateConfig(StateNames, reinterpret_cast<TArray<TStructOnScope<FStateStruct>>&>(OutStates))
```

<a id="sym-1487423"></a>

## UStatePerObjectConfig::LoadStateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 252 · function

```
void UStatePerObjectConfig::LoadStateConfig()
```

AST · строки 252–254

```
253 Пустое тело функции.
```

<a id="sym-1487424"></a>

## UStatePerObjectConfig::InitConfigDefaults

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 259 · function

```
void UStatePerObjectConfig::InitConfigDefaults()
```

Передаёт управление InitConfigDefaultsInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает InitConfigDefaultsInternal()
```

<a id="sym-1487425"></a>

## UStatePerObjectConfig::InitConfigDefaultsInternal

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 267 · function

```
void UStatePerObjectConfig::InitConfigDefaultsInternal()
```

AST · строки 267–269

```
268 Пустое тело функции.
```

<a id="sym-1487426"></a>

## UStatePerObjectConfig::RegisterStateConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 272 · prototype

```
void UStatePerObjectConfig::RegisterStateConfig(const TArray<FString> & StateNames,TArray<TStructOnScope<FStateStruct>> & OutStates)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486819)

<a id="sym-1487427"></a>

## UStatePerObjectConfig::OverridePerObjectConfigSection

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 274 · prototype

```
void UStatePerObjectConfig::OverridePerObjectConfigSection(FString & SectionName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486820)

<a id="sym-1487428"></a>

## UStatePerObjectConfig::GetArchetype

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 285 · prototype

```
UStatePerObjectConfig * UStatePerObjectConfig::GetArchetype(FStateConfigParms ConfigParms,FString FullSection,FString FormattedName)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486817)

Комментарий исходника

```
Internal singleton for getting the custom archetype/default-object instance for a config section/object (to allow custom default values)

@param ConfigParms		Specifies the parameters for the config section/object to get/create, and how it should be created
@param FullSection		The full section name used by the config section/object
@param FormattedName		The base formatted object name to use, for unique/singleton object lookup/caching
@return					Returns a cached or newly created instance of the config section/object archetype
```

<a id="sym-1487429"></a>

## UStatePerObjectConfig::LoadStructConfig

Source/Runtime/Net/Core/Public/Net/Core/Connection/StateStruct.h, строка 296 · prototype

```
bool UStatePerObjectConfig::LoadStructConfig(FStructOnScope & OutStruct,const TCHAR * SectionName,const TCHAR * InFilename=nullptr)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486821)

Комментарий исходника

```
Uses reflection to load all struct config variables from the specified ini section.
NOTE: Reflection does not work with multiple inheritance.

@param OutStruct		The struct to load the settings into
@param SectionName	The ini section name containing the struct configuration
@param InFilename	The ini filename to read from
@return				Whether or not the struct config variables were read successfully
```

<a id="sym-1487430"></a>

## UE::Net::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 14 · prototype

```
void UE::Net::MarkNetObjectStateDirty(FNetHandle NetHandle,int32 StartRepIndex,int32 EndRepIndex)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487454)

<a id="sym-1487431"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 22 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487432"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 23 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle(FPollHandle &&)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487456)

<a id="sym-1487433"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::~FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 24 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::~FPollHandle()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487458)

<a id="sym-1487434"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 26 · prototype

```
FPollHandle & UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =(FPollHandle &&)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487457)

<a id="sym-1487435"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 28 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle(const FPollHandle &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487436"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 29 · prototype

```
FPollHandle & UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =(const FPollHandle &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487437"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 31 · prototype

```
bool UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487459)

<a id="sym-1487438"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::Destroy

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 34 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::Destroy()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487460)

Комментарий исходника

```
Destroy the handle, making it invalid in the process.
```

<a id="sym-1487439"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 44 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle(uint32 InIndex)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487455)

<a id="sym-1487440"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 54 · prototype

```
bool UE::Net::FGlobalDirtyNetObjectTracker::IsUsingPerPropertyDirtyTracking()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486834)

Комментарий исходника

```
Returns true if we are tracking dirtiness per property.
```

<a id="sym-1487441"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 57 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty(FNetHandle,const int32,const int32)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486825)

Комментарий исходника

```
Marks an object as dirty. Assumes Init() has been called.
```

<a id="sym-1487442"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 60 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty(FNetHandle Handle)
```

Передаёт управление MarkNetObjectStateDirty с аргументами Handle, INDEX_NONE, INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает MarkNetObjectStateDirty(Handle, INDEX_NONE, INDEX_NONE)
```

<a id="sym-1487443"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::DECLARE_DELEGATE

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 66 · prototype

```
UE::Net::FGlobalDirtyNetObjectTracker::DECLARE_DELEGATE(FPreResetDelegate)
```

Явное объявление · строки 66–66

```
Объявляет одноадресный делегат. Аргументы объявления — (FPreResetDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1487444"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::CreatePoller

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 69 · prototype

```
FPollHandle UE::Net::FGlobalDirtyNetObjectTracker::CreatePoller(FPreResetDelegate InPreResetDelegate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486827)

Комментарий исходника

```
Create a poller which is assumed to call PollDirtyNetObjects(). Assumes Init() has been called.
```

<a id="sym-1487445"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjects

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 76 · prototype

```
const TSet<FNetHandle> & UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjects(const FPollHandle & Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486829)

Комментарий исходника

```
Returns the objects with dirty state. The reference can only be assumed to be valid until the next call to ResetDirtyNetObjects().
A matching call to ResetDirtyNetObjects() is required but should not be called until all pollers have had the chance to call GetDirtyNetObjects().
Assumes Init() has been called.
```

<a id="sym-1487446"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjectsAndProperties

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 83 · prototype

```
const FDirtyHandleAndPropertyMap & UE::Net::FGlobalDirtyNetObjectTracker::GetDirtyNetObjectsAndProperties(const FPollHandle & Handle)
```

Комментарий исходника

```
Returns the objects with dirty state including per property dirtiness. The reference can only be assumed to be valid until the next call to ResetDirtyNetObjects().
A matching call to ResetDirtyNetObjects() is required but should not be called until all pollers have had the chance to call GetDirtyNetObjects().
Assumes Init() has been called.
```

<a id="sym-1487447"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::LockDirtyListUntilReset

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 88 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::LockDirtyListUntilReset(const FPollHandle & Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486831)

Комментарий исходника

```
Detect any updates to the dirty list until all pollers have gathered and reset the list.
```

<a id="sym-1487448"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjects

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 95 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjects(const FPollHandle &)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486832)

Комментарий исходника

```
Clears the set of dirty net objects. GetDirtyNetObjects() must be called first. Some synchronization is needed between pollers such that all pollers have the chance to call GetDirtyNetObjects() first.
It may be a good idea to have the polling done in a NetDriver TickFlush() or similar and resetting done in PostTickFlush().
Assumes Init() has been called.
```

<a id="sym-1487449"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjectsIfSinglePoller

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 101 · prototype

```
bool UE::Net::FGlobalDirtyNetObjectTracker::ResetDirtyNetObjectsIfSinglePoller(const FPollHandle &)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486833)

Комментарий исходника

```
Reset the list of dirty net objects but only if there is a single poller registered in the system.
Returns true if the reset was executed.
```

<a id="sym-1487450"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::Init

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 107 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::Init()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486835)

Комментарий исходника

```
If push model is compiled in Init() creates a new instance that is used by functions that need it. Checks that no instance exists.
```

<a id="sym-1487451"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::Deinit

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 110 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::Deinit()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486836)

Комментарий исходника

```
Destroys the instance if it exists.
```

<a id="sym-1487452"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::DestroyPoller

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 114 · prototype

```
void UE::Net::FGlobalDirtyNetObjectTracker::DestroyPoller(uint32 HandleIndex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486828)

Комментарий исходника

```
Called by NetPollHandle destructor.
```

<a id="sym-1487453"></a>

## UE::Net::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 120 · function

```
void UE::Net::MarkNetObjectStateDirty(FNetHandle NetHandle)
```

Передаёт управление FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty с аргументами NetHandle, INDEX_NONE, INDEX_NONE. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty(NetHandle, INDEX_NONE, INDEX_NONE)
```

<a id="sym-1487454"></a>

## UE::Net::MarkNetObjectStateDirty

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 125 · function

```
void UE::Net::MarkNetObjectStateDirty(FNetHandle NetHandle,int32 StartRepIndex,int32 EndRepIndex)
```

Передаёт управление FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty с аргументами NetHandle, StartRepIndex, EndRepIndex. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает FGlobalDirtyNetObjectTracker::MarkNetObjectStateDirty(NetHandle, StartRepIndex, EndRepIndex)
```

<a id="sym-1487455"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 130 · function

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle(uint32 InIndex)
```

Границы Ctags · строки 130–133

```
132 Пустое тело функции.
```

<a id="sym-1487456"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 135 · function

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::FPollHandle(FPollHandle && Other)
```

Границы Ctags · строки 135–139

```
137 Записывает в Index значение Other.Index
138 Записывает в Other.Index значение InvalidIndex
```

<a id="sym-1487457"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 141 · function

```
FGlobalDirtyNetObjectTracker::FPollHandle & UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::operator =(FPollHandle && Other)
```

Границы Ctags · строки 141–152

```
143 Если (IsValid())
145   Вызывает FGlobalDirtyNetObjectTracker::DestroyPoller(Index)
148 Записывает в Index значение Other.Index
149 Записывает в Other.Index значение InvalidIndex
151 Возвращает *this
```

<a id="sym-1487458"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::~FPollHandle

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 154 · function

```
UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::~FPollHandle()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 154–157

```
156 Вызывает Destroy()
```

<a id="sym-1487459"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 159 · function

```
bool UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

Границы Ctags · строки 159–162

```
161 Возвращает Index != InvalidIndex
```

<a id="sym-1487460"></a>

## UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::Destroy

Source/Runtime/Net/Core/Public/Net/Core/DirtyNetObjectTracker/GlobalDirtyNetObjectTracker.h, строка 164 · function

```
void UE::Net::FGlobalDirtyNetObjectTracker::FPollHandle::Destroy()
```

Границы Ctags · строки 164–171

```
166 Если (IsValid())
168   Вызывает FGlobalDirtyNetObjectTracker::DestroyPoller(Index)
169   Записывает в Index значение InvalidIndex
```

<a id="sym-1487461"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 18 · prototype

```
DECLARE_DELEGATE_OneParam(FDDoSSeverityEscalation,FString)
```

Явное объявление · строки 18–18

```
Объявляет одноадресный делегат. Аргументы объявления — (FDDoSSeverityEscalation,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1487462"></a>

## FDDoSPacketCounters::FDDoSPacketCounters

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 49 · function

```
FDDoSPacketCounters::FDDoSPacketCounters()
```

AST · строки 49–58

```
50 Инициализирует — : NonConnPacketCounter(0) , NetConnPacketCounter(0) , DisconnPacketCounter(0) , BadPacketCounter(0) , ErrorPacketCounter(0) , DroppedPacketCounter(0) , WorstFrameReceiveTimeMS(0)
57 Пустое тело функции.
```

<a id="sym-1487463"></a>

## FDDoSState::FDDoSState

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 95 · function

```
FDDoSState::FDDoSState()
```

AST · строки 95–106

```
96 Инициализирует — : bSendEscalateAnalytics(true) , EscalateQuotaPacketsPerSec(-1) , EscalateQuotaDisconnPacketsPerSec(-1) , EscalateQuotaBadPacketsPerSec(-1) , EscalateTimeQuotaMSPerFrame(-1) , PacketLimitPerFrame(-1) , PacketTimeLimitMSPerFrame(-1) , NetConnPacketTimeLimitMSPerFrame(-1) , CooloffTime(-1)
105 Пустое тело функции.
```

<a id="sym-1487464"></a>

## FDDoSState::HasHitQuota

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 115 · function

```
bool FDDoSState::HasHitQuota(FDDoSPacketCounters & InCounter,int32 TimePassedMS) const
```

AST · строки 115–123

```
117 Объявляет — const bool bAtQuota = EscalateQuotaPacketsPerSec > 0 && InCounter.NonConnPacketCounter >= EscalateQuotaPacketsPerSec;
118 Объявляет — const bool bAtDisconnQuota = EscalateQuotaDisconnPacketsPerSec > 0 && InCounter.DisconnPacketCounter >= EscalateQuotaDisconnPacketsPerSec;
119 Объявляет — const bool bAtBadQuota = EscalateQuotaBadPacketsPerSec > 0 && InCounter.BadPacketCounter >= EscalateQuotaBadPacketsPerSec;
120 Объявляет — const bool bAtTimeQuota = EscalateTimeQuotaMSPerFrame > 0 && TimePassedMS > EscalateTimeQuotaMSPerFrame;
122 Возвращает bAtQuota || bAtDisconnQuota || bAtBadQuota || bAtTimeQuota
```

<a id="sym-1487465"></a>

## FDDoSStateConfig::FDDoSStateConfig

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 135 · function

```
FDDoSStateConfig::FDDoSStateConfig()
```

AST · строки 135–138

```
136 Инициализирует — : SeverityCategory(TEXT(""))
137 Пустое тело функции.
```

<a id="sym-1487466"></a>

## FDDoSStateConfig::ApplyState

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 140 · function

```
void FDDoSStateConfig::ApplyState(FDDoSState & Target)
```

AST · строки 140–151

```
142 Записывает в Target.bSendEscalateAnalytics значение bSendEscalateAnalytics
143 Записывает в Target.EscalateQuotaPacketsPerSec значение EscalateQuotaPacketsPerSec
144 Записывает в Target.EscalateQuotaDisconnPacketsPerSec значение EscalateQuotaDisconnPacketsPerSec
145 Записывает в Target.EscalateQuotaBadPacketsPerSec значение EscalateQuotaBadPacketsPerSec
146 Записывает в Target.EscalateTimeQuotaMSPerFrame значение EscalateTimeQuotaMSPerFrame
147 Записывает в Target.PacketLimitPerFrame значение PacketLimitPerFrame
148 Записывает в Target.PacketTimeLimitMSPerFrame значение PacketTimeLimitMSPerFrame
149 Записывает в Target.NetConnPacketTimeLimitMSPerFrame значение NetConnPacketTimeLimitMSPerFrame
150 Записывает в Target.CooloffTime значение CooloffTime
```

<a id="sym-1487467"></a>

## FDDoSStateConfig::ApplyAdjustedState

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 157 · function

```
void FDDoSStateConfig::ApplyAdjustedState(FDDoSState & Target,float FrameAdjustment)
```

AST · строки 157–164

```
161 Записывает в Target.PacketLimitPerFrame значение (PacketLimitPerFrame == -1 ? -1 : (int32)((float)PacketLimitPerFrame * FrameAdjustment))
162 Записывает в Target.PacketTimeLimitMSPerFrame значение (PacketTimeLimitMSPerFrame == -1 ? -1 : (int32)((float)PacketTimeLimitMSPerFrame * FrameAdjustment))
163 Записывает в Target.NetConnPacketTimeLimitMSPerFrame значение (NetConnPacketTimeLimitMSPerFrame == -1 ? -1 : (int32)((float)NetConnPacketTimeLimitMSPerFrame * FrameAdjustment))
```

<a id="sym-1487468"></a>

## FDDoSDetection::FDDoSDetection

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 178 · prototype

```
FDDoSDetection::FDDoSDetection()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486837)

Комментарий исходника

```
Default constructor
```

<a id="sym-1487469"></a>

## FDDoSDetection::Init

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 186 · prototype

```
void FDDoSDetection::Init(int32 MaxTickRate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486838)

Комментарий исходника

```
Initializes the DDoS detection settings

@param MaxTickRate	The maximum tick rate of the server
```

<a id="sym-1487470"></a>

## FDDoSDetection::InitConfig

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 191 · prototype

```
void FDDoSDetection::InitConfig()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486839)

Комментарий исходника

```
Initializes the settings from the .ini file - must support reloading of settings on-the-fly
```

<a id="sym-1487471"></a>

## FDDoSDetection::SetMaxTickRate

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 196 · prototype

```
void FDDoSDetection::SetMaxTickRate(int32 MaxTickRate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486840)

Комментарий исходника

```
Initialize the expected tick rate.
```

<a id="sym-1487472"></a>

## FDDoSDetection::UpdateSeverity

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 203 · prototype

```
void FDDoSDetection::UpdateSeverity(bool bEscalate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486841)

Комментарий исходника

```
Updates the current DDoS detection severity state

@param bEscalate		Whether or not we are escalating or de-escalating the severity state
```

<a id="sym-1487473"></a>

## FDDoSDetection::PreFrameReceive

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 209 · prototype

```
void FDDoSDetection::PreFrameReceive(float DeltaTime)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486842)

Комментарий исходника

```
Triggered before packet receive begins, during the current frame
```

<a id="sym-1487474"></a>

## FDDoSDetection::PostFrameReceive

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 214 · prototype

```
void FDDoSDetection::PostFrameReceive()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486843)

Комментарий исходника

```
Triggered after packet receive ends, during the current frame
```

<a id="sym-1487475"></a>

## FDDoSDetection::CondCheckNonConnQuotasAndLimits

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 220 · function

```
void FDDoSDetection::CondCheckNonConnQuotasAndLimits()
```

AST · строки 220–227

```
223 Если (((NonConnPacketCounter + DisconnPacketCounter) & 0x7F) == 0)
225   Записывает в bHitFrameNonConnLimit значение CheckNonConnQuotasAndLimits()
```

<a id="sym-1487476"></a>

## FDDoSDetection::CondCheckNetConnLimits

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 232 · function

```
void FDDoSDetection::CondCheckNetConnLimits()
```

AST · строки 232–239

```
235 Если ((NetConnPacketCounter & 0x7F) == 0)
237   Записывает в bHitFrameNetConnLimit значение CheckNetConnLimits()
```

<a id="sym-1487477"></a>

## FDDoSDetection::CheckLogRestrictions

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 245 · function

```
bool FDDoSDetection::CheckLogRestrictions()
```

AST · строки 245–248

```
247 Возвращает bDDoSLogRestrictions || (bDDoSDetection && ++LogHitCounter > DDoSLogSpamLimit)
```

<a id="sym-1487478"></a>

## FDDoSDetection::IsDDoSDetectionEnabled

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 253 · function

```
bool FDDoSDetection::IsDDoSDetectionEnabled() const
```

AST · строки 253–253

```
253 Возвращает bDDoSDetection
```

<a id="sym-1487479"></a>

## FDDoSDetection::IsDDoSAnalyticsEnabled

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 254 · function

```
bool FDDoSDetection::IsDDoSAnalyticsEnabled() const
```

AST · строки 254–254

```
254 Возвращает bDDoSAnalytics
```

<a id="sym-1487480"></a>

## FDDoSDetection::ShouldBlockNonConnPackets

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 255 · function

```
bool FDDoSDetection::ShouldBlockNonConnPackets() const
```

AST · строки 255–255

```
255 Возвращает bHitFrameNonConnLimit
```

<a id="sym-1487481"></a>

## FDDoSDetection::ShouldBlockNetConnPackets

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 256 · function

```
bool FDDoSDetection::ShouldBlockNetConnPackets() const
```

AST · строки 256–256

```
256 Возвращает bHitFrameNetConnLimit
```

<a id="sym-1487482"></a>

## FDDoSDetection::IncNonConnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 258 · function

```
void FDDoSDetection::IncNonConnPacketCounter()
```

AST · строки 258–258

```
258 Операция — ++NonConnPacketCounter
```

<a id="sym-1487483"></a>

## FDDoSDetection::GetNonConnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 259 · function

```
int32 FDDoSDetection::GetNonConnPacketCounter() const
```

AST · строки 259–259

```
259 Возвращает NonConnPacketCounter
```

<a id="sym-1487484"></a>

## FDDoSDetection::IncNetConnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 260 · function

```
void FDDoSDetection::IncNetConnPacketCounter()
```

AST · строки 260–260

```
260 Операция — ++NetConnPacketCounter
```

<a id="sym-1487485"></a>

## FDDoSDetection::GetNetConnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 261 · function

```
int32 FDDoSDetection::GetNetConnPacketCounter() const
```

AST · строки 261–261

```
261 Возвращает NetConnPacketCounter
```

<a id="sym-1487486"></a>

## FDDoSDetection::IncDisconnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 262 · function

```
void FDDoSDetection::IncDisconnPacketCounter()
```

AST · строки 262–262

```
262 Операция — ++ DisconnPacketCounter
```

<a id="sym-1487487"></a>

## FDDoSDetection::GetDisconnPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 263 · function

```
int32 FDDoSDetection::GetDisconnPacketCounter() const
```

AST · строки 263–263

```
263 Возвращает DisconnPacketCounter
```

<a id="sym-1487488"></a>

## FDDoSDetection::IncBadPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 264 · function

```
void FDDoSDetection::IncBadPacketCounter()
```

AST · строки 264–264

```
264 Операция — ++BadPacketCounter
```

<a id="sym-1487489"></a>

## FDDoSDetection::GetBadPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 265 · function

```
int32 FDDoSDetection::GetBadPacketCounter() const
```

AST · строки 265–265

```
265 Возвращает BadPacketCounter
```

<a id="sym-1487490"></a>

## FDDoSDetection::IncErrorPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 266 · function

```
void FDDoSDetection::IncErrorPacketCounter()
```

AST · строки 266–266

```
266 Операция — ++ErrorPacketCounter
```

<a id="sym-1487491"></a>

## FDDoSDetection::GetErrorPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 267 · function

```
int32 FDDoSDetection::GetErrorPacketCounter() const
```

AST · строки 267–267

```
267 Возвращает ErrorPacketCounter
```

<a id="sym-1487492"></a>

## FDDoSDetection::IncDroppedPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 268 · function

```
void FDDoSDetection::IncDroppedPacketCounter(int32 Count=1)
```

AST · строки 268–268

```
268 Обновляет DroppedPacketCounter операцией += с Count
```

<a id="sym-1487493"></a>

## FDDoSDetection::GetDroppedPacketCounter

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 269 · function

```
int32 FDDoSDetection::GetDroppedPacketCounter() const
```

AST · строки 269–269

```
269 Возвращает DroppedPacketCounter
```

<a id="sym-1487494"></a>

## FDDoSDetection::CheckNonConnQuotasAndLimits

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 277 · prototype

```
bool FDDoSDetection::CheckNonConnQuotasAndLimits()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486844)

Комментарий исходника

```
Performs periodic checks on trigger quota's and packet limits, for non-NetConnection packets

@return	Whether or not non-NetConnection packet limits have been reached
```

<a id="sym-1487495"></a>

## FDDoSDetection::CheckNetConnLimits

Source/Runtime/Net/Core/Public/Net/Core/Misc/DDoSDetection.h, строка 284 · function

```
bool FDDoSDetection::CheckNetConnLimits()
```

AST · строки 284–288

```
286 Возвращает NetConnPacketTimeLimitMSPerFrame > 0 && (int32)((FPlatformTime::Seconds() - StartFrameRecvTimestamp) * 1000.0) > NetConnPacketTimeLimitMSPerFrame
```

<a id="sym-1487496"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 52 · prototype

```
FGuidReferences::FGuidReferences(FBitReader & InReader,FBitReaderMark & InMark,const TSet<FNetworkGUID> & InUnmappedGUIDs,const TSet<FNetworkGUID> & InMappedDynamicGUIDs,const int32 InParentIndex,const int32 InCmdIndex,UPackageMap * InPackageMap)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486845)

<a id="sym-1487497"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 62 · function

```
FGuidReferences::FGuidReferences(FGuidReferencesMap * InArray,const int32 InParentIndex,const int32 InCmdIndex,UPackageMap * InPackageMap)
```

AST · строки 62–73

```
67 Инициализирует — : ParentIndex(InParentIndex), CmdIndex(InCmdIndex), NumBufferBits(0), Array(InArray), PackageMap(InPackageMap)
73 Пустое тело функции.
```

<a id="sym-1487498"></a>

## FGuidReferences::~FGuidReferences

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 76 · prototype

```
FGuidReferences::~FGuidReferences()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486849)

<a id="sym-1487499"></a>

## FGuidReferences::operator =

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 78 · prototype

```
FGuidReferences & FGuidReferences::operator =(const FGuidReferences & Other)
```

Явное объявление · строки 78–78

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1487500"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 79 · prototype

```
FGuidReferences::FGuidReferences(const FGuidReferences & Other)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486846)

<a id="sym-1487501"></a>

## FGuidReferences::operator =

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 81 · prototype

```
FGuidReferences & FGuidReferences::operator =(FGuidReferences &&)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486847)

<a id="sym-1487502"></a>

## FGuidReferences::FGuidReferences

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 82 · prototype

```
FGuidReferences::FGuidReferences(FGuidReferences && Other)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486848)

<a id="sym-1487503"></a>

## FGuidReferences::CountBytes

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 84 · function

```
void FGuidReferences::CountBytes(FArchive & Ar) const
```

AST · строки 84–98

```
86 Вызывает UnmappedGUIDs.CountBytes(Ar)
87 Вызывает MappedDynamicGUIDs.CountBytes(Ar)
88 Вызывает Buffer.CountBytes(Ar)
90 Если (Array)
92   Вызывает Array->CountBytes(Ar)
93   Перебор — for (const auto& GuidReferencePair : *Array)
95     Вызывает GuidReferencePair.Value.CountBytes(Ar)
```

<a id="sym-1487504"></a>

## FGuidReferences::GetUnmappedGUIDs

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 101 · function

```
const TSet<FNetworkGUID> & FGuidReferences::GetUnmappedGUIDs() const
```

Границы Ctags · строки 101–101

```
101 Возвращает UnmappedGUIDs
```

<a id="sym-1487505"></a>

## FGuidReferences::AddUnmappedGUID

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 104 · prototype

```
void FGuidReferences::AddUnmappedGUID(FNetworkGUID InGUID)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486850)

Комментарий исходника

```
Starts tracking InGUID if not already and calls UPackageMap::AddUnmappedNetGUIDReference if bRemapStableSubobjects is enabled.
```

<a id="sym-1487506"></a>

## FGuidReferences::RemoveUnmappedGUID

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 107 · prototype

```
void FGuidReferences::RemoveUnmappedGUID(FNetworkGUID InGUID)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486851)

Комментарий исходника

```
Stops tracking a GUID and calls UPackageMap::RemoveUnmappedNetGUIDReference if bRemapStableSubobjects is enabled.
```

<a id="sym-1487507"></a>

## FGuidReferences::UpdateUnmappedGUIDs

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 110 · prototype

```
bool FGuidReferences::UpdateUnmappedGUIDs(UPackageMap * InPackageMap,UObject * OriginalObject,const FProperty * Property,int32 AbsOffset)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486852)

Комментарий исходника

```
Called by FRepLayout to update GUID tracking when updating unmapped objects.
```

<a id="sym-1487508"></a>

## FGuidReferences::TrackAllUnmappedGUIDs

Source/Runtime/Net/Core/Public/Net/Core/Misc/GuidReferences.h, строка 142 · prototype

```
void FGuidReferences::TrackAllUnmappedGUIDs() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486853)

Комментарий исходника

```
Calls UPackageMap::AddUnmappedNetGUIDReference for all GUIDs in UnmappedGUIDs, if bRemapStableSubobjects si enabled.
```

<a id="sym-1487509"></a>

## UE::Net::IsSpecialNetConditionGroup

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 32 · prototype

```
bool UE::Net::IsSpecialNetConditionGroup(FName NetConditionGroup)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486854)

Комментарий исходника

```
Returns true if the netcondition is one of the special explicit groups.
```

<a id="sym-1487510"></a>

## UE::Net::FNetConditionGroupManager::RegisterSubObjectInGroup

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 54 · prototype

```
void UE::Net::FNetConditionGroupManager::RegisterSubObjectInGroup(UObject * SubObject,FName NetConditionGroup)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486855)

Комментарий исходника

```
Add a subobject into a netcondition group
```

<a id="sym-1487511"></a>

## UE::Net::FNetConditionGroupManager::RegisterSubObjectInMultipleGroups

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 57 · prototype

```
void UE::Net::FNetConditionGroupManager::RegisterSubObjectInMultipleGroups(UObject * SubObject,TArrayView<FName> NetConditionGroups)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486856)

Комментарий исходника

```
Add a subobject to many netcondition groups
```

<a id="sym-1487512"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromGroup

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 60 · prototype

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromGroup(UObject * SubObject,FName NetConditionGroup)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486857)

Комментарий исходника

```
Remove a subobject from a netcondition group
```

<a id="sym-1487513"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromMultipleGroups

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 63 · prototype

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromMultipleGroups(UObject * SubObject,TArrayView<FName> NetConditionGroups)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486858)

Комментарий исходника

```
Remove a subobject from many netcondition groups
```

<a id="sym-1487514"></a>

## UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromAllGroups

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 66 · prototype

```
void UE::Net::FNetConditionGroupManager::UnregisterSubObjectFromAllGroups(UObject * SubObject)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486859)

Комментарий исходника

```
Remove the subobject from all groups it was included into
```

<a id="sym-1487515"></a>

## UE::Net::FNetConditionGroupManager::GetSubObjectNetConditionGroups

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 69 · function

```
TArrayView<const FName> UE::Net::FNetConditionGroupManager::GetSubObjectNetConditionGroups(FObjectKey SubObjectKey) const
```

AST · строки 69–73

```
71 Объявляет — const FSubObjectGroupInfo* GroupInfo = SubObjectGroupMap.Find(SubObjectKey);
72 Возвращает GroupInfo ? TArrayView<const FName>(GroupInfo->NetGroups) : TArrayView<const FName>()
```

<a id="sym-1487516"></a>

## UE::Net::FNetConditionGroupManager::CountBytes

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetConditionGroupManager.h, строка 75 · prototype

```
void UE::Net::FNetConditionGroupManager::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486860)

<a id="sym-1487517"></a>

## UE::Net::FNetContext::IsInsideNetRPC

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetContext.h, строка 26 · function

```
bool UE::Net::FNetContext::IsInsideNetRPC()
```

AST · строки 26–26

```
26 Возвращает bIsInRPCStack
```

<a id="sym-1487518"></a>

## UE::Net::FNetContext::FNetContext

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetContext.h, строка 32 · prototype

```
UE::Net::FNetContext::FNetContext()
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487519"></a>

## UE::Net::FNetContext::~FNetContext

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetContext.h, строка 33 · prototype

```
UE::Net::FNetContext::~FNetContext()
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487520"></a>

## UE::Net::FScopedNetContextRPC::FScopedNetContextRPC

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetContext.h, строка 48 · prototype

```
UE::Net::FScopedNetContextRPC::FScopedNetContextRPC()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486861)

<a id="sym-1487521"></a>

## UE::Net::FScopedNetContextRPC::~FScopedNetContextRPC

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetContext.h, строка 49 · prototype

```
UE::Net::FScopedNetContextRPC::~FScopedNetContextRPC()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486862)

<a id="sym-1487522"></a>

## UE::Net::FSubObjectRegistry::AddSubObjectUnique

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 43 · prototype

```
FSubObjectRegistry::EResult UE::Net::FSubObjectRegistry::AddSubObjectUnique(UObject * InSubObject,ELifetimeCondition InNetCondition)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486864)

Комментарий исходника

```
Adds a subobject and returns if it's a new entry or existing entry
```

<a id="sym-1487523"></a>

## UE::Net::FSubObjectRegistry::RemoveSubObject

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 46 · prototype

```
bool UE::Net::FSubObjectRegistry::RemoveSubObject(UObject * InSubObject)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486866)

Комментарий исходника

```
Remove the subobject from the replicated list. Returns true if the subobject had been registered.
```

<a id="sym-1487524"></a>

## UE::Net::FSubObjectRegistry::IsEmpty

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 48 · function

```
bool UE::Net::FSubObjectRegistry::IsEmpty() const
```

AST · строки 48–48

```
48 Возвращает Registry.Num() == 0
```

<a id="sym-1487525"></a>

## UE::Net::FSubObjectRegistry::Num

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 49 · function

```
int32 UE::Net::FSubObjectRegistry::Num() const
```

Возвращает результат Registry.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Registry.Num()
```

<a id="sym-1487526"></a>

## UE::Net::FSubObjectRegistry::CleanRegistryIndexes

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 55 · prototype

```
void UE::Net::FSubObjectRegistry::CleanRegistryIndexes(const TArrayView<int32> & IndexesToClean)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486868)

Комментарий исходника

```
Remove all the indexes specified by the passed array
@param IndexesToClean Array of indexes sorted from smallest to biggest. The sorted order is assumed to have been done by the caller
```

<a id="sym-1487527"></a>

## UE::Net::FSubObjectRegistry::GetNetCondition

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 58 · prototype

```
ELifetimeCondition UE::Net::FSubObjectRegistry::GetNetCondition(UObject * SubObject) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486865)

Комментарий исходника

```
Find the NetCondition of a SubObject. Returns COND_MAX if not registered
```

<a id="sym-1487528"></a>

## UE::Net::FSubObjectRegistry::FEntry::FEntry

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 90 · function

```
UE::Net::FSubObjectRegistry::FEntry::FEntry(UObject * InSubObject,ELifetimeCondition InNetCondition=COND_None)
```

AST · строки 90–99

```
91 Инициализирует — : SubObject(InSubObject) , Key(InSubObject) , NetCondition(InNetCondition) #if UE_NET_REPACTOR_NAME_DEBUG , SubObjectClassName(InSubObject != nullptr ? ((UObjectBase*)((UObjectBase*)InSubObject)->GetClass())->GetFName() : NAME_None) , SubObjectName(InSubObject != nullptr ? ((UObjectBase*)InSubObject)->GetFName() : NAME_None)
98 Пустое тело функции.
```

<a id="sym-1487529"></a>

## UE::Net::FSubObjectRegistry::FEntry::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 101 · function

```
bool UE::Net::FSubObjectRegistry::FEntry::operator ==(const FEntry & rhs) const
```

Результат определяет оператор == для левого операнда Key и правого операнда rhs.Key.

AST · строки 101–101

```
101 Возвращает Key == rhs.Key
```

<a id="sym-1487530"></a>

## UE::Net::FSubObjectRegistry::FEntry::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 102 · function

```
bool UE::Net::FSubObjectRegistry::FEntry::operator ==(const UObject * rhs) const
```

Результат определяет оператор == для левого операнда SubObject и правого операнда rhs.

AST · строки 102–102

```
102 Возвращает SubObject == rhs
```

<a id="sym-1487531"></a>

## UE::Net::FSubObjectRegistry::FEntry::GetSubObject

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 104 · function

```
UObject * UE::Net::FSubObjectRegistry::FEntry::GetSubObject() const
```

AST · строки 104–111

```
106 Ветка препроцессора — #if UE_NET_SUBOBJECTLIST_WEAKPTR
107   Возвращает SubObject.Get()
108   Ветка препроцессора — #else
109     Возвращает SubObject
```

<a id="sym-1487532"></a>

## UE::Net::FSubObjectRegistry::GetRegistryList

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 115 · function

```
const TArray<FSubObjectRegistry::FEntry> & UE::Net::FSubObjectRegistry::GetRegistryList() const
```

Границы Ctags · строки 115–115

```
115 Возвращает Registry
```

<a id="sym-1487533"></a>

## UE::Net::FSubObjectRegistry::IsSubObjectInRegistry

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 118 · prototype

```
bool UE::Net::FSubObjectRegistry::IsSubObjectInRegistry(const UObject * SubObject) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486867)

Комментарий исходника

```
Returns true if the subobject is contained in this list
```

<a id="sym-1487534"></a>

## UE::Net::FReplicatedComponentInfo::FReplicatedComponentInfo

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 148 · function

```
UE::Net::FReplicatedComponentInfo::FReplicatedComponentInfo(UActorComponent * InComponent,ELifetimeCondition InNetCondition=COND_None)
```

AST · строки 148–157

```
149 Инициализирует — : Component(InComponent) , Key((UObject*)InComponent) , NetCondition(InNetCondition) #if UE_NET_REPACTOR_NAME_DEBUG , ComponentClassName(InComponent != nullptr ? ((UObjectBase*)((UObjectBase*)InComponent)->GetClass())->GetFName() : NAME_None) , ComponentName(InComponent != nullptr ? ((UObjectBase*)InComponent)->GetFName() : NAME_None)
156 Пустое тело функции.
```

<a id="sym-1487535"></a>

## UE::Net::FReplicatedComponentInfo::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 159 · function

```
bool UE::Net::FReplicatedComponentInfo::operator ==(const FReplicatedComponentInfo & rhs) const
```

Результат определяет оператор == для левого операнда Key и правого операнда rhs.Key.

AST · строки 159–159

```
159 Возвращает Key == rhs.Key
```

<a id="sym-1487536"></a>

## UE::Net::FReplicatedComponentInfo::operator ==

Source/Runtime/Net/Core/Public/Net/Core/Misc/NetSubObjectRegistry.h, строка 160 · function

```
bool UE::Net::FReplicatedComponentInfo::operator ==(const UActorComponent * rhs) const
```

Результат определяет оператор == для левого операнда Component и правого операнда rhs.

AST · строки 160–160

```
160 Возвращает Component == rhs
```

<a id="sym-1487537"></a>

## FPacketAudit::FScopedAuditAccess::FScopedAuditAccess

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 82 · prototype

```
FPacketAudit::FScopedAuditAccess::FScopedAuditAccess(FPacketAudit & InAudtor)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486889)

<a id="sym-1487538"></a>

## FPacketAudit::FScopedAuditAccess::~FScopedAuditAccess

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 84 · prototype

```
FPacketAudit::FScopedAuditAccess::~FScopedAuditAccess()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486890)

<a id="sym-1487539"></a>

## FPacketAudit::FPacketAudit

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 95 · function

```
FPacketAudit::FPacketAudit()
```

AST · строки 95–97

```
96 Пустое тело функции.
```

<a id="sym-1487540"></a>

## FPacketAudit::FPacketAudit

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 102 · prototype

```
FPacketAudit::FPacketAudit(FPlatformProcess::FSemaphore * InGameMutex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486879)

Комментарий исходника

```
Default constructor
```

<a id="sym-1487541"></a>

## FPacketAudit::~FPacketAudit

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 107 · prototype

```
FPacketAudit::~FPacketAudit()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486880)

Комментарий исходника

```
Default destructor
```

<a id="sym-1487542"></a>

## FPacketAudit::Init

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 113 · prototype

```
void FPacketAudit::Init()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486881)

Комментарий исходника

```
Initialize GPacketAudtor
```

<a id="sym-1487543"></a>

## FPacketAudit::Destruct

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 118 · prototype

```
void FPacketAudit::Destruct()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486882)

Комментарий исходника

```
Destroy GPacketAuditor
```

<a id="sym-1487544"></a>

## FPacketAudit::AddStage

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 127 · function

```
void FPacketAudit::AddStage(FString StageName,FBitWriter & OutPacket,bool bByteAligned=false)
```

AST · строки 127–135

```
129 Ветка препроцессора — #if !UE_BUILD_SHIPPING
130   Если (GPacketAuditor != nullptr)
132     Вызывает GPacketAuditor->AddStage_Internal(StageName, OutPacket, bByteAligned)
```

<a id="sym-1487545"></a>

## FPacketAudit::CheckStage

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 144 · function

```
void FPacketAudit::CheckStage(FString StageName,FBitReader & InPacket,bool bByteAligned=false)
```

AST · строки 144–152

```
146 Ветка препроцессора — #if !UE_BUILD_SHIPPING
147   Если (GPacketAuditor != nullptr)
149     Вызывает GPacketAuditor->CheckStage_Internal(StageName, InPacket, bByteAligned)
```

<a id="sym-1487546"></a>

## FPacketAudit::NotifyLowLevelSend

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 159 · function

```
void FPacketAudit::NotifyLowLevelSend(FBitWriter & OutPacket)
```

AST · строки 159–167

```
161 Ветка препроцессора — #if !UE_BUILD_SHIPPING
162   Если (GPacketAuditor != nullptr)
164     Вызывает GPacketAuditor->NotifyLowLevelSend_Internal(OutPacket)
```

<a id="sym-1487547"></a>

## FPacketAudit::NotifyLowLevelReceive

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 174 · function

```
void FPacketAudit::NotifyLowLevelReceive(FBitReader & InPacket)
```

AST · строки 174–182

```
176 Ветка препроцессора — #if !UE_BUILD_SHIPPING
177   Если (GPacketAuditor != nullptr)
179     Вызывает GPacketAuditor->NotifyLowLevelReceive_Internal(InPacket)
```

<a id="sym-1487548"></a>

## FPacketAudit::NotifyLowLevelSend

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 186 · function

```
void FPacketAudit::NotifyLowLevelSend(uint8 * Data,uint32 DataLen,uint32 DataLenBits)
```

AST · строки 186–198

```
188 Ветка препроцессора — #if !UE_BUILD_SHIPPING
189   Если (GPacketAuditor != nullptr)
191     Объявляет — FBitWriter OutPacket(DataLenBits);
193     Вызывает OutPacket.SerializeBits(Data, DataLenBits)
195     Вызывает GPacketAuditor->NotifyLowLevelSend_Internal(OutPacket)
```

<a id="sym-1487549"></a>

## FPacketAudit::NotifyLowLevelReceive

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 200 · function

```
void FPacketAudit::NotifyLowLevelReceive(uint8 * Data,uint32 DataLen)
```

AST · строки 200–210

```
202 Ветка препроцессора — #if !UE_BUILD_SHIPPING
203   Если (GPacketAuditor != nullptr)
205     Объявляет — FBitReader InPacket(Data, DataLen * 8);
207     Вызывает NotifyLowLevelReceive(InPacket)
```

<a id="sym-1487550"></a>

## FPacketAudit::AddStage_Internal

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 214 · prototype

```
void FPacketAudit::AddStage_Internal(FString StageName,FBitWriter & OutPacket,bool bByteAligned)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486883)

<a id="sym-1487551"></a>

## FPacketAudit::CheckStage_Internal

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 216 · prototype

```
void FPacketAudit::CheckStage_Internal(FString StageName,FBitReader & InPacket,bool bByteAligned)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486884)

<a id="sym-1487552"></a>

## FPacketAudit::NotifyLowLevelSend_Internal

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 218 · prototype

```
void FPacketAudit::NotifyLowLevelSend_Internal(FBitWriter & OutPacket)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486885)

<a id="sym-1487553"></a>

## FPacketAudit::NotifyLowLevelReceive_Internal

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 220 · prototype

```
void FPacketAudit::NotifyLowLevelReceive_Internal(FBitReader & InPacket)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486886)

<a id="sym-1487554"></a>

## FPacketAudit::PacketCRC

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 230 · prototype

```
uint32 FPacketAudit::PacketCRC(uint8 * Data,uint32 DataLenBits)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486887)

Комментарий исходника

```
Gets the CRC of a packet, zeroing any unwritten bits in the last byte beforehand.

@param Data			The packet data
@param DataLenBits	The length of the data, in bits
@return				Returns the CRC of the packet
```

<a id="sym-1487555"></a>

## FPacketAudit::DumpAuditData

Source/Runtime/Net/Core/Public/Net/Core/Misc/PacketAudit.h, строка 236 · prototype

```
void FPacketAudit::DumpAuditData(FScopedAuditAccess & AuditLock,uint32 InPacketCRC=0)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486888)

Комментарий исходника

```
Dumps the collected packet audit data to the log
```

<a id="sym-1487556"></a>

## TResizableCircularQueue::TResizableCircularQueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 26 · prototype

```
TResizableCircularQueue::TResizableCircularQueue(SIZE_T InitialCapacity)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487581)

Комментарий исходника

```
Construct Empty Queue with the given initial Capacity, Capacity must be a power of two since we rely on unsigned arithmetics for wraparound
```

<a id="sym-1487557"></a>

## TResizableCircularQueue::TResizableCircularQueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 27 · function

```
TResizableCircularQueue::TResizableCircularQueue()
```

AST · строки 27–27

```
27 Инициализирует — : TResizableCircularQueue(0U)
27 Пустое тело функции.
```

<a id="sym-1487558"></a>

## TResizableCircularQueue::~TResizableCircularQueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 28 · prototype

```
TResizableCircularQueue::~TResizableCircularQueue()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487582)

<a id="sym-1487559"></a>

## TResizableCircularQueue::IsEmpty

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 31 · function

```
bool TResizableCircularQueue::IsEmpty() const
```

Результат определяет оператор == для левого операнда Head и правого операнда Tail.

AST · строки 31–31

```
31 Возвращает Head == Tail
```

<a id="sym-1487560"></a>

## TResizableCircularQueue::Count

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 34 · function

```
SIZE_T TResizableCircularQueue::Count() const
```

AST · строки 34–34

```
34 Возвращает Head - Tail
```

<a id="sym-1487561"></a>

## TResizableCircularQueue::AllocatedCapacity

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 37 · function

```
SIZE_T TResizableCircularQueue::AllocatedCapacity() const
```

Возвращает результат Storage.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–37

```
37 Возвращает Storage.Num()
```

<a id="sym-1487562"></a>

## TResizableCircularQueue::Enqueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 40 · prototype

```
void TResizableCircularQueue::Enqueue(const ElementT & SrcData)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487583)

Комментарий исходника

```
Push single element to the back of the Queue
```

<a id="sym-1487563"></a>

## TResizableCircularQueue::EnqueueDefaulted_GetRef

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 47 · prototype

```
ElementT & TResizableCircularQueue::EnqueueDefaulted_GetRef()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487584)

Комментарий исходника

```
Push single default constructed element to the back of the Queue, returning a reference to it.

@see Enqueue_GetRef
```

<a id="sym-1487564"></a>

## TResizableCircularQueue::Enqueue_GetRef

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 54 · prototype

```
ElementT & TResizableCircularQueue::Enqueue_GetRef()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487585)

Комментарий исходника

```
Push single element to the back of the Queue, returning a reference to it. POD types will not be initialized.

@see EnqueueDefaulted_GetRef
```

<a id="sym-1487565"></a>

## TResizableCircularQueue::Enqueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 61 · prototype

```
ElementT & TResizableCircularQueue::Enqueue()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487586)

Комментарий исходника

```
Push single element to the back of the Queue, returning a reference to it. POD types will not be initialized.

@see Enqueue_GetRef, EnqueueDefaulted_GetRef
```

<a id="sym-1487566"></a>

## TResizableCircularQueue::Pop

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 64 · prototype

```
void TResizableCircularQueue::Pop()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487588)

Комментарий исходника

```
Pop elements from the front of the queue
```

<a id="sym-1487567"></a>

## TResizableCircularQueue::Pop

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 67 · prototype

```
void TResizableCircularQueue::Pop(SIZE_T Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487587)

Комментарий исходника

```
Pop Count elements from the front of the queue
```

<a id="sym-1487568"></a>

## TResizableCircularQueue::PopNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 70 · prototype

```
void TResizableCircularQueue::PopNoCheck()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487589)

Комментарий исходника

```
Unchecked version, Pop a single element from the front of the queue
```

<a id="sym-1487569"></a>

## TResizableCircularQueue::PopNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 73 · prototype

```
void TResizableCircularQueue::PopNoCheck(SIZE_T Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487590)

Комментарий исходника

```
Unchecked version, Pop Count elements from the front of the queue
```

<a id="sym-1487570"></a>

## TResizableCircularQueue::PeekAtOffset

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 76 · function

```
const ElementT & TResizableCircularQueue::PeekAtOffset(SIZE_T Offset=0) const
```

Границы Ctags · строки 76–76

```
76 Вызывает check(Offset < Count())
76 Возвращает PeekAtOffsetNoCheck(Offset)
```

<a id="sym-1487571"></a>

## TResizableCircularQueue::PokeAtOffset

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 79 · function

```
ElementT & TResizableCircularQueue::PokeAtOffset(SIZE_T Offset=0)
```

Границы Ctags · строки 79–79

```
79 Вызывает check(Offset < Count())
79 Возвращает PokeAtOffsetNoCheck(Offset)
```

<a id="sym-1487572"></a>

## TResizableCircularQueue::Peek

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 82 · function

```
const ElementT & TResizableCircularQueue::Peek() const
```

Возвращает результат PeekAtOffset с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает PeekAtOffset(0)
```

<a id="sym-1487573"></a>

## TResizableCircularQueue::Poke

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 85 · function

```
ElementT & TResizableCircularQueue::Poke()
```

Возвращает результат PokeAtOffset с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 85–85

```
85 Возвращает PokeAtOffset(0)
```

<a id="sym-1487574"></a>

## TResizableCircularQueue::PeekAtOffsetNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 88 · function

```
const ElementT & TResizableCircularQueue::PeekAtOffsetNoCheck(SIZE_T Offset=0) const
```

Границы Ctags · строки 88–88

```
88 Возвращает Storage.GetData()[(Tail + Offset) & IndexMask]
```

<a id="sym-1487575"></a>

## TResizableCircularQueue::PokeAtOffsetNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 91 · function

```
ElementT & TResizableCircularQueue::PokeAtOffsetNoCheck(SIZE_T Offset=0)
```

Границы Ctags · строки 91–91

```
91 Возвращает Storage.GetData()[(Tail + Offset) & IndexMask]
```

<a id="sym-1487576"></a>

## TResizableCircularQueue::PeekNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 94 · function

```
const ElementT & TResizableCircularQueue::PeekNoCheck() const
```

Возвращает результат PeekAtOffsetNoCheck с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 94–94

```
94 Возвращает PeekAtOffsetNoCheck(0)
```

<a id="sym-1487577"></a>

## TResizableCircularQueue::Trim

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 97 · prototype

```
void TResizableCircularQueue::Trim()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487592)

Комментарий исходника

```
Trim memory usage to the next power of two for the current size
```

<a id="sym-1487578"></a>

## TResizableCircularQueue::Reset

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 100 · prototype

```
void TResizableCircularQueue::Reset()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487593)

Комментарий исходника

```
Empty queue without releasing memory
```

<a id="sym-1487579"></a>

## TResizableCircularQueue::Empty

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 103 · prototype

```
void TResizableCircularQueue::Empty()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487594)

Комментарий исходника

```
Empty queue and release memory
```

<a id="sym-1487580"></a>

## TResizableCircularQueue::SetCapacity

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 117 · prototype

```
void TResizableCircularQueue::SetCapacity(SIZE_T NewCapacity)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487591)

Комментарий исходника

```
Resize buffer maintaining validity of stored data.
```

<a id="sym-1487581"></a>

## TResizableCircularQueue::TResizableCircularQueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 131 · function

```
TResizableCircularQueue::TResizableCircularQueue(SIZE_T InitialCapacity)
```

AST · строки 131–142

```
132 Инициализирует — : Head(0u) , Tail(0u) , IndexMask(0u)
137 Вызывает checkSlow((InitialCapacity & (InitialCapacity - 1)) == 0)
138 Если (InitialCapacity > 0)
140   Вызывает SetCapacity(InitialCapacity)
```

<a id="sym-1487582"></a>

## TResizableCircularQueue::~TResizableCircularQueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 145 · function

```
TResizableCircularQueue::~TResizableCircularQueue()
```

AST · строки 145–149

```
147 Вызывает PopNoCheck(Count())
148 Вызывает Storage.SetNumUnsafeInternal(0)
```

<a id="sym-1487583"></a>

## TResizableCircularQueue::Enqueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 152 · function

```
void TResizableCircularQueue::Enqueue(const ElementT & SrcData)
```

AST · строки 152–164

```
154 Объявляет — const SIZE_T RequiredCapacity = Count() + 1;
155 Если (RequiredCapacity > AllocatedCapacity())
158   Вызывает SetCapacity(RequiredCapacity)
161 Объявляет — const IndexT MaskedIndex = Head++ & IndexMask;
162 Объявляет — T* DstData = Storage.GetData() + MaskedIndex;
163 Операция — new (DstData) T(SrcData)
```

<a id="sym-1487584"></a>

## TResizableCircularQueue::EnqueueDefaulted_GetRef

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 167 · function

```
TResizableCircularQueue<T,AllocatorT>::ElementT & TResizableCircularQueue::EnqueueDefaulted_GetRef()
```

Границы Ctags · строки 167–181

```
169 Объявляет — const SIZE_T RequiredCapacity = Count() + 1;
170 Если (RequiredCapacity > AllocatedCapacity())
173   Вызывает SetCapacity(RequiredCapacity)
176 Объявляет — const IndexT MaskedIndex = Head++ & IndexMask;
177 Объявляет — T* DstData = Storage.GetData() + MaskedIndex;
178 Операция — new (DstData) T()
180 Возвращает *DstData
```

<a id="sym-1487585"></a>

## TResizableCircularQueue::Enqueue_GetRef

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 184 · function

```
TResizableCircularQueue<T,AllocatorT>::ElementT & TResizableCircularQueue::Enqueue_GetRef()
```

Границы Ctags · строки 184–201

```
186 Объявляет — const SIZE_T RequiredCapacity = Count() + 1;
187 Если (RequiredCapacity > AllocatedCapacity())
190   Вызывает SetCapacity(RequiredCapacity)
193 Объявляет — const IndexT MaskedIndex = Head++ & IndexMask;
194 Объявляет — T* DstData = Storage.GetData() + MaskedIndex;
195 Если (bConstructElements)
197   Операция — new (DstData) T()
200 Возвращает *DstData
```

<a id="sym-1487586"></a>

## TResizableCircularQueue::Enqueue

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 204 · function

```
TResizableCircularQueue<T,AllocatorT>::ElementT & TResizableCircularQueue::Enqueue()
```

Возвращает результат Enqueue_GetRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–207

```
206 Возвращает Enqueue_GetRef()
```

<a id="sym-1487587"></a>

## TResizableCircularQueue::Pop

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 211 · function

```
void TResizableCircularQueue::Pop(SIZE_T PopCount)
```

AST · строки 211–217

```
213 Если (ensure(Count() >= PopCount))
215   Вызывает PopNoCheck(PopCount)
```

<a id="sym-1487588"></a>

## TResizableCircularQueue::Pop

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 220 · function

```
void TResizableCircularQueue::Pop()
```

AST · строки 220–226

```
222 Если (ensure(Count() > 0))
224   Вызывает PopNoCheck()
```

<a id="sym-1487589"></a>

## TResizableCircularQueue::PopNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 229 · function

```
void TResizableCircularQueue::PopNoCheck()
```

AST · строки 229–239

```
231 Если (bDestructElements)
233   Объявляет — const IndexT MaskedIndex = Tail & IndexMask;
234   Объявляет — T* Data = Storage.GetData() + MaskedIndex;
235   Вызывает DestructItem(Data)
238 Операция — ++Tail
```

<a id="sym-1487590"></a>

## TResizableCircularQueue::PopNoCheck

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 242 · function

```
void TResizableCircularQueue::PopNoCheck(SIZE_T Count)
```

AST · строки 242–265

```
244 Если (bDestructElements)
246   Объявляет — const IndexT MaskedTailStart = Tail & IndexMask;
247   Объявляет — const IndexT MaskedTailEnd = (Tail + Count) & IndexMask;
249   Если ((Count > 0) & (MaskedTailStart >= MaskedTailEnd))
251     Объявляет — T* Data = Storage.GetData();
252     Объявляет — const SIZE_T FirstDestructCount = (Storage.Num() - MaskedTailStart);
253     Вызывает DestructItems(Data + MaskedTailStart, FirstDestructCount)
254     Вызывает DestructItems(Data, MaskedTailEnd)
256   Иначе
258     Объявляет — T* Data = Storage.GetData() + MaskedTailStart;
259     Вызывает DestructItems(Data, Count)
263 Вызывает check(SIZE_T(Tail) + Count <= TNumericLimits<IndexT>::Max())
264 Обновляет Tail операцией += с (IndexT)Count
```

<a id="sym-1487591"></a>

## TResizableCircularQueue::SetCapacity

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 268 · function

```
void TResizableCircularQueue::SetCapacity(SIZE_T RequiredCapacity)
```

AST · строки 268–317

```
270 Операция — using SizeType = typename StorageT::SizeType;
272 Объявляет — SIZE_T NewCapacity = FMath::RoundUpToPowerOfTwo64(RequiredCapacity);
274 Если ((NewCapacity == Storage.Num()) || (NewCapacity < Count()))
276   Завершает вызов без значения
279 Если (Storage.Num() > 0)
281   Объявляет — StorageT NewStorage;
282   Вызывает NewStorage.Empty(static_cast<SizeType>(NewCapacity))
285   Объявляет — const IndexT MaskedTail = Tail & IndexMask;
286   Объявляет — const IndexT MaskedHead = Head & IndexMask;
288   Объявляет — const ElementT* SrcData = Storage.GetData();
289   Объявляет — const SIZE_T SrcCapacity = Storage.Num();
290   Объявляет — const SIZE_T SrcSize = Count();
291   Объявляет — ElementT* DstData = NewStorage.GetData();
294   Если ((SrcSize > 0) & (MaskedTail >= MaskedHead))
296     Объявляет — const SIZE_T CopyCount = (SrcCapacity - MaskedTail);
297     Вызывает NewStorage.Append(SrcData + MaskedTail, static_cast<SizeType>(CopyCount))
298     Вызывает NewStorage.Append(SrcData, MaskedHead)
300   Иначе
302     Вызывает NewStorage.Append(SrcData + MaskedTail, static_cast<SizeType>(SrcSize))
305   Вызывает NewStorage.AddUninitialized(static_cast<SizeType>(NewCapacity - SrcSize))
307   Записывает в this->Storage значение MoveTemp(NewStorage)
308   Записывает в IndexMask значение static_cast<IndexT>(NewCapacity - 1)
309   Записывает в Tail значение 0u
310   Записывает в Head значение static_cast<IndexT>(SrcSize)
312 Иначе
314   Записывает в IndexMask значение static_cast<IndexT>(NewCapacity - 1)
315   Вызывает Storage.AddUninitialized(static_cast<SizeType>(NewCapacity))
```

<a id="sym-1487592"></a>

## TResizableCircularQueue::Trim

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 320 · function

```
void TResizableCircularQueue::Trim()
```

AST · строки 320–330

```
322 Если (IsEmpty())
324   Вызывает Empty()
326 Иначе
328   Вызывает SetCapacity(Count())
```

<a id="sym-1487593"></a>

## TResizableCircularQueue::Reset

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 333 · function

```
void TResizableCircularQueue::Reset()
```

AST · строки 333–338

```
335 Вызывает PopNoCheck(Count())
336 Записывает в Head значение 0
337 Записывает в Tail значение 0
```

<a id="sym-1487594"></a>

## TResizableCircularQueue::Empty

Source/Runtime/Net/Core/Public/Net/Core/Misc/ResizableCircularQueue.h, строка 341 · function

```
void TResizableCircularQueue::Empty()
```

AST · строки 341–351

```
343 Вызывает PopNoCheck(Count())
344 Записывает в Head значение 0
345 Записывает в Tail значение 0
346 Записывает в IndexMask значение IndexT(-1)
349 Вызывает Storage.SetNumUnsafeInternal(0)
350 Вызывает Storage.Empty()
```

<a id="sym-1487595"></a>

## UE::Net::FNetBitArrayBase::AndOp

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 57 · function

```
StorageWordType UE::Net::FNetBitArrayBase::AndOp(StorageWordType A,StorageWordType B)
```

AST · строки 57–57

```
57 Возвращает A & B
```

<a id="sym-1487596"></a>

## UE::Net::FNetBitArrayBase::AndNotOp

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 58 · function

```
StorageWordType UE::Net::FNetBitArrayBase::AndNotOp(StorageWordType A,StorageWordType B)
```

AST · строки 58–58

```
58 Возвращает A & ~B
```

<a id="sym-1487597"></a>

## UE::Net::FNetBitArrayBase::OrOp

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 59 · function

```
StorageWordType UE::Net::FNetBitArrayBase::OrOp(StorageWordType A,StorageWordType B)
```

AST · строки 59–59

```
59 Возвращает A | B
```

<a id="sym-1487598"></a>

## UE::Net::FNetBitArrayBase::XorOp

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 60 · function

```
StorageWordType UE::Net::FNetBitArrayBase::XorOp(StorageWordType A,StorageWordType B)
```

AST · строки 60–60

```
60 Возвращает A ^ B
```

<a id="sym-1487599"></a>

## UE::Net::FNetBitArrayBase::RoundUpToMaxWordBitCount

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 63 · function

```
uint32 UE::Net::FNetBitArrayBase::RoundUpToMaxWordBitCount(uint32 Value)
```

AST · строки 63–66

```
65 Возвращает Value > 0 ? ((Value + WordBitCount - 1) & ~(WordBitCount - 1)) : WordBitCount
```

<a id="sym-1487600"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 77 · prototype

```
UE::Net::FNetBitArray::FNetBitArray()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487750)

Комментарий исходника

```
Creates an empty NetBitArray.
```

<a id="sym-1487601"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 80 · prototype

```
UE::Net::FNetBitArray::FNetBitArray(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487752)

Комментарий исходника

```
Creates an array with size BitCount bits.
```

<a id="sym-1487602"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 83 · prototype

```
UE::Net::FNetBitArray::FNetBitArray(uint32 BitCountIn,const ENoResetNoValidateType)
```

Комментарий исходника

```
Construct NetBitArray with the given BitCount but doesn't zero the allocated memory. Useful when the entire bit array will be overwritten before being read.
```

<a id="sym-1487603"></a>

## UE::Net::FNetBitArray::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 86 · prototype

```
bool UE::Net::FNetBitArray::operator ==(const FNetBitArray & Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487751)

Комментарий исходника

```
Return true if equal including BitCount and padding bits
```

<a id="sym-1487604"></a>

## UE::Net::FNetBitArray::Init

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 92 · prototype

```
void UE::Net::FNetBitArray::Init(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487754)

Комментарий исходника

```
Sets a new size and resets the array's contents.
@param BitCount - The number of bits in the array after the operation.
```

<a id="sym-1487605"></a>

## UE::Net::FNetBitArray::InitAndCopy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 97 · prototype

```
void UE::Net::FNetBitArray::InitAndCopy(const FNetBitArray & Source)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487756)

Комментарий исходника

```
Initialize a bit array with another array.
```

<a id="sym-1487606"></a>

## UE::Net::FNetBitArray::InitAndCopy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 98 · prototype

```
void UE::Net::FNetBitArray::InitAndCopy(const FNetBitArrayView & Source)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487757)

<a id="sym-1487607"></a>

## UE::Net::FNetBitArray::Empty

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 102 · prototype

```
void UE::Net::FNetBitArray::Empty()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487758)

Комментарий исходника

```
Release all memory and set capacity to 0 bits
```

<a id="sym-1487608"></a>

## UE::Net::FNetBitArray::SetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 110 · prototype

```
void UE::Net::FNetBitArray::SetNumBits(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487759)

Комментарий исходника

```
Sets the number of bits to BitCount. If the array grows the new bits will be cleared.
Existing bits will remain intact.

@param BitCount - The number of bits in the array after the operation.
```

<a id="sym-1487609"></a>

## UE::Net::FNetBitArray::AddBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 118 · prototype

```
void UE::Net::FNetBitArray::AddBits(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487760)

Комментарий исходника

```
Grows the size with the specified number of bits. New bits will be cleared.

@param BitCount - The number of bits to add to the array.
@see SetNumBits
```

<a id="sym-1487610"></a>

## UE::Net::FNetBitArray::GetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 121 · prototype

```
uint32 UE::Net::FNetBitArray::GetNumBits() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487761)

Комментарий исходника

```
Returns the number of bits
```

<a id="sym-1487611"></a>

## UE::Net::FNetBitArray::GetNumWords

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 124 · prototype

```
uint32 UE::Net::FNetBitArray::GetNumWords() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487762)

Комментарий исходника

```
Returns the number of words in our storage
```

<a id="sym-1487612"></a>

## UE::Net::FNetBitArray::GetDataChecked

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 130 · function

```
const StorageWordType * UE::Net::FNetBitArray::GetDataChecked(uint32 MaxWordIterationCount) const
```

AST · строки 130–134

```
132 Вызывает checkf((int32)MaxWordIterationCount <= Storage.Num(), TEXT("MaxWordIterationCount (%u) is higher than this NetBitArray word count (%d). Out of Bounds memory access will occur."), MaxWordIterationCount, Storage.Num())
133 Возвращает Storage.GetData()
```

<a id="sym-1487613"></a>

## UE::Net::FNetBitArray::GetDataChecked

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 140 · function

```
StorageWordType * UE::Net::FNetBitArray::GetDataChecked(uint32 MaxWordIterationCount)
```

AST · строки 140–144

```
142 Вызывает checkf((int32)MaxWordIterationCount <= Storage.Num(), TEXT("MaxWordIterationCount (%u) is higher than this NetBitArray word count (%d). Out of Bounds memory access will occur."), MaxWordIterationCount, Storage.Num())
143 Возвращает Storage.GetData()
```

<a id="sym-1487614"></a>

## UE::Net::FNetBitArray::GetData

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 147 · function

```
const StorageWordType * UE::Net::FNetBitArray::GetData() const
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 147–147

```
147 Возвращает Storage.GetData()
```

<a id="sym-1487615"></a>

## UE::Net::FNetBitArray::GetData

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 150 · function

```
StorageWordType * UE::Net::FNetBitArray::GetData()
```

Возвращает результат Storage.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–150

```
150 Возвращает Storage.GetData()
```

<a id="sym-1487616"></a>

## UE::Net::FNetBitArray::GetWord

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 153 · function

```
StorageWordType UE::Net::FNetBitArray::GetWord(uint32 WordIndex) const
```

Границы Ctags · строки 153–157

```
155 Вызывает checkf(WordIndex < (uint32)Storage.Num(), TEXT("NetBitArray index out of bounds: %u / max %u"), WordIndex, Storage.Num())
156 Возвращает Storage.GetData()[WordIndex]
```

<a id="sym-1487617"></a>

## UE::Net::FNetBitArray::GetWord

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 160 · function

```
StorageWordType & UE::Net::FNetBitArray::GetWord(uint32 WordIndex)
```

Границы Ctags · строки 160–164

```
162 Вызывает checkf(WordIndex < (uint32)Storage.Num(), TEXT("NetBitArray index out of bounds: %u / max %u"), WordIndex, Storage.Num())
163 Возвращает Storage.GetData()[WordIndex]
```

<a id="sym-1487618"></a>

## UE::Net::FNetBitArray::Reset

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 168 · function

```
void UE::Net::FNetBitArray::Reset()
```

Передаёт управление ClearAllBits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает ClearAllBits()
```

<a id="sym-1487619"></a>

## UE::Net::FNetBitArray::ClearAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 171 · prototype

```
void UE::Net::FNetBitArray::ClearAllBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487763)

Комментарий исходника

```
Clear all bits in the array.
```

<a id="sym-1487620"></a>

## UE::Net::FNetBitArray::SetAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 174 · prototype

```
void UE::Net::FNetBitArray::SetAllBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487764)

Комментарий исходника

```
Sets all bits in the array, but clears padding bits.
```

<a id="sym-1487621"></a>

## UE::Net::FNetBitArray::IsBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 177 · function

```
bool UE::Net::FNetBitArray::IsBitSet(uint32 Index) const
```

Возвращает результат GetBit с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает GetBit(Index)
```

<a id="sym-1487622"></a>

## UE::Net::FNetBitArray::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 180 · prototype

```
bool UE::Net::FNetBitArray::IsAnyBitSet() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487765)

Комментарий исходника

```
Returns true if any bit is set in the bitset. Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487623"></a>

## UE::Net::FNetBitArray::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 183 · prototype

```
bool UE::Net::FNetBitArray::IsAnyBitSet(uint32 StartIndex,uint32 Count) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487766)

Комментарий исходника

```
Returns true if any bit is set in the specified range. The range will be clamped if needed.  Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487624"></a>

## UE::Net::FNetBitArray::IsNoBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 186 · prototype

```
bool UE::Net::FNetBitArray::IsNoBitSet() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487767)

Комментарий исходника

```
Returns true if no bit is set in the bitset. Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487625"></a>

## UE::Net::FNetBitArray::SetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 189 · prototype

```
void UE::Net::FNetBitArray::SetBit(uint32 Index)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487768)

Комментарий исходника

```
Set the bit with the specified index
```

<a id="sym-1487626"></a>

## UE::Net::FNetBitArray::SetBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 192 · prototype

```
void UE::Net::FNetBitArray::SetBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487769)

Комментарий исходника

```
Set the bit with the specified index to bValue
```

<a id="sym-1487627"></a>

## UE::Net::FNetBitArray::SetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 195 · prototype

```
void UE::Net::FNetBitArray::SetBits(uint32 StartIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487770)

Комментарий исходника

```
Set the bit with the specified index to bValue
```

<a id="sym-1487628"></a>

## UE::Net::FNetBitArray::ClearBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 198 · prototype

```
void UE::Net::FNetBitArray::ClearBits(uint32 StartIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487771)

Комментарий исходника

```
Clear the bits in the specified range
```

<a id="sym-1487629"></a>

## UE::Net::FNetBitArray::ClearBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 201 · prototype

```
void UE::Net::FNetBitArray::ClearBit(uint32 Index)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487772)

Комментарий исходника

```
Clear the bit with the specified index
```

<a id="sym-1487630"></a>

## UE::Net::FNetBitArray::OrBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 204 · prototype

```
void UE::Net::FNetBitArray::OrBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487774)

Комментарий исходника

```
Do an Or operation on the specified index
```

<a id="sym-1487631"></a>

## UE::Net::FNetBitArray::AndBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 207 · prototype

```
void UE::Net::FNetBitArray::AndBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487775)

Комментарий исходника

```
Do an And operation on the specified index
```

<a id="sym-1487632"></a>

## UE::Net::FNetBitArray::GetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 210 · prototype

```
bool UE::Net::FNetBitArray::GetBit(uint32 Index) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487773)

Комментарий исходника

```
Get the bit with the specified index
```

<a id="sym-1487633"></a>

## UE::Net::FNetBitArray::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 213 · prototype

```
uint32 UE::Net::FNetBitArray::FindFirstZero() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487776)

Комментарий исходника

```
Find first zero bit. Returns InvalidIndex if no zero bit was found
```

<a id="sym-1487634"></a>

## UE::Net::FNetBitArray::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 216 · prototype

```
uint32 UE::Net::FNetBitArray::FindFirstOne() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487777)

Комментарий исходника

```
Find first set bit. Returns InvalidIndex if no zero bit was found
```

<a id="sym-1487635"></a>

## UE::Net::FNetBitArray::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 219 · prototype

```
uint32 UE::Net::FNetBitArray::FindFirstZero(uint32 StartIndex) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487778)

Комментарий исходника

```
Find first zero bit starting from StartIndex. Returns InvalidIndex if no zero bit was found.
```

<a id="sym-1487636"></a>

## UE::Net::FNetBitArray::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 222 · prototype

```
uint32 UE::Net::FNetBitArray::FindFirstOne(uint32 StartIndex) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487779)

Комментарий исходника

```
Find first set bit starting from StartIndex. Returns InvalidIndex if no set bit was found.
```

<a id="sym-1487637"></a>

## UE::Net::FNetBitArray::FindLastZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 225 · prototype

```
uint32 UE::Net::FNetBitArray::FindLastZero() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487780)

Комментарий исходника

```
Find last zero bit. Returns InvalidIndex if no zero bit was found.
```

<a id="sym-1487638"></a>

## UE::Net::FNetBitArray::FindLastOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 228 · prototype

```
uint32 UE::Net::FNetBitArray::FindLastOne() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487781)

Комментарий исходника

```
Find last set bit. Returns InvalidIndex if no set bit was found.
```

<a id="sym-1487639"></a>

## UE::Net::FNetBitArray::ToString

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 231 · prototype

```
FString UE::Net::FNetBitArray::ToString() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486896)

Комментарий исходника

```
Only prints the amount of set bits in the array. @see FNetBitArrayPrinter for more print options
```

<a id="sym-1487640"></a>

## UE::Net::FNetBitArray::GetSetBitIndices

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 244 · prototype

```
uint32 UE::Net::FNetBitArray::GetSetBitIndices(uint32 StartIndex,uint32 Count,uint32 * OutIndices,uint32 OutIndicesCapacity) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487782)

Комментарий исходника

```
Retrieves set bits in the provided range and returns how many indices were written to OutIndices.
If OutIndices is filled to its capacity the search for set bits will end. OutIndices may be modified
beyond the returned count but within the capacity.

@param StartIndex Which bit index to start searching for set bits.
@param Count How many bits to check. The count will be clamped to number of bits in the array so you can pass ~0U to check all bits.
@param OutIndices Where to store the indices of the set bits. Indices with lower numbers will be stored first.
@param OutIndicesCapacity How many indices can be stored in OutIndices.
@returns Number of indices OutIndices was populated with.
```

<a id="sym-1487641"></a>

## UE::Net::FNetBitArray::CountSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 247 · prototype

```
uint32 UE::Net::FNetBitArray::CountSetBits(uint32 StartIndex=0,uint32 Count=~0U) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487783)

Комментарий исходника

```
Counts the number of set bits in this array in the provided range.
```

<a id="sym-1487642"></a>

## UE::Net::FNetBitArray::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 250 · prototype

```
void UE::Net::FNetBitArray::Copy(const FNetBitArray & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487784)

Комментарий исходника

```
Copy bits from other bit array. The other array must have the same bit count.
```

<a id="sym-1487643"></a>

## UE::Net::FNetBitArray::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 251 · prototype

```
void UE::Net::FNetBitArray::Copy(const FNetBitArrayView & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487785)

<a id="sym-1487644"></a>

## UE::Net::FNetBitArray::Set

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 261 · prototype

```
void UE::Net::FNetBitArray::Set(const FNetBitArray & First,WordOpFunctor && WordOp,const FNetBitArray & Second)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487786)

Комментарий исходника

```
Overwrite this bit array with the result of a word operation from two other arrays

@param First The first bit array to pass in the word operation
@param WordOp The operation to perform on the two bit arrays
@param Second The second bit array to pass in the word operation
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487645"></a>

## UE::Net::FNetBitArray::Combine

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 270 · prototype

```
void UE::Net::FNetBitArray::Combine(const FNetBitArray & Other,WordOpFunctor && WordOp)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487787)

Комментарий исходника

```
Combine this array with another array using a word operation functor. Bit counts need to match.

@param Other The other array to combine with.
@param WordOpFunctor The operation to perform for each word to combine. Signature is StorageWordType(StorageWordType ThisWord, StorageWordType OtherWord).
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487646"></a>

## UE::Net::FNetBitArray::CombineMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 282 · prototype

```
void UE::Net::FNetBitArray::CombineMultiple(WordOpFunctor1 && Op,const FNetBitArray & ArrayA,WordOpFunctor2 && Op2,const FNetBitArray & ArrayB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487788)

Комментарий исходника

```
Combine this array with the result of a bitwise operation of two other arrays.
eg: ThisArray = ThisArray Op (ArrayA Op2 ArrayB)

@param Op Operation to execute on the word of this array and the result of the operation on the two other arrays
@param ArrayA The first bit array to execute the other operation on
@param Op2 The operation to execute on the word of the read-only array passed in parameter
@param ArrayB The second bit array to execute the other operation on
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487647"></a>

## UE::Net::FNetBitArray::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 286 · prototype

```
void UE::Net::FNetBitArray::ForAllSetBits(T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487789)

Комментарий исходника

```
Iterate over all set bits and invoke functor with signature void(uint32 BitIndex).
```

<a id="sym-1487648"></a>

## UE::Net::FNetBitArray::ForAllSetBitsInRange

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 290 · prototype

```
void UE::Net::FNetBitArray::ForAllSetBitsInRange(const uint32 StartBit,const uint32 EndBit,T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487790)

Комментарий исходника

```
Iterate over all set bits and invoke functor with signature void(uint32 BitIndex). EndBit is clamped to the the number of bits in the array minus one.
```

<a id="sym-1487649"></a>

## UE::Net::FNetBitArray::ForAllUnsetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 294 · prototype

```
void UE::Net::FNetBitArray::ForAllUnsetBits(T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487791)

Комментарий исходника

```
Iterate over all the zero bits and invoke functor with signature void(uint32 BitIndex).
```

<a id="sym-1487650"></a>

## UE::Net::FNetBitArray::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 298 · prototype

```
void UE::Net::FNetBitArray::ForAllSetBits(const FNetBitArray & A,const FNetBitArray & B,T && WordOpFunctor,V && Functor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487792)

Комментарий исходника

```
Iterate over all words and execute Functor, with signature void(uint32 BitIndex), for all set bits after executing WordOpFunctor
```

<a id="sym-1487651"></a>

## UE::Net::FNetBitArray::ForAllSetBitsMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 302 · prototype

```
void UE::Net::FNetBitArray::ForAllSetBitsMultiple(const FNetBitArray & A,WordOpFunctor1 && Op1,const FNetBitArray & B,WordOpFunctor2 && Op2,const FNetBitArray & C,UserFunctor && Functor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487793)

Комментарий исходника

```
Call the functor for every bit still set after the following operation: "A Op1 (B Op2 C)"
```

<a id="sym-1487652"></a>

## UE::Net::FNetBitArray::ForAllExclusiveBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 306 · prototype

```
void UE::Net::FNetBitArray::ForAllExclusiveBits(const FNetBitArray & A,const FNetBitArray & B,T && FunctorA,V && FunctorB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487794)

Комментарий исходника

```
Compare two BitArrays bit by bit and invoke FunctorA(BitIndex) for bits set only in array A and invoke FunctorB(BitIndex) for bits set only in array B.
```

<a id="sym-1487653"></a>

## UE::Net::FNetBitArray::ForAllExclusiveBitsByPredicate

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 310 · prototype

```
void UE::Net::FNetBitArray::ForAllExclusiveBitsByPredicate(const FNetBitArray & A,const FNetBitArray & B,T && FunctorA,V && FunctorB,Predicate && Pred)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487795)

Комментарий исходника

```
Compare two BitArrays bit by bit. Where they differ and Predicate(BitIndex) returns true FunctorA(BitIndex) is invoked for bits set only in array A and FunctorB(BitIndex) is invoked for bits set only in array B.
```

<a id="sym-1487654"></a>

## UE::Net::FNetBitArray::begin

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 316 · prototype

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArray::begin() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487797)

Комментарий исходника

```
DO NOT USE DIRECTLY
Range-based for loop support iterating over set bits and returning the index to the set bit.
```

<a id="sym-1487655"></a>

## UE::Net::FNetBitArray::end

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 317 · prototype

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArray::end() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487798)

<a id="sym-1487656"></a>

## UE::Net::FNetBitArray::GetLastWordMask

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 320 · function

```
StorageWordType UE::Net::FNetBitArray::GetLastWordMask() const
```

AST · строки 320–320

```
320 Возвращает (~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1)))
```

<a id="sym-1487657"></a>

## UE::Net::FNetBitArray::ClearPaddingBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 321 · prototype

```
void UE::Net::FNetBitArray::ClearPaddingBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487796)

<a id="sym-1487658"></a>

## UE::Net::FNetBitArray::Reserve

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 324 · prototype

```
void UE::Net::FNetBitArray::Reserve(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487755)

Комментарий исходника

```
Sets a new size but doesn't initialize the contents with zero'd memory.
```

<a id="sym-1487659"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 341 · prototype

```
UE::Net::FNetBitArrayView::FNetBitArrayView()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487800)

Комментарий исходника

```
Constructor will produce a valid but empty bitarray.
```

<a id="sym-1487660"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 344 · prototype

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn,const ENoResetNoValidateType)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487801)

Комментарий исходника

```
Construct NetBitArray from external storage. Storage must be large enough to fit given the BitCount. No clearing of storage and no validation that padding bits are cleared.
```

<a id="sym-1487661"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 346 · prototype

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn,const EResetOnInitType)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487802)

Комментарий исходника

```
Construct NetBitArray from external storage. Storage must be large enough to fit given the BitCount. Clears the entire storage.
```

<a id="sym-1487662"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 348 · prototype

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487803)

Комментарий исходника

```
Construct NetBitArray from external storage. Storage must be large enough to fit given the BitCount. Validates that padding bits are cleared.
```

<a id="sym-1487663"></a>

## UE::Net::FNetBitArrayView::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 351 · prototype

```
bool UE::Net::FNetBitArrayView::operator ==(const FNetBitArrayView & Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487804)

Комментарий исходника

```
Return true if equal including BitCount and padding bits
```

<a id="sym-1487664"></a>

## UE::Net::FNetBitArrayView::IsBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 354 · function

```
bool UE::Net::FNetBitArrayView::IsBitSet(uint32 Index) const
```

Возвращает результат GetBit с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–354

```
354 Возвращает GetBit(Index)
```

<a id="sym-1487665"></a>

## UE::Net::FNetBitArrayView::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 357 · prototype

```
bool UE::Net::FNetBitArrayView::IsAnyBitSet() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487805)

Комментарий исходника

```
Returns true if any bit is set in the bitset Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487666"></a>

## UE::Net::FNetBitArrayView::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 360 · prototype

```
bool UE::Net::FNetBitArrayView::IsAnyBitSet(uint32 StartIndex,uint32 Count) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487806)

Комментарий исходника

```
Returns true if any bit is set in the specified range. The range will be clamped if needed. Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487667"></a>

## UE::Net::FNetBitArrayView::IsNoBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 363 · prototype

```
bool UE::Net::FNetBitArrayView::IsNoBitSet() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487807)

Комментарий исходника

```
Returns true if no bit is set in the bitset. Note: Padding bits in storage are expected to be zero.
```

<a id="sym-1487668"></a>

## UE::Net::FNetBitArrayView::Reset

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 367 · function

```
void UE::Net::FNetBitArrayView::Reset()
```

Передаёт управление ClearAllBits без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 367–367

```
367 Вызывает ClearAllBits()
```

<a id="sym-1487669"></a>

## UE::Net::FNetBitArrayView::ClearAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 370 · prototype

```
void UE::Net::FNetBitArrayView::ClearAllBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487808)

Комментарий исходника

```
Clear all bits to zero
```

<a id="sym-1487670"></a>

## UE::Net::FNetBitArrayView::ClearPaddingBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 373 · prototype

```
void UE::Net::FNetBitArrayView::ClearPaddingBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487809)

Комментарий исходника

```
All padding bits will be set to zero
```

<a id="sym-1487671"></a>

## UE::Net::FNetBitArrayView::SetAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 376 · prototype

```
void UE::Net::FNetBitArrayView::SetAllBits()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487810)

Комментарий исходника

```
Set all bits, padding bits will be zeroed
```

<a id="sym-1487672"></a>

## UE::Net::FNetBitArrayView::SetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 379 · prototype

```
void UE::Net::FNetBitArrayView::SetBit(uint32 Index)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487813)

Комментарий исходника

```
Set the bit with the specified index
```

<a id="sym-1487673"></a>

## UE::Net::FNetBitArrayView::SetBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 382 · prototype

```
void UE::Net::FNetBitArrayView::SetBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487814)

Комментарий исходника

```
Set the bit with the specified index to bValue
```

<a id="sym-1487674"></a>

## UE::Net::FNetBitArrayView::SetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 385 · prototype

```
void UE::Net::FNetBitArrayView::SetBits(uint32 StartIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487815)

Комментарий исходника

```
Set the bits in the specified range to true
```

<a id="sym-1487675"></a>

## UE::Net::FNetBitArrayView::ClearBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 388 · prototype

```
void UE::Net::FNetBitArrayView::ClearBits(uint32 StartIndex,uint32 Count)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487816)

Комментарий исходника

```
Clear the bits in the specified range
```

<a id="sym-1487676"></a>

## UE::Net::FNetBitArrayView::ClearBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 391 · prototype

```
void UE::Net::FNetBitArrayView::ClearBit(uint32 Index) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487817)

Комментарий исходника

```
Clear the bit with the specified index
```

<a id="sym-1487677"></a>

## UE::Net::FNetBitArrayView::GetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 394 · prototype

```
bool UE::Net::FNetBitArrayView::GetBit(uint32 Index) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487818)

Комментарий исходника

```
Get the bit with the specified index
```

<a id="sym-1487678"></a>

## UE::Net::FNetBitArrayView::OrBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 397 · prototype

```
void UE::Net::FNetBitArrayView::OrBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487819)

Комментарий исходника

```
Do an Or operation on the specified index
```

<a id="sym-1487679"></a>

## UE::Net::FNetBitArrayView::AndBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 400 · prototype

```
void UE::Net::FNetBitArrayView::AndBitValue(uint32 Index,bool bValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487820)

Комментарий исходника

```
Do an And operation on the specified index
```

<a id="sym-1487680"></a>

## UE::Net::FNetBitArrayView::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 403 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindFirstZero() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487821)

Комментарий исходника

```
Find first zero bit. Returns InvalidIndex if no zero bit was found
```

<a id="sym-1487681"></a>

## UE::Net::FNetBitArrayView::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 406 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindFirstOne() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487822)

Комментарий исходника

```
Find first set bit. Returns InvalidIndex if no zero bit was found
```

<a id="sym-1487682"></a>

## UE::Net::FNetBitArrayView::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 409 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindFirstZero(uint32 StartIndex) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487823)

Комментарий исходника

```
Find first zero bit starting from StartIndex. Returns InvalidIndex if no zero bit was found.
```

<a id="sym-1487683"></a>

## UE::Net::FNetBitArrayView::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 412 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindFirstOne(uint32 StartIndex) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487824)

Комментарий исходника

```
Find first set bit starting from StartIndex. Returns InvalidIndex if no set bit was found.
```

<a id="sym-1487684"></a>

## UE::Net::FNetBitArrayView::FindLastZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 415 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindLastZero() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487825)

Комментарий исходника

```
Find last zero bit. Returns InvalidIndex if no zero bit was found.
```

<a id="sym-1487685"></a>

## UE::Net::FNetBitArrayView::FindLastOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 418 · prototype

```
uint32 UE::Net::FNetBitArrayView::FindLastOne() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487826)

Комментарий исходника

```
Find last set bit. Returns InvalidIndex if no set bit was found.
```

<a id="sym-1487686"></a>

## UE::Net::FNetBitArrayView::GetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 421 · prototype

```
uint32 UE::Net::FNetBitArrayView::GetNumBits() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487828)

Комментарий исходника

```
Returns the number of bits
```

<a id="sym-1487687"></a>

## UE::Net::FNetBitArrayView::GetNumWords

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 424 · prototype

```
uint32 UE::Net::FNetBitArrayView::GetNumWords() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487827)

Комментарий исходника

```
Returns the number of words in our storage
```

<a id="sym-1487688"></a>

## UE::Net::FNetBitArrayView::GetDataChecked

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 430 · function

```
const StorageWordType * UE::Net::FNetBitArrayView::GetDataChecked(uint32 MaxWordIterationCount) const
```

AST · строки 430–434

```
432 Вызывает checkf(MaxWordIterationCount <= WordCount, TEXT("MaxWordIterationCount (%u) is higher than this NetBitArrayView word count (%u). Out of Bounds memory access will occur."), MaxWordIterationCount, WordCount)
433 Возвращает Storage
```

<a id="sym-1487689"></a>

## UE::Net::FNetBitArrayView::GetDataChecked

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 440 · function

```
StorageWordType * UE::Net::FNetBitArrayView::GetDataChecked(uint32 MaxWordIterationCount)
```

AST · строки 440–444

```
442 Вызывает checkf(MaxWordIterationCount <= WordCount, TEXT("MaxWordIterationCount (%u) is higher than this NetBitArrayView word count (%u). Out of Bounds memory access will occur."), MaxWordIterationCount, WordCount)
443 Возвращает Storage
```

<a id="sym-1487690"></a>

## UE::Net::FNetBitArrayView::GetData

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 447 · function

```
const StorageWordType * UE::Net::FNetBitArrayView::GetData() const
```

Границы Ctags · строки 447–447

```
447 Возвращает Storage
```

<a id="sym-1487691"></a>

## UE::Net::FNetBitArrayView::GetData

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 450 · function

```
StorageWordType * UE::Net::FNetBitArrayView::GetData()
```

Границы Ctags · строки 450–450

```
450 Возвращает Storage
```

<a id="sym-1487692"></a>

## UE::Net::FNetBitArrayView::GetWord

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 453 · function

```
StorageWordType UE::Net::FNetBitArrayView::GetWord(uint32 WordIndex) const
```

AST · строки 453–457

```
455 Вызывает checkf(WordIndex < WordCount, TEXT("NetBitArrayView index out of bounds: %u / max %u"), WordIndex, WordCount)
456 Возвращает Storage[WordIndex]
```

<a id="sym-1487693"></a>

## UE::Net::FNetBitArrayView::GetWord

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 460 · function

```
StorageWordType & UE::Net::FNetBitArrayView::GetWord(uint32 WordIndex)
```

Границы Ctags · строки 460–464

```
462 Вызывает checkf(WordIndex < WordCount, TEXT("NetBitArrayView index out of bounds: %u / max %u"), WordIndex, WordCount)
463 Возвращает Storage[WordIndex]
```

<a id="sym-1487694"></a>

## UE::Net::FNetBitArrayView::ToString

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 467 · prototype

```
FString UE::Net::FNetBitArrayView::ToString() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486897)

Комментарий исходника

```
Only prints the amount of set bits in the array. @see FNetBitArrayPrinter for more print options
```

<a id="sym-1487695"></a>

## UE::Net::FNetBitArrayView::GetSetBitIndices

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 480 · prototype

```
uint32 UE::Net::FNetBitArrayView::GetSetBitIndices(uint32 StartIndex,uint32 Count,uint32 * OutIndices,uint32 OutIndicesCapacity) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487829)

Комментарий исходника

```
Retrieves set bits in the provided range and returns how many indices were written to OutIndices.
If OutIndices is filled to its capacity the search for set bits will end. OutIndices may be modified
beyond the returned count but within the capacity.

@param StartIndex Which bit index to start searching for set bits.
@param Count How many bits to check. The count will be clamped to number of bits in the array so you can pass ~0U to check all bits.
@param OutIndices Where to store the indices of the set bits. Indices with lower numbers will be stored first.
@param OutIndicesCapacity How many indices can be stored in OutIndices.
@returns Number of indices OutIndices was populated with.
```

<a id="sym-1487696"></a>

## UE::Net::FNetBitArrayView::CountSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 483 · prototype

```
uint32 UE::Net::FNetBitArrayView::CountSetBits(uint32 StartIndex=0,uint32 Count=~0U) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487830)

Комментарий исходника

```
Counts the number of set bits in this array in the provided range.
```

<a id="sym-1487697"></a>

## UE::Net::FNetBitArrayView::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 486 · prototype

```
void UE::Net::FNetBitArrayView::Copy(const FNetBitArrayView & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487811)

Комментарий исходника

```
Copy bits from other bit array. The other array must have the same bit count.
```

<a id="sym-1487698"></a>

## UE::Net::FNetBitArrayView::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 487 · prototype

```
void UE::Net::FNetBitArrayView::Copy(const FNetBitArray & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487812)

<a id="sym-1487699"></a>

## UE::Net::FNetBitArrayView::Set

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 497 · prototype

```
void UE::Net::FNetBitArrayView::Set(const FNetBitArrayView & First,WordOpFunctor && WordOp,const FNetBitArrayView & Second)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487831)

Комментарий исходника

```
Overwrite this bit array with the result of a word operation from two other arrays

@param First The first bit array to pass in the word operation
@param WordOp The operation to perform on the two bit arrays
@param Second The second bit array to pass in the word operation
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487700"></a>

## UE::Net::FNetBitArrayView::Combine

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 506 · prototype

```
void UE::Net::FNetBitArrayView::Combine(const FNetBitArrayView & Other,WordOpFunctor && WordOp)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487832)

Комментарий исходника

```
Combine this array with another array using a word operation functor. Bit counts need to match.

@param Other The other array to combine with.
@param WordOpFunctor The operation to perform for each word to combine. Signature is StorageWordType(StorageWordType ThisWord, StorageWordType OtherWord).
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487701"></a>

## UE::Net::FNetBitArrayView::CombineMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 518 · prototype

```
void UE::Net::FNetBitArrayView::CombineMultiple(WordOpFunctor1 && Op,const FNetBitArrayView & ArrayA,WordOpFunctor2 && Op2,const FNetBitArrayView & ArrayB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487833)

Комментарий исходника

```
Combine this array with the result of a bitwise operation of two other arrays.
eg: ThisArray = ThisArray Op (ArrayA Op2 ArrayB)

@param Op Operation to execute on the word of this array and the result of the operation on the two other arrays
@param ArrayA The first bit array to execute the other operation on
@param Op2 The operation to execute on the word of the read-only array passed in parameter
@param ArrayB The second bit array to execute the other operation on
@see FNetBitArrayHelper::AndOp, FNetBitArrayHelper::AndNotOp, FNetBitArrayHelper::OrOp, FNetBitArrayHelper::XorOp
```

<a id="sym-1487702"></a>

## UE::Net::FNetBitArrayView::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 522 · prototype

```
void UE::Net::FNetBitArrayView::ForAllSetBits(T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487834)

Комментарий исходника

```
Iterate over all set bits and invoke functor with signature void(uint32 BitIndex).
```

<a id="sym-1487703"></a>

## UE::Net::FNetBitArrayView::ForAllSetBitsInRange

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 526 · prototype

```
void UE::Net::FNetBitArrayView::ForAllSetBitsInRange(const uint32 StartBit,const uint32 EndBit,T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487835)

Комментарий исходника

```
Iterate over all set bits from StartBit to EndBit (inclusive) and invoke functor with signature void(uint32 BitIndex). EndBit is clamped to the the number of bits in the array minus one.
```

<a id="sym-1487704"></a>

## UE::Net::FNetBitArrayView::ForAllUnsetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 530 · prototype

```
void UE::Net::FNetBitArrayView::ForAllUnsetBits(T && Functor) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487836)

Комментарий исходника

```
Iterate over all the zero bits and invoke functor with signature void(uint32 BitIndex).
```

<a id="sym-1487705"></a>

## UE::Net::FNetBitArrayView::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 534 · prototype

```
void UE::Net::FNetBitArrayView::ForAllSetBits(const FNetBitArrayView & A,const FNetBitArrayView & B,T && WordOpFunctor,V && Functor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487837)

Комментарий исходника

```
Iterate over all words and execute Functor, with signature void(uint32 BitIndex), for all set bits after executing WordOpFunctor
```

<a id="sym-1487706"></a>

## UE::Net::FNetBitArrayView::ForAllSetBitsMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 538 · prototype

```
void UE::Net::FNetBitArrayView::ForAllSetBitsMultiple(const FNetBitArrayView & A,WordOpFunctor1 && Op1,const FNetBitArrayView & B,WordOpFunctor2 && Op2,const FNetBitArrayView & C,UserFunctor && Functor)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487838)

Комментарий исходника

```
Call the functor for every bit still set after the following operation: "A Op1 (B Op2 C)"
```

<a id="sym-1487707"></a>

## UE::Net::FNetBitArrayView::ForAllExclusiveBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 542 · prototype

```
void UE::Net::FNetBitArrayView::ForAllExclusiveBits(const FNetBitArrayView & A,const FNetBitArrayView & B,T && FunctorA,V && FunctorB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487839)

Комментарий исходника

```
Compare two BitArrays bit by bit and invoke FunctorA(BitIndex) for bits set only in array A and invoke FunctorB(BitIndex) for bits set only in array B.
```

<a id="sym-1487708"></a>

## UE::Net::FNetBitArrayView::ForAllExclusiveBitsByPredicate

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 546 · prototype

```
void UE::Net::FNetBitArrayView::ForAllExclusiveBitsByPredicate(const FNetBitArrayView & A,const FNetBitArrayView & B,T && FunctorA,V && FunctorB,Predicate && Pred)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487840)

Комментарий исходника

```
Compare two BitArrays bit by bit. Where they differ and Predicate(BitIndex) returns true FunctorA(BitIndex) is invoked for bits set only in array A and FunctorB(BitIndex) is invoked for bits set only in array B.
```

<a id="sym-1487709"></a>

## UE::Net::FNetBitArrayView::CalculateRequiredWordCount

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 548 · prototype

```
uint32 UE::Net::FNetBitArrayView::CalculateRequiredWordCount(uint32 BitCount)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487799)

<a id="sym-1487710"></a>

## UE::Net::FNetBitArrayView::begin

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 554 · prototype

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArrayView::begin() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487841)

Комментарий исходника

```
DO NOT USE DIRECTLY
Range-based for loop support iterating over set bits and returning the index to the set bit.
```

<a id="sym-1487711"></a>

## UE::Net::FNetBitArrayView::end

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 555 · prototype

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArrayView::end() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487842)

<a id="sym-1487712"></a>

## UE::Net::FNetBitArrayView::GetLastWordMask

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 558 · function

```
StorageWordType UE::Net::FNetBitArrayView::GetLastWordMask() const
```

AST · строки 558–558

```
558 Возвращает (~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1)))
```

<a id="sym-1487713"></a>

## UE::Net::FNetBitArrayHelper::GetLastWordMask

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 579 · function

```
StorageWordType UE::Net::FNetBitArrayHelper::GetLastWordMask(uint32 BitCount)
```

AST · строки 579–582

```
581 Возвращает (~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1)))
```

<a id="sym-1487714"></a>

## UE::Net::FNetBitArrayHelper::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 584 · function

```
bool UE::Net::FNetBitArrayHelper::IsAnyBitSet(const StorageWordType * Storage,const uint32 WordCount)
```

AST · строки 584–595

```
586 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
588   Если (Storage[WordIt])
590     Возвращает true
594 Возвращает false
```

<a id="sym-1487715"></a>

## UE::Net::FNetBitArrayHelper::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 597 · function

```
bool UE::Net::FNetBitArrayHelper::IsAnyBitSet(const StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count)
```

AST · строки 597–626

```
600 Если ((Count == 0) | (StartIndex >= BitCount))
602   Возвращает false
605 Объявляет — const uint32 EndIndex = static_cast<uint32>(FPlatformMath::Min(uint64(StartIndex) + Count - 1U, uint64(BitCount) - 1U));
606 Объявляет — const uint32 WordStartIt = StartIndex / WordBitCount;
607 Объявляет — StorageWordType StartWordMask = (~StorageWordType(0) << (StartIndex & (WordBitCount - 1)));
608 Объявляет — const uint32 WordEndIt = EndIndex / WordBitCount;
609 Объявляет — const StorageWordType EndWordMask = (~StorageWordType(0) >> (~EndIndex & (WordBitCount - 1)));
611 Цикл — for (uint32 WordIt = WordStartIt; WordIt <= WordEndIt; ++WordIt)
614   Объявляет — const bool bIsEndWord = (WordIt == WordEndIt);
615   Объявляет — const StorageWordType WordMask = StartWordMask & (bIsEndWord ? EndWordMask : ~StorageWordType(0));
617   Записывает в StartWordMask значение ~StorageWordType(0)
619   Если (Storage[WordIt] & WordMask)
621     Возвращает true
625 Возвращает false
```

<a id="sym-1487716"></a>

## UE::Net::FNetBitArrayHelper::SetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 628 · function

```
void UE::Net::FNetBitArrayHelper::SetBits(StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count)
```

AST · строки 628–648

```
630 Вызывает UE_NETBITARRAY_CHECK((Count > 0) & (StartIndex < BitCount))
632 Объявляет — const uint32 EndIndex = static_cast<uint32>(FPlatformMath::Min(uint64(StartIndex) + Count - 1U, uint64(BitCount) - 1U));
633 Объявляет — const uint32 WordStartIt = StartIndex / WordBitCount;
634 Объявляет — StorageWordType StartWordMask = (~StorageWordType(0) << (StartIndex & (WordBitCount - 1)));
635 Объявляет — const uint32 WordEndIt = EndIndex / WordBitCount;
636 Объявляет — const StorageWordType EndWordMask = (~StorageWordType(0) >> (~EndIndex & (WordBitCount - 1)));
638 Цикл — for (uint32 WordIt = WordStartIt; WordIt <= WordEndIt; ++WordIt)
641   Объявляет — const bool bIsEndWord = (WordIt == WordEndIt);
642   Объявляет — const StorageWordType WordMask = StartWordMask & (bIsEndWord ? EndWordMask : ~StorageWordType(0));
644   Записывает в StartWordMask значение ~StorageWordType(0)
646   Обновляет Storage[WordIt] операцией |= с ~StorageWordType(0) & WordMask
```

<a id="sym-1487717"></a>

## UE::Net::FNetBitArrayHelper::ClearBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 650 · function

```
void UE::Net::FNetBitArrayHelper::ClearBits(StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count)
```

AST · строки 650–670

```
652 Вызывает UE_NETBITARRAY_CHECK((Count > 0) & (StartIndex < BitCount))
654 Объявляет — const uint32 EndIndex = static_cast<uint32>(FPlatformMath::Min(uint64(StartIndex) + Count - 1U, uint64(BitCount) - 1U));
655 Объявляет — const uint32 WordStartIt = StartIndex / WordBitCount;
656 Объявляет — StorageWordType StartWordMask = (~StorageWordType(0) << (StartIndex & (WordBitCount - 1)));
657 Объявляет — const uint32 WordEndIt = EndIndex / WordBitCount;
658 Объявляет — const StorageWordType EndWordMask = (~StorageWordType(0) >> (~EndIndex & (WordBitCount - 1)));
660 Цикл — for (uint32 WordIt = WordStartIt; WordIt <= WordEndIt; ++WordIt)
663   Объявляет — const bool bIsEndWord = (WordIt == WordEndIt);
664   Объявляет — const StorageWordType WordMask = StartWordMask & (bIsEndWord ? EndWordMask : ~StorageWordType(0));
666   Записывает в StartWordMask значение ~StorageWordType(0)
668   Записывает в Storage[WordIt] значение Storage[WordIt] & ~WordMask
```

<a id="sym-1487718"></a>

## UE::Net::FNetBitArrayHelper::SetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 672 · function

```
void UE::Net::FNetBitArrayHelper::SetBit(StorageWordType * Storage,const uint32 BitCount,const uint32 Index)
```

AST · строки 672–680

```
674 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
676 Объявляет — const SIZE_T WordIndex = Index/WordBitCount;
677 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
679 Обновляет Storage[WordIndex] операцией |= с WordMask
```

<a id="sym-1487719"></a>

## UE::Net::FNetBitArrayHelper::SetBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 682 · function

```
void UE::Net::FNetBitArrayHelper::SetBitValue(StorageWordType * Storage,const uint32 BitCount,const uint32 Index,const bool bValue)
```

AST · строки 682–691

```
684 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
686 Объявляет — const SIZE_T WordIndex = Index/WordBitCount;
687 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
688 Объявляет — const StorageWordType ValueMask = bValue ? WordMask : StorageWordType(0);
690 Записывает в Storage[WordIndex] значение (Storage[WordIndex] & ~WordMask) | ValueMask
```

<a id="sym-1487720"></a>

## UE::Net::FNetBitArrayHelper::ClearBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 693 · function

```
void UE::Net::FNetBitArrayHelper::ClearBit(StorageWordType * Storage,const uint32 BitCount,const uint32 Index)
```

AST · строки 693–701

```
695 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
697 Объявляет — const SIZE_T WordIndex = Index/WordBitCount;
698 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
700 Обновляет Storage[WordIndex] операцией &= с ~WordMask
```

<a id="sym-1487721"></a>

## UE::Net::FNetBitArrayHelper::GetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 703 · function

```
bool UE::Net::FNetBitArrayHelper::GetBit(const StorageWordType * Storage,const uint32 BitCount,const uint32 Index)
```

AST · строки 703–711

```
705 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
707 Объявляет — const SIZE_T WordIndex = Index/WordBitCount;
708 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
710 Возвращает (Storage[WordIndex] & WordMask) != 0u
```

<a id="sym-1487722"></a>

## UE::Net::FNetBitArrayHelper::OrBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 713 · function

```
void UE::Net::FNetBitArrayHelper::OrBitValue(StorageWordType * Storage,const uint32 BitCount,const uint32 Index,const bool bValue)
```

AST · строки 713–722

```
715 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
717 Объявляет — const SIZE_T WordIndex = Index / WordBitCount;
718 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
719 Объявляет — const StorageWordType ValueMask = bValue ? WordMask : StorageWordType(0);
721 Записывает в Storage[WordIndex] значение Storage[WordIndex] | ValueMask
```

<a id="sym-1487723"></a>

## UE::Net::FNetBitArrayHelper::AndBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 724 · function

```
void UE::Net::FNetBitArrayHelper::AndBitValue(StorageWordType * Storage,const uint32 BitCount,const uint32 Index,const bool bValue)
```

AST · строки 724–733

```
726 Вызывает UE_NETBITARRAY_CHECK(Index < BitCount)
728 Объявляет — const SIZE_T WordIndex = Index / WordBitCount;
729 Объявляет — const StorageWordType WordMask = (StorageWordType(1) << (Index & (WordBitCount - 1)));
730 Объявляет — const StorageWordType ValueMask = bValue ? ~StorageWordType(0) : ~WordMask;
732 Записывает в Storage[WordIndex] значение Storage[WordIndex] & ValueMask
```

<a id="sym-1487724"></a>

## UE::Net::FNetBitArrayHelper::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 735 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindFirstZero(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount)
```

AST · строки 735–749

```
737 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
739   Объявляет — const StorageWordType Word = Storage[WordIt];
740   Если (Word != StorageWordType(~StorageWordType(0)))
742     Объявляет — const uint32 Index = CurrentBitIndex + FPlatformMath::CountTrailingZeros(~Word);
744     Возвращает (Index < BitCount ? Index : FNetBitArrayBase::InvalidIndex)
748 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487725"></a>

## UE::Net::FNetBitArrayHelper::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 751 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindFirstOne(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount)
```

AST · строки 751–765

```
753 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
755   Объявляет — const StorageWordType Word = Storage[WordIt];
756   Если (Word != 0)
758     Объявляет — const uint32 Index = CurrentBitIndex + FPlatformMath::CountTrailingZeros(Word);
760     Возвращает (Index < BitCount ? Index : FNetBitArrayBase::InvalidIndex)
764 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487726"></a>

## UE::Net::FNetBitArrayHelper::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 767 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindFirstZero(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount,const uint32 StartIndex)
```

AST · строки 767–785

```
770 Объявляет — uint32 CurrentBitIndex = StartIndex & ~(WordBitCount - 1U);
771 Объявляет — uint32 WordMask = ~(~0U << (StartIndex & (WordBitCount - 1U)));
772 Цикл — for (uint32 WordIt = StartIndex/WordBitCount; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
774   Объявляет — const StorageWordType Word = Storage[WordIt] | WordMask;
775   Записывает в WordMask значение 0U
776   Если (Word != StorageWordType(~StorageWordType(0)))
778     Объявляет — const uint32 Index = CurrentBitIndex + FPlatformMath::CountTrailingZeros(~Word);
780     Возвращает (Index < BitCount ? Index : FNetBitArrayBase::InvalidIndex)
784 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487727"></a>

## UE::Net::FNetBitArrayHelper::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 787 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindFirstOne(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount,const uint32 StartIndex)
```

AST · строки 787–806

```
789 Объявляет — uint32 CurrentBitIndex = StartIndex & ~(WordBitCount - 1U);
791 Объявляет — uint32 WordMask = ~0U << (StartIndex & (WordBitCount - 1U));
792 Цикл — for (uint32 WordIt = StartIndex/WordBitCount; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
794   Объявляет — const StorageWordType Word = Storage[WordIt] & WordMask;
796   Записывает в WordMask значение ~0U
797   Если (Word != 0)
799     Объявляет — const uint32 Index = CurrentBitIndex + FPlatformMath::CountTrailingZeros(Word);
801     Возвращает (Index < BitCount ? Index : FNetBitArrayBase::InvalidIndex)
805 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487728"></a>

## UE::Net::FNetBitArrayHelper::FindLastZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 808 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindLastZero(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount)
```

AST · строки 808–828

```
810 Объявляет — StorageWordType WordMask = GetLastWordMask(BitCount);
812 Цикл — for (uint32 WordIt = WordCount; WordIt > 0; )
814   Операция — --WordIt
815   Объявляет — const StorageWordType Word = Storage[WordIt];
816   Если (Word != WordMask)
818     Объявляет — const uint32 BitOffset = WordIt*WordBitCount;
819     Объявляет — const uint32 Index = BitOffset + WordBitCount - 1U - FPlatformMath::CountLeadingZeros(~Word & WordMask);
821     Возвращает (Index < BitCount ? Index : FNetBitArrayBase::InvalidIndex)
824   Записывает в WordMask значение StorageWordType(~StorageWordType(0))
827 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487729"></a>

## UE::Net::FNetBitArrayHelper::FindLastOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 830 · function

```
uint32 UE::Net::FNetBitArrayHelper::FindLastOne(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount)
```

AST · строки 830–845

```
832 Цикл — for (uint32 WordIt = WordCount; WordIt > 0; )
834   Операция — --WordIt
835   Объявляет — const StorageWordType Word = Storage[WordIt];
836   Если (Word != 0U)
838     Объявляет — const uint32 BitOffset = WordIt*WordBitCount;
839     Объявляет — const uint32 Index = BitOffset + WordBitCount - 1U - FPlatformMath::CountLeadingZeros(Word);
840     Возвращает Index
844 Возвращает FNetBitArrayBase::InvalidIndex
```

<a id="sym-1487730"></a>

## UE::Net::FNetBitArrayHelper::GetSetBitIndices

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 847 · prototype

```
uint32 UE::Net::FNetBitArrayHelper::GetSetBitIndices(const StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count,uint32 * const OutIndices,const uint32 OutIndicesCapacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487731"></a>

## UE::Net::FNetBitArrayHelper::CountSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 849 · prototype

```
uint32 UE::Net::FNetBitArrayHelper::CountSetBits(const StorageWordType * Storage,const uint32 BitCount,const uint32 StartIndex,const uint32 Count)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486899)

<a id="sym-1487732"></a>

## UE::Net::FNetBitArrayHelper::Set

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 851 · function

```
void UE::Net::FNetBitArrayHelper::Set(StorageWordType * Storage,const StorageWordType * FirstSource,const StorageWordType * SecondSource,const uint32 WordCount,WordOpFunctor && WordOp)
```

AST · строки 851–857

```
853 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
855   Записывает в Storage[WordIt] значение WordOp(FirstSource[WordIt], SecondSource[WordIt])
```

<a id="sym-1487733"></a>

## UE::Net::FNetBitArrayHelper::Combine

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 859 · function

```
void UE::Net::FNetBitArrayHelper::Combine(StorageWordType * Storage,const StorageWordType * OtherStorage,const uint32 WordCount,Functor && WordOp)
```

AST · строки 859–865

```
861 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
863   Записывает в Storage[WordIt] значение WordOp(Storage[WordIt], OtherStorage[WordIt])
```

<a id="sym-1487734"></a>

## UE::Net::FNetBitArrayHelper::CombineMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 867 · function

```
void UE::Net::FNetBitArrayHelper::CombineMultiple(StorageWordType * WriteStorage,const StorageWordType * const ReadStorageA,const StorageWordType * const ReadStorageB,const uint32 WordCount,WordOpFunctor1 && WordOpWrite,WordOpFunctor2 && WordOpRead)
```

AST · строки 867–873

```
869 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
871   Записывает в WriteStorage[WordIt] значение WordOpWrite(WriteStorage[WordIt], WordOpRead(ReadStorageA[WordIt], ReadStorageB[WordIt]))
```

<a id="sym-1487735"></a>

## UE::Net::FNetBitArrayHelper::IsEqual

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 875 · function

```
bool UE::Net::FNetBitArrayHelper::IsEqual(const StorageWordType * Storage,const StorageWordType * OtherStorage,const uint32 WordCount)
```

AST · строки 875–883

```
877 Объявляет — StorageWordType Result = 0U;
878 Цикл — for (uint32 WordIt = 0; WordIt < WordCount; ++WordIt)
880   Обновляет Result операцией |= с Storage[WordIt] ^ OtherStorage[WordIt]
882 Возвращает Result == 0U
```

<a id="sym-1487736"></a>

## UE::Net::FNetBitArrayHelper::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 885 · function

```
void UE::Net::FNetBitArrayHelper::ForAllSetBits(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount,T && Functor)
```

AST · строки 885–902

```
887 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
888 Объявляет — const uint32 LastWordIt = WordCount - 1;
890 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
892   Объявляет — StorageWordType CurrentWord = Storage[WordIt] & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
895   Цикл с условием — while (CurrentWord)
897     Объявляет — const uint32 BitIndex = CurrentBitIndex + FPlatformMath::CountTrailingZeros(CurrentWord);
898     Вызывает Functor(BitIndex)
899     Обновляет CurrentWord операцией &= с CurrentWord - 1
```

<a id="sym-1487737"></a>

## UE::Net::FNetBitArrayHelper::ForAllSetBitsInRange

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 905 · function

```
void UE::Net::FNetBitArrayHelper::ForAllSetBitsInRange(const StorageWordType * Storage,const uint32 TotalWordCount,const uint32 TotalBitCount,const uint32 StartBit,const uint32 InEndBit,T && Functor)
```

AST · строки 905–934

```
907 Объявляет — const uint32 EndBit = FPlatformMath::Min(InEndBit, TotalBitCount - 1U);
908 Если ((TotalBitCount == 0U) || (StartBit >= TotalBitCount) || (EndBit < StartBit))
910   Завершает вызов без значения
913 Объявляет — const uint32 StartWord = StartBit / WordBitCount;
914 Объявляет — const uint32 EndWord = EndBit / WordBitCount;
915 Объявляет — const uint32 StartWordBitIndex = StartWord * WordBitCount;
916 Объявляет — const uint32 EndWordBitIndex = EndWord * WordBitCount;
917 Объявляет — const StorageWordType StartWordMask = ~StorageWordType(0) << (StartBit - StartWordBitIndex);
918 Объявляет — const uint32 EndWordBitCount = (EndBit - EndWordBitIndex) + 1;
919 Объявляет — const StorageWordType EndWordMask = ~StorageWordType(0) >> (WordBitCount - EndWordBitCount);
921 Цикл — for (uint32 WordIt = StartWord, CurrentBitIndex = StartWordBitIndex; WordIt <= EndWord; ++WordIt, CurrentBitIndex += WordBitCount)
923   Объявляет — StorageWordType WordMask = (~StorageWordType(0) & ((WordIt == StartWord) ? StartWordMask : ~0U)) & ((WordIt == EndWord) ? EndWordMask : ~0U);
924   Объявляет — StorageWordType CurrentWord = Storage[WordIt] & WordMask;
927   Цикл с условием — while (CurrentWord)
929     Объявляет — const uint32 BitIndex = CurrentBitIndex + FPlatformMath::CountTrailingZeros(CurrentWord);
930     Вызывает Functor(BitIndex)
931     Обновляет CurrentWord операцией &= с CurrentWord - 1
```

<a id="sym-1487738"></a>

## UE::Net::FNetBitArrayHelper::ForAllUnsetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 936 · function

```
void UE::Net::FNetBitArrayHelper::ForAllUnsetBits(const StorageWordType * Storage,const uint32 WordCount,const uint32 BitCount,T && Functor)
```

AST · строки 936–956

```
938 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
939 Объявляет — const uint32 LastWordIt = WordCount - 1;
941 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
943   Объявляет — const StorageWordType WordMask = ((WordIt == LastWordIt) ? LastWordMask : ~0U);
946   Объявляет — StorageWordType CurrentWord = ~Storage[WordIt] & WordMask;
949   Цикл с условием — while (CurrentWord)
951     Объявляет — const uint32 BitIndex = CurrentBitIndex + FPlatformMath::CountTrailingZeros(CurrentWord);
952     Вызывает Functor(BitIndex)
953     Обновляет CurrentWord операцией &= с CurrentWord - 1
```

<a id="sym-1487739"></a>

## UE::Net::FNetBitArrayHelper::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 958 · function

```
void UE::Net::FNetBitArrayHelper::ForAllSetBits(const StorageWordType * StorageA,const StorageWordType * StorageB,const uint32 WordCount,const uint32 BitCount,T && WordOpFunctor,V && Functor)
```

AST · строки 958–978

```
960 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
961 Объявляет — const uint32 LastWordIt = WordCount - 1;
963 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
965   Объявляет — const StorageWordType CurrentWordA = StorageA[WordIt];
966   Объявляет — const StorageWordType CurrentWordB = StorageB[WordIt];
968   Объявляет — StorageWordType CurrentWord = WordOpFunctor(CurrentWordA, CurrentWordB) & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
971   Цикл с условием — while (CurrentWord)
973     Объявляет — const uint32 BitIndex = CurrentBitIndex + FPlatformMath::CountTrailingZeros(CurrentWord);
974     Вызывает Functor(BitIndex)
975     Обновляет CurrentWord операцией &= с CurrentWord - 1
```

<a id="sym-1487740"></a>

## UE::Net::FNetBitArrayHelper::ForAllSetBitsMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 980 · function

```
void UE::Net::FNetBitArrayHelper::ForAllSetBitsMultiple(const StorageWordType * StorageA,const StorageWordType * StorageB,const StorageWordType * StorageC,const uint32 WordCount,const uint32 BitCount,WordOpFunctor1 && WordOp1,WordOpFunctor2 && WordOp2,UserFunctor && Functor)
```

AST · строки 980–1001

```
982 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
983 Объявляет — const uint32 LastWordIt = WordCount - 1;
985 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
987   Объявляет — const StorageWordType CurrentWordA = StorageA[WordIt];
988   Объявляет — const StorageWordType CurrentWordB = StorageB[WordIt];
989   Объявляет — const StorageWordType CurrentWordC = StorageC[WordIt];
991   Объявляет — StorageWordType CurrentWord = WordOp1(CurrentWordA, WordOp2(CurrentWordB, CurrentWordC) ) & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
994   Цикл с условием — while (CurrentWord)
996     Объявляет — const uint32 BitIndex = CurrentBitIndex + FPlatformMath::CountTrailingZeros(CurrentWord);
997     Вызывает Functor(BitIndex)
998     Обновляет CurrentWord операцией &= с CurrentWord - 1
```

<a id="sym-1487741"></a>

## UE::Net::FNetBitArrayHelper::ForAllExclusiveBitsByPredicate

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1003 · function

```
void UE::Net::FNetBitArrayHelper::ForAllExclusiveBitsByPredicate(const StorageWordType * StorageA,const StorageWordType * StorageB,const uint32 WordCount,const uint32 BitCount,T && FunctorA,V && FunctorB,Predicate && Pred)
```

AST · строки 1003–1039

```
1005 Объявляет — const StorageWordType LastWordMask = ~StorageWordType(0) >> (uint32(-int32(BitCount)) & (WordBitCount - 1));
1006 Объявляет — const uint32 LastWordIt = WordCount - 1;
1008 Цикл — for (uint32 WordIt = 0, CurrentBitIndex = 0; WordIt < WordCount; ++WordIt, CurrentBitIndex += WordBitCount)
1010   Объявляет — StorageWordType CurrentWordA = StorageA[WordIt];
1011   Объявляет — const StorageWordType CurrentWordB = StorageB[WordIt];
1012   Объявляет — StorageWordType CurrentWordXOR = (CurrentWordA ^ CurrentWordB) & ((WordIt == LastWordIt) ? LastWordMask : ~0U);
1015   Объявляет — uint32 LocalBitIndex = CurrentBitIndex;
1016   Цикл с условием — while (CurrentWordXOR)
1018     Если (CurrentWordXOR & 0x1)
1020       Если (Pred(LocalBitIndex))
1022         Если (CurrentWordA & 0x1)
1024           Вызывает FunctorA(LocalBitIndex)
1026         Иначе
1028           Вызывает FunctorB(LocalBitIndex)
1033     Обновляет CurrentWordXOR операцией >>= с 1
1034     Обновляет CurrentWordA операцией >>= с 1
1036     Операция — ++LocalBitIndex
```

<a id="sym-1487742"></a>

## UE::Net::FNetBitArrayHelper::ForAllExclusiveBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1041 · function

```
void UE::Net::FNetBitArrayHelper::ForAllExclusiveBits(const StorageWordType * StorageA,const StorageWordType * StorageB,const uint32 WordCount,const uint32 BitCount,T && FunctorA,V && FunctorB)
```

AST · строки 1041–1049

```
1043 Объявляет — constexpr auto AlwaysProcessPredicate = [](uint32 Index) { return true; };
1048 Возвращает ForAllExclusiveBitsByPredicate(StorageA, StorageB, WordCount, BitCount, FunctorA, FunctorB, AlwaysProcessPredicate)
```

<a id="sym-1487743"></a>

## UE::Net::FNetBitArrayHelper::ForAllExclusiveBits::__anon73e5419d0102

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1044 · function

```
UE::Net::FNetBitArrayHelper::ForAllExclusiveBits::__anon73e5419d0102(uint32 Index)
```

Лямбда AST · строки 1044–1046

```
1043 Захват лямбды — []
1045 Возвращает true
```

<a id="sym-1487744"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1062 · prototype

```
UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487847)

<a id="sym-1487745"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator ++

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1064 · prototype

```
FNetBitArrayRangedForConstIterator & UE::Net::Private::FNetBitArrayRangedForConstIterator::operator ++()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487849)

<a id="sym-1487746"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator !=

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1066 · prototype

```
bool UE::Net::Private::FNetBitArrayRangedForConstIterator::operator !=(const FNetBitArrayRangedForConstIterator & It) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487851)

<a id="sym-1487747"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator *

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1069 · prototype

```
uint32 UE::Net::Private::FNetBitArrayRangedForConstIterator::operator *() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487850)

Комментарий исходника

```
Returns the bit index the iterator is pointing at.
```

<a id="sym-1487748"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1081 · prototype

```
UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator(const FNetBitArrayBase::StorageWordType * InData UE_LIFETIMEBOUND,uint32 BitCount,ERangeStart RangeStart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487749"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::AdvanceToNextSetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1083 · prototype

```
void UE::Net::Private::FNetBitArrayRangedForConstIterator::AdvanceToNextSetBit()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487852)

<a id="sym-1487750"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1097 · function

```
UE::Net::FNetBitArray::FNetBitArray()
```

AST · строки 1097–1100

```
1098 Инициализирует — : BitCount(0)
1099 Пустое тело функции.
```

<a id="sym-1487751"></a>

## UE::Net::FNetBitArray::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1102 · function

```
bool UE::Net::FNetBitArray::operator ==(const FNetBitArray & Other) const
```

AST · строки 1102–1110

```
1104 Если (BitCount != Other.BitCount)
1106   Возвращает false
1109 Возвращает FNetBitArrayHelper::IsEqual(this->GetData(), Other.GetData(), GetNumWords())
```

<a id="sym-1487752"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1112 · function

```
UE::Net::FNetBitArray::FNetBitArray(uint32 InBitCount)
```

AST · строки 1112–1116

```
1113 Инициализирует — : BitCount(InBitCount)
1115 Вызывает Init(InBitCount)
```

<a id="sym-1487753"></a>

## UE::Net::FNetBitArray::FNetBitArray

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1118 · function

```
UE::Net::FNetBitArray::FNetBitArray(uint32 InBitCount,const FNetBitArrayBase::ENoResetNoValidateType)
```

AST · строки 1118–1122

```
1119 Инициализирует — : BitCount(InBitCount)
1121 Вызывает Reserve(BitCount)
```

<a id="sym-1487754"></a>

## UE::Net::FNetBitArray::Init

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1124 · function

```
void UE::Net::FNetBitArray::Init(uint32 InBitCount)
```

AST · строки 1124–1131

```
1126 Записывает в BitCount значение InBitCount
1128 Объявляет — const uint32 WordCount = (InBitCount + WordBitCount - 1U)/WordBitCount;
1129 Вызывает Storage.Reset(WordCount)
1130 Вызывает Storage.AddZeroed(WordCount)
```

<a id="sym-1487755"></a>

## UE::Net::FNetBitArray::Reserve

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1133 · function

```
void UE::Net::FNetBitArray::Reserve(uint32 InBitCount)
```

AST · строки 1133–1140

```
1135 Записывает в BitCount значение InBitCount
1137 Объявляет — const uint32 WordCount = (InBitCount + WordBitCount - 1U) / WordBitCount;
1138 Вызывает Storage.Reset(WordCount)
1139 Вызывает Storage.AddUninitialized(WordCount)
```

<a id="sym-1487756"></a>

## UE::Net::FNetBitArray::InitAndCopy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1142 · function

```
void UE::Net::FNetBitArray::InitAndCopy(const FNetBitArray & Source)
```

AST · строки 1142–1147

```
1144 Вызывает Reserve(Source.GetNumBits())
1146 Вызывает Copy(Source)
```

<a id="sym-1487757"></a>

## UE::Net::FNetBitArray::InitAndCopy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1149 · function

```
void UE::Net::FNetBitArray::InitAndCopy(const FNetBitArrayView & Source)
```

AST · строки 1149–1154

```
1151 Вызывает Reserve(Source.GetNumBits())
1153 Вызывает Copy(Source)
```

<a id="sym-1487758"></a>

## UE::Net::FNetBitArray::Empty

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1156 · function

```
void UE::Net::FNetBitArray::Empty()
```

AST · строки 1156–1160

```
1158 Записывает в BitCount значение 0U
1159 Вызывает Storage.Empty()
```

<a id="sym-1487759"></a>

## UE::Net::FNetBitArray::SetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1162 · function

```
void UE::Net::FNetBitArray::SetNumBits(uint32 InBitCount)
```

AST · строки 1162–1169

```
1164 Записывает в BitCount значение InBitCount
1166 Объявляет — const uint32 WordCount = (InBitCount + WordBitCount - 1U)/WordBitCount;
1167 Вызывает Storage.SetNumZeroed(WordCount, EAllowShrinking::No)
1168 Вызывает ClearPaddingBits()
```

<a id="sym-1487760"></a>

## UE::Net::FNetBitArray::AddBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1171 · function

```
void UE::Net::FNetBitArray::AddBits(uint32 AdditionalBitCount)
```

Передаёт управление SetNumBits с аргументами BitCount + AdditionalBitCount. Сам вызов записан как отдельная инструкция.

AST · строки 1171–1174

```
1173 Вызывает SetNumBits(BitCount + AdditionalBitCount)
```

<a id="sym-1487761"></a>

## UE::Net::FNetBitArray::GetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1176 · function

```
uint32 UE::Net::FNetBitArray::GetNumBits() const
```

AST · строки 1176–1179

```
1178 Возвращает BitCount
```

<a id="sym-1487762"></a>

## UE::Net::FNetBitArray::GetNumWords

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1181 · function

```
uint32 UE::Net::FNetBitArray::GetNumWords() const
```

AST · строки 1181–1184

```
1183 Возвращает static_cast<uint32>(Storage.Num())
```

<a id="sym-1487763"></a>

## UE::Net::FNetBitArray::ClearAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1186 · function

```
void UE::Net::FNetBitArray::ClearAllBits()
```

AST · строки 1186–1189

```
1188 Вызывает FPlatformMemory::Memset(Storage.GetData(), 0, Storage.Num()*sizeof(StorageWordType))
```

<a id="sym-1487764"></a>

## UE::Net::FNetBitArray::SetAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1191 · function

```
void UE::Net::FNetBitArray::SetAllBits()
```

AST · строки 1191–1195

```
1193 Вызывает FPlatformMemory::Memset(Storage.GetData(), 0xff, Storage.Num()*sizeof(StorageWordType))
1194 Вызывает ClearPaddingBits()
```

<a id="sym-1487765"></a>

## UE::Net::FNetBitArray::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1197 · function

```
bool UE::Net::FNetBitArray::IsAnyBitSet() const
```

AST · строки 1197–1200

```
1199 Возвращает FNetBitArrayHelper::IsAnyBitSet(Storage.GetData(), Storage.Num())
```

<a id="sym-1487766"></a>

## UE::Net::FNetBitArray::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1202 · function

```
bool UE::Net::FNetBitArray::IsAnyBitSet(uint32 StartIndex,uint32 Count) const
```

AST · строки 1202–1205

```
1204 Возвращает ((Count == 1U) ? GetBit(StartIndex) : FNetBitArrayHelper::IsAnyBitSet(Storage.GetData(), BitCount, StartIndex, Count))
```

<a id="sym-1487767"></a>

## UE::Net::FNetBitArray::IsNoBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1207 · function

```
bool UE::Net::FNetBitArray::IsNoBitSet() const
```

AST · строки 1207–1210

```
1209 Возвращает !IsAnyBitSet()
```

<a id="sym-1487768"></a>

## UE::Net::FNetBitArray::SetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1212 · function

```
void UE::Net::FNetBitArray::SetBit(uint32 Index)
```

AST · строки 1212–1215

```
1214 Вызывает FNetBitArrayHelper::SetBit(Storage.GetData(), BitCount, Index)
```

<a id="sym-1487769"></a>

## UE::Net::FNetBitArray::SetBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1217 · function

```
void UE::Net::FNetBitArray::SetBitValue(uint32 Index,bool bValue)
```

AST · строки 1217–1220

```
1219 Вызывает FNetBitArrayHelper::SetBitValue(Storage.GetData(), BitCount, Index, bValue)
```

<a id="sym-1487770"></a>

## UE::Net::FNetBitArray::SetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1222 · function

```
void UE::Net::FNetBitArray::SetBits(uint32 StartIndex,uint32 Count)
```

AST · строки 1222–1225

```
1224 Вызывает FNetBitArrayHelper::SetBits(Storage.GetData(), BitCount, StartIndex, Count)
```

<a id="sym-1487771"></a>

## UE::Net::FNetBitArray::ClearBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1227 · function

```
void UE::Net::FNetBitArray::ClearBits(uint32 StartIndex,uint32 Count)
```

AST · строки 1227–1230

```
1229 Вызывает FNetBitArrayHelper::ClearBits(Storage.GetData(), BitCount, StartIndex, Count)
```

<a id="sym-1487772"></a>

## UE::Net::FNetBitArray::ClearBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1232 · function

```
void UE::Net::FNetBitArray::ClearBit(uint32 Index)
```

AST · строки 1232–1235

```
1234 Вызывает FNetBitArrayHelper::ClearBit(Storage.GetData(), BitCount, Index)
```

<a id="sym-1487773"></a>

## UE::Net::FNetBitArray::GetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1237 · function

```
bool UE::Net::FNetBitArray::GetBit(uint32 Index) const
```

AST · строки 1237–1240

```
1239 Возвращает FNetBitArrayHelper::GetBit(Storage.GetData(), BitCount, Index)
```

<a id="sym-1487774"></a>

## UE::Net::FNetBitArray::OrBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1242 · function

```
void UE::Net::FNetBitArray::OrBitValue(uint32 Index,bool bValue)
```

AST · строки 1242–1245

```
1244 Вызывает FNetBitArrayHelper::OrBitValue(Storage.GetData(), BitCount, Index, bValue)
```

<a id="sym-1487775"></a>

## UE::Net::FNetBitArray::AndBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1247 · function

```
void UE::Net::FNetBitArray::AndBitValue(uint32 Index,bool bValue)
```

AST · строки 1247–1250

```
1249 Вызывает FNetBitArrayHelper::AndBitValue(Storage.GetData(), BitCount, Index, bValue)
```

<a id="sym-1487776"></a>

## UE::Net::FNetBitArray::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1252 · function

```
uint32 UE::Net::FNetBitArray::FindFirstZero() const
```

AST · строки 1252–1255

```
1254 Возвращает FNetBitArrayHelper::FindFirstZero(Storage.GetData(), Storage.Num(), BitCount)
```

<a id="sym-1487777"></a>

## UE::Net::FNetBitArray::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1257 · function

```
uint32 UE::Net::FNetBitArray::FindFirstOne() const
```

AST · строки 1257–1260

```
1259 Возвращает FNetBitArrayHelper::FindFirstOne(Storage.GetData(), Storage.Num(), BitCount)
```

<a id="sym-1487778"></a>

## UE::Net::FNetBitArray::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1262 · function

```
uint32 UE::Net::FNetBitArray::FindFirstZero(uint32 StartIndex) const
```

AST · строки 1262–1265

```
1264 Возвращает FNetBitArrayHelper::FindFirstZero(Storage.GetData(), Storage.Num(), BitCount, StartIndex)
```

<a id="sym-1487779"></a>

## UE::Net::FNetBitArray::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1267 · function

```
uint32 UE::Net::FNetBitArray::FindFirstOne(uint32 StartIndex) const
```

AST · строки 1267–1270

```
1269 Возвращает FNetBitArrayHelper::FindFirstOne(Storage.GetData(), Storage.Num(), BitCount, StartIndex)
```

<a id="sym-1487780"></a>

## UE::Net::FNetBitArray::FindLastZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1272 · function

```
uint32 UE::Net::FNetBitArray::FindLastZero() const
```

AST · строки 1272–1275

```
1274 Возвращает FNetBitArrayHelper::FindLastZero(Storage.GetData(), Storage.Num(), BitCount)
```

<a id="sym-1487781"></a>

## UE::Net::FNetBitArray::FindLastOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1277 · function

```
uint32 UE::Net::FNetBitArray::FindLastOne() const
```

AST · строки 1277–1280

```
1279 Возвращает FNetBitArrayHelper::FindLastOne(Storage.GetData(), Storage.Num(), BitCount)
```

<a id="sym-1487782"></a>

## UE::Net::FNetBitArray::GetSetBitIndices

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1282 · function

```
uint32 UE::Net::FNetBitArray::GetSetBitIndices(uint32 StartIndex,uint32 Count,uint32 * OutIndices,uint32 OutIndicesCapacity) const
```

AST · строки 1282–1285

```
1284 Возвращает FNetBitArrayHelper::GetSetBitIndices(Storage.GetData(), BitCount, StartIndex, Count, OutIndices, OutIndicesCapacity)
```

<a id="sym-1487783"></a>

## UE::Net::FNetBitArray::CountSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1287 · function

```
uint32 UE::Net::FNetBitArray::CountSetBits(uint32 StartIndex,uint32 Count) const
```

AST · строки 1287–1290

```
1289 Возвращает FNetBitArrayHelper::CountSetBits(Storage.GetData(), BitCount, StartIndex, Count)
```

<a id="sym-1487784"></a>

## UE::Net::FNetBitArray::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1292 · function

```
void UE::Net::FNetBitArray::Copy(const FNetBitArray & Other)
```

AST · строки 1292–1300

```
1294 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1295 Если (GetNumWords() > 0 && Other.GetNumWords() > 0)
1298   Вызывает FPlatformMemory::Memcpy(GetData(), Other.GetData(), GetNumWords() * sizeof(StorageWordType))
```

<a id="sym-1487785"></a>

## UE::Net::FNetBitArray::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1302 · function

```
void UE::Net::FNetBitArray::Copy(const FNetBitArrayView & Other)
```

AST · строки 1302–1310

```
1304 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1305 Если (GetNumWords() > 0 && Other.GetNumWords() > 0)
1308   Вызывает FPlatformMemory::Memcpy(GetData(), Other.GetData(), GetNumWords() * sizeof(StorageWordType))
```

<a id="sym-1487786"></a>

## UE::Net::FNetBitArray::Set

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1312 · function

```
void UE::Net::FNetBitArray::Set(const FNetBitArray & First,WordOpFunctor && WordOp,const FNetBitArray & Second)
```

AST · строки 1312–1317

```
1314 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, First)
1315 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Second)
1316 Вызывает FNetBitArrayHelper::Set(GetData(), First.GetData(), Second.GetData(), GetNumWords(), WordOp)
```

<a id="sym-1487787"></a>

## UE::Net::FNetBitArray::Combine

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1319 · function

```
void UE::Net::FNetBitArray::Combine(const FNetBitArray & Other,WordOpFunctor && WordOp)
```

AST · строки 1319–1323

```
1321 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1322 Вызывает FNetBitArrayHelper::Combine(Storage.GetData(), Other.Storage.GetData(), Storage.Num(), WordOp)
```

<a id="sym-1487788"></a>

## UE::Net::FNetBitArray::CombineMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1325 · function

```
void UE::Net::FNetBitArray::CombineMultiple(WordOpFunctor1 && Op,const FNetBitArray & ArrayA,WordOpFunctor2 && Op2,const FNetBitArray & ArrayB)
```

AST · строки 1325–1330

```
1327 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, ArrayA)
1328 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, ArrayB)
1329 Вызывает FNetBitArrayHelper::CombineMultiple(Storage.GetData(), ArrayA.Storage.GetData(), ArrayB.Storage.GetData(), Storage.Num(), Op, Op2)
```

<a id="sym-1487789"></a>

## UE::Net::FNetBitArray::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1332 · function

```
void UE::Net::FNetBitArray::ForAllSetBits(T && Functor) const
```

AST · строки 1332–1335

```
1334 Вызывает FNetBitArrayHelper::ForAllSetBits(Storage.GetData(), Storage.Num(), BitCount, Functor)
```

<a id="sym-1487790"></a>

## UE::Net::FNetBitArray::ForAllSetBitsInRange

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1337 · function

```
void UE::Net::FNetBitArray::ForAllSetBitsInRange(const uint32 StartBit,const uint32 EndBit,T && Functor) const
```

AST · строки 1337–1340

```
1339 Вызывает FNetBitArrayHelper::ForAllSetBitsInRange(Storage.GetData(), Storage.Num(), BitCount, StartBit, EndBit, Functor)
```

<a id="sym-1487791"></a>

## UE::Net::FNetBitArray::ForAllUnsetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1342 · function

```
void UE::Net::FNetBitArray::ForAllUnsetBits(T && Functor) const
```

AST · строки 1342–1345

```
1344 Вызывает FNetBitArrayHelper::ForAllUnsetBits(Storage.GetData(), Storage.Num(), BitCount, Functor)
```

<a id="sym-1487792"></a>

## UE::Net::FNetBitArray::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1347 · function

```
void UE::Net::FNetBitArray::ForAllSetBits(const FNetBitArray & A,const FNetBitArray & B,T && WordOpFunctor,V && Functor)
```

AST · строки 1347–1351

```
1349 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1350 Вызывает FNetBitArrayHelper::ForAllSetBits(A.Storage.GetData(), B.Storage.GetData(), A.Storage.Num(), A.BitCount, WordOpFunctor, Functor)
```

<a id="sym-1487793"></a>

## UE::Net::FNetBitArray::ForAllSetBitsMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1353 · function

```
void UE::Net::FNetBitArray::ForAllSetBitsMultiple(const FNetBitArray & A,WordOpFunctor1 && Op1,const FNetBitArray & B,WordOpFunctor2 && Op2,const FNetBitArray & C,UserFunctor && Functor)
```

AST · строки 1353–1358

```
1355 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(A, B)
1356 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(B, C)
1357 Вызывает FNetBitArrayHelper::ForAllSetBitsMultiple(A.Storage.GetData(), B.Storage.GetData(), C.Storage.GetData(), A.Storage.Num(), A.BitCount, Op1, Op2, Functor)
```

<a id="sym-1487794"></a>

## UE::Net::FNetBitArray::ForAllExclusiveBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1360 · function

```
void UE::Net::FNetBitArray::ForAllExclusiveBits(const FNetBitArray & A,const FNetBitArray & B,T && FunctorA,V && FunctorB)
```

AST · строки 1360–1364

```
1362 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1363 Вызывает FNetBitArrayHelper::ForAllExclusiveBits(A.Storage.GetData(), B.Storage.GetData(), A.Storage.Num(), A.BitCount, FunctorA, FunctorB)
```

<a id="sym-1487795"></a>

## UE::Net::FNetBitArray::ForAllExclusiveBitsByPredicate

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1366 · function

```
void UE::Net::FNetBitArray::ForAllExclusiveBitsByPredicate(const FNetBitArray & A,const FNetBitArray & B,T && FunctorA,V && FunctorB,Predicate && Pred)
```

AST · строки 1366–1370

```
1368 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1369 Вызывает FNetBitArrayHelper::ForAllExclusiveBitsByPredicate(A.Storage.GetData(), B.Storage.GetData(), A.Storage.Num(), A.BitCount, FunctorA, FunctorB, Pred)
```

<a id="sym-1487796"></a>

## UE::Net::FNetBitArray::ClearPaddingBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1372 · function

```
void UE::Net::FNetBitArray::ClearPaddingBits()
```

AST · строки 1372–1379

```
1374 Если (BitCount > 0)
1376   Объявляет — StorageWordType& LastWord = Storage.GetData()[Storage.Num() - 1];
1377   Обновляет LastWord операцией &= с GetLastWordMask()
```

<a id="sym-1487797"></a>

## UE::Net::FNetBitArray::begin

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1384 · function

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArray::begin() const
```

AST · строки 1384–1387

```
1386 Возвращает Private::FNetBitArrayRangedForConstIterator(Storage.GetData(), BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::Begin)
```

<a id="sym-1487798"></a>

## UE::Net::FNetBitArray::end

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1389 · function

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArray::end() const
```

AST · строки 1389–1392

```
1391 Возвращает Private::FNetBitArrayRangedForConstIterator(Storage.GetData(), BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::End)
```

<a id="sym-1487799"></a>

## UE::Net::FNetBitArrayView::CalculateRequiredWordCount

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1398 · function

```
uint32 UE::Net::FNetBitArrayView::CalculateRequiredWordCount(uint32 BitCount)
```

AST · строки 1398–1401

```
1400 Возвращает (BitCount + WordBitCount - 1) / WordBitCount
```

<a id="sym-1487800"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1403 · function

```
UE::Net::FNetBitArrayView::FNetBitArrayView()
```

AST · строки 1403–1408

```
1404 Инициализирует — : Storage(&BitCount) , WordCount(0) , BitCount(0)
1407 Пустое тело функции.
```

<a id="sym-1487801"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1410 · function

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn,const ENoResetNoValidateType)
```

AST · строки 1410–1419

```
1411 Инициализирует — : Storage(StorageIn) , WordCount(CalculateRequiredWordCount(BitCountIn)) , BitCount(BitCountIn)
1415 Если (BitCountIn == 0)
1417   Записывает в Storage значение const_cast<uint32*>(&BitCount)
```

<a id="sym-1487802"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1421 · function

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn,const EResetOnInitType)
```

AST · строки 1421–1425

```
1422 Инициализирует — : FNetBitArrayView(StorageIn, BitCountIn, NoResetNoValidate)
1424 Вызывает ClearAllBits()
```

<a id="sym-1487803"></a>

## UE::Net::FNetBitArrayView::FNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1427 · function

```
UE::Net::FNetBitArrayView::FNetBitArrayView(StorageWordType * StorageIn,uint32 BitCountIn)
```

AST · строки 1427–1432

```
1428 Инициализирует — : FNetBitArrayView(StorageIn, BitCountIn, NoResetNoValidate)
1430 Вызывает UE_NETBITARRAY_CHECK(Storage != nullptr)
1431 Вызывает UE_NETBITARRAY_CHECK((BitCount == 0) || ((Storage[WordCount - 1] & ~GetLastWordMask()) == 0u))
```

<a id="sym-1487804"></a>

## UE::Net::FNetBitArrayView::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1434 · function

```
bool UE::Net::FNetBitArrayView::operator ==(const FNetBitArrayView & Other) const
```

AST · строки 1434–1442

```
1436 Если (BitCount != Other.BitCount)
1438   Возвращает false
1441 Возвращает FNetBitArrayHelper::IsEqual(this->GetData(), Other.GetData(), GetNumWords())
```

<a id="sym-1487805"></a>

## UE::Net::FNetBitArrayView::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1444 · function

```
bool UE::Net::FNetBitArrayView::IsAnyBitSet() const
```

Возвращает результат FNetBitArrayHelper::IsAnyBitSet с аргументами Storage, WordCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1444–1447

```
1446 Возвращает FNetBitArrayHelper::IsAnyBitSet(Storage, WordCount)
```

<a id="sym-1487806"></a>

## UE::Net::FNetBitArrayView::IsAnyBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1449 · function

```
bool UE::Net::FNetBitArrayView::IsAnyBitSet(uint32 StartIndex,uint32 Count) const
```

AST · строки 1449–1452

```
1451 Возвращает ((Count == 1U) ? GetBit(StartIndex) : FNetBitArrayHelper::IsAnyBitSet(GetData(), BitCount, StartIndex, Count))
```

<a id="sym-1487807"></a>

## UE::Net::FNetBitArrayView::IsNoBitSet

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1454 · function

```
bool UE::Net::FNetBitArrayView::IsNoBitSet() const
```

AST · строки 1454–1457

```
1456 Возвращает !IsAnyBitSet()
```

<a id="sym-1487808"></a>

## UE::Net::FNetBitArrayView::ClearAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1459 · function

```
void UE::Net::FNetBitArrayView::ClearAllBits()
```

AST · строки 1459–1462

```
1461 Вызывает FPlatformMemory::Memset(&Storage[0], 0, WordCount * sizeof(StorageWordType))
```

<a id="sym-1487809"></a>

## UE::Net::FNetBitArrayView::ClearPaddingBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1464 · function

```
void UE::Net::FNetBitArrayView::ClearPaddingBits()
```

AST · строки 1464–1470

```
1466 Если (BitCount > 0)
1468   Записывает в Storage[WordCount - 1] значение Storage[WordCount - 1] & GetLastWordMask()
```

<a id="sym-1487810"></a>

## UE::Net::FNetBitArrayView::SetAllBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1472 · function

```
void UE::Net::FNetBitArrayView::SetAllBits()
```

AST · строки 1472–1476

```
1474 Вызывает FPlatformMemory::Memset(&Storage[0], 0xff, WordCount * sizeof(StorageWordType))
1475 Вызывает ClearPaddingBits()
```

<a id="sym-1487811"></a>

## UE::Net::FNetBitArrayView::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1478 · function

```
void UE::Net::FNetBitArrayView::Copy(const FNetBitArrayView & Other)
```

AST · строки 1478–1485

```
1480 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1481 Если (GetNumWords() > 0 && Other.GetNumWords() > 0 )
1483   Вызывает FPlatformMemory::Memcpy(&Storage[0], &Other.Storage[0], WordCount * sizeof(StorageWordType))
```

<a id="sym-1487812"></a>

## UE::Net::FNetBitArrayView::Copy

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1487 · function

```
void UE::Net::FNetBitArrayView::Copy(const FNetBitArray & Other)
```

AST · строки 1487–1494

```
1489 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1490 Если (GetNumWords() > 0 && Other.GetNumWords() > 0)
1492   Вызывает FPlatformMemory::Memcpy(&Storage[0], Other.GetData(), WordCount * sizeof(StorageWordType))
```

<a id="sym-1487813"></a>

## UE::Net::FNetBitArrayView::SetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1496 · function

```
void UE::Net::FNetBitArrayView::SetBit(uint32 Index)
```

Передаёт управление FNetBitArrayHelper::SetBit с аргументами Storage, BitCount, Index. Сам вызов записан как отдельная инструкция.

AST · строки 1496–1499

```
1498 Вызывает FNetBitArrayHelper::SetBit(Storage, BitCount, Index)
```

<a id="sym-1487814"></a>

## UE::Net::FNetBitArrayView::SetBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1501 · function

```
void UE::Net::FNetBitArrayView::SetBitValue(uint32 Index,bool bValue)
```

Передаёт управление FNetBitArrayHelper::SetBitValue с аргументами Storage, BitCount, Index, bValue. Сам вызов записан как отдельная инструкция.

AST · строки 1501–1504

```
1503 Вызывает FNetBitArrayHelper::SetBitValue(Storage, BitCount, Index, bValue)
```

<a id="sym-1487815"></a>

## UE::Net::FNetBitArrayView::SetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1506 · function

```
void UE::Net::FNetBitArrayView::SetBits(uint32 StartIndex,uint32 Count)
```

Передаёт управление FNetBitArrayHelper::SetBits с аргументами Storage, BitCount, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1506–1509

```
1508 Вызывает FNetBitArrayHelper::SetBits(Storage, BitCount, StartIndex, Count)
```

<a id="sym-1487816"></a>

## UE::Net::FNetBitArrayView::ClearBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1511 · function

```
void UE::Net::FNetBitArrayView::ClearBits(uint32 StartIndex,uint32 Count)
```

Передаёт управление FNetBitArrayHelper::ClearBits с аргументами Storage, BitCount, StartIndex, Count. Сам вызов записан как отдельная инструкция.

AST · строки 1511–1514

```
1513 Вызывает FNetBitArrayHelper::ClearBits(Storage, BitCount, StartIndex, Count)
```

<a id="sym-1487817"></a>

## UE::Net::FNetBitArrayView::ClearBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1516 · function

```
void UE::Net::FNetBitArrayView::ClearBit(uint32 Index) const
```

Передаёт управление FNetBitArrayHelper::ClearBit с аргументами Storage, BitCount, Index. Сам вызов записан как отдельная инструкция.

AST · строки 1516–1519

```
1518 Вызывает FNetBitArrayHelper::ClearBit(Storage, BitCount, Index)
```

<a id="sym-1487818"></a>

## UE::Net::FNetBitArrayView::GetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1521 · function

```
bool UE::Net::FNetBitArrayView::GetBit(uint32 Index) const
```

Возвращает результат FNetBitArrayHelper::GetBit с аргументами Storage, BitCount, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1521–1524

```
1523 Возвращает FNetBitArrayHelper::GetBit(Storage, BitCount, Index)
```

<a id="sym-1487819"></a>

## UE::Net::FNetBitArrayView::OrBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1526 · function

```
void UE::Net::FNetBitArrayView::OrBitValue(uint32 Index,bool bValue)
```

Передаёт управление FNetBitArrayHelper::OrBitValue с аргументами Storage, BitCount, Index, bValue. Сам вызов записан как отдельная инструкция.

AST · строки 1526–1529

```
1528 Вызывает FNetBitArrayHelper::OrBitValue(Storage, BitCount, Index, bValue)
```

<a id="sym-1487820"></a>

## UE::Net::FNetBitArrayView::AndBitValue

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1531 · function

```
void UE::Net::FNetBitArrayView::AndBitValue(uint32 Index,bool bValue)
```

Передаёт управление FNetBitArrayHelper::AndBitValue с аргументами Storage, BitCount, Index, bValue. Сам вызов записан как отдельная инструкция.

AST · строки 1531–1534

```
1533 Вызывает FNetBitArrayHelper::AndBitValue(Storage, BitCount, Index, bValue)
```

<a id="sym-1487821"></a>

## UE::Net::FNetBitArrayView::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1536 · function

```
uint32 UE::Net::FNetBitArrayView::FindFirstZero() const
```

Возвращает результат FNetBitArrayHelper::FindFirstZero с аргументами Storage, WordCount, BitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1536–1539

```
1538 Возвращает FNetBitArrayHelper::FindFirstZero(Storage, WordCount, BitCount)
```

<a id="sym-1487822"></a>

## UE::Net::FNetBitArrayView::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1541 · function

```
uint32 UE::Net::FNetBitArrayView::FindFirstOne() const
```

Возвращает результат FNetBitArrayHelper::FindFirstOne с аргументами Storage, WordCount, BitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1541–1544

```
1543 Возвращает FNetBitArrayHelper::FindFirstOne(Storage, WordCount, BitCount)
```

<a id="sym-1487823"></a>

## UE::Net::FNetBitArrayView::FindFirstZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1546 · function

```
uint32 UE::Net::FNetBitArrayView::FindFirstZero(uint32 StartIndex) const
```

Возвращает результат FNetBitArrayHelper::FindFirstZero с аргументами Storage, WordCount, BitCount, StartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1546–1549

```
1548 Возвращает FNetBitArrayHelper::FindFirstZero(Storage, WordCount, BitCount, StartIndex)
```

<a id="sym-1487824"></a>

## UE::Net::FNetBitArrayView::FindFirstOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1551 · function

```
uint32 UE::Net::FNetBitArrayView::FindFirstOne(uint32 StartIndex) const
```

Возвращает результат FNetBitArrayHelper::FindFirstOne с аргументами Storage, WordCount, BitCount, StartIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1554

```
1553 Возвращает FNetBitArrayHelper::FindFirstOne(Storage, WordCount, BitCount, StartIndex)
```

<a id="sym-1487825"></a>

## UE::Net::FNetBitArrayView::FindLastZero

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1556 · function

```
uint32 UE::Net::FNetBitArrayView::FindLastZero() const
```

Возвращает результат FNetBitArrayHelper::FindLastZero с аргументами Storage, WordCount, BitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1556–1559

```
1558 Возвращает FNetBitArrayHelper::FindLastZero(Storage, WordCount, BitCount)
```

<a id="sym-1487826"></a>

## UE::Net::FNetBitArrayView::FindLastOne

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1561 · function

```
uint32 UE::Net::FNetBitArrayView::FindLastOne() const
```

Возвращает результат FNetBitArrayHelper::FindLastOne с аргументами Storage, WordCount, BitCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1561–1564

```
1563 Возвращает FNetBitArrayHelper::FindLastOne(Storage, WordCount, BitCount)
```

<a id="sym-1487827"></a>

## UE::Net::FNetBitArrayView::GetNumWords

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1566 · function

```
uint32 UE::Net::FNetBitArrayView::GetNumWords() const
```

AST · строки 1566–1569

```
1568 Возвращает WordCount
```

<a id="sym-1487828"></a>

## UE::Net::FNetBitArrayView::GetNumBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1571 · function

```
uint32 UE::Net::FNetBitArrayView::GetNumBits() const
```

AST · строки 1571–1574

```
1573 Возвращает BitCount
```

<a id="sym-1487829"></a>

## UE::Net::FNetBitArrayView::GetSetBitIndices

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1576 · function

```
uint32 UE::Net::FNetBitArrayView::GetSetBitIndices(uint32 StartIndex,uint32 Count,uint32 * OutIndices,uint32 OutIndicesCapacity) const
```

Возвращает результат FNetBitArrayHelper::GetSetBitIndices с аргументами Storage, BitCount, StartIndex, Count, OutIndices, OutIndicesCapacity. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1576–1579

```
1578 Возвращает FNetBitArrayHelper::GetSetBitIndices(Storage, BitCount, StartIndex, Count, OutIndices, OutIndicesCapacity)
```

<a id="sym-1487830"></a>

## UE::Net::FNetBitArrayView::CountSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1581 · function

```
uint32 UE::Net::FNetBitArrayView::CountSetBits(uint32 StartIndex,uint32 Count) const
```

Возвращает результат FNetBitArrayHelper::CountSetBits с аргументами Storage, BitCount, StartIndex, Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1581–1584

```
1583 Возвращает FNetBitArrayHelper::CountSetBits(Storage, BitCount, StartIndex, Count)
```

<a id="sym-1487831"></a>

## UE::Net::FNetBitArrayView::Set

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1586 · function

```
void UE::Net::FNetBitArrayView::Set(const FNetBitArrayView & First,WordOpFunctor && WordOp,const FNetBitArrayView & Second)
```

AST · строки 1586–1591

```
1588 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, First)
1589 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Second)
1590 Вызывает FNetBitArrayHelper::Set(GetData(), First.GetData(), Second.GetData(), GetNumWords(), WordOp)
```

<a id="sym-1487832"></a>

## UE::Net::FNetBitArrayView::Combine

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1593 · function

```
void UE::Net::FNetBitArrayView::Combine(const FNetBitArrayView & Other,WordOpFunctor && WordOp)
```

AST · строки 1593–1597

```
1595 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, Other)
1596 Вызывает FNetBitArrayHelper::Combine(Storage, Other.Storage, WordCount, WordOp)
```

<a id="sym-1487833"></a>

## UE::Net::FNetBitArrayView::CombineMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1599 · function

```
void UE::Net::FNetBitArrayView::CombineMultiple(WordOpFunctor1 && Op,const FNetBitArrayView & ArrayA,WordOpFunctor2 && Op2,const FNetBitArrayView & ArrayB)
```

AST · строки 1599–1604

```
1601 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, ArrayA)
1602 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(*this, ArrayB)
1603 Вызывает FNetBitArrayHelper::CombineMultiple(Storage, ArrayA.Storage, ArrayB.Storage, WordCount, Op, Op2)
```

<a id="sym-1487834"></a>

## UE::Net::FNetBitArrayView::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1606 · function

```
void UE::Net::FNetBitArrayView::ForAllSetBits(T && Functor) const
```

Передаёт управление FNetBitArrayHelper::ForAllSetBits с аргументами Storage, WordCount, BitCount, Functor. Сам вызов записан как отдельная инструкция.

AST · строки 1606–1609

```
1608 Вызывает FNetBitArrayHelper::ForAllSetBits(Storage, WordCount, BitCount, Functor)
```

<a id="sym-1487835"></a>

## UE::Net::FNetBitArrayView::ForAllSetBitsInRange

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1611 · function

```
void UE::Net::FNetBitArrayView::ForAllSetBitsInRange(const uint32 StartBit,const uint32 EndBit,T && Functor) const
```

Передаёт управление FNetBitArrayHelper::ForAllSetBitsInRange с аргументами Storage, WordCount, BitCount, StartBit, EndBit, Functor. Сам вызов записан как отдельная инструкция.

AST · строки 1611–1614

```
1613 Вызывает FNetBitArrayHelper::ForAllSetBitsInRange(Storage, WordCount, BitCount, StartBit, EndBit, Functor)
```

<a id="sym-1487836"></a>

## UE::Net::FNetBitArrayView::ForAllUnsetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1616 · function

```
void UE::Net::FNetBitArrayView::ForAllUnsetBits(T && Functor) const
```

Передаёт управление FNetBitArrayHelper::ForAllUnsetBits с аргументами Storage, WordCount, BitCount, Functor. Сам вызов записан как отдельная инструкция.

AST · строки 1616–1619

```
1618 Вызывает FNetBitArrayHelper::ForAllUnsetBits(Storage, WordCount, BitCount, Functor)
```

<a id="sym-1487837"></a>

## UE::Net::FNetBitArrayView::ForAllSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1622 · function

```
void UE::Net::FNetBitArrayView::ForAllSetBits(const FNetBitArrayView & A,const FNetBitArrayView & B,T && WordOpFunctor,V && Functor)
```

AST · строки 1622–1626

```
1624 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1625 Вызывает FNetBitArrayHelper::ForAllSetBits(A.Storage, B.Storage, A.WordCount, A.BitCount, WordOpFunctor, Functor)
```

<a id="sym-1487838"></a>

## UE::Net::FNetBitArrayView::ForAllSetBitsMultiple

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1629 · function

```
void UE::Net::FNetBitArrayView::ForAllSetBitsMultiple(const FNetBitArrayView & A,WordOpFunctor1 && Op1,const FNetBitArrayView & B,WordOpFunctor2 && Op2,const FNetBitArrayView & C,UserFunctor && Functor)
```

AST · строки 1629–1634

```
1631 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(A, B)
1632 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(B, C)
1633 Вызывает FNetBitArrayHelper::ForAllSetBitsMultiple(A.Storage, B.Storage, C.Storage, A.WordCount, A.BitCount, Op1, Op2, Functor)
```

<a id="sym-1487839"></a>

## UE::Net::FNetBitArrayView::ForAllExclusiveBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1637 · function

```
void UE::Net::FNetBitArrayView::ForAllExclusiveBits(const FNetBitArrayView & A,const FNetBitArrayView & B,T && FunctorA,V && FunctorB)
```

AST · строки 1637–1641

```
1639 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1640 Вызывает FNetBitArrayHelper::ForAllExclusiveBits(A.Storage, B.Storage, A.WordCount, A.BitCount, FunctorA, FunctorB)
```

<a id="sym-1487840"></a>

## UE::Net::FNetBitArrayView::ForAllExclusiveBitsByPredicate

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1644 · function

```
void UE::Net::FNetBitArrayView::ForAllExclusiveBitsByPredicate(const FNetBitArrayView & A,const FNetBitArrayView & B,T && FunctorA,V && FunctorB,Predicate && Pred)
```

AST · строки 1644–1648

```
1646 Вызывает UE_NETBITARRAY_CHECK(A.GetNumBits() == B.GetNumBits())
1647 Вызывает FNetBitArrayHelper::ForAllExclusiveBitsByPredicate(A.Storage, B.Storage, A.WordCount, A.BitCount, FunctorA, FunctorB, Pred)
```

<a id="sym-1487841"></a>

## UE::Net::FNetBitArrayView::begin

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1650 · function

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArrayView::begin() const
```

Возвращает результат Private::FNetBitArrayRangedForConstIterator с аргументами Storage, BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::Begin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1650–1653

```
1652 Возвращает Private::FNetBitArrayRangedForConstIterator(Storage, BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::Begin)
```

<a id="sym-1487842"></a>

## UE::Net::FNetBitArrayView::end

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1655 · function

```
Private::FNetBitArrayRangedForConstIterator UE::Net::FNetBitArrayView::end() const
```

Возвращает результат Private::FNetBitArrayRangedForConstIterator с аргументами Storage, BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1655–1658

```
1657 Возвращает Private::FNetBitArrayRangedForConstIterator(Storage, BitCount, Private::FNetBitArrayRangedForConstIterator::ERangeStart::End)
```

<a id="sym-1487843"></a>

## UE::Net::MakeNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1661 · function

```
FNetBitArrayView UE::Net::MakeNetBitArrayView(const FNetBitArrayView::StorageWordType * Storage,uint32 BitCount)
```

AST · строки 1661–1664

```
1663 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(Storage), BitCount)
```

<a id="sym-1487844"></a>

## UE::Net::MakeNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1666 · function

```
FNetBitArrayView UE::Net::MakeNetBitArrayView(const FNetBitArrayView::StorageWordType * Storage,uint32 BitCount,const FNetBitArrayBase::ENoResetNoValidateType)
```

AST · строки 1666–1669

```
1668 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(Storage), BitCount, FNetBitArrayBase::NoResetNoValidate)
```

<a id="sym-1487845"></a>

## UE::Net::MakeNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1672 · function

```
FNetBitArrayView UE::Net::MakeNetBitArrayView(const FNetBitArray & BitArray)
```

AST · строки 1672–1675

```
1674 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(BitArray.GetData()), BitArray.GetNumBits())
```

<a id="sym-1487846"></a>

## UE::Net::MakeNetBitArrayView

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1678 · function

```
FNetBitArrayView UE::Net::MakeNetBitArrayView(FNetBitArray & BitArray,const FNetBitArrayBase::ENoResetNoValidateType)
```

AST · строки 1678–1681

```
1680 Возвращает FNetBitArrayView(const_cast<FNetBitArrayView::StorageWordType*>(BitArray.GetData()), BitArray.GetNumBits(), FNetBitArrayBase::NoResetNoValidate)
```

<a id="sym-1487847"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1695 · function

```
UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator()
```

AST · строки 1695–1697

```
1696 Пустое тело функции.
```

<a id="sym-1487848"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1699 · function

```
UE::Net::Private::FNetBitArrayRangedForConstIterator::FNetBitArrayRangedForConstIterator(const FNetBitArrayBase::StorageWordType * InData UE_LIFETIMEBOUND,uint32 InBitCount,FNetBitArrayRangedForConstIterator::ERangeStart RangeStart)
```

AST · строки 1699–1708

```
1700 Инициализирует — : Data(InData) , BitCount(InBitCount) , WordCount(FNetBitArrayView::CalculateRequiredWordCount(BitCount)) , CurrentBitIndex(RangeStart == ERangeStart::Begin ? 0 : BitCount)
1705 Вызывает UE_NETBITARRAY_CHECK(InData != nullptr || InBitCount == 0)
1706 Записывает в CurrentWord значение (CurrentBitIndex < BitCount ? Data[0] : FNetBitArrayBase::StorageWordType(0))
1707 Вызывает AdvanceToNextSetBit()
```

<a id="sym-1487849"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator ++

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1710 · function

```
FNetBitArrayRangedForConstIterator & UE::Net::Private::FNetBitArrayRangedForConstIterator::operator ++()
```

Границы Ctags · строки 1710–1714

```
1712 Вызывает AdvanceToNextSetBit()
1713 Возвращает *this
```

<a id="sym-1487850"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator *

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1716 · function

```
uint32 UE::Net::Private::FNetBitArrayRangedForConstIterator::operator *() const
```

AST · строки 1716–1719

```
1718 Возвращает CurrentBitIndex
```

<a id="sym-1487851"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::operator !=

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1721 · function

```
bool UE::Net::Private::FNetBitArrayRangedForConstIterator::operator !=(const FNetBitArrayRangedForConstIterator & It) const
```

AST · строки 1721–1725

```
1723 Вызывает UE_NETBITARRAY_CHECK(this->Data == It.Data)
1724 Возвращает this->CurrentBitIndex != It.CurrentBitIndex
```

<a id="sym-1487852"></a>

## UE::Net::Private::FNetBitArrayRangedForConstIterator::AdvanceToNextSetBit

Source/Runtime/Net/Core/Public/Net/Core/NetBitArray.h, строка 1727 · function

```
void UE::Net::Private::FNetBitArrayRangedForConstIterator::AdvanceToNextSetBit()
```

AST · строки 1727–1752

```
1729 Операция — using SignedWordType = typename std::make_signed<FNetBitArrayBase::StorageWordType>::type;
1731 Объявляет — uint32 WordIt = CurrentBitIndex/FNetBitArrayBase::WordBitCount;
1732 Цикл с условием — while (CurrentWord == 0U)
1734   Операция — ++WordIt
1735   Если (WordIt >= WordCount)
1737     Записывает в CurrentBitIndex значение BitCount
1738     Завершает вызов без значения
1741   Записывает в CurrentWord значение Data[WordIt]
1743   Обновляет CurrentBitIndex операцией += с FNetBitArrayBase::WordBitCount
1746 Объявляет — const uint32 NewBitIndex = (CurrentBitIndex & ~(FNetBitArrayBase::WordBitCount - 1U)) + FPlatformMath::CountTrailingZeros(CurrentWord);
1747 Записывает в CurrentBitIndex значение FPlatformMath::Min(NewBitIndex, BitCount)
1750 Объявляет — const FNetBitArrayBase::StorageWordType LeastSignificantBit = CurrentWord & FNetBitArrayBase::StorageWordType(-SignedWordType(CurrentWord));
1751 Обновляет CurrentWord операцией ^= с LeastSignificantBit
```

<a id="sym-1487853"></a>

## UE::Net::FNetBitArrayPrinter::PrintSetSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 21 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintSetSummary(const T & BitArray)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487861)

Комментарий исходника

```
Print the number of set bits in the bitarray
```

<a id="sym-1487854"></a>

## UE::Net::FNetBitArrayPrinter::PrintZeroSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 25 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintZeroSummary(const T & BitArray)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487862)

Комментарий исходника

```
Print the number of zero bits int he bitarray
```

<a id="sym-1487855"></a>

## UE::Net::FNetBitArrayPrinter::PrintSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 29 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintSetBits(const T & BitArray)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487863)

Комментарий исходника

```
Print the number of set bits in the bitarray and the value of each word with set bits in them
```

<a id="sym-1487856"></a>

## UE::Net::FNetBitArrayPrinter::PrintZeroBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 33 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintZeroBits(const T & BitArray)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487864)

Комментарий исходника

```
Print the number of zero bits in the bitarray and the value of each word with zero bits in them
```

<a id="sym-1487857"></a>

## UE::Net::FNetBitArrayPrinter::PrintDeltaSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 37 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintDeltaSummary(const T & BitArrayA,const U & BitArrayB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487865)

Комментарий исходника

```
Print the number of bits different between each array
```

<a id="sym-1487858"></a>

## UE::Net::FNetBitArrayPrinter::PrintDeltaBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 41 · prototype

```
FString UE::Net::FNetBitArrayPrinter::PrintDeltaBits(const T & BitArrayA,const U & BitArrayB)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487866)

Комментарий исходника

```
Print the number of bits different between each array and the value of each word with different bits in them
```

<a id="sym-1487859"></a>

## UE::Net::FNetBitArrayPrinter::FNetBitArrayPrinter

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 45 · prototype

```
UE::Net::FNetBitArrayPrinter::FNetBitArrayPrinter()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487860"></a>

## UE::Net::FNetBitArrayPrinter::~FNetBitArrayPrinter

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 46 · prototype

```
UE::Net::FNetBitArrayPrinter::~FNetBitArrayPrinter()
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487861"></a>

## UE::Net::FNetBitArrayPrinter::PrintSetSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 56 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintSetSummary(const T & BitArray)
```

AST · строки 56–59

```
58 Возвращает FString::Printf(TEXT("%u bits set"), BitArray.CountSetBits())
```

<a id="sym-1487862"></a>

## UE::Net::FNetBitArrayPrinter::PrintZeroSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 62 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintZeroSummary(const T & BitArray)
```

AST · строки 62–65

```
64 Возвращает FString::Printf(TEXT("%u bits zero"), BitArray.GetNumBits() - BitArray.CountSetBits())
```

<a id="sym-1487863"></a>

## UE::Net::FNetBitArrayPrinter::PrintSetBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 68 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintSetBits(const T & BitArray)
```

AST · строки 68–105

```
70 Операция — using WordType = typename T::StorageWordType;
72 Объявляет — FString Buffer;
73 Вызывает Buffer.Reserve(1024)
75 Объявляет — const uint32 BitEndIndex = BitArray.GetNumBits() - 1U;
76 Объявляет — const uint32 WordEndIndex = BitEndIndex / T::WordBitCount;
77 Объявляет — const WordType EndWordMask = (~WordType(0) >> (~BitEndIndex & (T::WordBitCount - 1U)));
79 Объявляет — const WordType* BitWordData = BitArray.GetData();
81 Объявляет — int32 TotalSetBits = 0;
82 Цикл — for (uint32 WordIndex = 0; WordIndex < BitArray.GetNumWords(); ++WordIndex)
84   Объявляет — const bool bIsEndWord = (WordIndex == WordEndIndex);
85   Объявляет — const WordType WordMask = bIsEndWord ? EndWordMask : ~WordType(0);
87   Объявляет — const WordType BitWord = BitWordData[WordIndex];
89   Объявляет — const int32 NumSetBits = FPlatformMath::CountBits(BitWord & WordMask);
91   Если (NumSetBits > 0)
93     Обновляет TotalSetBits операцией += с NumSetBits
95     Обновляет Buffer операцией += с FString::Printf(TEXT(" (0x%.2x)[%#.8x]"), WordIndex, BitWord)
99 Если (Buffer.IsEmpty())
101   Записывает в Buffer значение TEXT(" none")
104 Возвращает FString::Printf(TEXT("%d bits set:%s"), TotalSetBits, *Buffer)
```

<a id="sym-1487864"></a>

## UE::Net::FNetBitArrayPrinter::PrintZeroBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 108 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintZeroBits(const T & BitArray)
```

AST · строки 108–146

```
110 Операция — using WordType = typename T::StorageWordType;
112 Объявляет — FString Buffer;
113 Вызывает Buffer.Reserve(1024)
115 Объявляет — const uint32 BitEndIndex = BitArray.GetNumBits() - 1U;
116 Объявляет — const uint32 WordEndIndex = BitEndIndex / T::WordBitCount;
117 Объявляет — const WordType EndWordMask = (~WordType(0) >> (~BitEndIndex & (T::WordBitCount - 1U)));
119 Объявляет — const WordType* BitWordData = BitArray.GetData();
121 Объявляет — int32 TotalZeroBits = 0;
122 Цикл — for (uint32 WordIndex = 0; WordIndex < BitArray.GetNumWords(); ++WordIndex)
124   Объявляет — const bool bIsEndWord = (WordIndex == WordEndIndex);
125   Объявляет — const WordType WordMask = bIsEndWord ? EndWordMask : ~WordType(0);
127   Объявляет — const WordType BitWord = BitWordData[WordIndex];
128   Объявляет — const WordType FlipBitWord = ~(BitWord & WordMask);
130   Объявляет — const int32 NumZeroBits = FPlatformMath::CountBits(FlipBitWord);
132   Если (NumZeroBits > 0)
134     Обновляет TotalZeroBits операцией += с NumZeroBits
136     Обновляет Buffer операцией += с FString::Printf(TEXT(" (0x%.2x)[%#.8x]"), WordIndex, BitWord)
140 Если (Buffer.IsEmpty())
142   Записывает в Buffer значение TEXT(" none")
145 Возвращает FString::Printf(TEXT("%d bits zero:%s"), TotalZeroBits, *Buffer)
```

<a id="sym-1487865"></a>

## UE::Net::FNetBitArrayPrinter::PrintDeltaSummary

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 149 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintDeltaSummary(const T & BitArrayA,const U & BitArrayB)
```

AST · строки 149–171

```
151 Операция — using WordTypeT = typename T::StorageWordType;
152 Операция — using WordTypeU = typename U::StorageWordType;
153 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(BitArrayA, BitArrayB)
155 Объявляет — const WordTypeT* BitWordDataA = BitArrayA.GetData();
156 Объявляет — const WordTypeU* BitWordDataB = BitArrayB.GetData();
158 Объявляет — int32 DiffNumBits = 0;
159 Цикл — for (uint32 WordIndex = 0; WordIndex < BitArrayA.GetNumWords(); ++WordIndex)
161   Объявляет — const WordTypeT BitWordA = BitWordDataA[WordIndex];
162   Объявляет — const WordTypeU BitWordB = BitWordDataB[WordIndex];
165   Объявляет — const WordTypeT DeltaBits = BitWordA ^ BitWordB;
167   Обновляет DiffNumBits операцией += с FPlatformMath::CountBits(DeltaBits)
170 Возвращает FString::Printf(TEXT("%d bits differ"), DiffNumBits)
```

<a id="sym-1487866"></a>

## UE::Net::FNetBitArrayPrinter::PrintDeltaBits

Source/Runtime/Net/Core/Public/Net/Core/NetBitArrayPrinter.h, строка 174 · function

```
FString UE::Net::FNetBitArrayPrinter::PrintDeltaBits(const T & BitArrayA,const U & BitArrayB)
```

AST · строки 174–210

```
176 Операция — using WordTypeT = typename T::StorageWordType;
177 Операция — using WordTypeU = typename U::StorageWordType;
178 Вызывает UE_NETBITARRAY_VALIDATE_BOTH_COMPATIBLE(BitArrayA, BitArrayB)
180 Объявляет — FString Buffer;
181 Вызывает Buffer.Reserve(1024)
183 Объявляет — const WordTypeT* BitWordDataA = BitArrayA.GetData();
184 Объявляет — const WordTypeU* BitWordDataB = BitArrayB.GetData();
186 Объявляет — int32 DiffNumBits = 0;
187 Цикл — for (uint32 WordIndex = 0; WordIndex < BitArrayA.GetNumWords(); ++WordIndex)
189   Объявляет — const WordTypeT BitWordA = BitWordDataA[WordIndex];
190   Объявляет — const WordTypeU BitWordB = BitWordDataB[WordIndex];
192   Объявляет — const WordTypeT DeltaBits = BitWordA ^ BitWordB;
194   Объявляет — const int32 DiffBits = FPlatformMath::CountBits(DeltaBits);
196   Если (DiffBits > 0)
198     Обновляет DiffNumBits операцией += с DiffBits
200     Обновляет Buffer операцией += с FString::Printf(TEXT(" (0x%.2x)[%#.8x]vs[%#.8x]"), WordIndex, BitWordA, BitWordB)
204 Если (Buffer.IsEmpty())
206   Записывает в Buffer значение TEXT(" none")
209 Возвращает FString::Printf(TEXT("%d bits differ:%s"), DiffNumBits, *Buffer)
```

<a id="sym-1487867"></a>

## operator <<

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 20 · prototype

```
FAnsiStringBuilderBase & operator <<(FAnsiStringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486907)

<a id="sym-1487868"></a>

## operator <<

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 21 · prototype

```
FUtf8StringBuilderBase & operator <<(FUtf8StringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486908)

<a id="sym-1487869"></a>

## operator <<

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 22 · prototype

```
FWideStringBuilderBase & operator <<(FWideStringBuilderBase & Builder,const UE::Net::FNetHandle & NetHandle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486909)

<a id="sym-1487870"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 42 · prototype

```
UE::Net::FNetHandle::FNetHandle()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487886)

<a id="sym-1487871"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 43 · prototype

```
UE::Net::FNetHandle::FNetHandle(const FNetHandle & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487887)

<a id="sym-1487872"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 44 · prototype

```
UE::Net::FNetHandle::FNetHandle(FNetHandle && Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487888)

<a id="sym-1487873"></a>

## UE::Net::FNetHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 46 · prototype

```
FNetHandle & UE::Net::FNetHandle::operator =(const FNetHandle & Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487893)

<a id="sym-1487874"></a>

## UE::Net::FNetHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 47 · prototype

```
FNetHandle & UE::Net::FNetHandle::operator =(FNetHandle && Other)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487894)

<a id="sym-1487875"></a>

## UE::Net::FNetHandle::GetId

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 49 · prototype

```
uint64 UE::Net::FNetHandle::GetId() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487895)

<a id="sym-1487876"></a>

## UE::Net::FNetHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 50 · prototype

```
bool UE::Net::FNetHandle::IsValid() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487896)

<a id="sym-1487877"></a>

## UE::Net::FNetHandle::IsCompleteHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 52 · prototype

```
bool UE::Net::FNetHandle::IsCompleteHandle() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487897)

<a id="sym-1487878"></a>

## UE::Net::FNetHandle::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 54 · prototype

```
bool UE::Net::FNetHandle::operator ==(FNetHandle Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487898)

<a id="sym-1487879"></a>

## UE::Net::FNetHandle::operator <

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 55 · prototype

```
bool UE::Net::FNetHandle::operator <(FNetHandle Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487899)

<a id="sym-1487880"></a>

## UE::Net::FNetHandle::operator !=

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 56 · prototype

```
bool UE::Net::FNetHandle::operator !=(FNetHandle Other) const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487900)

<a id="sym-1487881"></a>

## UE::Net::FNetHandle::ToString

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 58 · prototype

```
FString UE::Net::FNetHandle::ToString() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486906)

<a id="sym-1487882"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 72 · prototype

```
UE::Net::FNetHandle::FNetHandle(FObjectKey ObjectKey)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487889)

<a id="sym-1487883"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 73 · prototype

```
UE::Net::FNetHandle::FNetHandle(FInternalValue InInternalValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487890)

<a id="sym-1487884"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 74 · prototype

```
UE::Net::FNetHandle::FNetHandle(uint64 InInternalValue)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487891)

<a id="sym-1487885"></a>

## UE::Net::FNetHandle::GetInternalValue

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 76 · prototype

```
uint64 UE::Net::FNetHandle::GetInternalValue() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487892)

<a id="sym-1487886"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 89 · function

```
UE::Net::FNetHandle::FNetHandle()
```

AST · строки 89–92

```
90 Инициализирует — : Value()
91 Пустое тело функции.
```

<a id="sym-1487887"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 94 · function

```
UE::Net::FNetHandle::FNetHandle(const FNetHandle & Other)
```

AST · строки 94–97

```
95 Инициализирует — : Value(Other.Value)
96 Пустое тело функции.
```

<a id="sym-1487888"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 99 · function

```
UE::Net::FNetHandle::FNetHandle(FNetHandle && Other)
```

AST · строки 99–102

```
100 Инициализирует — : Value(Other.Value)
101 Пустое тело функции.
```

<a id="sym-1487889"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 104 · function

```
UE::Net::FNetHandle::FNetHandle(FObjectKey ObjectKey)
```

AST · строки 104–111

```
108 Инициализирует — : Value(ObjectKey)
110 Пустое тело функции.
```

<a id="sym-1487890"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 113 · function

```
UE::Net::FNetHandle::FNetHandle(FInternalValue InInternalValue)
```

AST · строки 113–120

```
117 Инициализирует — : Value(BitCast<FObjectKey>(InInternalValue))
119 Пустое тело функции.
```

<a id="sym-1487891"></a>

## UE::Net::FNetHandle::FNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 122 · function

```
UE::Net::FNetHandle::FNetHandle(uint64 InInternalValue)
```

AST · строки 122–129

```
126 Инициализирует — : Value(BitCast<FObjectKey>(InInternalValue))
128 Пустое тело функции.
```

<a id="sym-1487892"></a>

## UE::Net::FNetHandle::GetInternalValue

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 131 · function

```
uint64 UE::Net::FNetHandle::GetInternalValue() const
```

AST · строки 131–134

```
133 Возвращает BitCast<uint64>(Value)
```

<a id="sym-1487893"></a>

## UE::Net::FNetHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 136 · function

```
FNetHandle & UE::Net::FNetHandle::operator =(const FNetHandle & Other)
```

Границы Ctags · строки 136–140

```
138 Записывает в Value значение Other.Value
139 Возвращает *this
```

<a id="sym-1487894"></a>

## UE::Net::FNetHandle::operator =

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 142 · function

```
FNetHandle & UE::Net::FNetHandle::operator =(FNetHandle && Other)
```

Границы Ctags · строки 142–146

```
144 Записывает в Value значение Other.Value
145 Возвращает *this
```

<a id="sym-1487895"></a>

## UE::Net::FNetHandle::GetId

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 148 · function

```
uint64 UE::Net::FNetHandle::GetId() const
```

AST · строки 148–155

```
150 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
151   Возвращает (Value.GetIdNumber() >> REMOTE_OBJECT_RESERVED_BIT_SIZE)
152   Ветка препроцессора — #else
153     Возвращает BitCast<FInternalValue>(Value).Id
```

<a id="sym-1487896"></a>

## UE::Net::FNetHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 157 · function

```
bool UE::Net::FNetHandle::IsValid() const
```

AST · строки 157–164

```
159 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
160   Возвращает Value != FRemoteObjectId()
161   Ветка препроцессора — #else
162     Возвращает Value != FObjectKey()
```

<a id="sym-1487897"></a>

## UE::Net::FNetHandle::IsCompleteHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 166 · function

```
bool UE::Net::FNetHandle::IsCompleteHandle() const
```

AST · строки 166–173

```
168 Ветка препроцессора — #if UE_WITH_REMOTE_OBJECT_HANDLE
169   Возвращает Value != FRemoteObjectId()
170   Ветка препроцессора — #else
171     Возвращает Value != FObjectKey()
```

<a id="sym-1487898"></a>

## UE::Net::FNetHandle::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 175 · function

```
bool UE::Net::FNetHandle::operator ==(FNetHandle Other) const
```

AST · строки 175–178

```
177 Возвращает GetId() == Other.GetId()
```

<a id="sym-1487899"></a>

## UE::Net::FNetHandle::operator <

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 180 · function

```
bool UE::Net::FNetHandle::operator <(FNetHandle Other) const
```

AST · строки 180–183

```
182 Возвращает GetId() < Other.GetId()
```

<a id="sym-1487900"></a>

## UE::Net::FNetHandle::operator !=

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 185 · function

```
bool UE::Net::FNetHandle::operator !=(FNetHandle Other) const
```

AST · строки 185–188

```
187 Возвращает GetId() != Other.GetId()
```

<a id="sym-1487901"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandle.h, строка 190 · function

```
uint32 UE::Net::GetTypeHash(FNetHandle Handle)
```

Возвращает результат GetTypeHash с аргументами Handle.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–193

```
192 Возвращает GetTypeHash(Handle.Value)
```

<a id="sym-1487902"></a>

## UE::Net::FNetHandleDestroyer::DestroyNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 18 · prototype

```
void UE::Net::FNetHandleDestroyer::DestroyNetHandle(FNetHandle Handle)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487909)

Комментарий исходника

```
Calls FNetHandleManager::DestroyNetHandle(Handle).
```

<a id="sym-1487903"></a>

## UE::Net::FNetHandleManager::GetNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 30 · prototype

```
FNetHandle UE::Net::FNetHandleManager::GetNetHandle(const UObject *)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486911)

Комментарий исходника

```
Returns the NetHandle for an object if it's present. Assumes Init() has been called.
```

<a id="sym-1487904"></a>

## UE::Net::FNetHandleManager::GetOrCreateNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 33 · prototype

```
FNetHandle UE::Net::FNetHandleManager::GetOrCreateNetHandle(const UObject *)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486912)

Комментарий исходника

```
Returns an existing NetHandle for an object if it's present or creates one if it's not. Assumes Init() has been called.
```

<a id="sym-1487905"></a>

## UE::Net::FNetHandleManager::MakeNetHandleFromId

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 36 · prototype

```
FNetHandle UE::Net::FNetHandleManager::MakeNetHandleFromId(uint32 Id)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486913)

Комментарий исходника

```
Returns a NetHandle given an Id that has previously been extracted from a valid NetHandle. The behavior is implementation defined if the Id was not extracted from a valid NetHandle.
```

<a id="sym-1487906"></a>

## UE::Net::FNetHandleManager::DestroyNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 42 · prototype

```
void UE::Net::FNetHandleManager::DestroyNetHandle(FNetHandle Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486914)

Комментарий исходника

```
Destroys a NetHandle and removes the association between it and the object such that GetObject(Handle) will return nullptr. Assumes Init() has been called.
```

<a id="sym-1487907"></a>

## UE::Net::FNetHandleManager::Init

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 48 · prototype

```
void UE::Net::FNetHandleManager::Init()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486915)

Комментарий исходника

```
Creates a new instance that is used by functions that need it. Checks that no instance exists.
```

<a id="sym-1487908"></a>

## UE::Net::FNetHandleManager::Deinit

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 51 · prototype

```
void UE::Net::FNetHandleManager::Deinit()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486916)

Комментарий исходника

```
Destroys the instance if it exists.
```

<a id="sym-1487909"></a>

## UE::Net::FNetHandleDestroyer::DestroyNetHandle

Source/Runtime/Net/Core/Public/Net/Core/NetHandle/NetHandleManager.h, строка 58 · function

```
void UE::Net::FNetHandleDestroyer::DestroyNetHandle(FNetHandle Handle)
```

Передаёт управление FNetHandleManager::DestroyNetHandle с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает FNetHandleManager::DestroyNetHandle(Handle)
```

<a id="sym-1487910"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogNetToken,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1487911"></a>

## UE::Net::FNetToken::FNetToken

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 47 · function

```
UE::Net::FNetToken::FNetToken()
```

AST · строки 47–50

```
48 Инициализирует — : Value(Invalid)
49 Пустое тело функции.
```

<a id="sym-1487912"></a>

## UE::Net::FNetToken::IsValid

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 52 · function

```
bool UE::Net::FNetToken::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidTokenIndex.

AST · строки 52–55

```
54 Возвращает Index != InvalidTokenIndex
```

<a id="sym-1487913"></a>

## UE::Net::FNetToken::IsAssignedByAuthority

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 57 · function

```
bool UE::Net::FNetToken::IsAssignedByAuthority() const
```

Результат определяет оператор != для левого операнда bIsAssignedByAuthority и правого операнда 0U.

AST · строки 57–60

```
59 Возвращает bIsAssignedByAuthority != 0U
```

<a id="sym-1487914"></a>

## UE::Net::FNetToken::GetIndex

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 62 · function

```
uint32 UE::Net::FNetToken::GetIndex() const
```

AST · строки 62–65

```
64 Возвращает Index
```

<a id="sym-1487915"></a>

## UE::Net::FNetToken::GetTypeId

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 67 · function

```
FTypeId UE::Net::FNetToken::GetTypeId() const
```

AST · строки 67–70

```
69 Возвращает TypeId
```

<a id="sym-1487916"></a>

## UE::Net::FNetToken::operator ==

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 72 · function

```
bool UE::Net::FNetToken::operator ==(const FNetToken & Other) const
```

Результат определяет оператор == для левого операнда Value и правого операнда Other.Value.

AST · строки 72–75

```
74 Возвращает Value == Other.Value
```

<a id="sym-1487917"></a>

## UE::Net::FNetToken::ToString

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 77 · prototype

```
FString UE::Net::FNetToken::ToString() const
```

[Разбор связанной реализации](symbols-1488.md#sym-1487920)

<a id="sym-1487918"></a>

## UE::Net::GetTypeHash

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 79 · function

```
uint32 UE::Net::GetTypeHash(const FNetToken & Token)
```

AST · строки 79–82

```
81 Возвращает ::GetTypeHash(Token.Value)
```

<a id="sym-1487919"></a>

## UE::Net::FNetToken::FNetToken

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 87 · function

```
UE::Net::FNetToken::FNetToken(uint32 InTypeId,uint32 InIndex,ENetTokenAuthority Authority)
```

AST · строки 87–93

```
89 Записывает в Padding значение 0U
90 Записывает в TypeId значение InTypeId
91 Записывает в Index значение InIndex
92 Записывает в bIsAssignedByAuthority значение Authority == ENetTokenAuthority::Authority ? 1U : 0U
```

<a id="sym-1487920"></a>

## UE::Net::FNetToken::ToString

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetToken.h, строка 118 · function

```
FString UE::Net::FNetToken::ToString() const
```

AST · строки 118–123

```
120 Объявляет — FString Result;
121 Записывает в Result значение FString::Printf(TEXT("NetToken (Auth:%u TypeId=%u Index=%u)"), IsAssignedByAuthority(), TypeId, Index)
122 Возвращает Result
```

<a id="sym-1487921"></a>

## UE::Net::FNetTokenExportContext::GetNetTokenStore

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 25 · prototype

```
FNetTokenStore * UE::Net::FNetTokenExportContext::GetNetTokenStore()
```

[Разбор связанной реализации](symbols-1488.md#sym-1487929)

<a id="sym-1487922"></a>

## UE::Net::FNetTokenExportContext::AddNetTokenPendingExport

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 26 · prototype

```
void UE::Net::FNetTokenExportContext::AddNetTokenPendingExport(UE::Net::FNetToken NetToken)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486924)

<a id="sym-1487923"></a>

## UE::Net::FNetTokenExportContext::AppendNetTokensPendingExport

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 27 · prototype

```
void UE::Net::FNetTokenExportContext::AppendNetTokensPendingExport(TArrayView<const UE::Net::FNetToken> NetTokens)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486923)

<a id="sym-1487924"></a>

## UE::Net::FNetTokenExportContext::GetNetTokensPendingExport

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 28 · prototype

```
TArrayView<const UE::Net::FNetToken> UE::Net::FNetTokenExportContext::GetNetTokensPendingExport() const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486925)

<a id="sym-1487925"></a>

## UE::Net::FNetTokenExportContext::GetNetTokenExportContext

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 29 · prototype

```
FNetTokenExportContext * UE::Net::FNetTokenExportContext::GetNetTokenExportContext(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486922)

<a id="sym-1487926"></a>

## UE::Net::FNetTokenExportContext::FNetTokenExportContext

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 34 · prototype

```
UE::Net::FNetTokenExportContext::FNetTokenExportContext(FNetTokenStore * InNetTokenStore,FNetTokenExports * InNetTokensPendingExport)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486921)

<a id="sym-1487927"></a>

## UE::Net::FNetTokenExportScope::FNetTokenExportScope

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 47 · prototype

```
UE::Net::FNetTokenExportScope::FNetTokenExportScope(FNetBitWriter & InNetBitWriter,UE::Net::FNetTokenStore * InNetTokenStore,FNetTokenExportContext::FNetTokenExports & TargetExports,const char * InDebugName="None")
```

[Разбор связанной реализации](symbols-1487.md#sym-1486919)

<a id="sym-1487928"></a>

## UE::Net::FNetTokenExportScope::~FNetTokenExportScope

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 48 · prototype

```
UE::Net::FNetTokenExportScope::~FNetTokenExportScope()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486920)

<a id="sym-1487929"></a>

## UE::Net::FNetTokenExportContext::GetNetTokenStore

Source/Runtime/Net/Core/Public/Net/Core/NetToken/NetTokenExportContext.h, строка 56 · function

```
FNetTokenStore * UE::Net::FNetTokenExportContext::GetNetTokenStore()
```

AST · строки 56–59

```
58 Возвращает NetTokenStore
```

<a id="sym-1487930"></a>

## UE::Net::Private::FNetPropertyConditionManager::FNetPropertyConditionManager

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 22 · prototype

```
UE::Net::Private::FNetPropertyConditionManager::FNetPropertyConditionManager()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486926)

<a id="sym-1487931"></a>

## UE::Net::Private::FNetPropertyConditionManager::~FNetPropertyConditionManager

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 23 · prototype

```
UE::Net::Private::FNetPropertyConditionManager::~FNetPropertyConditionManager()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486927)

<a id="sym-1487932"></a>

## UE::Net::Private::FNetPropertyConditionManager::Get

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 25 · prototype

```
FNetPropertyConditionManager & UE::Net::Private::FNetPropertyConditionManager::Get()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486928)

<a id="sym-1487933"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyActive

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 27 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyActive(const UObject * Object,const uint16 RepIndex,const bool bActive)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486929)

<a id="sym-1487934"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyActiveOverride

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 28 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyActiveOverride(const UObject * Object,const uint16 RepIndex,const bool bIsActive)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486930)

<a id="sym-1487935"></a>

## UE::Net::Private::FNetPropertyConditionManager::SetPropertyDynamicCondition

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 29 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::SetPropertyDynamicCondition(const UObject * Object,const uint16 RepIndex,const ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486931)

<a id="sym-1487936"></a>

## UE::Net::Private::FNetPropertyConditionManager::NotifyObjectDestroyed

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 31 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::NotifyObjectDestroyed(const FObjectKey ObjectKey)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486932)

<a id="sym-1487937"></a>

## UE::Net::Private::FNetPropertyConditionManager::FindOrCreatePropertyTracker

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 33 · prototype

```
TSharedPtr<FRepChangedPropertyTracker> UE::Net::Private::FNetPropertyConditionManager::FindOrCreatePropertyTracker(const FObjectKey ObjectKey)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486933)

<a id="sym-1487938"></a>

## UE::Net::Private::FNetPropertyConditionManager::FindPropertyTracker

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 34 · prototype

```
TSharedPtr<FRepChangedPropertyTracker> UE::Net::Private::FNetPropertyConditionManager::FindPropertyTracker(const FObjectKey ObjectKey) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486934)

<a id="sym-1487939"></a>

## UE::Net::Private::FNetPropertyConditionManager::LogMemory

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 36 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::LogMemory(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486936)

<a id="sym-1487940"></a>

## UE::Net::Private::FNetPropertyConditionManager::FAllowCreateTrackerFromSetPropertyActiveOverrideScope::FAllowCreateTrackerFromSetPropertyActiveOverrideScope

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 41 · function

```
UE::Net::Private::FNetPropertyConditionManager::FAllowCreateTrackerFromSetPropertyActiveOverrideScope::FAllowCreateTrackerFromSetPropertyActiveOverrideScope(FNetPropertyConditionManager & ConditionManager)
```

AST · строки 41–42

```
42 Инициализирует — : GuardValue(ConditionManager.bAllowCreateTrackerFromSetPropertyActiveOverride, true)
42 Пустое тело функции.
```

<a id="sym-1487941"></a>

## UE::Net::Private::FNetPropertyConditionManager::PostGarbageCollect

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditions.h, строка 50 · prototype

```
void UE::Net::Private::FNetPropertyConditionManager::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486935)

<a id="sym-1487942"></a>

## UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditionsDelegates.h, строка 18 · function

```
FOnPropertyCustomConditionChanged & UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyCustomConditionChangedDelegate()
```

Границы Ctags · строки 18–18

```
18 Возвращает OnPropertyCustomConditionChangedDelegate
```

<a id="sym-1487943"></a>

## UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyDynamicConditionChangedDelegate

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/PropertyConditionsDelegates.h, строка 19 · function

```
FOnPropertyDynamicConditionChanged & UE::Net::Private::FPropertyConditionDelegates::GetOnPropertyDynamicConditionChangedDelegate()
```

Границы Ctags · строки 19–19

```
19 Возвращает OnPropertyDynamicConditionChangedDelegate
```

<a id="sym-1487944"></a>

## FRepChangedPropertyTracker::FRepChangedPropertyTracker

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 25 · prototype

```
FRepChangedPropertyTracker::FRepChangedPropertyTracker()
```

Явное объявление · строки 25–25

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1487945"></a>

## FRepChangedPropertyTracker::FRepChangedPropertyTracker

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 26 · prototype

```
FRepChangedPropertyTracker::FRepChangedPropertyTracker(FCustomPropertyConditionState && InActiveState)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486937)

<a id="sym-1487946"></a>

## FRepChangedPropertyTracker::~FRepChangedPropertyTracker

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 28 · prototype

```
FRepChangedPropertyTracker::~FRepChangedPropertyTracker()
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1487947"></a>

## FRepChangedPropertyTracker::CountBytes

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 30 · prototype

```
void FRepChangedPropertyTracker::CountBytes(FArchive & Ar) const
```

[Разбор связанной реализации](symbols-1487.md#sym-1486940)

<a id="sym-1487948"></a>

## FRepChangedPropertyTracker::IsParentActive

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 32 · function

```
bool FRepChangedPropertyTracker::IsParentActive(uint16 ParentIndex) const
```

Возвращает результат ActiveState.GetActiveState с аргументами ParentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает ActiveState.GetActiveState(ParentIndex)
```

<a id="sym-1487949"></a>

## FRepChangedPropertyTracker::GetParentCount

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 37 · function

```
int32 FRepChangedPropertyTracker::GetParentCount() const
```

Возвращает результат ActiveState.GetNumProperties без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает ActiveState.GetNumProperties()
```

<a id="sym-1487950"></a>

## FRepChangedPropertyTracker::GetDynamicCondition

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 42 · function

```
ELifetimeCondition FRepChangedPropertyTracker::GetDynamicCondition(uint16 ParentIndex) const
```

Возвращает результат ActiveState.GetDynamicCondition с аргументами ParentIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает ActiveState.GetDynamicCondition(ParentIndex)
```

<a id="sym-1487951"></a>

## FRepChangedPropertyTracker::GetDynamicConditionChangeCounter

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 47 · function

```
uint32 FRepChangedPropertyTracker::GetDynamicConditionChangeCounter() const
```

Возвращает результат ActiveState.GetDynamicConditionChangeCounter без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает ActiveState.GetDynamicConditionChangeCounter()
```

<a id="sym-1487952"></a>

## FRepChangedPropertyTracker::SetDynamicCondition

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 56 · prototype

```
void FRepChangedPropertyTracker::SetDynamicCondition(const UObject * OwningObject,const uint16 RepIndex,const ELifetimeCondition Condition)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486939)

Комментарий исходника

```
Called from FNetPropertyConditionManager
```

<a id="sym-1487953"></a>

## FRepChangedPropertyTracker::SetCustomIsActiveOverride

Source/Runtime/Net/Core/Public/Net/Core/PropertyConditions/RepChangedPropertyTracker.h, строка 57 · prototype

```
void FRepChangedPropertyTracker::SetCustomIsActiveOverride(const UObject * OwningObject,const uint16 RepIndex,const bool bIsActive)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486938)

<a id="sym-1487954"></a>

## UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 290 · function

```
UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId()
```

AST · строки 290–290

```
290 Инициализирует — : Value(0xFFFFFFFFFFFFFFFFULL)
290 Пустое тело функции.
```

<a id="sym-1487955"></a>

## UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 291 · function

```
UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId(FNetLegacyPushObjectId Id)
```

AST · строки 291–291

```
291 Записывает в Value значение 0xFFFFFFFF00000000ULL | uint32(Id)
```

<a id="sym-1487956"></a>

## UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 292 · function

```
UEPushModelPrivate::FNetPushObjectId::FNetPushObjectId(FNetIrisPushObjectId Id)
```

Выполняет присваивание Value из Id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 292–292

```
292 Записывает в Value значение Id
```

<a id="sym-1487957"></a>

## UEPushModelPrivate::FNetPushObjectId::IsValid

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 294 · function

```
bool UEPushModelPrivate::FNetPushObjectId::IsValid() const
```

AST · строки 294–294

```
294 Возвращает Value != 0xFFFFFFFFFFFFFFFFULL
```

<a id="sym-1487958"></a>

## UEPushModelPrivate::FNetPushObjectId::IsIrisId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 295 · function

```
bool UEPushModelPrivate::FNetPushObjectId::IsIrisId() const
```

AST · строки 295–295

```
295 Возвращает uint32(Value >> 32U) != 0xFFFFFFFFU
```

<a id="sym-1487959"></a>

## UEPushModelPrivate::FNetPushObjectId::GetValue

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 296 · function

```
uint64 UEPushModelPrivate::FNetPushObjectId::GetValue() const
```

AST · строки 296–296

```
296 Возвращает Value
```

<a id="sym-1487960"></a>

## UEPushModelPrivate::FNetPushObjectId::GetLegacyPushObjectId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 298 · function

```
FNetLegacyPushObjectId UEPushModelPrivate::FNetPushObjectId::GetLegacyPushObjectId() const
```

Возвращает результат FNetLegacyPushObjectId с аргументами Value & 0xFFFFFFFFU. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–298

```
298 Возвращает FNetLegacyPushObjectId(Value & 0xFFFFFFFFU)
```

<a id="sym-1487961"></a>

## UEPushModelPrivate::FNetPushObjectId::GetIrisPushObjectId

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 299 · function

```
FNetIrisPushObjectId UEPushModelPrivate::FNetPushObjectId::GetIrisPushObjectId() const
```

AST · строки 299–299

```
299 Возвращает Value
```

<a id="sym-1487962"></a>

## UEPushModelPrivate::FPushModelPerNetDriverHandle::FPushModelPerNetDriverHandle

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 308 · function

```
UEPushModelPrivate::FPushModelPerNetDriverHandle::FPushModelPerNetDriverHandle(const FNetPushPerNetDriverId InNetDriverId,const FNetLegacyPushObjectId InObjectId)
```

AST · строки 308–314

```
309 Инициализирует — : NetDriverId(InNetDriverId) , ObjectId(InObjectId)
313 Вызывает check((INDEX_NONE == ObjectId) == (INDEX_NONE == NetDriverId))
```

<a id="sym-1487963"></a>

## UEPushModelPrivate::FPushModelPerNetDriverHandle::IsValid

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 325 · function

```
const bool UEPushModelPrivate::FPushModelPerNetDriverHandle::IsValid() const
```

Результат определяет оператор != для левого операнда INDEX_NONE и правого операнда ObjectId.

AST · строки 325–328

```
327 Возвращает INDEX_NONE != ObjectId
```

<a id="sym-1487964"></a>

## UEPushModelPrivate::FPushModelPerNetDriverHandle::MakeInvalidHandle

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 330 · function

```
FPushModelPerNetDriverHandle UEPushModelPrivate::FPushModelPerNetDriverHandle::MakeInvalidHandle()
```

Возвращает результат FPushModelPerNetDriverHandle с аргументами INDEX_NONE, INDEX_NONE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 330–333

```
332 Возвращает FPushModelPerNetDriverHandle(INDEX_NONE, INDEX_NONE)
```

<a id="sym-1487965"></a>

## UEPushModelPrivate::IsPushModelEnabled

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 340 · function

```
const bool UEPushModelPrivate::IsPushModelEnabled()
```

AST · строки 340–343

```
342 Возвращает bIsPushModelEnabled
```

<a id="sym-1487966"></a>

## UEPushModelPrivate::MakeBpPropertiesPushModel

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 346 · function

```
const bool UEPushModelPrivate::MakeBpPropertiesPushModel()
```

AST · строки 346–349

```
348 Возвращает bMakeBpPropertiesPushModel
```

<a id="sym-1487967"></a>

## UEPushModelPrivate::IsHandleCreationAllowed

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 352 · prototype

```
bool UEPushModelPrivate::IsHandleCreationAllowed()
```

[Разбор связанной реализации](symbols-1487.md#sym-1486970)

Комментарий исходника

```
Are we allowed to create new push model handles
```

<a id="sym-1487968"></a>

## UEPushModelPrivate::SetHandleCreationAllowed

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 355 · prototype

```
void UEPushModelPrivate::SetHandleCreationAllowed(bool bAllow)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486971)

Комментарий исходника

```
Control if we are allowed to create pushmodel handles
```

<a id="sym-1487969"></a>

## UEPushModelPrivate::ToString

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 357 · function

```
FString UEPushModelPrivate::ToString(const FNetPushObjectId Id)
```

AST с фрагментами · строки 357–360

```
359 Возвращает FString::Printf(TEXT("0x%" UINT64_X_FMT), Id.GetValue())
```

<a id="sym-1487970"></a>

## UEPushModelPrivate::MarkPropertyDirty

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 378 · prototype

```
void UEPushModelPrivate::MarkPropertyDirty(const UObject * Object,const FNetPushObjectId ObjectId,const int32 RepIndex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486962)

Комментарий исходника

```
Marks a specified property as dirty, causing it to be compared the next time the owner is considered
for Replication.

Note, C-Style Array Properties (Static Array is the name used everywhere else here), will
have a RepIndex equal to UProperty::RepIndex + ArrayIndex.

MARK_PROPERTY_DIRTY_FROM_NAME and MARK_PROPERTY_DIRTY_FROM_NAME_STATIC_ARRAY are preferred over
MARK_PROPERTY_DIRTY and MARK_PROPERTY_DIRTY_STATIC_ARRAY, because they offer compile time warnings
for things like invalid Class, Property, Static Array Index, etc., and they'll use compile time
constants instead of relying on UProperty::RepIndex.

@param Object	The object we're marking dirty.
@param ObjectId	The push ID for the object we're marking dirty.
@param RepIndex	The index of the property we're marking dirty. UProperty::RepIndex.
```

<a id="sym-1487971"></a>

## UEPushModelPrivate::MarkPropertyDirty

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 395 · prototype

```
void UEPushModelPrivate::MarkPropertyDirty(const UObject * Object,const FNetPushObjectId ObjectId,const int32 StartRepIndex,const int32 EndRepIndex)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486963)

Комментарий исходника

```
Marks a range of properties as dirty, causing it to be compared the next time the owner is considered
for Replication.

This is primarily used to mark entire Static Arrays 

MARK_PROPERTY_DIRTY_FROM_NAME and MARK_PROPERTY_DIRTY_FROM_NAME_STATIC_ARRAY are preferred over
MARK_PROPERTY_DIRTY and MARK_PROPERTY_DIRTY_STATIC_ARRAY, because they offer compile time warnings
for things like invalid Class, Property, Static Array Index, etc., and they'll use compile time
constants instead of relying on UProperty::RepIndex.

@param Object	The object we're marking dirty.
@param ObjectId	The push ID for the object we're marking dirty.
@param RepIndex	The index of the property we're marking dirty. UProperty::RepIndex.
```

<a id="sym-1487972"></a>

## UEPushModelPrivate::AddPushModelObject

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 402 · prototype

```
const FPushModelPerNetDriverHandle UEPushModelPrivate::AddPushModelObject(const FObjectKey ObjectId,const uint16 NumberOfReplicatedProperties)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486964)

<a id="sym-1487973"></a>

## UEPushModelPrivate::RemovePushModelObject

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 403 · prototype

```
void UEPushModelPrivate::RemovePushModelObject(const FPushModelPerNetDriverHandle Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486965)

<a id="sym-1487974"></a>

## UEPushModelPrivate::GetPerNetDriverState

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 405 · prototype

```
class:FPushModelPerNetDriverState * UEPushModelPrivate::GetPerNetDriverState(const FPushModelPerNetDriverHandle Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486966)

<a id="sym-1487975"></a>

## UEPushModelPrivate::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 407 · prototype

```
bool UEPushModelPrivate::DoesHaveDirtyPropertiesOrRecentlyCollectedGarbage(const FPushModelPerNetDriverHandle Handle)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486967)

<a id="sym-1487976"></a>

## UEPushModelPrivate::ValidateObjectIdReassignment

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 409 · prototype

```
bool UEPushModelPrivate::ValidateObjectIdReassignment(FNetLegacyPushObjectId CurrentId,FNetLegacyPushObjectId NewId)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486968)

<a id="sym-1487977"></a>

## UEPushModelPrivate::LogMemory

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 411 · prototype

```
void UEPushModelPrivate::LogMemory(FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486969)

<a id="sym-1487978"></a>

## UEPushModelPrivate::DECLARE_DELEGATE_ThreeParams

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 414 · prototype

```
UEPushModelPrivate::DECLARE_DELEGATE_ThreeParams(FIrisMarkPropertyDirty,const UObject *,UEPushModelPrivate::FNetIrisPushObjectId,const int32)
```

Явное объявление · строки 414–414

```
Объявляет одноадресный делегат. Аргументы объявления — (FIrisMarkPropertyDirty,const UObject *,UEPushModelPrivate::FNetIrisPushObjectId,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1487979"></a>

## UEPushModelPrivate::DECLARE_DELEGATE_FourParams

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 415 · prototype

```
UEPushModelPrivate::DECLARE_DELEGATE_FourParams(FIrisMarkPropertiesDirty,const UObject *,UEPushModelPrivate::FNetIrisPushObjectId,const int32,const int32)
```

Явное объявление · строки 415–415

```
Объявляет одноадресный делегат. Аргументы объявления — (FIrisMarkPropertiesDirty,const UObject *,UEPushModelPrivate::FNetIrisPushObjectId,const int32,const int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1487980"></a>

## UEPushModelPrivate::SetIrisMarkPropertyDirtyDelegate

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 417 · prototype

```
void UEPushModelPrivate::SetIrisMarkPropertyDirtyDelegate(const FIrisMarkPropertyDirty & Delegate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486960)

<a id="sym-1487981"></a>

## UEPushModelPrivate::SetIrisMarkPropertiesDirtyDelegate

Source/Runtime/Net/Core/Public/Net/Core/PushModel/PushModel.h, строка 418 · prototype

```
void UEPushModelPrivate::SetIrisMarkPropertiesDirtyDelegate(const FIrisMarkPropertiesDirty & Delegate)
```

[Разбор связанной реализации](symbols-1487.md#sym-1486961)

<a id="sym-1487982"></a>

## UE::Net::WriteQuantizedVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 19 · prototype

```
bool UE::Net::WriteQuantizedVector(const int32 Scale,const FVector3d & Value,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487013)

Комментарий исходника

```
Scales the supplied vector and then rounds to an integer value which is serialized.
If scaling cannot improve the precision of any of the components the value will not be scaled before rounding.
If scaling produces a value that would cause any of the components to be clamped then serialization
will fallback to send full precision components.
N.B. The Vector3f and Vector3d variants are bit compatible with eachother, but it's discouraged to mix types
when writing and reading.
```

<a id="sym-1487983"></a>

## UE::Net::WriteQuantizedVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 20 · prototype

```
bool UE::Net::WriteQuantizedVector(const int32 Scale,const FVector3f & Value,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487016)

<a id="sym-1487984"></a>

## UE::Net::ReadQuantizedVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 23 · prototype

```
bool UE::Net::ReadQuantizedVector(const int32 Scale,FVector3d & Value,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487014)

Комментарий исходника

```
Reads a quantized vector that was written using WriteQuantizedVector with the same scale.
```

<a id="sym-1487985"></a>

## UE::Net::ReadQuantizedVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 24 · prototype

```
bool UE::Net::ReadQuantizedVector(const int32 Scale,FVector3f & Value,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487017)

<a id="sym-1487986"></a>

## UE::Net::QuantizeVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 27 · prototype

```
FVector3d UE::Net::QuantizeVector(const int32 Scale,const FVector3d & Value)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487015)

Комментарий исходника

```
Quantize a vector using the same quantization as WriteQuantizedVector followed by ReadQuantizedVector.
```

<a id="sym-1487987"></a>

## UE::Net::QuantizeVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 28 · prototype

```
FVector3f UE::Net::QuantizeVector(const int32 Scale,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487018)

<a id="sym-1487988"></a>

## UE::Net::SerializeQuantizedVector

Source/Runtime/Net/Core/Public/Net/Core/Serialization/QuantizedVectorSerialization.h, строка 31 · function

```
bool UE::Net::SerializeQuantizedVector(FVector & Value,FArchive & Ar)
```

AST · строки 31–41

```
33 Если (Ar.IsLoading())
35   Возвращает ReadQuantizedVector(Scale, Value, Ar)
37 Иначе
39   Возвращает WriteQuantizedVector(Scale, Value, Ar)
```

<a id="sym-1487989"></a>

## UE::Net::CreatePersistentNetDebugName

Source/Runtime/Net/Core/Public/Net/Core/Trace/NetDebugName.h, строка 23 · prototype

```
const FNetDebugName * UE::Net::CreatePersistentNetDebugName(const TCHAR * Name,uint32 NameLen)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487088)

<a id="sym-1487990"></a>

## UE::Net::CreatePersistentNetDebugName

Source/Runtime/Net/Core/Public/Net/Core/Trace/NetDebugName.h, строка 24 · function

```
const FNetDebugName * UE::Net::CreatePersistentNetDebugName(const TCHAR * Name)
```

AST · строки 24–24

```
24 Возвращает CreatePersistentNetDebugName(Name, FCString::Strlen(Name))
```

<a id="sym-1487991"></a>

## UE::Net::GetReliabilityNetDebugName

Source/Runtime/Net/Core/Public/Net/Core/Trace/NetDebugName.h, строка 26 · prototype

```
FNetDebugName const * UE::Net::GetReliabilityNetDebugName(bool bIsReliable)
```

[Разбор связанной реализации](symbols-1488.md#sym-1487087)

<a id="sym-1487992"></a>

## ToCStr

Source/Runtime/Net/Core/Public/Net/Core/Trace/NetDebugName.h, строка 30 · function

```
const TCHAR * ToCStr(const UE::Net::FNetDebugName * DebugName)
```

AST · строки 30–40

```
32 Если (DebugName && DebugName->Name)
34   Возвращает DebugName->Name
36 Иначе
38   Возвращает TEXT("N/A")
```

<a id="sym-1487993"></a>

## UE::Net::Private::FNetTimer::FNetTimer

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 13 · function

```
UE::Net::Private::FNetTimer::FNetTimer(bool bEnabled)
```

AST · строки 13–16

```
14 Инициализирует — : StartCycle(bEnabled ? FPlatformTime::Cycles64() : uint64(0))
15 Пустое тело функции.
```

<a id="sym-1487994"></a>

## UE::Net::Private::FNetTimer::GetCyclesSinceStart

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 18 · function

```
uint64 UE::Net::Private::FNetTimer::GetCyclesSinceStart() const
```

AST · строки 18–18

```
18 Возвращает FPlatformTime::Cycles64() - StartCycle
```

<a id="sym-1487995"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 51 · prototype

```
uint32 GetBitStreamPositionForNetTrace(const UE::Net::FNetBitStreamReader & Stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487996"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 52 · prototype

```
uint32 GetBitStreamPositionForNetTrace(const UE::Net::FNetBitStreamWriter & Stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487997"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 53 · prototype

```
uint32 GetBitStreamPositionForNetTrace(const FBitReader & Stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487998"></a>

## GetBitStreamPositionForNetTrace

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 54 · prototype

```
uint32 GetBitStreamPositionForNetTrace(const FBitWriter & Stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1487999"></a>

## FNetTraceEventScope::FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 142 · prototype

```
FNetTraceEventScope::FNetTraceEventScope(uint64 ObjectId,T & InStream,FNetTraceCollector * InCollector,uint32 Verbosity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488085)

<a id="sym-1488000"></a>

## FNetTraceEventScope::FNetTraceEventScope

Source/Runtime/Net/Core/Public/Net/Core/Trace/Private/NetTraceInternal.h, строка 147 · prototype

```
FNetTraceEventScope::FNetTraceEventScope(TraceNameFunctor && TraceNameFunc,T & InStream,FNetTraceCollector * InCollector,uint32 Verbosity)
```

[Разбор связанной реализации](symbols-1489.md#sym-1488086)

Комментарий исходника

```
When a scope is disabled due to verbosity we want to deffer the tracing of names
We do this by using a lambda, this also allows us to complete eliminate statics if a scope is compiled out due to compile time verbosity
```

