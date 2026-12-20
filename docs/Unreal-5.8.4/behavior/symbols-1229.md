# Записи 1228001–1229000

[По модулям](README.md) · [Предыдущий том](symbols-1228.md) · [Следующий том](symbols-1230.md)

<a id="sym-1228001"></a>

## FBootProfiling::GetAppActivatedCounter

Source/Runtime/Core/Public/ProfilingDebugging/BootProfiling.h, строка 43 · prototype

```
int FBootProfiling::GetAppActivatedCounter(ECounterPhase phase)
```

[Разбор связанной реализации](symbols-1201.md#sym-1200999)

Комментарий исходника

```
Returns the amount of times the app has been activated (mobile/switch) during the specified phase. 
NOTE: returns -1 when an incorrect phase is passed.
```

<a id="sym-1228002"></a>

## CallstackTrace_Create

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 36 · prototype

```
void CallstackTrace_Create(class FMalloc * Malloc)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228010)

Комментарий исходника

```
Creates callstack tracing.
@param Malloc Allocator instance to use.
```

<a id="sym-1228003"></a>

## CallstackTrace_Initialize

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 41 · prototype

```
void CallstackTrace_Initialize()
```

[Разбор связанной реализации](symbols-1229.md#sym-1228011)

Комментарий исходника

```
Initializes callstack tracing. On some platforms this has to be delayed due to initialization order.
```

<a id="sym-1228004"></a>

## CallstackTrace_FilterModule

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 50 · prototype

```
bool CallstackTrace_FilterModule(FStringView ModuleName)
```

Комментарий исходника

```
Filter modules that should be considered for callstack tracing. Only used on
platforms that supports custom stack walking. See platform implementations for
details.
@param ModuleName Name of the module to be filtered
@return True if module should ignored for stack walking, false otherwise
```

<a id="sym-1228005"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 57 · prototype

```
AUTORTFM_OPEN uint32 CallstackTrace_GetCurrentId()
```

[Разбор связанной реализации](symbols-1229.md#sym-1228012)

Комментарий исходника

```
Capture the current callstack, and trace the definition if it has not already been encountered. The returned value
can be used in trace events and be resolved in analysis.
@return Unique id identifying the current callstack.
```

<a id="sym-1228006"></a>

## CallstackTrace_GetFallbackPlatformReturnAddressData

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 73 · function

```
void * CallstackTrace_GetFallbackPlatformReturnAddressData()
```

AST · строки 73–83

```
75 Если (FPlatformTLS::IsValidTlsSlot(GCallStackTracingTlsSlotIndex))
77   Возвращает FPlatformTLS::GetTlsValue(GCallStackTracingTlsSlotIndex)
79 Иначе
81   Возвращает nullptr
```

<a id="sym-1228007"></a>

## CallstackTrace_ResolveFullCallStack

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 88 · function

```
bool CallstackTrace_ResolveFullCallStack()
```

AST · строки 88–91

```
90 Возвращает CallstackTrace_GetFallbackPlatformReturnAddressData() == nullptr
```

<a id="sym-1228008"></a>

## FCallStackTraceLimitResolveScope::FCallStackTraceLimitResolveScope

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 99 · function

```
FORCENOINLINE FCallStackTraceLimitResolveScope::FCallStackTraceLimitResolveScope()
```

AST · строки 99–105

```
101 Если (FPlatformTLS::IsValidTlsSlot(GCallStackTracingTlsSlotIndex))
103   Вызывает FPlatformTLS::SetTlsValue(GCallStackTracingTlsSlotIndex, PLATFORM_RETURN_ADDRESS_FOR_CALLSTACKTRACING())
```

<a id="sym-1228009"></a>

## FCallStackTraceLimitResolveScope::~FCallStackTraceLimitResolveScope

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 107 · function

```
FORCENOINLINE FCallStackTraceLimitResolveScope::~FCallStackTraceLimitResolveScope()
```

AST · строки 107–113

```
109 Если (FPlatformTLS::IsValidTlsSlot(GCallStackTracingTlsSlotIndex))
111   Вызывает FPlatformTLS::SetTlsValue(GCallStackTracingTlsSlotIndex, nullptr)
```

<a id="sym-1228010"></a>

## CallstackTrace_Create

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 118 · function

```
void CallstackTrace_Create(class FMalloc * Malloc)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1228011"></a>

## CallstackTrace_Initialize

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 119 · function

```
void CallstackTrace_Initialize()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-1228012"></a>

## CallstackTrace_GetCurrentId

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 120 · function

```
AUTORTFM_OPEN uint32 CallstackTrace_GetCurrentId()
```

AST · строки 120–120

```
120 Возвращает 0
```

<a id="sym-1228013"></a>

## CallstackTrace_GetCurrentReturnAddressData

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 121 · function

```
void * CallstackTrace_GetCurrentReturnAddressData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 121–121

```
121 Возвращает nullptr
```

<a id="sym-1228014"></a>

## CallstackTrace_GetFallbackPlatformReturnAddressData

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 122 · function

```
void * CallstackTrace_GetFallbackPlatformReturnAddressData()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 122–122

```
122 Возвращает nullptr
```

<a id="sym-1228015"></a>

## CallstackTrace_ResolveFullCallStack

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 123 · function

```
bool CallstackTrace_ResolveFullCallStack()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 123–123

```
123 Возвращает true
```

<a id="sym-1228016"></a>

## FCallstackXORAndRLE::Compress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 135 · function

```
uint32 FCallstackXORAndRLE::Compress(TConstArrayView<uint64> Addresses,TArrayView<uint8> Compressed)
```

AST · строки 135–159

```
137 Вызывает check(Addresses.Num() * 8 <= Compressed.Num())
138 Объявляет — uint32 CompressedBytes = 0;
139 Объявляет — uint64 LastAddress = 0;
140 Цикл — for(uint8 Index = 0; Index < Addresses.Num(); ++Index)
142   Объявляет — const uint64 Address = Addresses[Index];
143   Объявляет — uint64 XorAddress = LastAddress ^ Address;
144   Записывает в LastAddress значение Address
145   Объявляет — const uint8 LeadingZeroes = uint8(FMath::CountLeadingZeros64(XorAddress));
146   Записывает в Compressed[CompressedBytes++] значение LeadingZeroes
147   Если (LeadingZeroes < 64)
149     Объявляет — int8 ValueBits = 64 - LeadingZeroes;
150     Тело цикла — do
152       Записывает в Compressed[CompressedBytes++] значение uint8(0xff & XorAddress)
153       Обновляет XorAddress операцией >>= с 8
154       Обновляет ValueBits операцией -= с 8
150     Условие продолжения — (ValueBits > 0)
158 Возвращает CompressedBytes
```

<a id="sym-1228017"></a>

## FCallstackXORAndRLE::Uncompress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 161 · function

```
uint32 FCallstackXORAndRLE::Uncompress(TConstArrayView<uint8> Compressed,TArrayView<uint64> Addresses,uint32 & OutTotalAddressCount)
```

AST · строки 161–192

```
163 Объявляет — const int32 Bytes = Compressed.Num();
164 Объявляет — int32 ByteIndex = 0;
165 Объявляет — uint64 LastAddress = 0;
166 Цикл с условием — while (ByteIndex < Bytes)
168   Объявляет — uint64 OutAddress = 0;
169   Объявляет — const uint8 LeadingZeroes = Compressed[ByteIndex++];
170   Если (LeadingZeroes < 64)
172     Объявляет — int8 ValueBits = 64 - LeadingZeroes;
173     Объявляет — uint8 BitsShift = 0;
174     Вызывает check(ValueBits <= (Bytes - ByteIndex)*8)
175     Цикл с условием — while (ValueBits > 0)
177       Записывает в OutAddress значение (uint64(Compressed[ByteIndex++]) << BitsShift) | OutAddress
178       Обновляет ValueBits операцией -= с 8
179       Обновляет BitsShift операцией += с 8
182   Записывает в OutAddress значение LastAddress ^ OutAddress
183   Записывает в LastAddress значение OutAddress
185   Если (OutTotalAddressCount < (uint32)Addresses.Num())
187     Записывает в Addresses[OutTotalAddressCount] значение OutAddress
189   Операция — OutTotalAddressCount++
191 Возвращает FMath::Min(OutTotalAddressCount, (uint32)Addresses.Num())
```

<a id="sym-1228018"></a>

## FCallstackDelta7bit::Compress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 201 · function

```
uint32 FCallstackDelta7bit::Compress(TConstArrayView<uint64> Addresses,TArrayView<uint8> Compressed)
```

AST · строки 201–222

```
203 Вызывает check(Addresses.Num() * 10 <= Compressed.Num())
204 Объявляет — uint32 CompressedBytes = 0;
205 Объявляет — uint64 LastAddress = 0;
206 Цикл — for(uint8 Index = 0; Index < Addresses.Num(); ++Index)
208   Объявляет — const uint64 Address = Addresses[Index];
209   Объявляет — const int64 Delta = int64(Address - LastAddress);
210   Записывает в LastAddress значение Address
212   Объявляет — uint64 EncodedAddress = (uint64(Delta) << 1) ^ uint64(Delta >> 63);
213   Тело цикла — do
215     Объявляет — uint8 Byte = EncodedAddress & 0x7F;
216     Обновляет EncodedAddress операцией >>= с 7
217     Записывает в Compressed[CompressedBytes++] значение Byte | uint8((EncodedAddress > 0) << 7)
213   Условие продолжения — (EncodedAddress > 0)
221 Возвращает CompressedBytes
```

<a id="sym-1228019"></a>

## FCallstackDelta7bit::Uncompress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 224 · function

```
uint32 FCallstackDelta7bit::Uncompress(TConstArrayView<uint8> Compressed,TArrayView<uint64> Addresses,uint32 & OutTotalAddressCount)
```

AST · строки 224–252

```
226 Объявляет — const int32 Bytes = Compressed.Num();
227 Объявляет — int32 ByteIndex = 0;
228 Объявляет — uint64 LastAddress = 0;
229 Цикл с условием — while (ByteIndex < Bytes)
231   Объявляет — uint64 EncodedAddress = 0;
232   Объявляет — int Shift = 0;
233   Объявляет — uint8 Byte = 0;
234   Тело цикла — do
236     Записывает в Byte значение Compressed[ByteIndex++]
237     Обновляет EncodedAddress операцией |= с uint64(Byte & 0x7F) << Shift
238     Обновляет Shift операцией += с 7
234   Условие продолжения — (Byte & 0x80)
241   Объявляет — int64 Delta = (EncodedAddress >> 1) ^ -(int64)(EncodedAddress & 1);
242   Объявляет — uint64 Address = LastAddress + Delta;
243   Записывает в LastAddress значение Address
245   Если (OutTotalAddressCount < (uint32)Addresses.Num())
247     Записывает в Addresses[OutTotalAddressCount] значение Address
249   Операция — OutTotalAddressCount++
251 Возвращает FMath::Min(OutTotalAddressCount, (uint32)Addresses.Num())
```

<a id="sym-1228020"></a>

## FCallstackDeltaVarInt::Compress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 261 · function

```
uint32 FCallstackDeltaVarInt::Compress(TConstArrayView<uint64> Addresses,TArrayView<uint8> Compressed)
```

AST · строки 261–276

```
263 Вызывает check(Addresses.Num() * 9 <= Compressed.Num())
264 Объявляет — uint8* CompressedPtr = Compressed.GetData();
265 Объявляет — uint64 LastAddress = 0;
266 Цикл — for(uint8 Index = 0; Index < Addresses.Num(); ++Index)
268   Объявляет — const uint64 Address = Addresses[Index];
269   Объявляет — int64 Delta = int64(Address - LastAddress);
270   Записывает в LastAddress значение Address
272   Объявляет — uint32 BytesCompressed = WriteVarInt(Delta, CompressedPtr);
273   Обновляет CompressedPtr операцией += с BytesCompressed
275 Возвращает uint32(CompressedPtr - Compressed.GetData())
```

<a id="sym-1228021"></a>

## FCallstackDeltaVarInt::Uncompress

Source/Runtime/Core/Public/ProfilingDebugging/CallstackTrace.h, строка 278 · function

```
uint32 FCallstackDeltaVarInt::Uncompress(TConstArrayView<uint8> Compressed,TArrayView<uint64> Addresses,uint32 & OutTotalAddressCount)
```

AST · строки 278–297

```
280 Объявляет — const uint8* CompressedPtr = Compressed.GetData();
281 Объявляет — const uint8* EndPtr = CompressedPtr + Compressed.Num();
282 Объявляет — uint64 Address = 0;
283 Цикл с условием — while (CompressedPtr < EndPtr)
285   Объявляет — uint32 BytesFound = 0;
286   Объявляет — int64 Delta = ReadVarInt(CompressedPtr, BytesFound);
287   Обновляет CompressedPtr операцией += с BytesFound
288   Обновляет Address операцией += с Delta
290   Если (OutTotalAddressCount < (uint32)Addresses.Num())
292     Записывает в Addresses[OutTotalAddressCount] значение Address
294   Операция — OutTotalAddressCount++
296 Возвращает FMath::Min(OutTotalAddressCount, (uint32)Addresses.Num())
```

<a id="sym-1228022"></a>

## FCookStatsManager::TKeyValuePair::TKeyValuePair

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 67 · function

```
FCookStatsManager::TKeyValuePair::TKeyValuePair(KeyType2 && InKey,ValueType2 && InValue)
```

AST · строки 67–70

```
68 Инициализирует — : Key(Forward<KeyType2>(InKey)), Value(Forward<ValueType2>(InValue))
69 Пустое тело функции.
```

<a id="sym-1228023"></a>

## FCookStatsManager::TKeyValuePair::TKeyValuePair

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 71 · function

```
FCookStatsManager::TKeyValuePair::TKeyValuePair()
```

AST · строки 71–73

```
71 Инициализирует — : Key {}, Value {}
72 Пустое тело функции.
```

<a id="sym-1228024"></a>

## FCookStatsManager::TKeyValuePair::operator ==

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 74 · function

```
bool FCookStatsManager::TKeyValuePair::operator ==(const TKeyValuePair & Other) const
```

Результат определяет оператор == для левого операнда Key и правого операнда Other.Key.

AST · строки 74–77

```
76 Возвращает Key == Other.Key
```

<a id="sym-1228025"></a>

## FCookStatsManager::TKeyValuePair::operator !=

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 78 · function

```
bool FCookStatsManager::TKeyValuePair::operator !=(const TKeyValuePair & Other) const
```

Результат определяет оператор != для левого операнда Key и правого операнда Other.Key.

AST · строки 78–81

```
80 Возвращает Key != Other.Key
```

<a id="sym-1228026"></a>

## FCookStatsManager::TKeyValuePair::operator <

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 82 · function

```
bool FCookStatsManager::TKeyValuePair::operator <(const TKeyValuePair & Other) const
```

Результат определяет оператор < для левого операнда Key и правого операнда Other.Key.

AST · строки 82–85

```
84 Возвращает Key < Other.Key
```

<a id="sym-1228027"></a>

## FCookStatsManager::TKeyValuePair::operator ()

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 86 · function

```
UE_FORCEINLINE_HINT bool FCookStatsManager::TKeyValuePair::operator ()(const TKeyValuePair & A,const TKeyValuePair & B) const
```

Результат определяет оператор < для левого операнда A.Key и правого операнда B.Key.

AST · строки 86–89

```
88 Возвращает A.Key < B.Key
```

<a id="sym-1228028"></a>

## FCookStatsManager::MakePair

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 96 · function

```
TKeyValuePair<typename TDecay<KeyType>::Type,typename TDecay<ValueType>::Type> FCookStatsManager::MakePair(KeyType && InKey,ValueType && InValue)
```

AST · строки 96–99

```
98 Возвращает TKeyValuePair<typename TDecay<KeyType>::Type, typename TDecay<ValueType>::Type>(Forward<KeyType>(InKey), Forward<ValueType>(InValue))
```

<a id="sym-1228029"></a>

## FCookStatsManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 108 · prototype

```
FCookStatsManager::DECLARE_MULTICAST_DELEGATE_OneParam(FGatherCookStatsDelegate,AddStatFuncRef)
```

Явное объявление · строки 108–108

```
Объявляет многоадресный делегат. Аргументы объявления — (FGatherCookStatsDelegate,AddStatFuncRef). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1228030"></a>

## FCookStatsManager::LogCookStats

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 114 · prototype

```
void FCookStatsManager::LogCookStats(AddStatFuncRef AddStat)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201017)

Комментарий исходника

```
Called after the cook is finished to gather the stats.
```

<a id="sym-1228031"></a>

## FCookStatsManager::FAutoRegisterCallback::FAutoRegisterCallback

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 120 · function

```
FCookStatsManager::FAutoRegisterCallback::FAutoRegisterCallback(Func Callback)
```

Передаёт управление CookStatsCallbacks.AddLambda с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает CookStatsCallbacks.AddLambda(Callback)
```

<a id="sym-1228032"></a>

## FCookStatsManager::CreateKeyValueArray

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 132 · function

```
TArray<FCookStatsManager::StringKeyValue> FCookStatsManager::CreateKeyValueArray(ArgTypes &&...Args)
```

AST · строки 132–138

```
134 Объявляет — TArray<FCookStatsManager::StringKeyValue> Attrs;
135 Вызывает Attrs.Empty(sizeof...(Args) / 2)
136 Вызывает ImplCreateKeyValueArray(Attrs, Forward<ArgTypes>(Args)...)
137 Возвращает Attrs
```

<a id="sym-1228033"></a>

## FCookStatsManager::ImplCreateKeyValueArray

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 142 · function

```
void FCookStatsManager::ImplCreateKeyValueArray(TArray<FCookStatsManager::StringKeyValue> & Attrs,KeyType && Key)
```

AST · строки 142–145

```
144 Вызывает Attrs.Emplace(LexToString(Forward<KeyType>(Key)), TEXT(""))
```

<a id="sym-1228034"></a>

## FCookStatsManager::ImplCreateKeyValueArray

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 148 · function

```
void FCookStatsManager::ImplCreateKeyValueArray(TArray<FCookStatsManager::StringKeyValue> & Attrs,KeyType && Key,ValueType && Value)
```

AST · строки 148–151

```
150 Вызывает Attrs.Emplace(LexToString(Forward<KeyType>(Key)), LexToString(Forward<ValueType>(Value)))
```

<a id="sym-1228035"></a>

## FCookStatsManager::ImplCreateKeyValueArray

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 154 · function

```
void FCookStatsManager::ImplCreateKeyValueArray(TArray<FCookStatsManager::StringKeyValue> & Attrs,KeyType && Key,ValueType && Value,ArgTypes &&...Args)
```

AST · строки 154–158

```
156 Вызывает Attrs.Emplace(LexToString(Forward<KeyType>(Key)), LexToString(Forward<ValueType>(Value)))
157 Вызывает ImplCreateKeyValueArray(Attrs, Forward<ArgTypes>(Args)...)
```

<a id="sym-1228036"></a>

## FCookStats::CallStats::GameAndOtherThreadAccumulator::Accumulate

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 205 · function

```
void FCookStats::CallStats::GameAndOtherThreadAccumulator::Accumulate(int64 Value,bool bIsInGameThread)
```

AST · строки 205–215

```
207 Если (bIsInGameThread)
209   Обновляет GameThread операцией += с Value
211 Иначе
211   Если (Value != 0)
213     Вызывает OtherThread.Add(Value)
```

<a id="sym-1228037"></a>

## FCookStats::CallStats::GameAndOtherThreadAccumulator::GetAccumulatedValue

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 217 · function

```
int64 FCookStats::CallStats::GameAndOtherThreadAccumulator::GetAccumulatedValue(bool bIsInGameThread) const
```

AST · строки 217–220

```
219 Возвращает bIsInGameThread ? GameThread : OtherThread.GetValue()
```

<a id="sym-1228038"></a>

## FCookStats::CallStats::Accumulate

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 227 · function

```
void FCookStats::CallStats::Accumulate(EHitOrMiss HitOrMiss,EStatType StatType,int64 Value,bool bIsInGameThread)
```

AST · строки 227–230

```
229 Вызывает Accumulators[(uint8)HitOrMiss][(uint8)StatType].Accumulate(Value, bIsInGameThread)
```

<a id="sym-1228039"></a>

## FCookStats::CallStats::GetAccumulatedValue

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 233 · function

```
int64 FCookStats::CallStats::GetAccumulatedValue(EHitOrMiss HitOrMiss,EStatType StatType,bool bIsInGameThread) const
```

AST · строки 233–236

```
235 Возвращает Accumulators[(uint8)HitOrMiss][(uint8)StatType].GetAccumulatedValue(bIsInGameThread)
```

<a id="sym-1228040"></a>

## FCookStats::CallStats::GetAccumulatedValueAnyThread

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 239 · function

```
int64 FCookStats::CallStats::GetAccumulatedValueAnyThread(EHitOrMiss HitOrMiss,EStatType StatType) const
```

AST · строки 239–242

```
241 Возвращает GetAccumulatedValue(HitOrMiss, StatType, true) + GetAccumulatedValue(HitOrMiss, StatType, false)
```

<a id="sym-1228041"></a>

## FCookStats::CallStats::LogStats

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 245 · function

```
void FCookStats::CallStats::LogStats(FCookStatsManager::AddStatFuncRef AddStat,const FString & StatName,const FString & NodeName,const TCHAR * CallName) const
```

AST · строки 245–272

```
247 Объявляет — auto LogStat = [&](EHitOrMiss HitOrMiss, bool bGameThread) { // only report the stat if it's non-zero if (GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) > 0) { AddStat(StatName, FCookStatsManager::CreateKeyValueArray( TEXT("ThreadName"), bGameThread ? TEXT("GameThread") : TEXT("OthrThread"), TEXT("Call"), CallName, TEXT("HitOrMiss"), HitOrMiss == EHitOrMiss::Hit ? TEXT("Hit") : TEXT("Miss"), TEXT("Count"), GetAccumulatedValue(HitOrMiss, EStatType::Counter, bGameThread), TEXT("TimeSec"), (double)GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) * FPlatformTime::GetSecondsPerCycle(), TEXT("MB"), (double)GetAccumulatedValue(HitOrMiss, EStatType::Bytes, bGameThread) / (1024.0 * 1024.0), TEXT("MB/s"), GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) == 0 ? 0.0 : (double)GetAccumulatedValue(HitOrMiss, EStatType::Bytes, bGameThread) / (1024.0 * 1024.0) / ((double)GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) * FPlatformTime::GetSecondsPerCycle()), TEXT("Node"), NodeName )); } };
268 Вызывает LogStat(EHitOrMiss::Hit, true)
269 Вызывает LogStat(EHitOrMiss::Miss, true)
270 Вызывает LogStat(EHitOrMiss::Hit, false)
271 Вызывает LogStat(EHitOrMiss::Miss, false)
```

<a id="sym-1228042"></a>

## FCookStats::CallStats::LogStats::__anonae1806f40102

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 248 · function

```
FCookStats::CallStats::LogStats::__anonae1806f40102(EHitOrMiss HitOrMiss, bool bGameThread)
```

Лямбда AST · строки 248–266

```
247 Захват лямбды — [&]
250 Если (GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) > 0)
252   Вызывает AddStat(StatName, FCookStatsManager::CreateKeyValueArray( TEXT("ThreadName"), bGameThread ? TEXT("GameThread") : TEXT("OthrThread"), TEXT("Call"), CallName, TEXT("HitOrMiss"), HitOrMiss == EHitOrMiss::Hit ? TEXT("Hit") : TEXT("Miss"), TEXT("Count"), GetAccumulatedValue(HitOrMiss, EStatType::Counter, bGameThread), TEXT("TimeSec"), (double)GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) * FPlatformTime::GetSecondsPerCycle(), TEXT("MB"), (double)GetAccumulatedValue(HitOrMiss, EStatType::Bytes, bGameThread) / (1024.0 * 1024.0), TEXT("MB/s"), GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) == 0 ? 0.0 : (double)GetAccumulatedValue(HitOrMiss, EStatType::Bytes, bGameThread) / (1024.0 * 1024.0) / ((double)GetAccumulatedValue(HitOrMiss, EStatType::Cycles, bGameThread) * FPlatformTime::GetSecondsPerCycle()), TEXT("Node"), NodeName ))
```

<a id="sym-1228043"></a>

## FCookStats::CallStats::Combine

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 274 · function

```
void FCookStats::CallStats::Combine(const CallStats & Other)
```

AST · строки 274–287

```
276 Цикл — for (int32 IsGameThread = 0; IsGameThread <= 1; IsGameThread++)
278   Цикл — for (int32 HitOrMiss = 0; HitOrMiss < (uint8)EHitOrMiss::MaxValue; HitOrMiss++)
280     Цикл — for (int32 StatType = 0; StatType < (uint8)EStatType::MaxValue; StatType++)
282       Объявляет — int64 Value = Other.GetAccumulatedValue((EHitOrMiss)HitOrMiss, (EStatType)StatType, IsGameThread == 1);
283       Вызывает Accumulate((EHitOrMiss)HitOrMiss, (EStatType)StatType, Value, IsGameThread == 1)
```

<a id="sym-1228044"></a>

## FCookStats::FScopedStatsCounter::FScopedStatsCounter

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 303 · function

```
FCookStats::FScopedStatsCounter::FScopedStatsCounter(CallStats & InStats)
```

AST · строки 303–308

```
304 Инициализирует — : Stats(InStats) , StartTime(FPlatformTime::Cycles64()) , bIsInGameThread(IsInGameThread())
307 Пустое тело функции.
```

<a id="sym-1228045"></a>

## FCookStats::FScopedStatsCounter::FScopedStatsCounter

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 310 · function

```
FCookStats::FScopedStatsCounter::FScopedStatsCounter(FScopedStatsCounter && InOther)
```

AST · строки 310–320

```
311 Инициализирует — : Stats(InOther.Stats) , StartTime(InOther.StartTime) , BytesProcessed(InOther.BytesProcessed) , bIsInGameThread(InOther.bIsInGameThread) , bCanceled(InOther.bCanceled) , bTrackCyclesOnly(InOther.bTrackCyclesOnly) , HitOrMiss(InOther.HitOrMiss)
319 Вызывает InOther.Cancel()
```

<a id="sym-1228046"></a>

## FCookStats::FScopedStatsCounter::FScopedStatsCounter

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 322 · prototype

```
FCookStats::FScopedStatsCounter::FScopedStatsCounter(const FScopedStatsCounter &)
```

Явное объявление · строки 322–322

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228047"></a>

## FCookStats::FScopedStatsCounter::~FScopedStatsCounter

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 325 · function

```
FCookStats::FScopedStatsCounter::~FScopedStatsCounter()
```

AST · строки 325–339

```
327 Если (!bCanceled)
329   Объявляет — uint64 CurrentTime = FPlatformTime::Cycles64();
330   Объявляет — const uint64 CyclesUsed = CurrentTime - StartTime;
332   Вызывает Stats.Accumulate(HitOrMiss, CallStats::EStatType::Cycles, CyclesUsed, bIsInGameThread)
333   Если (!bTrackCyclesOnly)
335     Вызывает Stats.Accumulate(HitOrMiss, CallStats::EStatType::Counter, 1l, bIsInGameThread)
337   Вызывает Stats.Accumulate(HitOrMiss, CallStats::EStatType::Bytes, BytesProcessed, bIsInGameThread)
```

<a id="sym-1228048"></a>

## FCookStats::FScopedStatsCounter::AddHit

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 343 · function

```
void FCookStats::FScopedStatsCounter::AddHit(int64 InBytesProcessed)
```

AST · строки 343–347

```
345 Записывает в HitOrMiss значение CallStats::EHitOrMiss::Hit
346 Записывает в BytesProcessed значение InBytesProcessed
```

<a id="sym-1228049"></a>

## FCookStats::FScopedStatsCounter::AddMiss

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 350 · function

```
void FCookStats::FScopedStatsCounter::AddMiss(int64 InBytesProcessed=0)
```

AST · строки 350–354

```
352 Записывает в HitOrMiss значение CallStats::EHitOrMiss::Miss
353 Записывает в BytesProcessed значение InBytesProcessed
```

<a id="sym-1228050"></a>

## FCookStats::FScopedStatsCounter::AddHitOrMiss

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 357 · function

```
void FCookStats::FScopedStatsCounter::AddHitOrMiss(CallStats::EHitOrMiss InHitOrMiss,int64 InBytesProcessed)
```

AST · строки 357–361

```
359 Записывает в HitOrMiss значение InHitOrMiss
360 Записывает в BytesProcessed значение InBytesProcessed
```

<a id="sym-1228051"></a>

## FCookStats::FScopedStatsCounter::Cancel

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 364 · function

```
void FCookStats::FScopedStatsCounter::Cancel()
```

Выполняет присваивание bCanceled из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 364–367

```
366 Записывает в bCanceled значение true
```

<a id="sym-1228052"></a>

## FCookStats::FScopedStatsCounter::TrackCyclesOnly

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 370 · function

```
void FCookStats::FScopedStatsCounter::TrackCyclesOnly()
```

Выполняет присваивание bTrackCyclesOnly из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 370–373

```
372 Записывает в bTrackCyclesOnly значение true
```

<a id="sym-1228053"></a>

## FDerivedDataUsageStats::TimeSyncWork

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 416 · function

```
FCookStats::FScopedStatsCounter FDerivedDataUsageStats::TimeSyncWork()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами SyncWorkStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 416–419

```
418 Возвращает FCookStats::FScopedStatsCounter(SyncWorkStats)
```

<a id="sym-1228054"></a>

## FDerivedDataUsageStats::TimeAsyncWait

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 422 · function

```
FCookStats::FScopedStatsCounter FDerivedDataUsageStats::TimeAsyncWait()
```

Возвращает результат FCookStats::FScopedStatsCounter с аргументами AsyncWaitStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает FCookStats::FScopedStatsCounter(AsyncWaitStats)
```

<a id="sym-1228055"></a>

## FDerivedDataUsageStats::LogStats

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 431 · function

```
void FDerivedDataUsageStats::LogStats(FCookStatsManager::AddStatFuncRef AddStat,const FString & StatName,const FString & NodeName) const
```

AST · строки 431–435

```
433 Вызывает SyncWorkStats.LogStats(AddStat, StatName, NodeName, TEXT("SyncWork"))
434 Вызывает AsyncWaitStats.LogStats(AddStat, StatName, NodeName, TEXT("AsyncWait"))
```

<a id="sym-1228056"></a>

## TracePackage

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 445 · prototype

```
void TracePackage(uint64 InId,const FStringView InName)
```

[Одноимённые определения макроса](macros.md#macro-1889)

<a id="sym-1228057"></a>

## TracePackageAssetClass

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 446 · prototype

```
void TracePackageAssetClass(uint64 InId,const FStringView InName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201019)

<a id="sym-1228058"></a>

## ShouldTracePackageInfo

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 447 · prototype

```
bool ShouldTracePackageInfo()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201023)

<a id="sym-1228059"></a>

## TracePackageStatBeginScope

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 451 · prototype

```
void TracePackageStatBeginScope(uint64 InId,uint64 Time,EPackageEventStatType StatType)
```

[Одноимённые определения макроса](macros.md#macro-1891)

<a id="sym-1228060"></a>

## TracePackageStatEndScope

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 452 · prototype

```
void TracePackageStatEndScope(uint64 InId,uint64 Time,EPackageEventStatType StatType)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201021)

<a id="sym-1228061"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 456 · prototype

```
FScopedCookStat::FScopedCookStat(const FScopedCookStat &)
```

Явное объявление · строки 456–456

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228062"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 457 · prototype

```
FScopedCookStat::FScopedCookStat(FScopedCookStat &&)
```

Явное объявление · строки 457–457

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228063"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 459 · function

```
FScopedCookStat::FScopedCookStat(uint64 Id,EPackageEventStatType InStatType)
```

AST · строки 459–464

```
460 Инициализирует — : Id(Id) , StatType(InStatType)
463 Вызывает TracePackageStatBeginScope(Id, FPlatformTime::Cycles64(), StatType)
```

<a id="sym-1228064"></a>

## FScopedCookStat::~FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 466 · function

```
FScopedCookStat::~FScopedCookStat()
```

AST · строки 466–469

```
468 Вызывает TracePackageStatEndScope(Id, FPlatformTime::Cycles64(), StatType)
```

<a id="sym-1228065"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 482 · prototype

```
FScopedCookStat::FScopedCookStat(const FScopedCookStat &)
```

Явное объявление · строки 482–482

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228066"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 483 · prototype

```
FScopedCookStat::FScopedCookStat(FScopedCookStat &&)
```

Явное объявление · строки 483–483

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228067"></a>

## FScopedCookStat::FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 485 · function

```
FScopedCookStat::FScopedCookStat(uint64 Id,EPackageEventStatType InStatType)
```

AST · строки 485–490

```
486 Инициализирует — : Id(Id) , StatType(InStatType)
489 Записывает в StartTimestamp значение FPlatformTime::Cycles64()
```

<a id="sym-1228068"></a>

## FScopedCookStat::~FScopedCookStat

Source/Runtime/Core/Public/ProfilingDebugging/CookStats.h, строка 492 · function

```
FScopedCookStat::~FScopedCookStat()
```

AST · строки 492–496

```
494 Объявляет — uint64 Duration = FPlatformTime::Cycles64() - StartTimestamp;
495 Вызывает TracePackageStat(Id, Duration, StatType)
```

<a id="sym-1228069"></a>

## FCountersTrace::OutputInitCounter

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 49 · prototype

```
uint16 FCountersTrace::OutputInitCounter(const TCHAR * CounterName,ETraceCounterType CounterType,ETraceCounterDisplayHint CounterDisplayHint)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201026)

<a id="sym-1228070"></a>

## FCountersTrace::OutputSetValue

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 50 · prototype

```
void FCountersTrace::OutputSetValue(uint16 CounterId,int64 Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201027)

<a id="sym-1228071"></a>

## FCountersTrace::OutputSetValue

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 51 · prototype

```
void FCountersTrace::OutputSetValue(uint16 CounterId,double Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201028)

<a id="sym-1228072"></a>

## FCountersTrace::AllocAndCopyCounterName

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 53 · prototype

```
const TCHAR * FCountersTrace::AllocAndCopyCounterName(const TCHAR * InCounterName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228073"></a>

## FCountersTrace::FreeCounterName

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 54 · prototype

```
void FCountersTrace::FreeCounterName(const TCHAR * InCounterName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201025)

<a id="sym-1228074"></a>

## FCountersTrace::TCounter::TCounter

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 60 · prototype

```
FCountersTrace::TCounter::TCounter()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228075"></a>

## FCountersTrace::TCounter::TCounter

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 63 · function

```
FCountersTrace::TCounter::TCounter(const TCHAR (& InCounterName)[N],ETraceCounterDisplayHint InCounterDisplayHint)
```

AST · строки 63–70

```
64 Инициализирует — : Value(0) , CounterName(InCounterName) // assumes that InCounterName is a static string , CounterId(0) , CounterFlags(uint8(InCounterDisplayHint))
69 Записывает в CounterId значение OutputInitCounter(InCounterName, CounterType, InCounterDisplayHint)
```

<a id="sym-1228076"></a>

## FCountersTrace::TCounter::TCounter

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 72 · function

```
FCountersTrace::TCounter::TCounter(ETraceCounterNameType InCounterNameType,const TCHAR * InCounterName,ETraceCounterDisplayHint InCounterDisplayHint)
```

AST · строки 72–86

```
73 Инициализирует — : Value(0) , CounterName(InCounterName) , CounterId(0) , CounterFlags(uint8(InCounterDisplayHint))
78 Записывает в CounterId значение OutputInitCounter(InCounterName, CounterType, InCounterDisplayHint)
80 Если (CounterId == 0 && InCounterNameType == TraceCounterNameType_Dynamic)
83   Записывает в CounterName значение AllocAndCopyCounterName(InCounterName)
84   Обновляет CounterFlags операцией |= с uint8(TraceCounterNameType_AllocNameCopy)
```

<a id="sym-1228077"></a>

## FCountersTrace::TCounter::~TCounter

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 88 · function

```
FCountersTrace::TCounter::~TCounter()
```

AST · строки 88–94

```
90 Если (CounterFlags & uint8(TraceCounterNameType_AllocNameCopy))
92   Вызывает FreeCounterName(CounterName)
```

<a id="sym-1228078"></a>

## FCountersTrace::TCounter::LateInit

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 96 · function

```
void FCountersTrace::TCounter::LateInit()
```

AST · строки 96–104

```
98 Объявляет — uint32 OldId = CounterId.load();
99 Если (!OldId)
101   Объявляет — uint32 NewId = OutputInitCounter(CounterName, CounterType, ETraceCounterDisplayHint(CounterFlags & 0xF));
102   Вызывает CounterId.compare_exchange_weak(OldId, NewId)
```

<a id="sym-1228079"></a>

## FCountersTrace::TCounter::Get

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 106 · function

```
ValueType FCountersTrace::TCounter::Get() const
```

AST · строки 106–109

```
108 Возвращает Value
```

<a id="sym-1228080"></a>

## FCountersTrace::TCounter::Set

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 111 · function

```
void FCountersTrace::TCounter::Set(ValueType InValue)
```

AST · строки 111–122

```
113 Если (bUnchecked || Value != InValue)
115   Записывает в Value значение InValue
116   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
118     Вызывает LateInit()
119     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228081"></a>

## FCountersTrace::TCounter::SetIfDifferent

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 124 · function

```
void FCountersTrace::TCounter::SetIfDifferent(ValueType InValue)
```

AST · строки 124–135

```
126 Если (Value != InValue)
128   Записывает в Value значение InValue
129   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
131     Вызывает LateInit()
132     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228082"></a>

## FCountersTrace::TCounter::SetAlways

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 137 · function

```
void FCountersTrace::TCounter::SetAlways(ValueType InValue)
```

AST · строки 137–145

```
139 Записывает в Value значение InValue
140 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
142   Вызывает LateInit()
143   Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228083"></a>

## FCountersTrace::TCounter::Add

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 147 · function

```
void FCountersTrace::TCounter::Add(ValueType InValue)
```

AST · строки 147–158

```
149 Если (bUnchecked || InValue != 0)
151   Обновляет Value операцией += с InValue
152   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
154     Вызывает LateInit()
155     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228084"></a>

## FCountersTrace::TCounter::AddIfNotZero

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 160 · function

```
void FCountersTrace::TCounter::AddIfNotZero(ValueType InValue)
```

AST · строки 160–171

```
162 Если (InValue != 0)
164   Обновляет Value операцией += с InValue
165   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
167     Вызывает LateInit()
168     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228085"></a>

## FCountersTrace::TCounter::AddAlways

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 173 · function

```
void FCountersTrace::TCounter::AddAlways(ValueType InValue)
```

AST · строки 173–181

```
175 Обновляет Value операцией += с InValue
176 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
178   Вызывает LateInit()
179   Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228086"></a>

## FCountersTrace::TCounter::Subtract

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 183 · function

```
void FCountersTrace::TCounter::Subtract(ValueType InValue)
```

AST · строки 183–194

```
185 Если (bUnchecked || InValue != 0)
187   Обновляет Value операцией -= с InValue
188   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
190     Вызывает LateInit()
191     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228087"></a>

## FCountersTrace::TCounter::SubtractIfNotZero

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 196 · function

```
void FCountersTrace::TCounter::SubtractIfNotZero(ValueType InValue)
```

AST · строки 196–207

```
198 Если (InValue != 0)
200   Обновляет Value операцией -= с InValue
201   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
203     Вызывает LateInit()
204     Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228088"></a>

## FCountersTrace::TCounter::SubtractAlways

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 209 · function

```
void FCountersTrace::TCounter::SubtractAlways(ValueType InValue)
```

AST · строки 209–217

```
211 Обновляет Value операцией -= с InValue
212 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
214   Вызывает LateInit()
215   Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228089"></a>

## FCountersTrace::TCounter::Increment

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 219 · function

```
void FCountersTrace::TCounter::Increment()
```

AST · строки 219–227

```
221 Операция — ++Value
222 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
224   Вызывает LateInit()
225   Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228090"></a>

## FCountersTrace::TCounter::Decrement

Source/Runtime/Core/Public/ProfilingDebugging/CountersTrace.h, строка 229 · function

```
void FCountersTrace::TCounter::Decrement()
```

AST · строки 229–237

```
231 Операция — --Value
232 Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CountersChannel))
234   Вызывает LateInit()
235   Вызывает OutputSetValue(uint16(CounterId), Value)
```

<a id="sym-1228091"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 56 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputEventType(const ANSICHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Комментарий исходника

```
Output CPU event definition (spec).
The trace event emitted by this function is an "important event" (so all events emitted will add to the Trace System's cache).
It is the responsibility of the caller code to ensure this function is not abused.
@param Name - The event name
@param File - The source filename
@param Line - The line number in source file
@returns The event definition id
```

<a id="sym-1228092"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 57 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputEventType(const TCHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228093"></a>

## FCpuProfilerTrace::OutputEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 58 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputEventType(FNameParam Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228094"></a>

## FCpuProfilerTrace::OutputEventMetadataSpec

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 69 · prototype

```
FORCENOINLINE void FCpuProfilerTrace::OutputEventMetadataSpec(uint32 SpecId,const TCHAR * StaticName,const TCHAR * NameFormat,const TArray<uint8> & FieldNames)
```

Комментарий исходника

```
Output CPU event metadata spec.
The trace event emitted by this function is an "important event" (so all events emitted will add to the Trace System's cache).
It is the responsibility of the caller code to ensure this function is not abused.
@param SpecId - The SpecId of the event to associate this metadata spec with
@param StaticName - The static name of the event
@param NameFormat - The format string for the event
@param FieldNames - Cbor data representing the serialized field names. These should be descriptive names for the metadata values passed to OutputBeginEventWithMetadata.
```

<a id="sym-1228095"></a>

## FCpuProfilerTrace::OutputMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 77 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputMetadata(uint32 SpecId,const TArray<uint8> & CborData)
```

Комментарий исходника

```
Output CPU event metadata. This metadata can than be associated with multiple timing events emitted with OutputBeginEventWithMetadata.
@param SpecId - The SpecId of the event to associate this metadata with.
@param CborData - The serialized metadata associated with the event.
@returns A MetadataId that can be used with OutputBeginEventWithMetadata. Returns 0 if the cpu channel is off.
```

<a id="sym-1228096"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 87 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputDynamicEventType(const ANSICHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Комментарий исходника

```
Output CPU event definition (spec) for a dynamic event.
The Name will be cached and the trace event will only be emitted once (for each unique Name; even if File or Line changes).
@param Name - The event name
@param File - The source filename
@param Line - The line number in source file
@returns The event definition id
```

<a id="sym-1228097"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 88 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputDynamicEventType(const TCHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228098"></a>

## FCpuProfilerTrace::OutputDynamicEventType

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 89 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputDynamicEventType(FNameParam Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228099"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 100 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputDynamicEventTypeWithId(FNameParam Id,const ANSICHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Комментарий исходника

```
Output CPU event definition (spec) for a dynamic event identified by an FName.
The Id will be cached and the trace event will only be emitted once (for each unique Id; even if Name, File or Line changes).
This is faster and less memory expensive than \ref OutputDynamicEventType that receives ANSICHAR* or TCHAR* name.
@param Id - The id of event
@param Name - The name of event
@param File - The source filename
@param Line - The line number in source file
```

<a id="sym-1228100"></a>

## FCpuProfilerTrace::OutputDynamicEventTypeWithId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 101 · prototype

```
FORCENOINLINE uint32 FCpuProfilerTrace::OutputDynamicEventTypeWithId(FNameParam Id,const TCHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228101"></a>

## FCpuProfilerTrace::OutputBeginEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 107 · prototype

```
void FCpuProfilerTrace::OutputBeginEvent(uint32 SpecId)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201046)

Комментарий исходника

```
Output begin event marker for a given spec. Must always be matched with an end event.
@param SpecId - The event definition id.
```

<a id="sym-1228102"></a>

## FCpuProfilerTrace::OutputBeginEventWithMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 113 · prototype

```
void FCpuProfilerTrace::OutputBeginEventWithMetadata(uint32 MetadataId)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201066)

Комментарий исходника

```
Output begin event marker with metadata for a given spec. Must always be matched with an end event.
@param MetadataId - The MetadataId returned from OutputMetadata.
```

<a id="sym-1228103"></a>

## FCpuProfilerTrace::OutputEndEventWithMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 118 · prototype

```
void FCpuProfilerTrace::OutputEndEventWithMetadata()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201079)

Комментарий исходника

```
Output end event marker for an event traced with OutputBeginEventWithMetadata.
```

<a id="sym-1228104"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 127 · prototype

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(const ANSICHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201049)

Комментарий исходника

```
Output begin event marker for a dynamic event name. This is more expensive than statically known event
names using \ref OutputBeginEvent. Must always be matched with an end event.
@param Name - The name of event
@param File - The source filename
@param Line - The line number in source file
```

<a id="sym-1228105"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 128 · prototype

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(const TCHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201052)

<a id="sym-1228106"></a>

## FCpuProfilerTrace::OutputBeginDynamicEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 138 · prototype

```
void FCpuProfilerTrace::OutputBeginDynamicEvent(FNameParam Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201055)

Комментарий исходника

```
Output begin event marker for a dynamic event identified by an FName. This is more expensive than
statically known event names using \ref OutputBeginEvent, but it is faster than \ref OutputBeginDynamicEvent
that receives ANSICHAR* / TCHAR* name. Must always be matched with an end event.
@param Name - The name of event
@param File - The source filename
@param Line - The line number in source file
```

<a id="sym-1228107"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 149 · prototype

```
void FCpuProfilerTrace::OutputBeginDynamicEventWithId(FNameParam Id,const ANSICHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201058)

Комментарий исходника

```
Output begin event marker for a dynamic event identified by an FName. This is more expensive than
statically known event names using \ref OutputBeginEvent, but it is faster than \ref OutputBeginDynamicEvent
that receives ANSICHAR* / TCHAR* name. Must always be matched with an end event.
@param Id - The id of event
@param Name - The name of event
@param File - The source filename
@param Line - The line number in source file
```

<a id="sym-1228108"></a>

## FCpuProfilerTrace::OutputBeginDynamicEventWithId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 150 · prototype

```
void FCpuProfilerTrace::OutputBeginDynamicEventWithId(FNameParam Id,const TCHAR * Name,const ANSICHAR * File=nullptr,uint32 Line=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201061)

<a id="sym-1228109"></a>

## FCpuProfilerTrace::OutputEndEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 155 · prototype

```
void FCpuProfilerTrace::OutputEndEvent()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201069)

Комментарий исходника

```
Output end event marker for static or dynamic event for the currently open scope.
```

<a id="sym-1228110"></a>

## FCpuProfilerTrace::OutputResumeEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 162 · prototype

```
void FCpuProfilerTrace::OutputResumeEvent(uint64 SpecId,uint32 & TimerScopeDepth)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201064)

Комментарий исходника

```
Output resume marker for a given spec. Must always be matched with an suspend event.
@param SpecId - The unique Resume Event definition id
@param TimerScopeDepth - updates the depth of the current OutputBeginEvent depth
```

<a id="sym-1228111"></a>

## FCpuProfilerTrace::OutputSuspendEvent

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 167 · prototype

```
void FCpuProfilerTrace::OutputSuspendEvent()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201065)

Комментарий исходника

```
Output suspend event marker for the currently open resume event.
```

<a id="sym-1228112"></a>

## FCpuProfilerTrace::FlushThreadBuffer

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 172 · prototype

```
void FCpuProfilerTrace::FlushThreadBuffer()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201094)

Комментарий исходника

```
Make sure all thread data has reached the destination. Can be useful to call this before entering a wait condition that might take a while.
```

<a id="sym-1228113"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 181 · prototype

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,const ANSICHAR * Name,const ANSICHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201040)

Комментарий исходника

```
Get or create a unique event definition id for the given parameters.
@param InOutSpecId - The event definition id.
@param Name - The name of event
@param File - The source filename
@param Line - The line number in source file
```

<a id="sym-1228114"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 182 · prototype

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,const TCHAR * Name,const ANSICHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201042)

<a id="sym-1228115"></a>

## FCpuProfilerTrace::GetOrCreateSpecId

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 183 · prototype

```
void FCpuProfilerTrace::GetOrCreateSpecId(uint32 & InOutSpecId,FNameParam Name,const ANSICHAR * File,uint32 Line)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201044)

<a id="sym-1228116"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 188 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 InSpecId,bool bInCondition)
```

Передаёт управление BeginEventCommon с аргументами InSpecId. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 188–192

```
191 Вызывает BeginEventCommon(InSpecId)
```

<a id="sym-1228117"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 194 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 InSpecId,const UE::Trace::FChannel & InChannel,bool bInCondition)
```

Передаёт управление BeginEventCommon с аргументами InSpecId. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 194–198

```
197 Вызывает BeginEventCommon(InSpecId)
```

<a id="sym-1228118"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 200 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,const ANSICHAR * InEventName,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 200–204

```
203 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228119"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 206 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,const ANSICHAR * InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 206–210

```
209 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228120"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 212 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,const TCHAR * InEventName,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 212–216

```
215 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228121"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 218 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,const TCHAR * InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 218–222

```
221 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228122"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 224 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,FNameParam InEventName,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 224–228

```
227 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228123"></a>

## FCpuProfilerTrace::FEventScope::FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 230 · function

```
FCpuProfilerTrace::FEventScope::FEventScope(uint32 & InOutSpecId,FNameParam InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * File,uint32 Line)
```

Передаёт управление BeginEventCommon с аргументами InOutSpecId, InEventName, File, Line. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 230–234

```
233 Вызывает BeginEventCommon(InOutSpecId, InEventName, File, Line)
```

<a id="sym-1228124"></a>

## FCpuProfilerTrace::FEventScope::~FEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 236 · function

```
FCpuProfilerTrace::FEventScope::~FEventScope()
```

AST · строки 236–242

```
238 Если (bEnabled)
240   Вызывает OutputEndEvent()
```

<a id="sym-1228125"></a>

## FCpuProfilerTrace::FEventScope::BeginEventCommon

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 245 · function

```
void FCpuProfilerTrace::FEventScope::BeginEventCommon(uint32 InSpecId)
```

AST · строки 245–251

```
247 Если (bEnabled)
249   Вызывает OutputBeginEvent(InSpecId)
```

<a id="sym-1228126"></a>

## FCpuProfilerTrace::FEventScope::BeginEventCommon

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 253 · function

```
void FCpuProfilerTrace::FEventScope::BeginEventCommon(uint32 & InOutSpecId,const ANSICHAR * InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 253–260

```
255 Если (bEnabled)
257   Вызывает GetOrCreateSpecId(InOutSpecId, InEventName, File, Line)
258   Вызывает OutputBeginEvent(FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId))
```

<a id="sym-1228127"></a>

## FCpuProfilerTrace::FEventScope::BeginEventCommon

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 262 · function

```
void FCpuProfilerTrace::FEventScope::BeginEventCommon(uint32 & InOutSpecId,const TCHAR * InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 262–269

```
264 Если (bEnabled)
266   Вызывает GetOrCreateSpecId(InOutSpecId, InEventName, File, Line)
267   Вызывает OutputBeginEvent(FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId))
```

<a id="sym-1228128"></a>

## FCpuProfilerTrace::FEventScope::BeginEventCommon

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 271 · function

```
void FCpuProfilerTrace::FEventScope::BeginEventCommon(uint32 & InOutSpecId,FNameParam InEventName,const ANSICHAR * File,uint32 Line)
```

AST · строки 271–278

```
273 Если (bEnabled)
275   Вызывает GetOrCreateSpecId(InOutSpecId, InEventName, File, Line)
276   Вызывает OutputBeginEvent(FPlatformAtomics::AtomicRead_Relaxed((volatile int32*)&InOutSpecId))
```

<a id="sym-1228129"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 285 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(const ANSICHAR * InEventName,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 285–292

```
288 Если (bEnabled)
290   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228130"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 294 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(const ANSICHAR * InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 294–301

```
297 Если (bEnabled)
299   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228131"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 303 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(const TCHAR * InEventName,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 303–310

```
306 Если (bEnabled)
308   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228132"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 312 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(const TCHAR * InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 312–319

```
315 Если (bEnabled)
317   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228133"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 321 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(FNameParam InEventName,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 321–328

```
324 Если (bEnabled)
326   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228134"></a>

## FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 330 · function

```
FCpuProfilerTrace::FDynamicEventScope::FDynamicEventScope(FNameParam InEventName,const UE::Trace::FChannel & InChannel,bool bInCondition,const ANSICHAR * InFile=nullptr,uint32 InLine=0)
```

Границы Ctags · строки 330–337

```
333 Если (bEnabled)
335   Вызывает OutputBeginDynamicEvent(InEventName, InFile, InLine)
```

<a id="sym-1228135"></a>

## FCpuProfilerTrace::FDynamicEventScope::~FDynamicEventScope

Source/Runtime/Core/Public/ProfilingDebugging/CpuProfilerTrace.h, строка 339 · function

```
FCpuProfilerTrace::FDynamicEventScope::~FDynamicEventScope()
```

AST · строки 339–345

```
341 Если (bEnabled)
343   Вызывает OutputEndEvent()
```

<a id="sym-1228136"></a>

## FCsvDeclaredStat::FCsvDeclaredStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 238 · function

```
FCsvDeclaredStat::FCsvDeclaredStat(const TCHAR * InNameString,uint32 InCategoryIndex)
```

AST · строки 238–243

```
239 Инициализирует — : Name(InNameString) , CategoryIndex(InCategoryIndex)
242 Вызывает TRACE_CSV_PROFILER_DECLARED_STAT(Name, InCategoryIndex)
```

<a id="sym-1228137"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 256 · prototype

```
ENUM_CLASS_FLAGS(ECsvProfilerFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1228138"></a>

## FCsvCaptureCommand::FCsvCaptureCommand

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 260 · function

```
FCsvCaptureCommand::FCsvCaptureCommand()
```

AST · строки 260–264

```
261 Инициализирует — : CommandType(ECsvCommandType::Count) , FrameRequested(-1) , Value(-1)
264 Пустое тело функции.
```

<a id="sym-1228139"></a>

## FCsvCaptureCommand::FCsvCaptureCommand

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 266 · function

```
FCsvCaptureCommand::FCsvCaptureCommand(ECsvCommandType InCommandType,uint32 InFrameRequested,uint32 InValue,const FString & InDestinationFolder,const FString & InFilename,ECsvProfilerFlags InFlags)
```

AST · строки 266–273

```
267 Инициализирует — : CommandType(InCommandType) , FrameRequested(InFrameRequested) , Value(InValue) , DestinationFolder(InDestinationFolder) , Filename(InFilename) , Flags(InFlags)
273 Пустое тело функции.
```

<a id="sym-1228140"></a>

## FCsvCaptureCommand::FCsvCaptureCommand

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 275 · function

```
FCsvCaptureCommand::FCsvCaptureCommand(ECsvCommandType InCommandType,uint32 InFrameRequested,TPromise<FString> * InCompletion,TSharedFuture<FString> InFuture)
```

AST · строки 275–280

```
276 Инициализирует — : CommandType(InCommandType) , FrameRequested(InFrameRequested) , Completion(MoveTemp(InCompletion)) , Future(InFuture)
280 Пустое тело функции.
```

<a id="sym-1228141"></a>

## FCsvPersistentCustomStatBase::FCsvPersistentCustomStatBase

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 305 · function

```
FCsvPersistentCustomStatBase::FCsvPersistentCustomStatBase(FName InName,uint32 InCategoryIndex,bool bInResetEachFrame,ECsvPersistentCustomStatType InStatType)
```

AST · строки 305–308

```
306 Инициализирует — : Name(InName), CategoryIndex(InCategoryIndex), bResetEachFrame(bInResetEachFrame), StatType(InStatType)
307 Пустое тело функции.
```

<a id="sym-1228142"></a>

## FCsvPersistentCustomStatBase::GetStatType

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 310 · function

```
ECsvPersistentCustomStatType FCsvPersistentCustomStatBase::GetStatType() const
```

AST · строки 310–313

```
312 Возвращает StatType
```

<a id="sym-1228143"></a>

## TCsvPersistentCustomStat::TCsvPersistentCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 336 · function

```
TCsvPersistentCustomStat::TCsvPersistentCustomStat(FName InName,uint32 InCategoryIndex,bool bInResetEachFrame)
```

AST · строки 336–339

```
337 Инициализирует — : FCsvPersistentCustomStatBase(InName, InCategoryIndex, bInResetEachFrame, ECsvPersistentCustomStatType::Float) , Value(0.0f)
339 Пустое тело функции.
```

<a id="sym-1228144"></a>

## TCsvPersistentCustomStat::Add

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 341 · function

```
float TCsvPersistentCustomStat::Add(float Rhs)
```

AST · строки 341–350

```
343 Объявляет — float Previous = Value.load(std::memory_order_consume);
344 Объявляет — float Desired = Previous + Rhs;
345 Цикл с условием — while (!Value.compare_exchange_weak(Previous, Desired, std::memory_order_release, std::memory_order_consume))
347   Записывает в Desired значение Previous + Rhs
349 Возвращает Desired
```

<a id="sym-1228145"></a>

## TCsvPersistentCustomStat::Sub

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 351 · function

```
float TCsvPersistentCustomStat::Sub(float Rhs)
```

Возвращает результат Add с аргументами -Rhs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 351–354

```
353 Возвращает Add(-Rhs)
```

<a id="sym-1228146"></a>

## TCsvPersistentCustomStat::Set

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 355 · function

```
void TCsvPersistentCustomStat::Set(float NewVal)
```

Возвращает результат Value.store с аргументами NewVal, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 355–358

```
357 Возвращает Value.store(NewVal, std::memory_order_relaxed)
```

<a id="sym-1228147"></a>

## TCsvPersistentCustomStat::GetValue

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 359 · function

```
float TCsvPersistentCustomStat::GetValue()
```

Возвращает результат Value.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 359–362

```
361 Возвращает Value.load()
```

<a id="sym-1228148"></a>

## TCsvPersistentCustomStat::GetClassStatType

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 363 · function

```
ECsvPersistentCustomStatType TCsvPersistentCustomStat::GetClassStatType()
```

AST · строки 363–363

```
363 Возвращает ECsvPersistentCustomStatType::Float
```

<a id="sym-1228149"></a>

## TCsvPersistentCustomStat::TCsvPersistentCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 374 · function

```
TCsvPersistentCustomStat::TCsvPersistentCustomStat(FName InName,uint32 InCategoryIndex,bool bInResetEachFrame)
```

AST · строки 374–377

```
375 Инициализирует — : FCsvPersistentCustomStatBase(InName, InCategoryIndex, bInResetEachFrame, ECsvPersistentCustomStatType::Int) , Value(0)
377 Пустое тело функции.
```

<a id="sym-1228150"></a>

## TCsvPersistentCustomStat::Add

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 379 · function

```
int32 TCsvPersistentCustomStat::Add(int32 Rhs)
```

Возвращает результат Value.fetch_add с аргументами Rhs, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает Value.fetch_add(Rhs, std::memory_order_relaxed)
```

<a id="sym-1228151"></a>

## TCsvPersistentCustomStat::Sub

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 383 · function

```
int32 TCsvPersistentCustomStat::Sub(int32 Rhs)
```

Возвращает результат Value.fetch_sub с аргументами Rhs, std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 383–386

```
385 Возвращает Value.fetch_sub(Rhs, std::memory_order_relaxed)
```

<a id="sym-1228152"></a>

## TCsvPersistentCustomStat::Set

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 387 · function

```
void TCsvPersistentCustomStat::Set(int32 NewVal)
```

Передаёт управление Value.store с аргументами NewVal, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает Value.store(NewVal, std::memory_order_relaxed)
```

<a id="sym-1228153"></a>

## TCsvPersistentCustomStat::GetValue

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 391 · function

```
int32 TCsvPersistentCustomStat::GetValue()
```

Возвращает результат Value.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–394

```
393 Возвращает Value.load()
```

<a id="sym-1228154"></a>

## TCsvPersistentCustomStat::GetClassStatType

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 395 · function

```
ECsvPersistentCustomStatType TCsvPersistentCustomStat::GetClassStatType()
```

AST · строки 395–395

```
395 Возвращает ECsvPersistentCustomStatType::Int
```

<a id="sym-1228155"></a>

## FCsvProfiler::FCsvProfiler

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 420 · prototype

```
FCsvProfiler::FCsvProfiler()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201297)

<a id="sym-1228156"></a>

## FCsvProfiler::~FCsvProfiler

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 421 · prototype

```
FCsvProfiler::~FCsvProfiler()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201299)

<a id="sym-1228157"></a>

## FCsvProfiler::Get

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 422 · prototype

```
FCsvProfiler * FCsvProfiler::Get()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201296)

<a id="sym-1228158"></a>

## FCsvProfiler::Init

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 424 · prototype

```
void FCsvProfiler::Init()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201348)

<a id="sym-1228159"></a>

## FCsvProfiler::PreInit

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 426 · prototype

```
void FCsvProfiler::PreInit(const TCHAR * Commandline)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201347)

<a id="sym-1228160"></a>

## FCsvProfiler::BeginStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 430 · prototype

```
void FCsvProfiler::BeginStat(const char * StatName,uint32 CategoryIndex,const char * NamedEventName=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201315)

Комментарий исходника

```
Push/pop events
```

<a id="sym-1228161"></a>

## FCsvProfiler::BeginStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 431 · prototype

```
void FCsvProfiler::BeginStat(const FName & StatName,uint32 CategoryIndex)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201316)

<a id="sym-1228162"></a>

## FCsvProfiler::EndStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 432 · prototype

```
void FCsvProfiler::EndStat(const char * StatName,uint32 CategoryIndex)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201317)

<a id="sym-1228163"></a>

## FCsvProfiler::EndStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 433 · prototype

```
void FCsvProfiler::EndStat(const FName & StatName,uint32 CategoryIndex)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201318)

<a id="sym-1228164"></a>

## FCsvProfiler::BeginExclusiveStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 435 · prototype

```
void FCsvProfiler::BeginExclusiveStat(const char * StatName,const char * NamedEventName=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201319)

<a id="sym-1228165"></a>

## FCsvProfiler::EndExclusiveStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 436 · prototype

```
void FCsvProfiler::EndExclusiveStat(const char * StatName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201320)

<a id="sym-1228166"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 438 · prototype

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201340)

<a id="sym-1228167"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 439 · prototype

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201342)

<a id="sym-1228168"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 440 · prototype

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201341)

<a id="sym-1228169"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 441 · prototype

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201343)

<a id="sym-1228170"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 442 · prototype

```
void FCsvProfiler::RecordCustomStat(const char * StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201344)

<a id="sym-1228171"></a>

## FCsvProfiler::RecordCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 443 · prototype

```
void FCsvProfiler::RecordCustomStat(const FName & StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201345)

<a id="sym-1228172"></a>

## FCsvProfiler::RecordEndOfPipeCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 445 · prototype

```
void FCsvProfiler::RecordEndOfPipeCustomStat(const FName & StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201346)

<a id="sym-1228173"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 448 · prototype

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,float Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201337)

Комментарий исходника

```
Warning: Don't use this unless the stat is one of a handful of key stats that we want to capture in CSV_PROFILER_MINIMAL mode
```

<a id="sym-1228174"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 449 · prototype

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,int32 Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201338)

<a id="sym-1228175"></a>

## FCsvProfiler::RecordCustomStatMinimal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 450 · prototype

```
void FCsvProfiler::RecordCustomStatMinimal(const char * StatName,uint32 CategoryIndex,double Value,const ECsvCustomStatOp CustomStatOp)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201339)

<a id="sym-1228176"></a>

## FCsvProfiler::RecordEvent

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 452 · prototype

```
void FCsvProfiler::RecordEvent(int32 CategoryIndex,const FString & EventText,bool bLog=true,bool bAllowDelegate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201327)

<a id="sym-1228177"></a>

## FCsvProfiler::RecordEventAtFrameStart

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 453 · prototype

```
void FCsvProfiler::RecordEventAtFrameStart(int32 CategoryIndex,const FString & EventText,bool bLog=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201328)

<a id="sym-1228178"></a>

## FCsvProfiler::RecordEventAtTimestamp

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 454 · prototype

```
void FCsvProfiler::RecordEventAtTimestamp(int32 CategoryIndex,const FString & EventText,uint64 Cycles64,bool bLog=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201336)

<a id="sym-1228179"></a>

## FCsvProfiler::SetMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 457 · prototype

```
void FCsvProfiler::SetMetadata(const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201332)

Комментарий исходника

```
Metadata values set with this function will persist between captures.
```

<a id="sym-1228180"></a>

## FCsvProfiler::SetNonPersistentMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 459 · prototype

```
void FCsvProfiler::SetNonPersistentMetadata(const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201333)

Комментарий исходника

```
Metadata values set with this function will be cleared after the capture ends.
```

<a id="sym-1228181"></a>

## FCsvProfiler::RegisterCategory

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 461 · prototype

```
int32 FCsvProfiler::RegisterCategory(const FString & Name,bool bEnableByDefault,bool bIsGlobal)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201133)

<a id="sym-1228182"></a>

## FCsvProfiler::GetCategoryIndex

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 462 · prototype

```
int32 FCsvProfiler::GetCategoryIndex(const FString & Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201132)

<a id="sym-1228183"></a>

## FCsvProfiler::RecordEventf

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 465 · function

```
void FCsvProfiler::RecordEventf(int32 CategoryIndex,const FmtType & Fmt,Types...Args)
```

AST с фрагментами · строки 465–473

```
467 Операция — UE_AUTORTFM_OPEN { static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.")
470 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FCsvProfiler::RecordEventf");
471 Вызывает RecordEventfInternal(CategoryIndex, true, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1228184"></a>

## FCsvProfiler::RecordEventfNoLog

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 476 · function

```
void FCsvProfiler::RecordEventfNoLog(int32 CategoryIndex,const FmtType & Fmt,Types...Args)
```

AST с фрагментами · строки 476–484

```
478 Операция — UE_AUTORTFM_OPEN { static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.")
481 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FCsvProfiler::RecordEventfNoLog");
482 Вызывает RecordEventfInternal(CategoryIndex, false, (const TCHAR*)Fmt, Args...)
```

<a id="sym-1228185"></a>

## FCsvProfiler::BeginSetWaitStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 486 · prototype

```
void FCsvProfiler::BeginSetWaitStat(const char * StatName,const char * FormattedStatName,const char * FormattedStatNameNonCP)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201321)

<a id="sym-1228186"></a>

## FCsvProfiler::EndSetWaitStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 487 · prototype

```
void FCsvProfiler::EndSetWaitStat()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201322)

<a id="sym-1228187"></a>

## FCsvProfiler::BeginWait

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 489 · prototype

```
void FCsvProfiler::BeginWait()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201323)

<a id="sym-1228188"></a>

## FCsvProfiler::EndWait

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 490 · prototype

```
void FCsvProfiler::EndWait()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201324)

<a id="sym-1228189"></a>

## FCsvProfiler::BeginRegion

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 492 · prototype

```
void FCsvProfiler::BeginRegion(int32 CategoryIndex,const TCHAR * RegionName,const TCHAR * SubCategoryName=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201329)

<a id="sym-1228190"></a>

## FCsvProfiler::EndRegion

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 493 · prototype

```
void FCsvProfiler::EndRegion(int32 CategoryIndex,const TCHAR * RegionName,const TCHAR * SubCategoryName=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201330)

<a id="sym-1228191"></a>

## FCsvProfiler::GetDefaultDirectory

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 495 · prototype

```
FString FCsvProfiler::GetDefaultDirectory()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201325)

<a id="sym-1228192"></a>

## FCsvProfiler::IsCapturing

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 497 · prototype

```
bool FCsvProfiler::IsCapturing()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201350)

<a id="sym-1228193"></a>

## FCsvProfiler::IsCapturing_Renderthread

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 498 · prototype

```
bool FCsvProfiler::IsCapturing_Renderthread()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201362)

<a id="sym-1228194"></a>

## FCsvProfiler::IsWritingFile

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 501 · prototype

```
bool FCsvProfiler::IsWritingFile() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201351)

Комментарий исходника

```
Singleton interface
```

<a id="sym-1228195"></a>

## FCsvProfiler::IsEndCapturePending

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 502 · prototype

```
bool FCsvProfiler::IsEndCapturePending() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201352)

<a id="sym-1228196"></a>

## FCsvProfiler::GetCaptureFrameNumber

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 504 · prototype

```
int32 FCsvProfiler::GetCaptureFrameNumber() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201354)

<a id="sym-1228197"></a>

## FCsvProfiler::GetCaptureFrameNumberRT

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 505 · prototype

```
int32 FCsvProfiler::GetCaptureFrameNumberRT() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201355)

<a id="sym-1228198"></a>

## FCsvProfiler::GetNumFrameToCaptureOnEvent

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 506 · prototype

```
int32 FCsvProfiler::GetNumFrameToCaptureOnEvent() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201356)

<a id="sym-1228199"></a>

## FCsvProfiler::GetCsvID

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 507 · prototype

```
const FGuid & FCsvProfiler::GetCsvID() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201357)

<a id="sym-1228200"></a>

## FCsvProfiler::GetNumBytesWritten

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 508 · prototype

```
uint64 FCsvProfiler::GetNumBytesWritten() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201358)

<a id="sym-1228201"></a>

## FCsvProfiler::EnableCategoryByString

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 510 · prototype

```
bool FCsvProfiler::EnableCategoryByString(const FString & CategoryName) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201359)

<a id="sym-1228202"></a>

## FCsvProfiler::EnableCategoryByIndex

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 511 · prototype

```
void FCsvProfiler::EnableCategoryByIndex(uint32 CategoryIndex,bool bEnable) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201360)

<a id="sym-1228203"></a>

## FCsvProfiler::IsCategoryEnabled

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 512 · prototype

```
bool FCsvProfiler::IsCategoryEnabled(uint32 CategoryIndex) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201361)

<a id="sym-1228204"></a>

## FCsvProfiler::BeginFrame

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 515 · prototype

```
void FCsvProfiler::BeginFrame()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201300)

Комментарий исходника

```
Per-frame update
```

<a id="sym-1228205"></a>

## FCsvProfiler::EndFrame

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 516 · prototype

```
void FCsvProfiler::EndFrame()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201302)

<a id="sym-1228206"></a>

## FCsvProfiler::BeginCapture

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 519 · prototype

```
void FCsvProfiler::BeginCapture(int InNumFramesToCapture=-1,const FString & InDestinationFolder=FString (),const FString & InFilename=FString (),ECsvProfilerFlags InFlags=ECsvProfilerFlags::None)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201309)

Комментарий исходника

```
Begin Capture
```

<a id="sym-1228207"></a>

## FCsvProfiler::EndCapture

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 529 · prototype

```
TSharedFuture<FString> FCsvProfiler::EndCapture(FGraphEventRef EventToSignal={})
```

[Разбор связанной реализации](symbols-1202.md#sym-1201310)

Комментарий исходника

```
End Capture
EventToSignal is optional. If provided, the CSV profiler will signal the event when the async file write is complete.
The returned TFuture can be waited on to retrieve the filename of the csv file that was written to disk.
```

<a id="sym-1228208"></a>

## FCsvProfiler::OnEndFramePostFork

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 532 · prototype

```
void FCsvProfiler::OnEndFramePostFork()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201304)

Комментарий исходника

```
Called at the end of the first frame after forking
```

<a id="sym-1228209"></a>

## FCsvProfiler::BeginFrameRT

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 535 · prototype

```
void FCsvProfiler::BeginFrameRT()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201305)

Комментарий исходника

```
Renderthread begin/end frame
```

<a id="sym-1228210"></a>

## FCsvProfiler::EndFrameRT

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 536 · prototype

```
void FCsvProfiler::EndFrameRT()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201306)

<a id="sym-1228211"></a>

## FCsvProfiler::BeginFrameEOP

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 538 · prototype

```
void FCsvProfiler::BeginFrameEOP()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201307)

<a id="sym-1228212"></a>

## FCsvProfiler::UpdateFrameTime

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 541 · prototype

```
void FCsvProfiler::UpdateFrameTime()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201308)

Комментарий исходника

```
Called from the engine tick at the point where we should compute the current frame time.
```

<a id="sym-1228213"></a>

## FCsvProfiler::SetDeviceProfileName

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 543 · prototype

```
void FCsvProfiler::SetDeviceProfileName(FString InDeviceProfileName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201314)

<a id="sym-1228214"></a>

## FCsvProfiler::GetOutputFilename

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 545 · function

```
FString FCsvProfiler::GetOutputFilename() const
```

AST · строки 545–545

```
545 Возвращает OutputFilename
```

<a id="sym-1228215"></a>

## FCsvProfiler::GetMetadataMapCopy

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 546 · prototype

```
TMap<FString,FString> FCsvProfiler::GetMetadataMapCopy()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201334)

<a id="sym-1228216"></a>

## FCsvProfiler::IsWaitTrackingEnabledOnCurrentThread

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 548 · prototype

```
bool FCsvProfiler::IsWaitTrackingEnabledOnCurrentThread()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201353)

<a id="sym-1228217"></a>

## FCsvProfiler::GetFrameExecCommands

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 550 · prototype

```
void FCsvProfiler::GetFrameExecCommands(TArray<FString> & OutFrameCommands)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201134)

<a id="sym-1228218"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 553 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE(FOnCSVProfileStart)
```

Явное объявление · строки 553–553

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileStart). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1228219"></a>

## FCsvProfiler::OnCSVProfileStart

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 554 · function

```
FOnCSVProfileStart & FCsvProfiler::OnCSVProfileStart()
```

Границы Ctags · строки 554–554

```
554 Возвращает OnCSVProfileStartDelegate
```

<a id="sym-1228220"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 557 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE(FOnCSVProfileFirstFrame)
```

Явное объявление · строки 557–557

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileFirstFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1228221"></a>

## FCsvProfiler::OnCSVProfileFirstFrame

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 558 · function

```
FOnCSVProfileFirstFrame & FCsvProfiler::OnCSVProfileFirstFrame()
```

Границы Ctags · строки 558–558

```
558 Возвращает OnCSVProfileFirstFrameDelegate
```

<a id="sym-1228222"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 561 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE(FOnCSVProfileEndRequested)
```

Явное объявление · строки 561–561

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileEndRequested). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1228223"></a>

## FCsvProfiler::OnCSVProfileEndRequested

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 562 · function

```
FOnCSVProfileEndRequested & FCsvProfiler::OnCSVProfileEndRequested()
```

Границы Ctags · строки 562–562

```
562 Возвращает OnCSVProfileEndRequestedDelegate
```

<a id="sym-1228224"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 564 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE(FOnCSVProfileEnd)
```

Явное объявление · строки 564–564

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileEnd). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1228225"></a>

## FCsvProfiler::OnCSVProfileEnd

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 565 · function

```
FOnCSVProfileEnd & FCsvProfiler::OnCSVProfileEnd()
```

Границы Ctags · строки 565–565

```
565 Возвращает OnCSVProfileEndDelegate
```

<a id="sym-1228226"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 567 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE_OneParam(FOnCSVProfileFinished,const FString &)
```

Явное объявление · строки 567–567

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileFinished,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1228227"></a>

## FCsvProfiler::OnCSVProfileFinished

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 568 · function

```
FOnCSVProfileFinished & FCsvProfiler::OnCSVProfileFinished()
```

Границы Ctags · строки 568–568

```
568 Возвращает OnCSVProfileFinishedDelegate
```

<a id="sym-1228228"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 571 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE(FOnCSVProfileEndFrame)
```

Явное объявление · строки 571–571

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVProfileEndFrame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1228229"></a>

## FCsvProfiler::OnCSVProfileEndFrame

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 572 · function

```
FOnCSVProfileEndFrame & FCsvProfiler::OnCSVProfileEndFrame()
```

Границы Ctags · строки 572–572

```
572 Возвращает OnCSVProfileEndFrameDelegate
```

<a id="sym-1228230"></a>

## FCsvProfiler::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 576 · prototype

```
FCsvProfiler::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCSVEvent,const FString &,const FString &)
```

Явное объявление · строки 576–576

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCSVEvent,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1228231"></a>

## FCsvProfiler::OnCSVProfileEvent

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 577 · function

```
FOnCSVEvent & FCsvProfiler::OnCSVProfileEvent()
```

Границы Ctags · строки 577–577

```
577 Возвращает OnCSVProfileEventDelegate
```

<a id="sym-1228232"></a>

## FCsvProfiler::SetRenderThreadId

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 579 · function

```
void FCsvProfiler::SetRenderThreadId(uint32 InRenderThreadId)
```

Выполняет присваивание RenderThreadId из InRenderThreadId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 579–582

```
581 Записывает в RenderThreadId значение InRenderThreadId
```

<a id="sym-1228233"></a>

## FCsvProfiler::SetRHIThreadId

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 584 · function

```
void FCsvProfiler::SetRHIThreadId(uint32 InRHIThreadId)
```

Выполняет присваивание RHIThreadId из InRHIThreadId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 584–587

```
586 Записывает в RHIThreadId значение InRHIThreadId
```

<a id="sym-1228234"></a>

## FCsvProfiler::GetOrCreatePersistentCustomStatInt

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 591 · prototype

```
TCsvPersistentCustomStat<int32> * FCsvProfiler::GetOrCreatePersistentCustomStatInt(FName Name,int32 CategoryIndex=CSV_CATEGORY_INDEX_GLOBAL,bool bResetEachFrame=false)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201364)

Комментарий исходника

```
Persistent custom stat methods. These are pre-registered custom stats whose value can persist over multiple frames
They are lower overhead than normal custom stats because accumulate ops don't require memory allocation
```

<a id="sym-1228235"></a>

## FCsvProfiler::GetOrCreatePersistentCustomStatFloat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 592 · prototype

```
TCsvPersistentCustomStat<float> * FCsvProfiler::GetOrCreatePersistentCustomStatFloat(FName Name,int32 CategoryIndex=CSV_CATEGORY_INDEX_GLOBAL,bool bResetEachFrame=false)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201365)

<a id="sym-1228236"></a>

## FCsvProfiler::RecordEventfInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 595 · prototype

```
void VARARGS FCsvProfiler::RecordEventfInternal(int32 CategoryIndex,bool bLog,const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 471](symbols-1229.md#sym-1228183) · [строка 482](symbols-1229.md#sym-1228184)

<a id="sym-1228237"></a>

## FCsvProfiler::InitInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 597 · prototype

```
void FCsvProfiler::InitInternal()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201349)

<a id="sym-1228238"></a>

## FCsvProfiler::RecordRegionEventInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 599 · prototype

```
void FCsvProfiler::RecordRegionEventInternal(const TCHAR * CategoryName,const TCHAR * RegionName,const TCHAR * SubCategoryName,bool bBegin)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201331)

<a id="sym-1228239"></a>

## FCsvProfiler::SetMetadataInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 607 · prototype

```
void FCsvProfiler::SetMetadataInternal(const TCHAR * Key,const TCHAR * Value,bool bSanitize=true,EMetadataPersistenceType PersistenceType=EMetadataPersistenceType::Persistent)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201335)

<a id="sym-1228240"></a>

## FCsvProfiler::FinalizeCsvFile

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 609 · prototype

```
void FCsvProfiler::FinalizeCsvFile()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201313)

<a id="sym-1228241"></a>

## FCsvProfiler::ProcessStatData

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 611 · prototype

```
float FCsvProfiler::ProcessStatData(FCsvProcessThreadDataStats * OutNumStatEntriesProcessed=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201363)

<a id="sym-1228242"></a>

## FCsvProfiler::BeginCaptureInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 613 · prototype

```
void FCsvProfiler::BeginCaptureInternal(const FCsvCaptureCommand & CurrentCommand)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201301)

<a id="sym-1228243"></a>

## FCsvProfiler::TryEndCaptureInternal

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 615 · prototype

```
bool FCsvProfiler::TryEndCaptureInternal(const FCsvCaptureCommand & CurrentCommand)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201303)

<a id="sym-1228244"></a>

## FScopedCsvStat::FScopedCsvStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 663 · function

```
FScopedCsvStat::FScopedCsvStat(const char * InStatName,uint32 InCategoryIndex,const char * InNamedEventName=nullptr)
```

AST с фрагментами · строки 663–669

```
664 Инициализирует — : StatName(InStatName) , CategoryIndex(InCategoryIndex)
667 Операция — UE_AUTORTFM_OPEN{ FCsvProfiler::BeginStat(StatName, CategoryIndex, InNamedEventName); }
668 Вызывает AutoRTFM::PushOnAbortHandler(this, [SN = StatName, CI = CategoryIndex](){ FCsvProfiler::EndStat(SN, CI); })
```

<a id="sym-1228245"></a>

## FScopedCsvStat::FScopedCsvStat::__anon751155880102

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 668 · function

```
FScopedCsvStat::FScopedCsvStat::__anon751155880102()
```

Лямбда AST · строки 668–668

```
668 Захват лямбды — [SN = StatName, CI = CategoryIndex]
668 Вызывает FCsvProfiler::EndStat(SN, CI)
```

<a id="sym-1228246"></a>

## FScopedCsvStat::~FScopedCsvStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 671 · function

```
FScopedCsvStat::~FScopedCsvStat()
```

AST с фрагментами · строки 671–675

```
673 Вызывает AutoRTFM::PopOnAbortHandler(this)
674 Операция — UE_AUTORTFM_OPEN{ FCsvProfiler::EndStat(StatName, CategoryIndex); }
```

<a id="sym-1228247"></a>

## FScopedCsvStatConditional::FScopedCsvStatConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 683 · function

```
FScopedCsvStatConditional::FScopedCsvStatConditional(const char * InStatName,uint32 InCategoryIndex,bool bInCondition,const char * InNamedEventName=nullptr)
```

AST · строки 683–692

```
684 Инициализирует — : StatName(InStatName) , CategoryIndex(InCategoryIndex) , bCondition(bInCondition)
688 Если (bCondition)
690   Вызывает FCsvProfiler::BeginStat(StatName, CategoryIndex, InNamedEventName)
```

<a id="sym-1228248"></a>

## FScopedCsvStatConditional::~FScopedCsvStatConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 694 · function

```
FScopedCsvStatConditional::~FScopedCsvStatConditional()
```

AST · строки 694–700

```
696 Если (bCondition)
698   Вызывает FCsvProfiler::EndStat(StatName, CategoryIndex)
```

<a id="sym-1228249"></a>

## FScopedCsvStatExclusive::FScopedCsvStatExclusive

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 710 · function

```
FScopedCsvStatExclusive::FScopedCsvStatExclusive(const char * InStatName,const char * InNamedEventName=nullptr)
```

AST с фрагментами · строки 710–715

```
711 Инициализирует — : StatName(InStatName)
713 Операция — UE_AUTORTFM_OPEN{ FCsvProfiler::BeginExclusiveStat(StatName, InNamedEventName); }
714 Вызывает AutoRTFM::PushOnAbortHandler(this, [SN = StatName](){ FCsvProfiler::EndExclusiveStat(SN); })
```

<a id="sym-1228250"></a>

## FScopedCsvStatExclusive::FScopedCsvStatExclusive::__anon751155880202

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 714 · function

```
FScopedCsvStatExclusive::FScopedCsvStatExclusive::__anon751155880202()
```

Лямбда AST · строки 714–714

```
714 Захват лямбды — [SN = StatName]
714 Вызывает FCsvProfiler::EndExclusiveStat(SN)
```

<a id="sym-1228251"></a>

## FScopedCsvStatExclusive::~FScopedCsvStatExclusive

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 717 · function

```
FScopedCsvStatExclusive::~FScopedCsvStatExclusive()
```

AST с фрагментами · строки 717–721

```
719 Вызывает AutoRTFM::PopOnAbortHandler(this)
720 Операция — UE_AUTORTFM_OPEN{ FCsvProfiler::EndExclusiveStat(StatName); }
```

<a id="sym-1228252"></a>

## FScopedCsvStatExclusiveConditional::FScopedCsvStatExclusiveConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 728 · function

```
FScopedCsvStatExclusiveConditional::FScopedCsvStatExclusiveConditional(const char * InStatName,bool bInCondition,const char * InNamedEventName=nullptr)
```

AST · строки 728–736

```
729 Инициализирует — : StatName(InStatName) , bCondition(bInCondition)
732 Если (bCondition)
734   Вызывает FCsvProfiler::BeginExclusiveStat(StatName, InNamedEventName)
```

<a id="sym-1228253"></a>

## FScopedCsvStatExclusiveConditional::~FScopedCsvStatExclusiveConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 738 · function

```
FScopedCsvStatExclusiveConditional::~FScopedCsvStatExclusiveConditional()
```

AST · строки 738–744

```
740 Если (bCondition)
742   Вызывает FCsvProfiler::EndExclusiveStat(StatName)
```

<a id="sym-1228254"></a>

## FScopedCsvStatRecursive::FScopedCsvStatRecursive

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 755 · function

```
FScopedCsvStatRecursive::FScopedCsvStatRecursive(int32 & InEntryCounter,const char * InStatName,uint32 InCategoryIndex,const char * InNamedEventName=nullptr)
```

AST · строки 755–765

```
756 Инициализирует — : StatName(InStatName) , CategoryIndex(InCategoryIndex) , EntryCounter(InEntryCounter)
760 Операция — ++EntryCounter
761 Если (EntryCounter == 1)
763   Вызывает FCsvProfiler::BeginStat(StatName, CategoryIndex, InNamedEventName)
```

<a id="sym-1228255"></a>

## FScopedCsvStatRecursive::~FScopedCsvStatRecursive

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 766 · function

```
FScopedCsvStatRecursive::~FScopedCsvStatRecursive()
```

AST · строки 766–773

```
768 Если (EntryCounter == 1)
770   Вызывает FCsvProfiler::EndStat(StatName, CategoryIndex)
772 Операция — --EntryCounter
```

<a id="sym-1228256"></a>

## FScopedCsvStatRecursiveConditional::FScopedCsvStatRecursiveConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 783 · function

```
FScopedCsvStatRecursiveConditional::FScopedCsvStatRecursiveConditional(int32 & InEntryCounter,const char * InStatName,uint32 InCategoryIndex,bool bInCondition,const char * InNamedEventName=nullptr)
```

AST · строки 783–797

```
784 Инициализирует — : StatName(InStatName) , CategoryIndex(InCategoryIndex) , EntryCounter(InEntryCounter) , bCondition(bInCondition)
789 Если (bCondition)
791   Операция — ++EntryCounter
792   Если (EntryCounter == 1)
794     Вызывает FCsvProfiler::BeginStat(StatName, CategoryIndex, InNamedEventName)
```

<a id="sym-1228257"></a>

## FScopedCsvStatRecursiveConditional::~FScopedCsvStatRecursiveConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 798 · function

```
FScopedCsvStatRecursiveConditional::~FScopedCsvStatRecursiveConditional()
```

AST · строки 798–808

```
800 Если (bCondition)
802   Если (EntryCounter == 1)
804     Вызывает FCsvProfiler::EndStat(StatName, CategoryIndex)
806   Операция — --EntryCounter
```

<a id="sym-1228258"></a>

## FScopedCsvWaitConditional::FScopedCsvWaitConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 814 · function

```
FScopedCsvWaitConditional::FScopedCsvWaitConditional(bool bInCondition)
```

AST · строки 814–821

```
815 Инициализирует — : bCondition(bInCondition)
817 Если (bCondition)
819   Вызывает FCsvProfiler::BeginWait()
```

<a id="sym-1228259"></a>

## FScopedCsvWaitConditional::~FScopedCsvWaitConditional

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 823 · function

```
FScopedCsvWaitConditional::~FScopedCsvWaitConditional()
```

AST · строки 823–829

```
825 Если (bCondition)
827   Вызывает FCsvProfiler::EndWait()
```

<a id="sym-1228260"></a>

## FScopedCsvSetWaitStat::FScopedCsvSetWaitStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 837 · function

```
FScopedCsvSetWaitStat::FScopedCsvSetWaitStat(const char * InStatName=nullptr,const char * InFormattedStatName=nullptr,const char * InFormattedStatNameNonCP=nullptr)
```

AST · строки 837–846

```
841 Инициализирует — : StatName(InStatName) , FormattedStatName(InFormattedStatName) , FormattedStatNameNonCP(InFormattedStatNameNonCP)
845 Вызывает FCsvProfiler::BeginSetWaitStat(StatName, FormattedStatName, FormattedStatNameNonCP)
```

<a id="sym-1228261"></a>

## FScopedCsvSetWaitStat::~FScopedCsvSetWaitStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 848 · function

```
FScopedCsvSetWaitStat::~FScopedCsvSetWaitStat()
```

Передаёт управление FCsvProfiler::EndSetWaitStat без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 848–851

```
850 Вызывает FCsvProfiler::EndSetWaitStat()
```

<a id="sym-1228262"></a>

## FCsvCategory::FCsvCategory

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 860 · function

```
FCsvCategory::FCsvCategory()
```

AST · строки 860–860

```
860 Инициализирует — : Index(-1)
860 Пустое тело функции.
```

<a id="sym-1228263"></a>

## FCsvCategory::FCsvCategory

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfiler.h, строка 861 · function

```
FCsvCategory::FCsvCategory(const TCHAR * CategoryString,bool bDefaultValue,bool bIsGlobal=false)
```

AST · строки 861–865

```
863 Записывает в Name значение CategoryString
864 Записывает в Index значение FCsvProfiler::RegisterCategory(Name, bDefaultValue, bIsGlobal)
```

<a id="sym-1228264"></a>

## FCsvProfilerTrace::OutputRegisterCategory

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 26 · prototype

```
void FCsvProfilerTrace::OutputRegisterCategory(int32 Index,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201371)

<a id="sym-1228265"></a>

## FCsvProfilerTrace::OutputInlineStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 27 · prototype

```
void FCsvProfilerTrace::OutputInlineStat(const char * StatName,int32 CategoryIndex)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201372)

<a id="sym-1228266"></a>

## FCsvProfilerTrace::OutputInlineStatExclusive

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 28 · prototype

```
void FCsvProfilerTrace::OutputInlineStatExclusive(const char * StatName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201374)

<a id="sym-1228267"></a>

## FCsvProfilerTrace::OutputDeclaredStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 29 · prototype

```
void FCsvProfilerTrace::OutputDeclaredStat(const FName & StatName,int32 CategoryIndex)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201375)

<a id="sym-1228268"></a>

## FCsvProfilerTrace::OutputBeginStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 30 · prototype

```
void FCsvProfilerTrace::OutputBeginStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201376)

<a id="sym-1228269"></a>

## FCsvProfilerTrace::OutputBeginStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 31 · prototype

```
void FCsvProfilerTrace::OutputBeginStat(const FName & StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201377)

<a id="sym-1228270"></a>

## FCsvProfilerTrace::OutputEndStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 32 · prototype

```
void FCsvProfilerTrace::OutputEndStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201378)

<a id="sym-1228271"></a>

## FCsvProfilerTrace::OutputEndStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 33 · prototype

```
void FCsvProfilerTrace::OutputEndStat(const FName & StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201379)

<a id="sym-1228272"></a>

## FCsvProfilerTrace::OutputBeginExclusiveStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 34 · prototype

```
void FCsvProfilerTrace::OutputBeginExclusiveStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201380)

<a id="sym-1228273"></a>

## FCsvProfilerTrace::OutputEndExclusiveStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 35 · prototype

```
void FCsvProfilerTrace::OutputEndExclusiveStat(const char * StatName,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201381)

<a id="sym-1228274"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 36 · prototype

```
void FCsvProfilerTrace::OutputCustomStat(const char * StatName,int32 CategoryIndex,int32 Value,uint8 OpType,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201382)

<a id="sym-1228275"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 37 · prototype

```
void FCsvProfilerTrace::OutputCustomStat(const FName & StatName,int32 CategoryIndex,int32 Value,uint8 OpType,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201383)

<a id="sym-1228276"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 38 · prototype

```
void FCsvProfilerTrace::OutputCustomStat(const char * StatName,int32 CategoryIndex,float Value,uint8 OpType,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201384)

<a id="sym-1228277"></a>

## FCsvProfilerTrace::OutputCustomStat

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 39 · prototype

```
void FCsvProfilerTrace::OutputCustomStat(const FName & StatName,int32 CategoryIndex,float Value,uint8 OpType,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201385)

<a id="sym-1228278"></a>

## FCsvProfilerTrace::OutputEvent

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 40 · prototype

```
void FCsvProfilerTrace::OutputEvent(const TCHAR * Text,int32 CategoryIndex,uint64 Cycles)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201387)

<a id="sym-1228279"></a>

## FCsvProfilerTrace::OutputBeginCapture

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 41 · prototype

```
void FCsvProfilerTrace::OutputBeginCapture(const TCHAR * Filename,uint32 RenderThreadId,uint32 RHIThreadId,const char * DefaultWaitStatName,bool bEnableCounts)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201386)

<a id="sym-1228280"></a>

## FCsvProfilerTrace::OutputEndCapture

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 42 · prototype

```
void FCsvProfilerTrace::OutputEndCapture()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201388)

<a id="sym-1228281"></a>

## FCsvProfilerTrace::OutputMetadata

Source/Runtime/Core/Public/ProfilingDebugging/CsvProfilerTrace.h, строка 43 · prototype

```
void FCsvProfilerTrace::OutputMetadata(const TCHAR * Key,const TCHAR * Value)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201389)

<a id="sym-1228282"></a>

## FDiagnosticTableWriterCSV::FDiagnosticTableWriterCSV

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 29 · function

```
FDiagnosticTableWriterCSV::FDiagnosticTableWriterCSV(FArchive * InOutputStream)
```

AST · строки 29–31

```
30 Инициализирует — : OutputStream(InOutputStream)
31 Пустое тело функции.
```

<a id="sym-1228283"></a>

## FDiagnosticTableWriterCSV::~FDiagnosticTableWriterCSV

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 34 · function

```
FDiagnosticTableWriterCSV::~FDiagnosticTableWriterCSV()
```

AST · строки 34–41

```
37 Вызывает check(!CurrentRow.Len())
40 Вызывает Close()
```

<a id="sym-1228284"></a>

## FDiagnosticTableWriterCSV::AddColumn

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 44 · function

```
void FDiagnosticTableWriterCSV::AddColumn(const TCHAR * Format,...)
```

AST · строки 44–66

```
46 Вызывает check(OutputStream)
49 Объявляет — TCHAR ColumnText[4096];
50 Вызывает GET_TYPED_VARARGS(TCHAR,ColumnText,UE_ARRAY_COUNT(ColumnText),UE_ARRAY_COUNT(ColumnText)-1,Format,Format)
53 Если (CurrentRow.Len())
55   Обновляет CurrentRow операцией += с TEXT(',')
59 Объявляет — FString EscapedText = ColumnText;
60 Записывает в EscapedText значение EscapedText.Replace(TEXT("\""),TEXT("\"\""))
63 Обновляет CurrentRow операцией += с TEXT('\"')
64 Обновляет CurrentRow операцией += с EscapedText
65 Обновляет CurrentRow операцией += с TEXT('\"')
```

<a id="sym-1228285"></a>

## FDiagnosticTableWriterCSV::CycleRow

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 69 · function

```
void FDiagnosticTableWriterCSV::CycleRow()
```

AST · строки 69–78

```
71 Вызывает check(OutputStream)
74 Вызывает OutputStream->Logf(TEXT("%s"),*CurrentRow)
77 Вызывает CurrentRow.Empty()
```

<a id="sym-1228286"></a>

## FDiagnosticTableWriterCSV::Close

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 81 · function

```
void FDiagnosticTableWriterCSV::Close()
```

AST · строки 81–89

```
83 Если (OutputStream)
86   Вызывает OutputStream->Close()
87   Записывает в OutputStream значение NULL
```

<a id="sym-1228287"></a>

## FDiagnosticTableWriterCSV::OutputStreamIsValid

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 92 · function

```
bool FDiagnosticTableWriterCSV::OutputStreamIsValid()
```

AST · строки 92–95

```
94 Возвращает (OutputStream != NULL)
```

<a id="sym-1228288"></a>

## FDiagnosticTableViewer::GetUniqueTemporaryFilePath

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 112 · function

```
FString FDiagnosticTableViewer::GetUniqueTemporaryFilePath(const TCHAR * BaseName)
```

AST · строки 112–115

```
114 Возвращает FString::Printf(TEXT("%sLogs/%s-%s.csv"), *FPaths::ProjectDir(), BaseName, *FDateTime::Now().ToString())
```

<a id="sym-1228289"></a>

## FDiagnosticTableViewer::FDiagnosticTableViewer

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 118 · function

```
FDiagnosticTableViewer::FDiagnosticTableViewer(const TCHAR * InTemporaryFilePath,bool bInSuppressViewer=false)
```

AST · строки 118–123

```
119 Инициализирует — : FDiagnosticTableWriterCSV(IFileManager::Get().CreateDebugFileWriter(InTemporaryFilePath)) , bHasOpenedViewer(false) , bSuppressViewer(bInSuppressViewer) , TemporaryFilePath(InTemporaryFilePath)
123 Пустое тело функции.
```

<a id="sym-1228290"></a>

## FDiagnosticTableViewer::~FDiagnosticTableViewer

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 126 · function

```
FDiagnosticTableViewer::~FDiagnosticTableViewer()
```

Передаёт управление OpenViewer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 126–129

```
128 Вызывает OpenViewer()
```

<a id="sym-1228291"></a>

## FDiagnosticTableViewer::OpenViewer

Source/Runtime/Core/Public/ProfilingDebugging/DiagnosticTable.h, строка 132 · function

```
void FDiagnosticTableViewer::OpenViewer()
```

AST · строки 132–144

```
134 Если (FPlatformProperties::HasEditorOnlyData() && !bHasOpenedViewer && !bSuppressViewer)
136   Записывает в bHasOpenedViewer значение true
139   Вызывает Close()
142   Вызывает FPlatformProcess::LaunchURL(*FString::Printf(TEXT("%s"),*IFileManager::Get().ConvertToAbsolutePathForExternalAppForRead(*TemporaryFilePath)), NULL, NULL)
```

<a id="sym-1228292"></a>

## FExternalProfiler::FExternalProfiler

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 28 · prototype

```
FExternalProfiler::FExternalProfiler()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201391)

Комментарий исходника

```
Constructor. An external profiler being constructed must assume it starts out paused.
To start profiling, call FActiveExternalProfilerBase::SetActiveProfilerRecording(true).
```

<a id="sym-1228293"></a>

## FExternalProfiler::~FExternalProfiler

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 31 · prototype

```
FExternalProfiler::~FExternalProfiler()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1228294"></a>

## FExternalProfiler::FrameSync

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 38 · prototype

```
void FExternalProfiler::FrameSync()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228295"></a>

## FExternalProfiler::Register

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 41 · function

```
void FExternalProfiler::Register()
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1228296"></a>

## FExternalProfiler::ProfilerPauseFunction

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 44 · prototype

```
void FExternalProfiler::ProfilerPauseFunction()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228297"></a>

## FExternalProfiler::ProfilerResumeFunction

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 47 · prototype

```
void FExternalProfiler::ProfilerResumeFunction()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228298"></a>

## FExternalProfiler::GetProfilerName

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 50 · prototype

```
const TCHAR * FExternalProfiler::GetProfilerName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228299"></a>

## FExternalProfiler::GetFeatureName

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 53 · prototype

```
FName FExternalProfiler::GetFeatureName()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201392)

Комментарий исходника

```
@return Returns the name to use for any profiler registered as a modular feature usable by this system
```

<a id="sym-1228300"></a>

## FExternalProfiler::OnEnableScopedEventsChanged

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 56 · function

```
void FExternalProfiler::OnEnableScopedEventsChanged(bool bEnabled)
```

Границы Ctags · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1228301"></a>

## FExternalProfiler::StartScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 59 · function

```
void FExternalProfiler::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

Границы Ctags · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1228302"></a>

## FExternalProfiler::StartScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 62 · function

```
void FExternalProfiler::StartScopedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 62–62

```
62 Вызывает StartScopedEvent(Color, ANSI_TO_TCHAR(Text))
```

<a id="sym-1228303"></a>

## FExternalProfiler::EndScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 65 · function

```
void FExternalProfiler::EndScopedEvent()
```

Границы Ctags · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-1228304"></a>

## FExternalProfiler::SetThreadName

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 67 · function

```
void FExternalProfiler::SetThreadName(const TCHAR * Name)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-1228305"></a>

## FActiveExternalProfilerBase::GetActiveProfiler

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 74 · function

```
FExternalProfiler * FActiveExternalProfilerBase::GetActiveProfiler()
```

AST · строки 74–74

```
74 Возвращает ActiveProfiler
```

<a id="sym-1228306"></a>

## FActiveExternalProfilerBase::InitActiveProfiler

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 97 · prototype

```
FExternalProfiler * FActiveExternalProfilerBase::InitActiveProfiler()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201395)

Комментарий исходника

```
Attach an external profiler, selected depending on configuration.

Normally, no external profiler is selected, but one can be set using one of the following:

1. A command line argument `-ProfilerName`, where `ProfilerName` matches the string returned
   by `FExternalProfiler::GetProfilerName()`
2. The environment variable `UE_EXTERNAL_PROFILER=ProfilerName`, where `ProfilerName` matches
   the string returned by `FExternalProfiler::GetProfilerName()`
3. The DefaultEngine.ini config variable `[Core.ProfilingDebugging]:ExternalProfiler`, where
   the value is a string that matches the string returned by `FExternalProfiler::GetProfilerName()`.

In that order of priority.
If no profiler is found matching these criteria, no profiler (nullptr) is attached.

To make a profiler discoverable by this function, register it into the `FExternalProfiler`
modular feature.

The search for a selected profiler is only performed once and then cached.
On subsequent calls, the cached result is returned.
```

<a id="sym-1228307"></a>

## FActiveExternalProfilerBase::SetActiveProfilerRecording

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 103 · prototype

```
bool FActiveExternalProfilerBase::SetActiveProfilerRecording(bool bRecording)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201396)

Комментарий исходника

```
Pauses or resumes the active profiler.
Returns the previous recording state (true if it was recording, false if it was paused.)
```

<a id="sym-1228308"></a>

## FActiveExternalProfilerBase::IsActiveProfilerRecording

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 104 · prototype

```
bool FActiveExternalProfilerBase::IsActiveProfilerRecording()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201397)

<a id="sym-1228309"></a>

## FActiveExternalProfilerBase::EnableScopedEvents

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 128 · prototype

```
void FActiveExternalProfilerBase::EnableScopedEvents(bool bEnable)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201398)

Комментарий исходника

```
Static: Enables or disables calls to the active profiler's StartScopedEvent and EndScopedEvent functions.

This function calls OnEnableScopedEventsChanged on the active external profiler if the enabled status
has changed. 
 
External profilers may support initiating captures either from an external tool or via code.
The performance cost of emitting scoped events varies by profiler. To minimize overhead, including 
calls to stubbed virtual functions, EnableScopedEvents can be used by a profiler implementation to
control event emission.

Example scenarios:

1. A profiler that doesn't implement scoped events can disable scoped events to avoid the overhead
   of calling stubbed virtual functions.
2. A profiler that implements scoped events and initiates captures externally can leverage 
   the default behavior of emitting events.
3. A profiler with high overhead scoped events may disable scoped events to avoid overhead and 
   require explicit user action to enable them.
4. A profiler that uses code-initiated captures may enable scoped events when capture starts
   and disables events when the capture ends.
```

<a id="sym-1228310"></a>

## FActiveExternalProfilerBase::AreScopedEventsEnabled

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 133 · prototype

```
bool FActiveExternalProfilerBase::AreScopedEventsEnabled()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201399)

Комментарий исходника

```
Returns true if scoped events are enabled by the active profiler.
```

<a id="sym-1228311"></a>

## FScopedExternalProfilerBase::StartScopedTimer

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 161 · prototype

```
void FScopedExternalProfilerBase::StartScopedTimer(const bool bWantPause)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201400)

Комментарий исходника

```
Pauses or resumes profiler and keeps track of the prior state so it can be restored later.

@param	bWantPause	true if this timer should 'include' code, or false to 'exclude' code
```

<a id="sym-1228312"></a>

## FScopedExternalProfilerBase::StopScopedTimer

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 164 · prototype

```
void FScopedExternalProfilerBase::StopScopedTimer()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201401)

Комментарий исходника

```
Stops the scoped timer and restores profiler to its prior state
```

<a id="sym-1228313"></a>

## FExternalProfilerIncluder::FExternalProfilerIncluder

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 187 · function

```
FExternalProfilerIncluder::FExternalProfilerIncluder()
```

AST · строки 187–191

```
189 Объявляет — const bool bWantPause = false;
190 Вызывает StartScopedTimer( bWantPause )
```

<a id="sym-1228314"></a>

## FExternalProfilerIncluder::~FExternalProfilerIncluder

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 194 · function

```
FExternalProfilerIncluder::~FExternalProfilerIncluder()
```

Передаёт управление StopScopedTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает StopScopedTimer()
```

<a id="sym-1228315"></a>

## FExternalProfilerExcluder::FExternalProfilerExcluder

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 216 · function

```
FExternalProfilerExcluder::FExternalProfilerExcluder()
```

AST · строки 216–220

```
218 Объявляет — const bool bWantPause = true;
219 Вызывает StartScopedTimer( bWantPause )
```

<a id="sym-1228316"></a>

## FExternalProfilerExcluder::~FExternalProfilerExcluder

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 223 · function

```
FExternalProfilerExcluder::~FExternalProfilerExcluder()
```

Передаёт управление StopScopedTimer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает StopScopedTimer()
```

<a id="sym-1228317"></a>

## FExternalProfilerTrace::StartScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 234 · function

```
void FExternalProfilerTrace::StartScopedEvent(const struct FColor & Color,const TCHAR * Text)
```

AST · строки 234–243

```
236 Если (FActiveExternalProfilerBase::AreScopedEventsEnabled())
238   Если (FExternalProfiler* Profiler = FActiveExternalProfilerBase::GetActiveProfiler())
240     Вызывает Profiler->StartScopedEvent(Color, Text)
```

<a id="sym-1228318"></a>

## FExternalProfilerTrace::StartScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 246 · function

```
void FExternalProfilerTrace::StartScopedEvent(const struct FColor & Color,const ANSICHAR * Text)
```

AST · строки 246–255

```
248 Если (FActiveExternalProfilerBase::AreScopedEventsEnabled())
250   Если (FExternalProfiler* Profiler = FActiveExternalProfilerBase::GetActiveProfiler())
252     Вызывает Profiler->StartScopedEvent(Color, Text)
```

<a id="sym-1228319"></a>

## FExternalProfilerTrace::EndScopedEvent

Source/Runtime/Core/Public/ProfilingDebugging/ExternalProfiler.h, строка 258 · function

```
void FExternalProfilerTrace::EndScopedEvent()
```

AST · строки 258–267

```
260 Если (FActiveExternalProfilerBase::AreScopedEventsEnabled())
262   Если (FExternalProfiler* Profiler = FActiveExternalProfilerBase::GetActiveProfiler())
264     Вызывает Profiler->EndScopedEvent()
```

<a id="sym-1228320"></a>

## FFormatArgsTrace::EncodeArgumentsWithArray

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 32 · function

```
int32 FFormatArgsTrace::EncodeArgumentsWithArray(BufferType & Array,Types...FormatArgs)
```

AST · строки 32–45

```
34 Объявляет — constexpr int32 FormatArgsCount = sizeof...(FormatArgs);
35 Операция — static_assert(FormatArgsCount < 256, "Maximum number of arguments is 256");
36 Объявляет — const int32 FormatArgsSize = 1 + FormatArgsCount + int32(GetArgumentsEncodedSize(FormatArgs...));
37 Вызывает Array.SetNumUninitialized(FormatArgsSize)
38 Объявляет — uint8* Buffer = Array.GetData();
39 Объявляет — uint8* TypeCodesBufferPtr = Buffer;
40 Записывает в *TypeCodesBufferPtr++ значение uint8(FormatArgsCount)
41 Объявляет — uint8* PayloadBufferPtr = TypeCodesBufferPtr + FormatArgsCount;
42 Вызывает EncodeArgumentsInternal(TypeCodesBufferPtr, PayloadBufferPtr, FormatArgs...)
43 Вызывает check(PayloadBufferPtr - Buffer == FormatArgsSize)
44 Возвращает FormatArgsSize
```

<a id="sym-1228321"></a>

## FFormatArgsTrace::EncodeArguments

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 49 · function

```
uint16 FFormatArgsTrace::EncodeArguments(uint8 (& Buffer)[BufferSize],Types...FormatArgs)
```

AST · строки 49–70

```
51 Операция — static_assert(BufferSize < 65536, "Maximum buffer size of 16 bits exceeded");
52 Объявляет — uint64 FormatArgsCount = sizeof...(FormatArgs);
53 Если (FormatArgsCount >= 256)
56   Возвращает 0
58 Объявляет — uint64 FormatArgsSize = 1 + FormatArgsCount + GetArgumentsEncodedSize(FormatArgs...);
59 Если (FormatArgsSize > BufferSize)
62   Возвращает 0
64 Объявляет — uint8* TypeCodesBufferPtr = Buffer;
65 Записывает в *TypeCodesBufferPtr++ значение uint8(FormatArgsCount)
66 Объявляет — uint8* PayloadBufferPtr = TypeCodesBufferPtr + FormatArgsCount;
67 Вызывает EncodeArgumentsInternal(TypeCodesBufferPtr, PayloadBufferPtr, FormatArgs...)
68 Вызывает check(PayloadBufferPtr - Buffer == FormatArgsSize)
69 Возвращает (uint16)FormatArgsSize
```

<a id="sym-1228322"></a>

## FFormatArgsTrace::GetArgumentEncodedSize

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 80 · function

```
uint64 FFormatArgsTrace::GetArgumentEncodedSize(T Argument)
```

AST · строки 80–97

```
82 Если (TIsStringArgument<T>::Value)
84   Если (Argument != nullptr)
86     Возвращает FMath::Min<int32>((int32)UINT16_MAX, (TCString<CharType>::Strlen(Argument) + 1) * sizeof(CharType))
88   Иначе
90     Возвращает sizeof(CharType)
93 Иначе
95   Возвращает sizeof(T)
```

<a id="sym-1228323"></a>

## FFormatArgsTrace::GetArgumentsEncodedSize

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 99 · function

```
uint64 FFormatArgsTrace::GetArgumentsEncodedSize()
```

AST · строки 99–102

```
101 Возвращает 0
```

<a id="sym-1228324"></a>

## FFormatArgsTrace::GetArgumentsEncodedSize

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 105 · function

```
uint64 FFormatArgsTrace::GetArgumentsEncodedSize(T Head,Types...Tail)
```

AST · строки 105–108

```
107 Возвращает GetArgumentEncodedSize(Head) + GetArgumentsEncodedSize(Tail...)
```

<a id="sym-1228325"></a>

## FFormatArgsTrace::EncodeArgumentInternal

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 111 · function

```
void FFormatArgsTrace::EncodeArgumentInternal(uint8 * & TypeCodesPtr,uint8 * & PayloadPtr,T Argument)
```

AST · строки 111–160

```
113 Если (TIsStringArgument<T>::Value)
115   Операция — using CharType = std::remove_cv_t<typename TRemovePointer<T>::Type>;
117   Записывает в *TypeCodesPtr++ значение FormatArgTypeCode_CategoryString | sizeof(CharType)
118   Если (Argument != nullptr)
120     Объявляет — uint16 SizeBytes = (uint16)FMath::Min<int32>((int32)UINT16_MAX, (TCString<CharType>::Strlen(Argument) + 1) * sizeof(CharType));
121     Вызывает memcpy(PayloadPtr, Argument, SizeBytes)
122     Если (UNLIKELY(SizeBytes == UINT16_MAX))
124       Объявляет — const CharType Ellipsis[4] = {L'.', L'.', L'.', L'\0'};
126       Объявляет — void* PatchPoint = PayloadPtr + SizeBytes - sizeof(Ellipsis) - (SizeBytes % sizeof(CharType));
127       Вызывает memcpy(PatchPoint, Ellipsis, sizeof(Ellipsis))
129     Обновляет PayloadPtr операцией += с SizeBytes
131   Иначе
133     Объявляет — CharType Terminator { 0 };
134     Вызывает memcpy(PayloadPtr, &Terminator, sizeof(CharType))
135     Обновляет PayloadPtr операцией += с sizeof(CharType)
138 Иначе
140   Если (std::is_floating_point_v<T>)
142     Записывает в *TypeCodesPtr++ значение FormatArgTypeCode_CategoryFloatingPoint | sizeof(T)
144   Иначе
146     Записывает в *TypeCodesPtr++ значение FormatArgTypeCode_CategoryInteger | sizeof(T)
149   Ветка препроцессора — #if PLATFORM_SUPPORTS_UNALIGNED_LOADS
150     Записывает в *reinterpret_cast<T*>(PayloadPtr) значение Argument
151     Ветка препроцессора — #else
155       Вызывает memcpy(PayloadPtr, &Argument, sizeof Argument)
158   Обновляет PayloadPtr операцией += с sizeof(T)
```

<a id="sym-1228326"></a>

## FFormatArgsTrace::EncodeArgumentsInternal

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 162 · function

```
void FFormatArgsTrace::EncodeArgumentsInternal(uint8 * & TypeCodesPtr,uint8 * & PayloadPtr)
```

AST · строки 162–164

```
163 Пустое тело функции.
```

<a id="sym-1228327"></a>

## FFormatArgsTrace::EncodeArgumentsInternal

Source/Runtime/Core/Public/ProfilingDebugging/FormatArgsTrace.h, строка 167 · function

```
void FFormatArgsTrace::EncodeArgumentsInternal(uint8 * & ArgDescriptorsPtr,uint8 * & ArgPayloadPtr,T Head,Types...Tail)
```

AST · строки 167–171

```
169 Вызывает EncodeArgumentInternal(ArgDescriptorsPtr, ArgPayloadPtr, Head)
170 Вызывает EncodeArgumentsInternal(ArgDescriptorsPtr, ArgPayloadPtr, Tail...)
```

<a id="sym-1228328"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogHistograms,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1228329"></a>

## FHistogram::InitLinear

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 36 · prototype

```
void FHistogram::InitLinear(double MinTime,double MaxTime,double BinSize)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201403)

Комментарий исходника

```
Inits histogram with linear, equally sized bins
```

<a id="sym-1228330"></a>

## FHistogram::InitHitchTracking

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 39 · prototype

```
void FHistogram::InitHitchTracking()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201404)

Комментарий исходника

```
Inits histogram to mimic our existing hitch buckets
```

<a id="sym-1228331"></a>

## FHistogram::InitFromArray

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 42 · prototype

```
void FHistogram::InitFromArray(TArrayView<const double> Thresholds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201405)

Комментарий исходника

```
Inits histogram with the specified bin boundaries, with the final bucket extending to infinity (e.g., passing in 0,5 creates a [0..5) bucket and a [5..infinity) bucket)
```

<a id="sym-1228332"></a>

## FHistogram::InitFromArray

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 45 · function

```
UE_FORCEINLINE_HINT void FHistogram::InitFromArray(std::initializer_list<double> Thresholds)
```

AST · строки 45–48

```
47 Вызывает InitFromArray(MakeArrayView(Thresholds))
```

<a id="sym-1228333"></a>

## FHistogram::Reset

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 51 · prototype

```
void FHistogram::Reset()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201406)

Комментарий исходника

```
Resets measurements, without resetting the configured bins.
```

<a id="sym-1228334"></a>

## FHistogram::AddMeasurement

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 54 · function

```
void FHistogram::AddMeasurement(double Value)
```

Передаёт управление AddMeasurement с аргументами Value, Value. Сам вызов записан как отдельная инструкция.

AST · строки 54–57

```
56 Вызывает AddMeasurement(Value, Value)
```

<a id="sym-1228335"></a>

## FHistogram::AddMeasurement

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 60 · prototype

```
void FHistogram::AddMeasurement(double ValueForBinning,double MeasurementValue)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201407)

Комментарий исходника

```
Adds an observed measurement (with a different thresholding key than the measurement, e.g., when accumulating time spent in a chart keyed on framerate).
```

<a id="sym-1228336"></a>

## FHistogram::DumpToLog

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 63 · prototype

```
void FHistogram::DumpToLog(const FString & HistogramName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201413)

Комментарий исходника

```
Prints histogram contents to the log.
```

<a id="sym-1228337"></a>

## FHistogram::DumpToJsonString

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 70 · prototype

```
FString FHistogram::DumpToJsonString(TFunctionRef<FString (double,double)> ConvertBinToLabel) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201408)

Комментарий исходника

```
Returns a string in a Json format: [{"Bin":"BinName","Count":Count,"Sum":Sum},...]. 
Bucket name is constructed by calling ConvertBinToLabel on the MinValue and UpperBound for each bin. 
Convert function is used to allow the bin range, which is stored as a double, to be printed prettily.
```

<a id="sym-1228338"></a>

## FHistogram::DumpToJsonString

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 73 · prototype

```
FString FHistogram::DumpToJsonString() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201409)

Комментарий исходника

```
Same as DumpToJsonString but uses a DefaultConvertBinToLabel.
```

<a id="sym-1228339"></a>

## FHistogram::DumpToJsonString2

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 80 · prototype

```
FString FHistogram::DumpToJsonString2(TFunctionRef<FString (double,double)> ConvertBinToLabel) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201410)

Комментарий исходника

```
Returns a string in a Json format: [{"BinName":{"Count":Count,"Sum":Sum}},...]. 
Bucket name is constructed by calling ConvertBinToLabel on the MinValue and UpperBound for each bin. 
Convert function is used to allow the bin range, which is stored as a double, to be printed prettily.
```

<a id="sym-1228340"></a>

## FHistogram::DumpToJsonString2

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 83 · prototype

```
FString FHistogram::DumpToJsonString2() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201411)

Комментарий исходника

```
Same as DumpToJsonString2 but uses a DefaultConvertBinToLabel.
```

<a id="sym-1228341"></a>

## FHistogram::DefaultConvertBinToLabel

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 86 · prototype

```
FString FHistogram::DefaultConvertBinToLabel(double MinValue,double UpperBound)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201412)

Комментарий исходника

```
Default stringifier for bins for use with DumpToJsonString. Truncates to int and uses Plus as the suffix for the last bin. ie. [0.0, 3.75, 9.8] -> 0_3, 3_9, 9_Plus
```

<a id="sym-1228342"></a>

## FHistogram::GetNumBins

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 89 · function

```
int32 FHistogram::GetNumBins() const
```

Возвращает результат Bins.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает Bins.Num()
```

<a id="sym-1228343"></a>

## FHistogram::GetBinLowerBound

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 95 · function

```
double FHistogram::GetBinLowerBound(int IdxBin) const
```

AST · строки 95–98

```
97 Возвращает Bins[IdxBin].MinValue
```

<a id="sym-1228344"></a>

## FHistogram::GetBinUpperBound

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 101 · function

```
double FHistogram::GetBinUpperBound(int IdxBin) const
```

AST · строки 101–104

```
103 Возвращает Bins[IdxBin].UpperBound
```

<a id="sym-1228345"></a>

## FHistogram::GetBinObservationsCount

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 107 · function

```
int32 FHistogram::GetBinObservationsCount(int IdxBin) const
```

AST · строки 107–110

```
109 Возвращает Bins[IdxBin].Count
```

<a id="sym-1228346"></a>

## FHistogram::GetBinObservationsSum

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 113 · function

```
double FHistogram::GetBinObservationsSum(int IdxBin) const
```

AST · строки 113–116

```
115 Возвращает Bins[IdxBin].Sum
```

<a id="sym-1228347"></a>

## FHistogram::GetNumMeasurements

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 119 · function

```
int64 FHistogram::GetNumMeasurements() const
```

AST · строки 119–122

```
121 Возвращает CountOfAllMeasures
```

<a id="sym-1228348"></a>

## FHistogram::GetSumOfAllMeasures

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 125 · function

```
double FHistogram::GetSumOfAllMeasures() const
```

AST · строки 125–128

```
127 Возвращает SumOfAllMeasures
```

<a id="sym-1228349"></a>

## FHistogram::GetAverageOfAllMeasures

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 131 · function

```
double FHistogram::GetAverageOfAllMeasures() const
```

AST · строки 131–134

```
133 Возвращает (CountOfAllMeasures > 0) ? (SumOfAllMeasures / (double)CountOfAllMeasures) : 0
```

<a id="sym-1228350"></a>

## FHistogram::GetMinOfAllMeasures

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 137 · function

```
double FHistogram::GetMinOfAllMeasures() const
```

AST · строки 137–140

```
139 Возвращает MinimalMeasurement
```

<a id="sym-1228351"></a>

## FHistogram::GetMaxOfAllMeasures

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 143 · function

```
double FHistogram::GetMaxOfAllMeasures() const
```

AST · строки 143–146

```
145 Возвращает MaximalMeasurement
```

<a id="sym-1228352"></a>

## FHistogram::operator -

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 148 · function

```
FHistogram FHistogram::operator -(const FHistogram & Other) const
```

AST · строки 148–159

```
151 Вызывает check(GetNumBins() == Other.GetNumBins())
153 Объявляет — FHistogram Tmp;
154 Цикл — for (int32 BinIndex = 0, NumBins = Bins.Num(); BinIndex < NumBins; BinIndex++)
156   Вызывает Tmp.Bins.Add(Bins[BinIndex] - Other.Bins[BinIndex])
158 Возвращает Tmp
```

<a id="sym-1228353"></a>

## FHistogram::operator +

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 161 · function

```
FHistogram FHistogram::operator +(const FHistogram & Other) const
```

AST · строки 161–172

```
164 Вызывает check(GetNumBins() == Other.GetNumBins())
166 Объявляет — FHistogram Tmp;
167 Цикл — for (int32 BinIndex = 0, NumBins = Bins.Num(); BinIndex < NumBins; BinIndex++)
169   Вызывает Tmp.Bins.Add(Bins[BinIndex] + Other.Bins[BinIndex])
171 Возвращает Tmp
```

<a id="sym-1228354"></a>

## FHistogram::operator +=

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 174 · function

```
FHistogram & FHistogram::operator +=(const FHistogram & Other)
```

Границы Ctags · строки 174–190

```
177 Вызывает check(GetNumBins() == Other.GetNumBins())
179 Цикл — for (int32 BinIndex = 0, NumBins = Bins.Num(); BinIndex < NumBins; BinIndex++)
181   Обновляет Bins[BinIndex] операцией += с Other.Bins[BinIndex]
184 Обновляет SumOfAllMeasures операцией += с Other.SumOfAllMeasures
185 Обновляет CountOfAllMeasures операцией += с Other.CountOfAllMeasures
186 Записывает в MinimalMeasurement значение FMath::Min(MinimalMeasurement, Other.MinimalMeasurement)
187 Записывает в MaximalMeasurement значение FMath::Max(MaximalMeasurement, Other.MaximalMeasurement)
189 Возвращает *this
```

<a id="sym-1228355"></a>

## FHistogram::FBin::FBin

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 209 · function

```
FHistogram::FBin::FBin()
```

AST · строки 209–211

```
210 Пустое тело функции.
```

<a id="sym-1228356"></a>

## FHistogram::FBin::FBin

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 214 · function

```
FHistogram::FBin::FBin(double MinInclusive,double MaxExclusive,double InSum,int32 InCount)
```

AST · строки 214–220

```
215 Инициализирует — : MinValue(MinInclusive) , UpperBound(MaxExclusive) , Sum(InSum) , Count(InCount)
219 Пустое тело функции.
```

<a id="sym-1228357"></a>

## FHistogram::FBin::FBin

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 223 · function

```
FHistogram::FBin::FBin(double MinInclusive,double MaxExclusive)
```

AST · строки 223–229

```
224 Инициализирует — : MinValue(MinInclusive) , UpperBound(MaxExclusive) , Sum(0) , Count(0)
228 Пустое тело функции.
```

<a id="sym-1228358"></a>

## FHistogram::FBin::FBin

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 232 · function

```
FHistogram::FBin::FBin(double MinInclusive)
```

AST · строки 232–238

```
233 Инициализирует — : MinValue(MinInclusive) , UpperBound(FLT_MAX) , Sum(0) , Count(0)
237 Пустое тело функции.
```

<a id="sym-1228359"></a>

## FHistogram::FBin::operator -

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 240 · function

```
UE_FORCEINLINE_HINT FBin FHistogram::FBin::operator -(const FBin & Other) const
```

Возвращает результат FBin с аргументами MinValue, UpperBound, Sum - Other.Sum, Count - Other.Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает FBin(MinValue, UpperBound, Sum - Other.Sum, Count - Other.Count)
```

<a id="sym-1228360"></a>

## FHistogram::FBin::operator +

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 244 · function

```
UE_FORCEINLINE_HINT FBin FHistogram::FBin::operator +(const FBin & Other) const
```

Возвращает результат FBin с аргументами MinValue, UpperBound, Sum + Other.Sum, Count + Other.Count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает FBin(MinValue, UpperBound, Sum + Other.Sum, Count + Other.Count)
```

<a id="sym-1228361"></a>

## FHistogram::FBin::operator +=

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 248 · function

```
FBin & FHistogram::FBin::operator +=(const FBin & Other)
```

Границы Ctags · строки 248–253

```
250 Обновляет Sum операцией += с Other.Sum
251 Обновляет Count операцией += с Other.Count
252 Возвращает *this
```

<a id="sym-1228362"></a>

## FHistogramBuilder::FHistogramBuilder

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 272 · function

```
FHistogramBuilder::FHistogramBuilder(FHistogram & InHistogram,double StartingValue=0.0)
```

AST · строки 272–281

```
273 Инициализирует — : MyHistogram(&InHistogram) , LastValue(StartingValue)
276 Записывает в MyHistogram->SumOfAllMeasures значение 0.0
277 Записывает в MyHistogram->CountOfAllMeasures значение 0
278 Записывает в MyHistogram->MinimalMeasurement значение DBL_MAX
279 Записывает в MyHistogram->MaximalMeasurement значение -DBL_MAX
280 Вызывает MyHistogram->Bins.Reset()
```

<a id="sym-1228363"></a>

## FHistogramBuilder::AddBin

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 284 · function

```
void FHistogramBuilder::AddBin(double MaxValue)
```

AST · строки 284–290

```
287 Вызывает check(MyHistogram)
288 Вызывает MyHistogram->Bins.Emplace(LastValue, MaxValue)
289 Записывает в LastValue значение MaxValue
```

<a id="sym-1228364"></a>

## FHistogramBuilder::FinishBins

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 293 · function

```
void FHistogramBuilder::FinishBins()
```

AST · строки 293–297

```
295 Вызывает MyHistogram->Bins.Emplace(LastValue)
296 Записывает в MyHistogram значение nullptr
```

<a id="sym-1228365"></a>

## FHistogramBuilder::~FHistogramBuilder

Source/Runtime/Core/Public/ProfilingDebugging/Histogram.h, строка 299 · function

```
FHistogramBuilder::~FHistogramBuilder()
```

AST · строки 299–306

```
302 Если (MyHistogram != nullptr)
304   Вызывает FinishBins()
```

<a id="sym-1228366"></a>

## FHttpTrace::DispatcherCreated

Source/Runtime/Core/Public/ProfilingDebugging/HttpTrace.h, строка 33 · prototype

```
UE_API void FHttpTrace::DispatcherCreated(uint64 Dispatcher,const ANSICHAR * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228367"></a>

## FHttpTrace::CategoryCreated

Source/Runtime/Core/Public/ProfilingDebugging/HttpTrace.h, строка 34 · prototype

```
UE_API void FHttpTrace::CategoryCreated(uint8 Category,const ANSICHAR * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228368"></a>

## FHttpTrace::RequestStarted

Source/Runtime/Core/Public/ProfilingDebugging/HttpTrace.h, строка 35 · prototype

```
UE_API void FHttpTrace::RequestStarted(uint64 Dispatcher,uint64 Request,const ANSICHAR * Url,int32 Priority,uint8 Category)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228369"></a>

## FHttpTrace::ChunkRangeAdded

Source/Runtime/Core/Public/ProfilingDebugging/HttpTrace.h, строка 36 · prototype

```
UE_API void FHttpTrace::ChunkRangeAdded(uint64 Request,const class FIoChunkId & ChunkId,uint32 Start,uint32 End)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228370"></a>

## FHttpTrace::RequestCompleted

Source/Runtime/Core/Public/ProfilingDebugging/HttpTrace.h, строка 37 · prototype

```
UE_API void FHttpTrace::RequestCompleted(uint64 Request,const ANSICHAR * Host,uint32 StatusCode,uint32 ContentLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228371"></a>

## FInstanceCountingObject::FInstanceCountingObject

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 38 · prototype

```
FInstanceCountingObject::FInstanceCountingObject(const TCHAR * InName,bool InLogConstruction=false)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201421)

Комментарий исходника

```
Constructor, though geneerally these objects should be created using the COUNT_INSTANCES_ 
macro.
```

<a id="sym-1228372"></a>

## FInstanceCountingObject::FInstanceCountingObject

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 43 · prototype

```
FInstanceCountingObject::FInstanceCountingObject(const FInstanceCountingObject & RHS)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201422)

Комментарий исходника

```
Copy-constructor for assigment
```

<a id="sym-1228373"></a>

## FInstanceCountingObject::~FInstanceCountingObject

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 46 · prototype

```
FInstanceCountingObject::~FInstanceCountingObject()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201423)

Комментарий исходника

```
Destructor
```

<a id="sym-1228374"></a>

## FInstanceCountingObject::GetInstanceCount

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 53 · prototype

```
int32 FInstanceCountingObject::GetInstanceCount(const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201426)

<a id="sym-1228375"></a>

## FInstanceCountingObject::LogCounts

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 61 · prototype

```
void FInstanceCountingObject::LogCounts(FOutputDevice & OutputDevice)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201427)

<a id="sym-1228376"></a>

## FInstanceCountingObject::IncrementStats

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 66 · prototype

```
void FInstanceCountingObject::IncrementStats()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201424)

Комментарий исходника

```
Increments stats for objects of this type
```

<a id="sym-1228377"></a>

## FInstanceCountingObject::DecrementStats

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 69 · prototype

```
void FInstanceCountingObject::DecrementStats()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201425)

Комментарий исходника

```
Decrements stats for objects of this type
```

<a id="sym-1228378"></a>

## FInstanceCountingObject::GetGlobals

Source/Runtime/Core/Public/ProfilingDebugging/InstanceCounter.h, строка 93 · prototype

```
FGlobalVars & FInstanceCountingObject::GetGlobals()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201420)

<a id="sym-1228379"></a>

## FIoStoreTrace::BackendName

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 30 · prototype

```
void FIoStoreTrace::BackendName(IIoDispatcherBackend * IoDispatcherBackend,const TCHAR * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228380"></a>

## FIoStoreTrace::RequestCreate

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 31 · prototype

```
void FIoStoreTrace::RequestCreate(FIoBatch * IoBatch,FIoRequestImpl * IoRequestImpl)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201429)

<a id="sym-1228381"></a>

## FIoStoreTrace::RequestUnresolved

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 32 · prototype

```
void FIoStoreTrace::RequestUnresolved(FIoRequestImpl * IoRequestImpl)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201430)

<a id="sym-1228382"></a>

## FIoStoreTrace::RequestStarted

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 33 · prototype

```
void FIoStoreTrace::RequestStarted(FIoRequestImpl * IoRequestImpl,IIoDispatcherBackend * IoDispatcherBackend)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201431)

<a id="sym-1228383"></a>

## FIoStoreTrace::RequestCompleted

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 34 · prototype

```
void FIoStoreTrace::RequestCompleted(FIoRequestImpl * IoRequestImpl,uint64 Size)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201432)

<a id="sym-1228384"></a>

## FIoStoreTrace::RequestFailed

Source/Runtime/Core/Public/ProfilingDebugging/IoStoreTrace.h, строка 35 · prototype

```
void FIoStoreTrace::RequestFailed(FIoRequestImpl * IoRequestImpl)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201433)

<a id="sym-1228385"></a>

## FLoadTimeTracker::Get

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 37 · prototype

```
FLoadTimeTracker & FLoadTimeTracker::Get()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201436)

<a id="sym-1228386"></a>

## FLoadTimeTracker::ReportScopeTime

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 40 · prototype

```
void FLoadTimeTracker::ReportScopeTime(double ScopeTime,const FName ScopeLabel)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201437)

Комментарий исходника

```
Adds a scoped time for a given label.  Records each instance individually
```

<a id="sym-1228387"></a>

## FLoadTimeTracker::GetScopeTimeAccumulator

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 43 · prototype

```
double & FLoadTimeTracker::GetScopeTimeAccumulator(const FName & ScopeLabel,const FName & ScopeInstance)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201438)

Комментарий исходника

```
Gets/adds a scoped time for a given label and instance. Records each instance individually
```

<a id="sym-1228388"></a>

## FLoadTimeTracker::DumpHighLevelLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 46 · prototype

```
void FLoadTimeTracker::DumpHighLevelLoadTimes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201439)

Комментарий исходника

```
Prints out total time and individual times
```

<a id="sym-1228389"></a>

## FLoadTimeTracker::DumpHighLevelLoadTimesStatic

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 48 · function

```
void FLoadTimeTracker::DumpHighLevelLoadTimesStatic()
```

AST · строки 48–51

```
50 Вызывает Get().DumpHighLevelLoadTimes()
```

<a id="sym-1228390"></a>

## FLoadTimeTracker::GetData

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 53 · function

```
const TMap<FName,TArray<double>> & FLoadTimeTracker::GetData() const
```

Границы Ctags · строки 53–56

```
55 Возвращает TimeInfo
```

<a id="sym-1228391"></a>

## FLoadTimeTracker::ResetHighLevelLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 58 · prototype

```
void FLoadTimeTracker::ResetHighLevelLoadTimes()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201440)

<a id="sym-1228392"></a>

## FLoadTimeTracker::DumpRawLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 61 · prototype

```
void FLoadTimeTracker::DumpRawLoadTimes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201441)

Комментарий исходника

```
Prints out raw load times for individual timers
```

<a id="sym-1228393"></a>

## FLoadTimeTracker::DumpRawLoadTimesStatic

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 63 · function

```
void FLoadTimeTracker::DumpRawLoadTimesStatic()
```

AST · строки 63–66

```
65 Вызывает Get().DumpRawLoadTimes()
```

<a id="sym-1228394"></a>

## FLoadTimeTracker::ResetRawLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 68 · prototype

```
void FLoadTimeTracker::ResetRawLoadTimes()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201442)

<a id="sym-1228395"></a>

## FLoadTimeTracker::ResetRawLoadTimesStatic

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 70 · function

```
void FLoadTimeTracker::ResetRawLoadTimesStatic()
```

AST · строки 70–73

```
72 Вызывает Get().ResetRawLoadTimes()
```

<a id="sym-1228396"></a>

## FLoadTimeTracker::StartAccumulatedLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 75 · prototype

```
void FLoadTimeTracker::StartAccumulatedLoadTimes()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201443)

<a id="sym-1228397"></a>

## FLoadTimeTracker::StartAccumulatedLoadTimesStatic

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 77 · function

```
void FLoadTimeTracker::StartAccumulatedLoadTimesStatic()
```

AST · строки 77–80

```
79 Вызывает Get().StartAccumulatedLoadTimes()
```

<a id="sym-1228398"></a>

## FLoadTimeTracker::StopAccumulatedLoadTimes

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 82 · prototype

```
void FLoadTimeTracker::StopAccumulatedLoadTimes()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201444)

<a id="sym-1228399"></a>

## FLoadTimeTracker::StopAccumulatedLoadTimesStatic

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 84 · function

```
void FLoadTimeTracker::StopAccumulatedLoadTimesStatic()
```

AST · строки 84–87

```
86 Вызывает Get().StopAccumulatedLoadTimes()
```

<a id="sym-1228400"></a>

## FLoadTimeTracker::IsAccumulating

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 89 · function

```
bool FLoadTimeTracker::IsAccumulating()
```

AST · строки 89–89

```
89 Возвращает bAccumulating
```

<a id="sym-1228401"></a>

## FLoadTimeTracker::FLoadTimeTracker

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 261 · prototype

```
FLoadTimeTracker::FLoadTimeTracker()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201435)

<a id="sym-1228402"></a>

## FScopedLoadTimeAccumulatorTimer::FScopedLoadTimeAccumulatorTimer

Source/Runtime/Core/Public/ProfilingDebugging/LoadTimeTracker.h, строка 269 · prototype

```
FScopedLoadTimeAccumulatorTimer::FScopedLoadTimeAccumulatorTimer(const FName & InTimerName,const FName & InInstanceName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201434)

<a id="sym-1228403"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 50 · prototype

```
ENUM_CLASS_FLAGS(EMemoryTraceHeapFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1228404"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 61 · prototype

```
ENUM_CLASS_FLAGS(EMemoryTraceHeapAllocationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1228405"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 86 · prototype

```
ENUM_CLASS_FLAGS(EMemoryTraceInit)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1228406"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 93 · prototype

```
UE_TRACE_CHANNEL_EXTERN(MemAllocChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

<a id="sym-1228407"></a>

## MemoryTrace_Create

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 96 · prototype

```
class:FMalloc * MemoryTrace_Create(class FMalloc * InMalloc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228408"></a>

## MemoryTrace_Initialize

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 97 · prototype

```
void MemoryTrace_Initialize()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201483)

<a id="sym-1228409"></a>

## MemoryTrace_GetAllocator

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 103 · prototype

```
class:FMalloc * MemoryTrace_GetAllocator()
```

[Разбор связанной реализации](symbols-1229.md#sym-1228430)

Комментарий исходника

```
Returns the untracked allocator used to initialize memory tracing. Only internally used.
@return A valid allocator if exists, nullptr otherwise.
```

<a id="sym-1228410"></a>

## MemoryTrace_HeapSpec

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 112 · prototype

```
HeapId MemoryTrace_HeapSpec(HeapId ParentId,const TCHAR * Name,EMemoryTraceHeapFlags Flags=EMemoryTraceHeapFlags::None)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228421)

Комментарий исходника

```
Register a new heap specification (name). Use the returned value when marking heaps.
@param ParentId Heap id of parent heap.
@param Name Descriptive name of the heap.
@param Flags Properties of this heap. See \ref EMemoryTraceHeapFlags
@return Heap id to use when allocating memory
```

<a id="sym-1228411"></a>

## MemoryTrace_RootHeapSpec

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 120 · prototype

```
HeapId MemoryTrace_RootHeapSpec(const TCHAR * Name,EMemoryTraceHeapFlags Flags=EMemoryTraceHeapFlags::None)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228420)

Комментарий исходника

```
Register a new root heap specification (name). Use the returned value as parent to other heaps.
@param Name Descriptive name of the root heap.
@param Flags Properties of the this root heap. See \ref EMemoryTraceHeapFlags
@return Heap id to use when allocating memory
```

<a id="sym-1228412"></a>

## MemoryTrace_MarkAllocAsHeap

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 129 · prototype

```
void MemoryTrace_MarkAllocAsHeap(uint64 Address,HeapId Heap,EMemoryTraceHeapAllocationFlags Flags=EMemoryTraceHeapAllocationFlags::None,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201495)

Комментарий исходника

```
Mark a traced allocation as being a heap.
@param Address Address of the allocation
@param Heap Heap id, see /ref MemoryTrace_HeapSpec. If no specific heap spec has been created the correct root heap needs to be given.
@param Flags Additional properties of the heap allocation. Note that \ref EMemoryTraceHeapAllocationFlags::Heap is implicit.
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228413"></a>

## MemoryTrace_UnmarkAllocAsHeap

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 138 · prototype

```
void MemoryTrace_UnmarkAllocAsHeap(uint64 Address,HeapId Heap,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201496)

Комментарий исходника

```
Unmark an allocation as a heap. When an allocation that has previously been used as a heap is reused as a regular
allocation.
@param Address Address of the allocation
@param Heap Heap id
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228414"></a>

## MemoryTrace_Alloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 148 · prototype

```
void MemoryTrace_Alloc(uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228424)

Комментарий исходника

```
Trace an allocation event.
@param Address Address of allocation
@param Size Size of allocation
@param Alignment Alignment of the allocation
@param RootHeap Which root heap this belongs to (system memory, video memory etc)
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228415"></a>

## MemoryTrace_Free

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 156 · prototype

```
void MemoryTrace_Free(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228425)

Комментарий исходника

```
Trace a free event.
@param Address Address of the allocation being freed
@param RootHeap Which root heap this belongs to (system memory, video memory etc)
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228416"></a>

## MemoryTrace_ReallocFree

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 164 · prototype

```
void MemoryTrace_ReallocFree(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228426)

Комментарий исходника

```
Trace a free related to a reallocation event.
@param Address Address of the allocation being freed
@param RootHeap Which root heap this belongs to (system memory, video memory etc)
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228417"></a>

## MemoryTrace_ReallocAlloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 173 · prototype

```
void MemoryTrace_ReallocAlloc(uint64 Address,uint64 NewSize,uint32 Alignment,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228427)

Комментарий исходника

```
Trace an allocation related to a reallocation event.
@param Address Address of allocation
@param NewSize Size of allocation
@param Alignment Alignment of the allocation
@param RootHeap Which root heap this belongs to (system memory, video memory etc)
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228418"></a>

## MemoryTrace_UpdateAlloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 181 · prototype

```
void MemoryTrace_UpdateAlloc(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228428)

Комментарий исходника

```
Trace an update alloc event. It updates context (mem tag and metadata) for an allocation.
@param Address Address of the allocation being updated
@param RootHeap Which root heap this belongs to (system memory, video memory etc)
@param ExternalCallstackId CallstackId to use, if 0 will use current callstack id.
```

<a id="sym-1228419"></a>

## MemoryTrace_SwapOp

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 189 · prototype

```
void MemoryTrace_SwapOp(uint64 PageAddress,EMemoryTraceSwapOperation SwapOperation,uint32 CompressedSize=0,uint32 CallstackId=0)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228429)

Комментарий исходника

```
Trace a swap operation. Only available for system memory root heap (EMemoryTraceRootHeap::SystemMemory).
@param PageAddress Page address for operation, in case of PageIn can be address of the page fault (not aligned to page boundary).
@param SwapOperation Which swap operation is happening to the address.
@param CompressedSize Compressed size of the page for page out operation.
@param CallstackId CallstackId to use, if 0 to ignore (will not use current callstack id).
```

<a id="sym-1228420"></a>

## MemoryTrace_RootHeapSpec

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 195 · function

```
HeapId MemoryTrace_RootHeapSpec(const TCHAR * Name,EMemoryTraceHeapFlags Flags=EMemoryTraceHeapFlags::None)
```

AST · строки 195–195

```
195 Возвращает ~0
```

<a id="sym-1228421"></a>

## MemoryTrace_HeapSpec

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 196 · function

```
HeapId MemoryTrace_HeapSpec(HeapId ParentId,const TCHAR * Name,EMemoryTraceHeapFlags Flags=EMemoryTraceHeapFlags::None)
```

AST · строки 196–196

```
196 Возвращает ~0
```

<a id="sym-1228422"></a>

## MemoryTrace_MarkAllocAsHeap

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 197 · function

```
void MemoryTrace_MarkAllocAsHeap(uint64 Address,HeapId Heap)
```

AST · строки 197–197

```
197 Пустое тело функции.
```

<a id="sym-1228423"></a>

## MemoryTrace_UnmarkAllocAsHeap

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 198 · function

```
void MemoryTrace_UnmarkAllocAsHeap(uint64 Address,HeapId Heap)
```

AST · строки 198–198

```
198 Пустое тело функции.
```

<a id="sym-1228424"></a>

## MemoryTrace_Alloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 199 · function

```
void MemoryTrace_Alloc(uint64 Address,uint64 Size,uint32 Alignment,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

AST · строки 199–199

```
199 Пустое тело функции.
```

<a id="sym-1228425"></a>

## MemoryTrace_Free

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 200 · function

```
void MemoryTrace_Free(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

AST · строки 200–200

```
200 Пустое тело функции.
```

<a id="sym-1228426"></a>

## MemoryTrace_ReallocFree

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 201 · function

```
void MemoryTrace_ReallocFree(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

AST · строки 201–201

```
201 Пустое тело функции.
```

<a id="sym-1228427"></a>

## MemoryTrace_ReallocAlloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 202 · function

```
void MemoryTrace_ReallocAlloc(uint64 Address,uint64 NewSize,uint32 Alignment,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1228428"></a>

## MemoryTrace_UpdateAlloc

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 203 · function

```
void MemoryTrace_UpdateAlloc(uint64 Address,HeapId RootHeap=EMemoryTraceRootHeap::SystemMemory,uint32 ExternalCallstackId=0)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1228429"></a>

## MemoryTrace_SwapOp

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 204 · function

```
void MemoryTrace_SwapOp(uint64 PageAddress,EMemoryTraceSwapOperation SwapOperation,uint32 CompressedSize=0,uint32 CallstackId=0)
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1228430"></a>

## MemoryTrace_GetAllocator

Source/Runtime/Core/Public/ProfilingDebugging/MemoryTrace.h, строка 205 · function

```
class:FMalloc * MemoryTrace_GetAllocator()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 205–205

```
205 Возвращает nullptr
```

<a id="sym-1228431"></a>

## UE_TRACE_CHANNEL_EXTERN

Source/Runtime/Core/Public/ProfilingDebugging/MetadataTrace.h, строка 26 · prototype

```
UE_TRACE_CHANNEL_EXTERN(MetadataChannel)
```

[Одноимённые определения макроса](macros.md#macro-1989)

Комментарий исходника

```
Channel that enables the metadata tracing
```

<a id="sym-1228432"></a>

## FMetadataTrace::SaveStack

Source/Runtime/Core/Public/ProfilingDebugging/MetadataTrace.h, строка 42 · prototype

```
uint32 FMetadataTrace::SaveStack()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201507)

<a id="sym-1228433"></a>

## FMetadataRestoreScope::FMetadataRestoreScope

Source/Runtime/Core/Public/ProfilingDebugging/MetadataTrace.h, строка 80 · prototype

```
FMetadataRestoreScope::FMetadataRestoreScope(uint32 InSavedMetadataIdentifier)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201508)

<a id="sym-1228434"></a>

## FMetadataRestoreScope::~FMetadataRestoreScope

Source/Runtime/Core/Public/ProfilingDebugging/MetadataTrace.h, строка 81 · prototype

```
FMetadataRestoreScope::~FMetadataRestoreScope()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201509)

<a id="sym-1228435"></a>

## FMetadataRestoreScope::ActivateScope

Source/Runtime/Core/Public/ProfilingDebugging/MetadataTrace.h, строка 83 · prototype

```
void FMetadataRestoreScope::ActivateScope(uint32 InStackId)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201510)

<a id="sym-1228436"></a>

## FTraceUtils::Encode7bit

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 37 · function

```
void FTraceUtils::Encode7bit(uint64 Value,uint8 * & BufferPtr)
```

AST · строки 37–46

```
40 Тело цикла — do
42   Объявляет — uint8 HasMoreBytes = (uint8)((Value > uint64(0x7F)) << 7);
43   Записывает в *(BufferPtr++) значение (uint8)(Value & 0x7F) | HasMoreBytes
44   Обновляет Value операцией >>= с 7
40 Условие продолжения — (Value > 0)
```

<a id="sym-1228437"></a>

## FTraceUtils::EncodeZigZag

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 48 · function

```
void FTraceUtils::EncodeZigZag(int64 Value,uint8 * & BufferPtr)
```

AST · строки 48–51

```
50 Вызывает Encode7bit((Value << 1) ^ (Value >> 63), BufferPtr)
```

<a id="sym-1228438"></a>

## FMiscTrace::OutputBookmarkSpec

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 58 · prototype

```
void FMiscTrace::OutputBookmarkSpec(const void * BookmarkPoint,const ANSICHAR * File,int32 Line,const TCHAR * Format)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228439"></a>

## FMiscTrace::OutputBookmark

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 61 · function

```
void FMiscTrace::OutputBookmark(uint32 CallstackId,const void * BookmarkPoint,Types...FormatArgs)
```

AST · строки 61–69

```
63 Объявляет — uint8 FormatArgsBuffer[4096];
64 Объявляет — uint16 FormatArgsSize = FFormatArgsTrace::EncodeArguments(FormatArgsBuffer, FormatArgs...);
65 Если (FormatArgsSize)
67   Вызывает OutputBookmarkInternal(BookmarkPoint, CallstackId, FormatArgsSize, FormatArgsBuffer)
```

<a id="sym-1228440"></a>

## FMiscTrace::OutputBookmarkCycles

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 72 · function

```
void FMiscTrace::OutputBookmarkCycles(uint32 CallstackId,uint64 Cycles,const void * BookmarkPoint,Types...FormatArgs)
```

AST · строки 72–80

```
74 Объявляет — uint8 FormatArgsBuffer[4096];
75 Объявляет — uint16 FormatArgsSize = FFormatArgsTrace::EncodeArguments(FormatArgsBuffer, FormatArgs...);
76 Если (FormatArgsSize)
78   Вызывает OutputBookmarkInternalCycles(Cycles, BookmarkPoint, CallstackId, FormatArgsSize, FormatArgsBuffer)
```

<a id="sym-1228441"></a>

## FMiscTrace::OutputBeginRegion

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 82 · prototype

```
void FMiscTrace::OutputBeginRegion(const TCHAR * RegionName,const TCHAR * Category=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201647)

<a id="sym-1228442"></a>

## FMiscTrace::OutputBeginRegionWithId

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 83 · prototype

```
uint64 FMiscTrace::OutputBeginRegionWithId(const TCHAR * RegionName,const TCHAR * Category=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201648)

<a id="sym-1228443"></a>

## FMiscTrace::OutputEndRegion

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 84 · prototype

```
void FMiscTrace::OutputEndRegion(const TCHAR * RegionName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201649)

<a id="sym-1228444"></a>

## FMiscTrace::OutputEndRegionWithId

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 85 · prototype

```
void FMiscTrace::OutputEndRegionWithId(uint64 RegionId)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201650)

<a id="sym-1228445"></a>

## FMiscTrace::OutputBeginFrame

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 87 · prototype

```
void FMiscTrace::OutputBeginFrame(ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201653)

<a id="sym-1228446"></a>

## FMiscTrace::OutputEndFrame

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 88 · prototype

```
void FMiscTrace::OutputEndFrame(ETraceFrameType FrameType)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201654)

<a id="sym-1228447"></a>

## FMiscTrace::OutputScreenshot

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 90 · prototype

```
void FMiscTrace::OutputScreenshot(const TCHAR * Name,uint64 Cycle,uint32 Width,uint32 Height,TArray64<uint8> Data)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201655)

<a id="sym-1228448"></a>

## FMiscTrace::ShouldTraceScreenshot

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 91 · prototype

```
bool FMiscTrace::ShouldTraceScreenshot()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201656)

<a id="sym-1228449"></a>

## FMiscTrace::ShouldTraceBookmark

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 92 · prototype

```
bool FMiscTrace::ShouldTraceBookmark()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201657)

<a id="sym-1228450"></a>

## FMiscTrace::ShouldTraceRegion

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 93 · prototype

```
bool FMiscTrace::ShouldTraceRegion()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201658)

<a id="sym-1228451"></a>

## FMiscTrace::OutputBookmarkInternal

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 96 · prototype

```
void FMiscTrace::OutputBookmarkInternal(const void * BookmarkPoint,uint32 CallstackId,uint16 EncodedFormatArgsSize,uint8 * EncodedFormatArgs)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201651)

<a id="sym-1228452"></a>

## FMiscTrace::OutputBookmarkInternalCycles

Source/Runtime/Core/Public/ProfilingDebugging/MiscTrace.h, строка 97 · prototype

```
void FMiscTrace::OutputBookmarkInternalCycles(uint64 Cycles,const void * BookmarkPoint,uint32 CallstackId,uint16 EncodedFormatArgsSize,uint8 * EncodedFormatArgs)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201652)

<a id="sym-1228453"></a>

## FPlatformEventsTrace::GetEvent

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 32 · prototype

```
EEventType FPlatformEventsTrace::GetEvent(const FString & Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201667)

<a id="sym-1228454"></a>

## FPlatformEventsTrace::Init

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 36 · prototype

```
void FPlatformEventsTrace::Init(uint32 SamplingIntervalUsec)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201536)

<a id="sym-1228455"></a>

## FPlatformEventsTrace::PostInit

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 37 · prototype

```
void FPlatformEventsTrace::PostInit()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201669)

<a id="sym-1228456"></a>

## FPlatformEventsTrace::CanEnable

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 38 · prototype

```
bool FPlatformEventsTrace::CanEnable(EEventType Event,const TCHAR ** OutReason)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 14](symbols-1202.md#sym-1201659) · [строка 39](symbols-1202.md#sym-1201661)

<a id="sym-1228457"></a>

## FPlatformEventsTrace::Enable

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 39 · prototype

```
void FPlatformEventsTrace::Enable(EEventType Event)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228467)

<a id="sym-1228458"></a>

## FPlatformEventsTrace::Disable

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 40 · prototype

```
void FPlatformEventsTrace::Disable(EEventType Event)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228468)

<a id="sym-1228459"></a>

## FPlatformEventsTrace::Stop

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 41 · prototype

```
void FPlatformEventsTrace::Stop()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201540)

<a id="sym-1228460"></a>

## FPlatformEventsTrace::OnTraceChannelUpdated

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 43 · prototype

```
void FPlatformEventsTrace::OnTraceChannelUpdated(const FString & ChannelName,bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201668)

<a id="sym-1228461"></a>

## FPlatformEventsTrace::OutputSettings

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 45 · prototype

```
void FPlatformEventsTrace::OutputSettings(uint32 SamplingIntervalUsec)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 623](symbols-1202.md#sym-1201536)

<a id="sym-1228462"></a>

## FPlatformEventsTrace::OutputContextSwitch

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 46 · prototype

```
void FPlatformEventsTrace::OutputContextSwitch(uint64 StartTime,uint64 EndTime,uint32 ThreadId,uint8 CoreNumber)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201664)

<a id="sym-1228463"></a>

## FPlatformEventsTrace::OutputStackSample

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 47 · prototype

```
void FPlatformEventsTrace::OutputStackSample(uint64 Time,uint32 ThreadId,const uint64 * Addresses,uint32 AddressCount)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201665)

<a id="sym-1228464"></a>

## FPlatformEventsTrace::OutputThreadName

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 48 · prototype

```
void FPlatformEventsTrace::OutputThreadName(uint32 ThreadId,uint32 ProcessId,const TCHAR * Name,uint32 NameLen)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201666)

<a id="sym-1228465"></a>

## FPlatformEventsTrace::Init

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 52 · function

```
void FPlatformEventsTrace::Init(uint32 SamplingIntervalUsec)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1228466"></a>

## FPlatformEventsTrace::PostInit

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 53 · function

```
void FPlatformEventsTrace::PostInit()
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1228467"></a>

## FPlatformEventsTrace::Enable

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 54 · function

```
void FPlatformEventsTrace::Enable(EEventType Event)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1228468"></a>

## FPlatformEventsTrace::Disable

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 55 · function

```
void FPlatformEventsTrace::Disable(EEventType Event)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1228469"></a>

## FPlatformEventsTrace::Stop

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 56 · function

```
void FPlatformEventsTrace::Stop()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1228470"></a>

## FPlatformEventsTrace::OnTraceChannelUpdated

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 57 · function

```
void FPlatformEventsTrace::OnTraceChannelUpdated(const FString & ChannelName,bool bIsEnabled)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-1228471"></a>

## FPlatformEventsTrace::OutputContextSwitch

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 59 · function

```
void FPlatformEventsTrace::OutputContextSwitch(uint64 StartTime,uint64 EndTime,uint32 ThreadId,uint8 CoreNumber)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1228472"></a>

## FPlatformEventsTrace::OutputStackSample

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 60 · function

```
void FPlatformEventsTrace::OutputStackSample(uint64 Time,uint32 ThreadId,const uint64 * Addresses,uint32 AddressCount)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-1228473"></a>

## FPlatformEventsTrace::OutputThreadName

Source/Runtime/Core/Public/ProfilingDebugging/PlatformEvents.h, строка 61 · function

```
void FPlatformEventsTrace::OutputThreadName(uint32 ThreadId,uint32 ProcessId,const TCHAR * Name,uint32 NameLen)
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1228474"></a>

## FPlatformFileTrace::BeginOpen

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 19 · prototype

```
void FPlatformFileTrace::BeginOpen(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201670)

<a id="sym-1228475"></a>

## FPlatformFileTrace::EndOpen

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 20 · prototype

```
void FPlatformFileTrace::EndOpen(uint64 FileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201671)

<a id="sym-1228476"></a>

## FPlatformFileTrace::FailOpen

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 21 · prototype

```
void FPlatformFileTrace::FailOpen(const TCHAR * Path)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201672)

<a id="sym-1228477"></a>

## FPlatformFileTrace::BeginReOpen

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 22 · prototype

```
void FPlatformFileTrace::BeginReOpen(uint64 OldFileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201673)

<a id="sym-1228478"></a>

## FPlatformFileTrace::EndReOpen

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 23 · prototype

```
void FPlatformFileTrace::EndReOpen(uint64 NewFileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201674)

<a id="sym-1228479"></a>

## FPlatformFileTrace::BeginClose

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 24 · prototype

```
void FPlatformFileTrace::BeginClose(uint64 FileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201675)

<a id="sym-1228480"></a>

## FPlatformFileTrace::EndClose

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 25 · prototype

```
void FPlatformFileTrace::EndClose(uint64 FileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201676)

<a id="sym-1228481"></a>

## FPlatformFileTrace::FailClose

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 26 · prototype

```
void FPlatformFileTrace::FailClose(uint64 FileHandle)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201677)

<a id="sym-1228482"></a>

## FPlatformFileTrace::BeginRead

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 27 · prototype

```
void FPlatformFileTrace::BeginRead(uint64 ReadHandle,uint64 FileHandle,uint64 Offset,uint64 Size)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201678)

<a id="sym-1228483"></a>

## FPlatformFileTrace::EndRead

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 28 · prototype

```
void FPlatformFileTrace::EndRead(uint64 ReadHandle,uint64 SizeRead)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201679)

<a id="sym-1228484"></a>

## FPlatformFileTrace::BeginWrite

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 29 · prototype

```
void FPlatformFileTrace::BeginWrite(uint64 WriteHandle,uint64 FileHandle,uint64 Offset,uint64 Size)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201680)

<a id="sym-1228485"></a>

## FPlatformFileTrace::EndWrite

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 30 · prototype

```
void FPlatformFileTrace::EndWrite(uint64 WriteHandle,uint64 SizeWritten)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201681)

<a id="sym-1228486"></a>

## FPlatformFileTrace::GetOpenFileHandleCount

Source/Runtime/Core/Public/ProfilingDebugging/PlatformFileTrace.h, строка 32 · prototype

```
uint32 FPlatformFileTrace::GetOpenFileHandleCount()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201682)

<a id="sym-1228487"></a>

## GetChangeListNumberForPerfTesting

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 38 · prototype

```
int32 GetChangeListNumberForPerfTesting()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201683)

Комментарий исходника

```
This will get the version that should be used with the Automated Performance Testing
If one is passed in we use that otherwise we use FApp::GetEngineVersion.  This allows
us to have build machine built .exe and test them. 

NOTE: had to use AutomatedBenchmarking as the parsing code is flawed and doesn't match
      on whole words.  so automatedperftestingChangelist was failing :-(
```

<a id="sym-1228488"></a>

## GetBuildNameForPerfTesting

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 45 · prototype

```
FString GetBuildNameForPerfTesting()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201685)

Комментарий исходника

```
This will return
  the name specified with -BuildName=SomeName (needs to be a valid c++ name a-z A-Z _ 0-9 so we don't run into issues when we pass it around) or if not specified
  "CL%d" where %d is coming from GetChangeListNumberForPerfTesting()
```

<a id="sym-1228489"></a>

## SendDataToPCViaUnrealConsole

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 53 · prototype

```
void SendDataToPCViaUnrealConsole(const FString & NotifyType,const FString & FullFileName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201686)

Комментарий исходника

```
This makes it so UnrealConsole will open up the memory profiler for us

@param NotifyType has the <namespace>:<type> (e.g. UE_PROFILER!UE3STATS:)
@param FullFileName the File name to copy from the console
```

<a id="sym-1228490"></a>

## CreateProfileFilename

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 63 · prototype

```
FString CreateProfileFilename(const FString & InFileExtension,bool bIncludeDateForDirectoryName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201687)

Комментарий исходника

```
This will generate the profiling file name that will work with limited filename sizes on consoles.
We want a uniform naming convention so we will all just call this function.

@param ProfilingType this is the type of profiling file this is
```

<a id="sym-1228491"></a>

## CreateProfileFilename

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 71 · prototype

```
FString CreateProfileFilename(const FString & InFilename,const FString & InFileExtension,bool bIncludeDateForDirectoryName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201688)

Комментарий исходника

```
This will generate the profiling file name that will work with limited filename sizes on consoles.
We want a uniform naming convention so we will all just call this function.
```

<a id="sym-1228492"></a>

## CreateProfileDirectoryAndFilename

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 76 · prototype

```
FString CreateProfileDirectoryAndFilename(const FString & InSubDirectoryName,const FString & InFileExtension)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201689)

Комментарий исходника

```
This will create the directories and the file name all in one function
```

<a id="sym-1228493"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/Core/Public/ProfilingDebugging/ProfilingHelpers.h, строка 80 · prototype

```
DECLARE_DELEGATE_RetVal(const FString,FGetMapNameDelegate)
```

Явное объявление · строки 80–80

```
Объявляет одноадресный делегат. Аргументы объявления — (const FString,FGetMapNameDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1228494"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 37 · prototype

```
FResourceSizeEx::FResourceSizeEx()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201690)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1228495"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 42 · prototype

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201691)

Комментарий исходника

```
Construct using a given mode.
```

<a id="sym-1228496"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 47 · prototype

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode,const SIZE_T InDedicatedSystemMemoryBytes,const SIZE_T InDedicatedVideoMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201692)

Комментарий исходника

```
Construct from known sizes.
```

<a id="sym-1228497"></a>

## FResourceSizeEx::FResourceSizeEx

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 53 · prototype

```
FResourceSizeEx::FResourceSizeEx(const EResourceSizeMode::Type InResourceSizeMode,const SIZE_T InUnknownMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201693)

Комментарий исходника

```
Construct from legacy unknown size.
Deliberately explicit to avoid accidental use.
```

<a id="sym-1228498"></a>

## FResourceSizeEx::LogSummary

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 55 · prototype

```
void FResourceSizeEx::LogSummary(FOutputDevice & Ar) const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201694)

<a id="sym-1228499"></a>

## FResourceSizeEx::GetResourceSizeMode

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 60 · prototype

```
EResourceSizeMode::Type FResourceSizeEx::GetResourceSizeMode() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201696)

Комментарий исходника

```
Get the type of resource size held in this struct.
```

<a id="sym-1228500"></a>

## FResourceSizeEx::AddDedicatedSystemMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 62 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedSystemMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201697)

<a id="sym-1228501"></a>

## FResourceSizeEx::AddDedicatedSystemMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 68 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedSystemMemoryBytes(const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201698)

Комментарий исходника

```
Add the given number of bytes to the dedicated system memory count.
@see DedicatedSystemMemoryBytes for a description of that memory type.
```

<a id="sym-1228502"></a>

## FResourceSizeEx::GetDedicatedSystemMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 74 · prototype

```
SIZE_T FResourceSizeEx::GetDedicatedSystemMemoryBytes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201699)

Комментарий исходника

```
Get the number of bytes allocated from dedicated system memory.
@see DedicatedSystemMemoryBytes for a description of that memory type.
```

<a id="sym-1228503"></a>

## FResourceSizeEx::AddDedicatedVideoMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 76 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedVideoMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201700)

<a id="sym-1228504"></a>

## FResourceSizeEx::AddDedicatedVideoMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 82 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddDedicatedVideoMemoryBytes(const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201701)

Комментарий исходника

```
Add the given number of bytes to the dedicated video memory count.
@see DedicatedVideoMemoryBytes for a description of that memory type.
```

<a id="sym-1228505"></a>

## FResourceSizeEx::GetDedicatedVideoMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 88 · prototype

```
SIZE_T FResourceSizeEx::GetDedicatedVideoMemoryBytes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201702)

Комментарий исходника

```
Get the number of bytes allocated from dedicated video memory.
@see DedicatedVideoMemoryBytes for a description of that memory type.
```

<a id="sym-1228506"></a>

## FResourceSizeEx::AddUnknownMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 90 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddUnknownMemoryBytes(const FName & Tag,const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201703)

<a id="sym-1228507"></a>

## FResourceSizeEx::AddUnknownMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 96 · prototype

```
FResourceSizeEx & FResourceSizeEx::AddUnknownMemoryBytes(const SIZE_T InMemoryBytes)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201704)

Комментарий исходника

```
Add the given number of bytes to the unknown memory count.
@see UnknownMemoryBytes for a description of that memory type.
```

<a id="sym-1228508"></a>

## FResourceSizeEx::GetUnknownMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 102 · prototype

```
SIZE_T FResourceSizeEx::GetUnknownMemoryBytes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201705)

Комментарий исходника

```
Get the number of bytes allocated from unknown memory.
@see UnknownMemoryBytes for a description of that memory type.
```

<a id="sym-1228509"></a>

## FResourceSizeEx::GetTotalMemoryBytes

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 107 · prototype

```
SIZE_T FResourceSizeEx::GetTotalMemoryBytes() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201706)

Комментарий исходника

```
Get the total number of bytes allocated from any memory.
```

<a id="sym-1228510"></a>

## FResourceSizeEx::operator +=

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 112 · prototype

```
FResourceSizeEx & FResourceSizeEx::operator +=(const FResourceSizeEx & InRHS)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201707)

Комментарий исходника

```
Add another FResourceSizeEx to this one.
```

<a id="sym-1228511"></a>

## operator +

Source/Runtime/Core/Public/ProfilingDebugging/ResourceSize.h, строка 142 · prototype

```
FResourceSizeEx operator +(FResourceSizeEx InLHS,const FResourceSizeEx & InRHS)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201708)

Комментарий исходника

```
Add two FResourceSizeEx instances together and return a copy.
```

<a id="sym-1228512"></a>

## FScopedDebugInfo::FScopedDebugInfo

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 26 · prototype

```
FScopedDebugInfo::FScopedDebugInfo(int32 InNumReplacedOuterCalls)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201709)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1228513"></a>

## FScopedDebugInfo::~FScopedDebugInfo

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 29 · prototype

```
FScopedDebugInfo::~FScopedDebugInfo()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201710)

Комментарий исходника

```
Destructor.
```

<a id="sym-1228514"></a>

## FScopedDebugInfo::GetFunctionName

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 32 · prototype

```
FString FScopedDebugInfo::GetFunctionName() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228515"></a>

## FScopedDebugInfo::GetFilename

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 35 · prototype

```
FString FScopedDebugInfo::GetFilename() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228516"></a>

## FScopedDebugInfo::GetLineNumber

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 38 · prototype

```
int32 FScopedDebugInfo::GetLineNumber() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1228517"></a>

## FScopedDebugInfo::GetDebugInfoStack

Source/Runtime/Core/Public/ProfilingDebugging/ScopedDebugInfo.h, строка 41 · prototype

```
FScopedDebugInfo * FScopedDebugInfo::GetDebugInfoStack()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201711)

Комментарий исходника

```
Accesses the list of debug infos on the stack in this thread.
```

<a id="sym-1228518"></a>

## AtomicDoubleFetchAdd

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 24 · prototype

```
double AtomicDoubleFetchAdd(std::atomic<double> & Value,double Delta,std::memory_order MemoryOrder=std::memory_order_seq_cst)
```

[Разбор связанной реализации](symbols-1229.md#sym-1228541)

Комментарий исходника

```
Implements the same behavior as std::atomic<double>.fetch_add(double Delta), which is only available in c++20.
This function will be deprecated and callsites will replace it with std::atomic<double>.fetch_add when versions
earlier than c++20 are deprecated.

Atomically adds Delta to Value, using the given MemoryOrder for the ReadModifyWrite of the new value.
@return The value before the finally successful addition.
```

<a id="sym-1228519"></a>

## FDurationTimer::FDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 34 · function

```
FDurationTimer::FDurationTimer(double & AccumulatorIn)
```

AST · строки 34–37

```
35 Инициализирует — : StartTime(FPlatformTime::Seconds()) , Accumulator(AccumulatorIn)
37 Пустое тело функции.
```

<a id="sym-1228520"></a>

## FDurationTimer::Start

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 39 · function

```
double FDurationTimer::Start()
```

AST · строки 39–43

```
41 Записывает в StartTime значение FPlatformTime::Seconds()
42 Возвращает StartTime
```

<a id="sym-1228521"></a>

## FDurationTimer::Stop

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 45 · function

```
double FDurationTimer::Stop()
```

AST · строки 45–52

```
47 Объявляет — double StopTime = FPlatformTime::Seconds();
48 Обновляет Accumulator операцией += с (StopTime - StartTime)
49 Записывает в StartTime значение StopTime
51 Возвращает StopTime
```

<a id="sym-1228522"></a>

## FScopedDurationTimer::FScopedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 68 · function

```
FScopedDurationTimer::FScopedDurationTimer(double & AccumulatorIn)
```

AST · строки 68–71

```
69 Инициализирует — : FDurationTimer(AccumulatorIn)
70 Пустое тело функции.
```

<a id="sym-1228523"></a>

## FScopedDurationTimer::~FScopedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 74 · function

```
FScopedDurationTimer::~FScopedDurationTimer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 74–77

```
76 Вызывает Stop()
```

<a id="sym-1228524"></a>

## FAutoScopedDurationTimer::FAutoScopedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 87 · function

```
FAutoScopedDurationTimer::FAutoScopedDurationTimer()
```

AST · строки 87–91

```
88 Инициализирует — : FScopedDurationTimer(AccumulatorValue) , AccumulatorValue(0)
90 Пустое тело функции.
```

<a id="sym-1228525"></a>

## FAutoScopedDurationTimer::GetTime

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 93 · function

```
double FAutoScopedDurationTimer::GetTime()
```

AST · строки 93–97

```
95 Вызывает Stop()
96 Возвращает AccumulatorValue
```

<a id="sym-1228526"></a>

## FDurationAtomicTimer::FDurationAtomicTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 111 · function

```
FDurationAtomicTimer::FDurationAtomicTimer(std::atomic<double> & AccumulatorIn,std::memory_order InMemoryOrder=std::memory_order_relaxed)
```

AST · строки 111–116

```
113 Инициализирует — : StartTime(FPlatformTime::Seconds()) , Accumulator(AccumulatorIn) , MemoryOrder(InMemoryOrder)
116 Пустое тело функции.
```

<a id="sym-1228527"></a>

## FDurationAtomicTimer::Start

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 118 · function

```
double FDurationAtomicTimer::Start()
```

AST · строки 118–122

```
120 Записывает в StartTime значение FPlatformTime::Seconds()
121 Возвращает StartTime
```

<a id="sym-1228528"></a>

## FDurationAtomicTimer::Stop

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 124 · function

```
double FDurationAtomicTimer::Stop()
```

AST · строки 124–131

```
126 Объявляет — double StopTime = FPlatformTime::Seconds();
127 Вызывает AtomicDoubleFetchAdd(Accumulator, StopTime - StartTime, MemoryOrder)
128 Записывает в StartTime значение StopTime
130 Возвращает StopTime
```

<a id="sym-1228529"></a>

## FScopedDurationAtomicTimer::FScopedDurationAtomicTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 149 · function

```
FScopedDurationAtomicTimer::FScopedDurationAtomicTimer(std::atomic<double> & AccumulatorIn,std::memory_order InMemoryOrder=std::memory_order_relaxed)
```

AST · строки 149–153

```
151 Инициализирует — : FDurationAtomicTimer(AccumulatorIn, InMemoryOrder)
152 Пустое тело функции.
```

<a id="sym-1228530"></a>

## FScopedDurationAtomicTimer::~FScopedDurationAtomicTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 156 · function

```
FScopedDurationAtomicTimer::~FScopedDurationAtomicTimer()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Stop()
```

<a id="sym-1228531"></a>

## TScopedDurationThreadSafeTimer::TScopedDurationThreadSafeTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 172 · function

```
TScopedDurationThreadSafeTimer::TScopedDurationThreadSafeTimer(ThreadSafeCounterClass & InCounter)
```

AST · строки 172–176

```
173 Инициализирует — :Counter(InCounter) , StartCycles(FPlatformTime::Cycles())
175 Пустое тело функции.
```

<a id="sym-1228532"></a>

## TScopedDurationThreadSafeTimer::~TScopedDurationThreadSafeTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 177 · function

```
TScopedDurationThreadSafeTimer::~TScopedDurationThreadSafeTimer()
```

AST · строки 177–180

```
179 Вызывает Counter.Add(FPlatformTime::Cycles() - StartCycles)
```

<a id="sym-1228533"></a>

## FScopedDurationTimeLogger::FScopedDurationTimeLogger

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 196 · function

```
FScopedDurationTimeLogger::FScopedDurationTimeLogger(FString InMsg=TEXT ("Scoped action"),FOutputDevice * InDevice=GLog)
```

AST · строки 196–203

```
197 Инициализирует — : Msg (MoveTemp(InMsg)) , Device (InDevice) , Accumulator(0.0) , Timer (Accumulator)
202 Вызывает Timer.Start()
```

<a id="sym-1228534"></a>

## FScopedDurationTimeLogger::~FScopedDurationTimeLogger

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 205 · function

```
FScopedDurationTimeLogger::~FScopedDurationTimeLogger()
```

AST · строки 205–209

```
207 Вызывает Timer.Stop()
208 Вызывает Device->Logf(TEXT("%s: %f secs"), *Msg, Accumulator)
```

<a id="sym-1228535"></a>

## FScopedSwitchedDurationTimer::FScopedSwitchedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 226 · function

```
FScopedSwitchedDurationTimer::FScopedSwitchedDurationTimer(double & AccumulatorIn,bool bDoFunctionalityIn)
```

AST · строки 226–231

```
227 Инициализирует — : StartTime(bDoFunctionalityIn ? FPlatformTime::Seconds() : 0) , Accumulator(AccumulatorIn) , bDoFunctionality(bDoFunctionalityIn)
230 Пустое тело функции.
```

<a id="sym-1228536"></a>

## FScopedSwitchedDurationTimer::~FScopedSwitchedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 233 · function

```
FScopedSwitchedDurationTimer::~FScopedSwitchedDurationTimer()
```

AST · строки 233–239

```
235 Если (bDoFunctionality)
237   Обновляет Accumulator операцией += с (FPlatformTime::Seconds() - StartTime)
```

<a id="sym-1228537"></a>

## FScopedSwitchedDurationTimer::Start

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 241 · function

```
double FScopedSwitchedDurationTimer::Start()
```

AST · строки 241–245

```
243 Записывает в StartTime значение FPlatformTime::Seconds()
244 Возвращает StartTime
```

<a id="sym-1228538"></a>

## FScopedSwitchedCountedDurationTimer::FScopedSwitchedCountedDurationTimer

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 264 · function

```
FScopedSwitchedCountedDurationTimer::FScopedSwitchedCountedDurationTimer(double & TimeAccumulatorIn,int32 & CountAccumlatorIn,bool bDoFunctionalityIn)
```

AST · строки 264–271

```
265 Инициализирует — : FScopedSwitchedDurationTimer(TimeAccumulatorIn, bDoFunctionalityIn)
267 Если (bDoFunctionalityIn)
269   Операция — ++CountAccumlatorIn
```

<a id="sym-1228539"></a>

## FScopedDurationTimeCustomLogger::FScopedDurationTimeCustomLogger

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 283 · function

```
FScopedDurationTimeCustomLogger::FScopedDurationTimeCustomLogger(const TCHAR * InTitle,double & InTotalTime,Func InLogFunc)
```

AST · строки 283–291

```
284 Инициализирует — : Title(InTitle) , LogFunc(InLogFunc) , TotalTime(InTotalTime)
288 Вызывает LogFunc(*FString::Printf(TEXT("%s started..."), InTitle))
290 Записывает в LocalTime значение -FPlatformTime::Seconds()
```

<a id="sym-1228540"></a>

## FScopedDurationTimeCustomLogger::~FScopedDurationTimeCustomLogger

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 293 · function

```
FScopedDurationTimeCustomLogger::~FScopedDurationTimeCustomLogger()
```

AST · строки 293–307

```
295 Обновляет LocalTime операцией += с FPlatformTime::Seconds()
296 Обновляет TotalTime операцией += с LocalTime
298 Объявляет — TStringBuilder<1024> Msg;
299 Вызывает Msg.Appendf(TEXT("%s took %s"), *Title, *FPlatformTime::PrettyTime(LocalTime))
301 Если (TotalTime > LocalTime)
303   Вызывает Msg.Appendf(TEXT(" (total: %s)"), *FPlatformTime::PrettyTime(TotalTime))
306 Вызывает LogFunc(*Msg)
```

<a id="sym-1228541"></a>

## AtomicDoubleFetchAdd

Source/Runtime/Core/Public/ProfilingDebugging/ScopedTimers.h, строка 317 · function

```
double AtomicDoubleFetchAdd(std::atomic<double> & Value,double Delta,std::memory_order MemoryOrder)
```

AST · строки 317–337

```
320 Объявляет — double Expected = Value.load(std::memory_order_relaxed);
321 Объявляет — double Desired;
322 Объявляет — std::memory_order ReadModifyWriteMemoryOrder = MemoryOrder == std::memory_order_relaxed ? std::memory_order_relaxed : MemoryOrder == std::memory_order_acq_rel ? std::memory_order_acq_rel : std::memory_order_seq_cst;
327 Объявляет — bool bExchangeSucceeded = false;
328 Тело цикла — do
330   Записывает в Desired значение Expected + Delta
331   Записывает в bExchangeSucceeded значение Value.compare_exchange_weak(Expected, Desired, /* success order */ ReadModifyWriteMemoryOrder, /* failure order */ std::memory_order_relaxed)
328 Условие продолжения — (!bExchangeSucceeded)
336 Возвращает Expected
```

<a id="sym-1228542"></a>

## UE::SpatialTrace::Private::FStringOrView::FStringOrView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 28 · function

```
UE::SpatialTrace::Private::FStringOrView::FStringOrView(const StringViewType & InView)
```

AST · строки 28–30

```
29 Инициализирует — : Storage(TInPlaceType<StringViewType>(), InView)
30 Пустое тело функции.
```

<a id="sym-1228543"></a>

## UE::SpatialTrace::Private::FStringOrView::FStringOrView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 31 · function

```
UE::SpatialTrace::Private::FStringOrView::FStringOrView(const StringType & InString)
```

AST · строки 31–33

```
32 Инициализирует — : Storage(TInPlaceType<StringType>(), InString)
33 Пустое тело функции.
```

<a id="sym-1228544"></a>

## UE::SpatialTrace::Private::FStringOrView::FStringOrView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 34 · function

```
UE::SpatialTrace::Private::FStringOrView::FStringOrView(StringType && InString)
```

AST · строки 34–36

```
35 Инициализирует — : Storage(TInPlaceType<StringType>(), MoveTemp(InString))
36 Пустое тело функции.
```

<a id="sym-1228545"></a>

## UE::SpatialTrace::Private::FStringOrView::FromView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 38 · function

```
FStringOrView UE::SpatialTrace::Private::FStringOrView::FromView(const StringViewType & InView)
```

Возвращает результат FStringOrView с аргументами InView. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FStringOrView(InView)
```

<a id="sym-1228546"></a>

## UE::SpatialTrace::Private::FStringOrView::FromString

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 43 · function

```
FStringOrView UE::SpatialTrace::Private::FStringOrView::FromString(const StringType & InString)
```

Возвращает результат FStringOrView с аргументами InString. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FStringOrView(InString)
```

<a id="sym-1228547"></a>

## UE::SpatialTrace::Private::FStringOrView::FromString

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 48 · function

```
FStringOrView UE::SpatialTrace::Private::FStringOrView::FromString(StringType && InString)
```

AST · строки 48–51

```
50 Возвращает FStringOrView(MoveTemp(InString))
```

<a id="sym-1228548"></a>

## UE::SpatialTrace::Private::FStringOrView::GetView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 53 · function

```
StringViewType UE::SpatialTrace::Private::FStringOrView::GetView() const
```

AST · строки 53–59

```
55 Возвращает Visit([](const auto& Value) -> StringViewType { return StringViewType(Value); }, Storage)
```

<a id="sym-1228549"></a>

## UE::SpatialTrace::Private::FStringOrView::GetView::__anon5dbb4c760102

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 56 · function

```
StringViewType UE::SpatialTrace::Private::FStringOrView::GetView::__anon5dbb4c760102(const auto& Value)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — []
57 Возвращает StringViewType(Value)
```

<a id="sym-1228550"></a>

## UE::SpatialTrace::Private::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 73 · prototype

```
UE::SpatialTrace::Private::ENUM_CLASS_FLAGS(EPointComponentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1228551"></a>

## UE::SpatialTrace::Private::TracePointSpec

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 85 · prototype

```
uint32 UE::SpatialTrace::Private::TracePointSpec(FStringView Name,EPointComponentFlags ComponentMask)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201713)

<a id="sym-1228552"></a>

## UE::SpatialTrace::Private::TracePointSet

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 86 · prototype

```
void UE::SpatialTrace::Private::TracePointSet(uint32 SpecId,EPointComponentFlags SpecComponentMask,EPointComponentFlags ChangedComponentMask,const FPointDataView & ComponentData)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201714)

<a id="sym-1228553"></a>

## UE::SpatialTrace::Private::GetOrCreatePointSpecId

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 87 · prototype

```
TTuple<uint32,bool> UE::SpatialTrace::Private::GetOrCreatePointSpecId(std::atomic<uint32> & InOutSpecId,FStringView Name,EPointComponentFlags ComponentMask)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201715)

<a id="sym-1228554"></a>

## UE::SpatialTrace::Private::TPointSpec::EnumHasAnyFlags

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 93 · prototype

```
static_assert (,"Point spec must have Position component.") UE::SpatialTrace::Private::TPointSpec::EnumHasAnyFlags(ComponentMask,EPointComponentFlags::Position)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228555"></a>

## UE::SpatialTrace::Private::TPointSpec::TPointSpec

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 108 · function

```
UE::SpatialTrace::Private::TPointSpec::TPointSpec(FStringOrView && InName)
```

AST · строки 108–111

```
109 Инициализирует — : Name(MoveTemp(InName))
110 Пустое тело функции.
```

<a id="sym-1228556"></a>

## UE::SpatialTrace::Private::TPointSpec::TPointSpec

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 115 · function

```
UE::SpatialTrace::Private::TPointSpec::TPointSpec(TPointSpec && Other)
```

AST · строки 115–120

```
116 Инициализирует — : Name(MoveTemp(Other.Name)) , Id(Other.Id.exchange(InvalidPointSpecId)) , Data(MoveTemp(Other.Data))
119 Пустое тело функции.
```

<a id="sym-1228557"></a>

## UE::SpatialTrace::Private::TPointSpec::operator =

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 122 · function

```
TPointSpec & UE::SpatialTrace::Private::TPointSpec::operator =(TPointSpec && Other)
```

Границы Ctags · строки 122–131

```
124 Если (this != &Other)
126   Записывает в Name значение MoveTemp(Other.Name)
127   Записывает в Id значение Other.Id.exchange(InvalidPointSpecId)
128   Записывает в Data значение MoveTemp(Other.Data)
130 Возвращает *this
```

<a id="sym-1228558"></a>

## UE::SpatialTrace::Private::TPointSpec::FromLiteral

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 134 · function

```
TPointSpec UE::SpatialTrace::Private::TPointSpec::FromLiteral(const LiteralType & InName)
```

AST · строки 134–138

```
136 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<LiteralType, TIsCharEncodingCompatibleWithTCHAR>::Value, "DisplayName must be a TCHAR array.");
137 Возвращает TPointSpec(FStringOrView::FromView(InName))
```

<a id="sym-1228559"></a>

## UE::SpatialTrace::Private::TPointSpec::FromView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 140 · function

```
TPointSpec UE::SpatialTrace::Private::TPointSpec::FromView(const FStringView & InName)
```

AST · строки 140–143

```
142 Возвращает TPointSpec(FStringOrView::FromView(InName))
```

<a id="sym-1228560"></a>

## UE::SpatialTrace::Private::TPointSpec::FromString

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 145 · function

```
TPointSpec UE::SpatialTrace::Private::TPointSpec::FromString(const FString & InName)
```

AST · строки 145–148

```
147 Возвращает TPointSpec(FStringOrView::FromString(InName))
```

<a id="sym-1228561"></a>

## UE::SpatialTrace::Private::TPointSpec::FromString

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 150 · function

```
TPointSpec UE::SpatialTrace::Private::TPointSpec::FromString(FString && InName)
```

AST · строки 150–153

```
152 Возвращает TPointSpec(FStringOrView::FromString(MoveTemp(InName)))
```

<a id="sym-1228562"></a>

## UE::SpatialTrace::Private::TPointSpec::Set

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 155 · function

```
void UE::SpatialTrace::Private::TPointSpec::Set(const FVector & Position)
```

Передаёт управление SetInternal с аргументами { .Position = Position, }. Сам вызов записан как отдельная инструкция.

AST · строки 155–161

```
158 Вызывает SetInternal({ .Position = Position, })
```

<a id="sym-1228563"></a>

## UE::SpatialTrace::Private::TPointSpec::Set

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 163 · function

```
void UE::SpatialTrace::Private::TPointSpec::Set(const FVector & Position,const FVector & Velocity)
```

Передаёт управление SetInternal с аргументами { .Position = Position, .Velocity = Velocity, }. Сам вызов записан как отдельная инструкция.

AST · строки 163–170

```
166 Вызывает SetInternal({ .Position = Position, .Velocity = Velocity, })
```

<a id="sym-1228564"></a>

## UE::SpatialTrace::Private::TPointSpec::Set

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 172 · function

```
void UE::SpatialTrace::Private::TPointSpec::Set(const FVector & Position,const FVector & Direction)
```

Передаёт управление SetInternal с аргументами { .Position = Position, .Direction = Direction, }. Сам вызов записан как отдельная инструкция.

AST · строки 172–179

```
175 Вызывает SetInternal({ .Position = Position, .Direction = Direction, })
```

<a id="sym-1228565"></a>

## UE::SpatialTrace::Private::TPointSpec::Set

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 181 · function

```
void UE::SpatialTrace::Private::TPointSpec::Set(const FVector & Position,const FVector & Velocity,const FVector & Direction)
```

Передаёт управление SetInternal с аргументами { .Position = Position, .Velocity = Velocity, .Direction = Direction, }. Сам вызов записан как отдельная инструкция.

AST · строки 181–189

```
184 Вызывает SetInternal({ .Position = Position, .Velocity = Velocity, .Direction = Direction, })
```

<a id="sym-1228566"></a>

## UE::SpatialTrace::Private::TPointSpec::SetInternal

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 193 · function

```
void UE::SpatialTrace::Private::TPointSpec::SetInternal(const FData & NewData)
```

AST · строки 193–230

```
195 Объявляет — EPointComponentFlags ChangedMask = EPointComponentFlags::None;
196 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Position))
198   Если (Data.Position != NewData.Position)
200     Записывает в Data.Position значение NewData.Position
201     Обновляет ChangedMask операцией |= с EPointComponentFlags::Position
204 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Velocity))
206   Если (Data.Velocity != NewData.Velocity)
208     Записывает в Data.Velocity значение NewData.Velocity
209     Обновляет ChangedMask операцией |= с EPointComponentFlags::Velocity
212 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Direction))
214   Если (Data.Direction != NewData.Direction)
216     Записывает в Data.Direction значение NewData.Direction
217     Обновляет ChangedMask операцией |= с EPointComponentFlags::Direction
221 Если (!UE_TRACE_CHANNELEXPR_IS_ENABLED(SpatialChannel) || ChangedMask == EPointComponentFlags::None)
223   Завершает вызов без значения
226 Объявляет — uint32 SpecId = InvalidPointSpecId;
227 Объявляет — bool bSpecCreated = false;
228 Записывает в Tie(SpecId, bSpecCreated) значение GetOrCreatePointSpecId(Id, Name.GetView(), ComponentMask)
229 Вызывает TracePointSet(SpecId, ComponentMask, bSpecCreated ? ComponentMask : ChangedMask, GetDataView())
```

<a id="sym-1228567"></a>

## UE::SpatialTrace::Private::TPointSpec::GetDataView

Source/Runtime/Core/Public/ProfilingDebugging/SpatialTrace.h, строка 232 · function

```
FPointDataView UE::SpatialTrace::Private::TPointSpec::GetDataView() const
```

AST · строки 232–248

```
234 Объявляет — FPointDataView DataView;
235 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Position))
237   Записывает в DataView.Position значение &Data.Position
239 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Velocity))
241   Записывает в DataView.Velocity значение &Data.Velocity
243 Если (EnumHasAnyFlags(ComponentMask, EPointComponentFlags::Direction))
245   Записывает в DataView.Direction значение &Data.Direction
247 Возвращает DataView
```

<a id="sym-1228568"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 73 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStall,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1228569"></a>

## UE::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 95 · prototype

```
UE::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnStallDetected,const FStallDetectedParams &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1228570"></a>

## UE::DECLARE_TS_MULTICAST_DELEGATE_OneParam

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 120 · prototype

```
UE::DECLARE_TS_MULTICAST_DELEGATE_OneParam(FOnStallCompleted,const FStallCompletedParams &)
```

[Одноимённые определения макроса](macros.md#macro-377)

<a id="sym-1228571"></a>

## UE::FStallDetectorStats::FStallDetectorStats

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 148 · prototype

```
UE::FStallDetectorStats::FStallDetectorStats(const TCHAR * InName,const double InBudgetSeconds,const EStallDetectorReportingMode InReportingMode)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201726)

Комментарий исходника

```
Construct a stats object for use with a stall detector
```

<a id="sym-1228572"></a>

## UE::FStallDetectorStats::~FStallDetectorStats

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 153 · prototype

```
UE::FStallDetectorStats::~FStallDetectorStats()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201727)

Комментарий исходника

```
Destruct a stats object, just removes it from the instance tracking
```

<a id="sym-1228573"></a>

## UE::FStallDetectorStats::OnStallCompleted

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 158 · prototype

```
void UE::FStallDetectorStats::OnStallCompleted(double InOverageSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201728)

Комментарий исходника

```
Stall detector scope has ended, record the interval
```

<a id="sym-1228574"></a>

## UE::FStallDetectorStats::TabulateStats

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 168 · prototype

```
void UE::FStallDetectorStats::TabulateStats(TArray<TabulatedResult> & TabulatedResults)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201729)

<a id="sym-1228575"></a>

## UE::FStallTimer::FStallTimer

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 211 · prototype

```
UE::FStallTimer::FStallTimer()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201732)

Комментарий исходника

```
Construct the timer, you must call Reset() before the other methods
```

<a id="sym-1228576"></a>

## UE::FStallTimer::Reset

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 216 · prototype

```
void UE::FStallTimer::Reset(const double InSeconds,const double InRemainingSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201733)

Комментарий исходника

```
Initialize the timer with the current timestamp and remaining time to track
```

<a id="sym-1228577"></a>

## UE::FStallTimer::Check

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 221 · prototype

```
void UE::FStallTimer::Check(const double InSeconds,double & OutDeltaSeconds,double & OutOverageSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201734)

Комментарий исходника

```
Perform a check against the specified timestamp and provide some useful details
```

<a id="sym-1228578"></a>

## UE::FStallTimer::Pause

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 226 · prototype

```
void UE::FStallTimer::Pause(const double InSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201735)

Комментарий исходника

```
Pause the timer
```

<a id="sym-1228579"></a>

## UE::FStallTimer::Resume

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 231 · prototype

```
void UE::FStallTimer::Resume(const double InSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201736)

Комментарий исходника

```
Resume the timer
```

<a id="sym-1228580"></a>

## UE::FStallDetector::FStallDetector

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 258 · prototype

```
UE::FStallDetector::FStallDetector(FStallDetectorStats & InStats)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201742)

Комментарий исходника

```
Construct the stall detector linking it to it's stats object and take a timestamp
```

<a id="sym-1228581"></a>

## UE::FStallDetector::~FStallDetector

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 263 · prototype

```
UE::FStallDetector::~FStallDetector()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201743)

Комментарий исходника

```
Destruct the stall detector and perform a check if appropriate (the default behavior)
```

<a id="sym-1228582"></a>

## UE::FStallDetector::CheckAndReset

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 270 · prototype

```
void UE::FStallDetector::CheckAndReset()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201745)

Комментарий исходника

```
Perform a Check and then reset the timer to the current time
This changes the mode of this class to defer the first check, and skip the destruction check
This mode enables this class to used as a global or static, and CheckAndReset() callable periodically
```

<a id="sym-1228583"></a>

## UE::FStallDetector::Pause

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 275 · prototype

```
void UE::FStallDetector::Pause(const double InSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201746)

Комментарий исходника

```
Pause the timer for an expectantly long/slow operation we don't want counted against the stall timer
```

<a id="sym-1228584"></a>

## UE::FStallDetector::Resume

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 280 · prototype

```
void UE::FStallDetector::Resume(const double InSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201747)

Комментарий исходника

```
Resume the timer at the specified timestamp
```

<a id="sym-1228585"></a>

## UE::FStallDetector::GetParent

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 285 · function

```
FStallDetector * UE::FStallDetector::GetParent()
```

AST · строки 285–288

```
287 Возвращает Parent
```

<a id="sym-1228586"></a>

## UE::FStallDetector::Seconds

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 293 · prototype

```
double UE::FStallDetector::Seconds()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201748)

Комментарий исходника

```
Sample the same clock that the stall detector uses internally
```

<a id="sym-1228587"></a>

## UE::FStallDetector::Startup

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 298 · prototype

```
void UE::FStallDetector::Startup()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201749)

Комментарий исходника

```
Initialize Stall Detector API resources
```

<a id="sym-1228588"></a>

## UE::FStallDetector::Shutdown

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 303 · prototype

```
void UE::FStallDetector::Shutdown()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201750)

Комментарий исходника

```
Cleanup Stall Detector API resources
```

<a id="sym-1228589"></a>

## UE::FStallDetector::IsRunning

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 308 · prototype

```
bool UE::FStallDetector::IsRunning()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201751)

Комментарий исходника

```
Stall Detector API is running?
```

<a id="sym-1228590"></a>

## UE::FStallDetector::Check

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 360 · prototype

```
double UE::FStallDetector::Check(bool bFinalCheck,double InCheckSeconds)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201744)

Комментарий исходника

```
Check the detector to see if we are over budget, called from both construction and background thread
@param bFinalCheck			Is this check the one performed at completion of the scope or measurement period?
@param InCheckSeconds		The timestamp at which to compare the start time to
@return The amount the scope's budget has been exceeded by or 0.0
```

<a id="sym-1228591"></a>

## UE::FStallDetectorPause::FStallDetectorPause

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 369 · prototype

```
UE::FStallDetectorPause::FStallDetectorPause()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201752)

<a id="sym-1228592"></a>

## UE::FStallDetectorPause::~FStallDetectorPause

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 370 · prototype

```
UE::FStallDetectorPause::~FStallDetectorPause()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201753)

<a id="sym-1228593"></a>

## UE::FStallDetectorPause::IsPaused

Source/Runtime/Core/Public/ProfilingDebugging/StallDetector.h, строка 371 · prototype

```
bool UE::FStallDetectorPause::IsPaused() const
```

[Разбор связанной реализации](symbols-1202.md#sym-1201754)

<a id="sym-1228594"></a>

## FStringTrace::GetNameRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 53 · prototype

```
UE_API UE::Trace::FEventRef32 FStringTrace::GetNameRef(const FName & Name)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201768)

Комментарий исходника

```
Gets the trace id of a FName.
@param Name Name to trace.
@return Id that can be used to reference the name.
```

<a id="sym-1228595"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 62 · prototype

```
UE_API UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const TCHAR * String)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201769)

Комментарий исходника

```
Gets the trace id of a static string. Will use the address of the string
for deduplication, so it is important to only pass static strings to this
function.
@param String Static string
@return Id that can be used to reference the string.
```

<a id="sym-1228596"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 71 · prototype

```
UE_API UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const ANSICHAR * String)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201770)

Комментарий исходника

```
Gets the trace id of a static string. Will use the address of the string
for deduplication, so it is important to only pass static strings to this
function.
@param String Static string
@return Id that can be used to reference the string.
```

<a id="sym-1228597"></a>

## FStringTrace::OnConnection

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 76 · prototype

```
void FStringTrace::OnConnection()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201771)

Комментарий исходника

```
On a new connection callback.
```

<a id="sym-1228598"></a>

## FStringTrace::GetNameRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 80 · function

```
UE_FORCEINLINE_HINT UE::Trace::FEventRef32 FStringTrace::GetNameRef(const FName & Name)
```

Возвращает результат UE::Trace::FEventRef32 с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 80–80

```
80 Возвращает UE::Trace::FEventRef32(0,0)
```

<a id="sym-1228599"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 81 · function

```
UE_FORCEINLINE_HINT UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const TCHAR * String)
```

Возвращает результат UE::Trace::FEventRef64 с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–81

```
81 Возвращает UE::Trace::FEventRef64(0,0)
```

<a id="sym-1228600"></a>

## FStringTrace::GetStaticStringRef

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 82 · function

```
UE_FORCEINLINE_HINT UE::Trace::FEventRef64 FStringTrace::GetStaticStringRef(const ANSICHAR * String)
```

Возвращает результат UE::Trace::FEventRef64 с аргументами 0,0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 82–82

```
82 Возвращает UE::Trace::FEventRef64(0,0)
```

<a id="sym-1228601"></a>

## FStringTrace::OnConnection

Source/Runtime/Core/Public/ProfilingDebugging/StringsTrace.h, строка 83 · function

```
UE_FORCEINLINE_HINT void FStringTrace::OnConnection()
```

Границы Ctags · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-1228602"></a>

## MemoryTrace_AnnounceCustomTag

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 22 · prototype

```
int32 MemoryTrace_AnnounceCustomTag(int32 Tag,int32 ParentTag,const TCHAR * Display)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201811)

<a id="sym-1228603"></a>

## MemoryTrace_AnnounceFNameTag

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 23 · prototype

```
int32 MemoryTrace_AnnounceFNameTag(const class FName & TagName)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201812)

<a id="sym-1228604"></a>

## MemoryTrace_GetActiveTag

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 24 · prototype

```
int32 MemoryTrace_GetActiveTag()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201813)

<a id="sym-1228605"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 50 · prototype

```
FMemScope::FMemScope()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201774)

<a id="sym-1228606"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 51 · prototype

```
FMemScope::FMemScope(int32 InTag,bool bShouldActivate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201775)

<a id="sym-1228607"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 52 · prototype

```
FMemScope::FMemScope(ELLMTag InTag,bool bShouldActivate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201776)

<a id="sym-1228608"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 53 · prototype

```
FMemScope::FMemScope(const class FName & InName,bool bShouldActivate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201777)

<a id="sym-1228609"></a>

## FMemScope::FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 54 · prototype

```
FMemScope::FMemScope(const UE::LLMPrivate::FTagData * TagData,bool bShouldActivate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201779)

<a id="sym-1228610"></a>

## FMemScope::~FMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 55 · prototype

```
FMemScope::~FMemScope()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201781)

<a id="sym-1228611"></a>

## FMemScope::SetTagAndActivate

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 57 · prototype

```
void FMemScope::SetTagAndActivate(const class FName & InName,bool bShouldActivate=true)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201778)

<a id="sym-1228612"></a>

## FMemScope::ActivateScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 60 · prototype

```
void FMemScope::ActivateScope(int32 InTag)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201780)

<a id="sym-1228613"></a>

## FDefaultMemScope::FDefaultMemScope

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 73 · function

```
FDefaultMemScope::FDefaultMemScope(TagType InTag)
```

AST · строки 73–76

```
74 Инициализирует — : FMemScope(InTag, MemoryTrace_GetActiveTag() == 0)
75 Пустое тело функции.
```

<a id="sym-1228614"></a>

## FMemScopePtr::FMemScopePtr

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 85 · prototype

```
FMemScopePtr::FMemScopePtr(uint64 InPtr,HeapId InRootHeap=EMemoryTraceRootHeap::SystemMemory)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201782)

<a id="sym-1228615"></a>

## FMemScopePtr::~FMemScopePtr

Source/Runtime/Core/Public/ProfilingDebugging/TagTrace.h, строка 86 · prototype

```
FMemScopePtr::~FMemScopePtr()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201783)

<a id="sym-1228616"></a>

## FTraceAuxiliary::FChannelPreset::FChannelPreset

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 49 · function

```
FTraceAuxiliary::FChannelPreset::FChannelPreset(const TCHAR * InName,const TCHAR * InChannels,bool bInIsReadOnly)
```

AST · строки 49–54

```
50 Инициализирует — : Name(InName) , ChannelList(InChannels) , bIsReadOnly(bInIsReadOnly)
53 Пустое тело функции.
```

<a id="sym-1228617"></a>

## FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 107 · prototype

```
FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE(FOnConnection)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Callback type when a new connection is established.
```

<a id="sym-1228618"></a>

## FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 112 · prototype

```
FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE(FOnClosed)
```

[Одноимённые определения макроса](macros.md#macro-374)

Комментарий исходника

```
Callback when a connection is closed.
```

<a id="sym-1228619"></a>

## FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 115 · prototype

```
FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnTraceStarted,FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Callback whenever a trace is started
```

<a id="sym-1228620"></a>

## FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 123 · prototype

```
FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnTraceStopped,FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Callback whenever a trace recording is stopped.
@param TraceType Kind of trace
@param TraceDestination Either filename and path for a file trace or the network connection for a network trace
@note Callback will not trigger if trace is stopped by TraceLog itself, for example network interuptions or disk write errors.
```

<a id="sym-1228621"></a>

## FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 129 · prototype

```
FTraceAuxiliary::DECLARE_TS_MULTICAST_DELEGATE_TwoParams(FOnSnapshotSaved,FTraceAuxiliary::EConnectionType TraceType,const FString & TraceDestination)
```

[Одноимённые определения макроса](macros.md#macro-379)

Комментарий исходника

```
Callback whenever a trace snapshot is saved.
Path is the file system path of the snapshot file.
```

<a id="sym-1228622"></a>

## FTraceAuxiliary::Start

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 152 · prototype

```
bool FTraceAuxiliary::Start(EConnectionType Type,const TCHAR * Target,const TCHAR * Channels=TEXT ("default"),FOptions * Options=nullptr,const FLogCategoryAlias & LogCategory=LogCore)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201946)

Комментарий исходника

```
Start tracing to a target (network connection or file) with an active set of channels. If a connection is
already active this call does nothing.
@param Type Type of connection. Network or File type. If a custom target is desired use \ref FTraceAuxiliary::Relay.
@param Target String to use for connection. See /ref EConnectionType for details.
@param Channels Comma separated list of channels to enable. Default set of channels are enabled if argument is not specified. If the pointer is null no channels are enabled.
@param Options Optional additional tracing options.
@param LogCategory Log channel to output messages to. Default set to 'Core'.
@return True when successfully starting the trace, false if the data connection could not be made.
```

<a id="sym-1228623"></a>

## FTraceAuxiliary::Relay

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 163 · prototype

```
bool FTraceAuxiliary::Relay(UPTRINT Handle,UE::Trace::IoWriteFunc WriteFunc,UE::Trace::IoCloseFunc CloseFunc,const TCHAR * Channels=TEXT ("default"),const FOptions * Options=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201947)

Комментарий исходника

```
Start tracing to a custom target by providing a handle and a write and close function. If a connection is already active this call does nothing.
@param Handle Anonymous handle to trace to. This will be passed to the writer and close functions.
@param WriteFunc A function to handle writing of trace data
@param CloseFunc A function to handle closing of the data stream.
@param Channels Comma separated list of channels to enable. Default set of channels are enabled if argument is not specified. If the pointer is null no channels are enabled.
@param Options Optional additional tracing options.
@return True when successfully starting the trace, false if the data connection could not be made.
```

<a id="sym-1228624"></a>

## FTraceAuxiliary::StartSecure

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 204 · prototype

```
bool FTraceAuxiliary::StartSecure(FSecureOptions & SecureOptions,FOptions * Options=nullptr,const TCHAR * Channels=TEXT ("default"))
```

[Разбор связанной реализации](symbols-1202.md#sym-1201948)

Комментарий исходника

```
Start tracing to network using a secure socket. This method is different from other tracing methods as it requires
the receiving peer to connect to this machine. Note that some options are controlled at the application level.
@param SecureOptions Options for how the secure connection is made
@param Options Optional additional tracing options.
@param Channels Comma separated list of channels to enable. Default set of channels are enabled if argument is not specified. If the pointer is null no channels are enabled.
```

<a id="sym-1228625"></a>

## FTraceAuxiliary::GetSecureCertificate

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 211 · prototype

```
TArrayView<uint8> FTraceAuxiliary::GetSecureCertificate()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201949)

Комментарий исходника

```
Retrieve the certificate if secure tracing was initialized with using self-signed certificates.
@return The certificate in DER format if using self-signed certificates. Otherwise an empty view. The view is valid for the remainder of the
process lifetime.
```

<a id="sym-1228626"></a>

## FTraceAuxiliary::GetSecureHost

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 217 · prototype

```
FString FTraceAuxiliary::GetSecureHost()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201950)

Комментарий исходника

```
Gets the configured hostname connecting peers needs to use.
@return Hostname or IP
```

<a id="sym-1228627"></a>

## FTraceAuxiliary::GetSecurePort

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 223 · prototype

```
uint16 FTraceAuxiliary::GetSecurePort()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201951)

Комментарий исходника

```
Gets the configured port connecting peers should use.
@return Port number secure connection will listen to.
```

<a id="sym-1228628"></a>

## FTraceAuxiliary::Stop

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 230 · prototype

```
bool FTraceAuxiliary::Stop()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201952)

Комментарий исходника

```
Stop tracing.
@return True if the trace was stopped, false if there was no data connection.
```

<a id="sym-1228629"></a>

## FTraceAuxiliary::Pause

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 235 · prototype

```
bool FTraceAuxiliary::Pause()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201953)

Комментарий исходника

```
Pause all tracing by disabling all active channels.
```

<a id="sym-1228630"></a>

## FTraceAuxiliary::IsPaused

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 240 · prototype

```
bool FTraceAuxiliary::IsPaused()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201954)

Комментарий исходника

```
@return True if trace was paused and the list of channels to resume exists.
```

<a id="sym-1228631"></a>

## FTraceAuxiliary::Resume

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 245 · prototype

```
bool FTraceAuxiliary::Resume()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201955)

Комментарий исходника

```
Resume tracing by enabling all previously active channels.
```

<a id="sym-1228632"></a>

## FTraceAuxiliary::WriteSnapshot

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 253 · prototype

```
bool FTraceAuxiliary::WriteSnapshot(const TCHAR * FilePath,uint32 MaxTailSize=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201956)

Комментарий исходника

```
Write tailing memory state to a utrace file.
@param FilePath Path to the file to write the snapshot to. If it is null or empty a file path will be generated.
@param MaxTailSize Maximum size of tail buffer to write. Zero means no limit. Total file size may be larger due to important events and
overhead.
```

<a id="sym-1228633"></a>

## FTraceAuxiliary::SendSnapshot

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 262 · prototype

```
bool FTraceAuxiliary::SendSnapshot(const TCHAR * Host=nullptr,uint32 Port=0,uint32 MaxTailSize=0)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201957)

Комментарий исходника

```
Write tailing memory state to a trace server.
@param Host Host to send snapshot to
@param Port Port to connect to host on. Zero means default port is used 
@param MaxTailSize Maximum size of tail buffer to write. Zero means no limit. Total stream size may be larger due to important events and
overhead.
```

<a id="sym-1228634"></a>

## FTraceAuxiliary::Initialize

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 268 · prototype

```
void FTraceAuxiliary::Initialize(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201961)

Комментарий исходника

```
Initialize Trace systems.
@param CommandLine to use for initializing
```

<a id="sym-1228635"></a>

## FTraceAuxiliary::InitializePresets

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 274 · prototype

```
void FTraceAuxiliary::InitializePresets(const TCHAR * CommandLine)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201963)

Комментарий исходника

```
Initialize channels that use the config driven presets.
@param CommandLine to use for initializing
```

<a id="sym-1228636"></a>

## FTraceAuxiliary::Shutdown

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 279 · prototype

```
void FTraceAuxiliary::Shutdown()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201964)

Комментарий исходника

```
Shut down Trace systems.
```

<a id="sym-1228637"></a>

## FTraceAuxiliary::TryAutoConnect

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 285 · prototype

```
void FTraceAuxiliary::TryAutoConnect()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201980)

Комментарий исходника

```
Attempts to auto connect to an active trace server if an active session
of Unreal Insights Session Browser is running.
```

<a id="sym-1228638"></a>

## FTraceAuxiliary::EnableCommandlineChannels

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 291 · prototype

```
void FTraceAuxiliary::EnableCommandlineChannels()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201965)

Комментарий исходника

```
Enable previously selected channels. This method can be called multiple times
 as channels can be announced on module loading.
```

<a id="sym-1228639"></a>

## FTraceAuxiliary::EnableChannels

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 299 · prototype

```
void FTraceAuxiliary::EnableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201966)

Комментарий исходника

```
Enable channels to emit events belonging to this category.
@note Note that presets cannot be used when specifying channel ids.
@param ChannelIds List of channels to enable.
@param OutErrors Contains deny reasons for channels that could not be enabled.
```

<a id="sym-1228640"></a>

## FTraceAuxiliary::DisableChannels

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 307 · prototype

```
void FTraceAuxiliary::DisableChannels(TConstArrayView<uint32> ChannelIds,TMap<uint32,FString> * OutErrors=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201967)

Комментарий исходника

```
Disable channels to mute events belonging to this category.
@note Note that presets cannot be used when specifying channel ids.
@param ChannelIds List of channels to disable.
@param OutErrors Contains deny reasons for channels that could not be disabled.
```

<a id="sym-1228641"></a>

## FTraceAuxiliary::EnableChannels

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 313 · prototype

```
void FTraceAuxiliary::EnableChannels(const TCHAR * Channels)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201968)

Комментарий исходника

```
Enable channels to emit events from this category.
@param Channels Comma separated list of channels and presets to enable.
```

<a id="sym-1228642"></a>

## FTraceAuxiliary::DisableChannels

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 319 · prototype

```
void FTraceAuxiliary::DisableChannels(const TCHAR * Channels=nullptr)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201969)

Комментарий исходника

```
Disable channels to stop recording traces with them.
@param Channels Comma separated list of channels and presets to disable. If null it will disable all active channels.
```

<a id="sym-1228643"></a>

## FTraceAuxiliary::GetTraceDestinationString

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 325 · prototype

```
FString FTraceAuxiliary::GetTraceDestinationString()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201970)

Комментарий исходника

```
Returns the destination string that is currently being traced to.
 Contains either a file path or network address. Empty if tracing is disabled.
```

<a id="sym-1228644"></a>

## FTraceAuxiliary::IsConnected

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 330 · prototype

```
bool FTraceAuxiliary::IsConnected()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201971)

Комментарий исходника

```
Returns whether the trace system is currently connected to a trace sink (network, file or custom relay).
```

<a id="sym-1228645"></a>

## FTraceAuxiliary::IsConnected

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 338 · prototype

```
bool FTraceAuxiliary::IsConnected(FGuid & OutSessionGuid,FGuid & OutTraceGuid)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201972)

Комментарий исходника

```
Returns whether the trace system is currently connected. If connected, it writes the session/trace identifiers.
@param OutSessionGuid If connected, the session guid
@param OutTraceGuid If connected, the trace guid
@return True if connected
```

<a id="sym-1228646"></a>

## FTraceAuxiliary::GetConnectionType

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 343 · prototype

```
EConnectionType FTraceAuxiliary::GetConnectionType()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201973)

Комментарий исходника

```
Returns the current connection type.
```

<a id="sym-1228647"></a>

## FTraceAuxiliary::GetActiveChannelsString

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 348 · prototype

```
void FTraceAuxiliary::GetActiveChannelsString(FStringBuilderBase & String)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201974)

Комментарий исходника

```
Adds a comma separated list of currently active channels to the passed in StringBuilder
```

<a id="sym-1228648"></a>

## FTraceAuxiliary::Panic

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 354 · prototype

```
void FTraceAuxiliary::Panic()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201975)

Комментарий исходника

```
Used when process is panicking. Stops all tracing immediately to avoid further allocations. Process is not
expected to continue after this call.
```

<a id="sym-1228649"></a>

## FTraceAuxiliary::GetInitializeDesc

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 359 · prototype

```
struct:UE::Trace::FInitializeDesc const * FTraceAuxiliary::GetInitializeDesc()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201976)

Комментарий исходника

```
Get the settings used to initialize TraceLog
```

<a id="sym-1228650"></a>

## FTraceAuxiliary::EnumerateFixedChannelPresets

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 364 · prototype

```
void FTraceAuxiliary::EnumerateFixedChannelPresets(PresetCallback Callback)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201977)

Комментарий исходника

```
Enumerate the channel presets that are defined in code.
```

<a id="sym-1228651"></a>

## FTraceAuxiliary::EnumerateChannelPresetsFromSettings

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 369 · prototype

```
void FTraceAuxiliary::EnumerateChannelPresetsFromSettings(PresetCallback Callback)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201978)

Комментарий исходника

```
Enumerate the channel presets that are defined in BaseEngine.ini, under the [Trace.ChannelPresets] section.
```

<a id="sym-1228652"></a>

## FTraceAuxiliary::GetTraceSystemStatus

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 410 · prototype

```
ETraceSystemStatus FTraceAuxiliary::GetTraceSystemStatus()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201979)

Комментарий исходника

```
Returns the current status of the trace system.
```

<a id="sym-1228653"></a>

## FTraceServerControls::Start

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 425 · prototype

```
bool FTraceServerControls::Start()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201983)

Комментарий исходника

```
Launch the server using the "fork" command. This spins off a separate running process.
@return True if the server was successfully started or already running.
```

<a id="sym-1228654"></a>

## FTraceServerControls::Stop

Source/Runtime/Core/Public/ProfilingDebugging/TraceAuxiliary.h, строка 431 · prototype

```
bool FTraceServerControls::Stop()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201984)

Комментарий исходника

```
Stop any running instance of the server.
@return True if the stop command was successful. False otherwise.
```

<a id="sym-1228655"></a>

## FTraceMalloc::FTraceMalloc

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 11 · prototype

```
FTraceMalloc::FTraceMalloc(FMalloc * InMalloc)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201498)

<a id="sym-1228656"></a>

## FTraceMalloc::~FTraceMalloc

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 12 · prototype

```
FTraceMalloc::~FTraceMalloc()
```

[Разбор связанной реализации](symbols-1202.md#sym-1201499)

<a id="sym-1228657"></a>

## FTraceMalloc::Malloc

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 14 · prototype

```
void * FTraceMalloc::Malloc(SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201500)

<a id="sym-1228658"></a>

## FTraceMalloc::Realloc

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 15 · prototype

```
void * FTraceMalloc::Realloc(void * Original,SIZE_T Count,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201501)

<a id="sym-1228659"></a>

## FTraceMalloc::Free

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 16 · prototype

```
void FTraceMalloc::Free(void * Original)
```

[Разбор связанной реализации](symbols-1202.md#sym-1201502)

<a id="sym-1228660"></a>

## FTraceMalloc::OnMallocInitialized

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 18 · function

```
void FTraceMalloc::OnMallocInitialized()
```

Передаёт управление WrappedMalloc->OnMallocInitialized без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает WrappedMalloc->OnMallocInitialized()
```

<a id="sym-1228661"></a>

## FTraceMalloc::OnPreFork

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 23 · function

```
void FTraceMalloc::OnPreFork()
```

Передаёт управление WrappedMalloc->OnPreFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает WrappedMalloc->OnPreFork()
```

<a id="sym-1228662"></a>

## FTraceMalloc::OnPostFork

Source/Runtime/Core/Public/ProfilingDebugging/TraceMalloc.h, строка 28 · function

```
void FTraceMalloc::OnPostFork()
```

Передаёт управление WrappedMalloc->OnPostFork без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает WrappedMalloc->OnPostFork()
```

<a id="sym-1228663"></a>

## UE::Sanitizer::RaceDetector::Initialize

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 16 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Initialize()
```

Комментарий исходника

```
Setup everything that is required for the race detector.
```

<a id="sym-1228664"></a>

## UE::Sanitizer::RaceDetector::Shutdown

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 18 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES bool UE::Sanitizer::RaceDetector::Shutdown()
```

Комментарий исходника

```
Cleanup everything about the race detector that was setup in Initialize.
```

<a id="sym-1228665"></a>

## UE::Sanitizer::RaceDetector::SetRaceCallbackFn

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 24 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::SetRaceCallbackFn(TRaceCallbackFn CallbackFn)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202108)

Комментарий исходника

```
Set a callback that will be called whenever a race is detected (filters will not apply).
NOTE: It is not safe to perform any allocation within the callback since it will be
called from instrumentation code.
```

<a id="sym-1228666"></a>

## UE::Sanitizer::RaceDetector::ResetRaceCallbackFn

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 26 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ResetRaceCallbackFn()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202109)

Комментарий исходника

```
Remove any callback that was previously set.
```

<a id="sym-1228667"></a>

## UE::Sanitizer::RaceDetector::DumpContext

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 29 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::DumpContext()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202115)

Комментарий исходника

```
Dump the current thread context to help with debugging.
```

<a id="sym-1228668"></a>

## UE::Sanitizer::RaceDetector::DumpContextDetailed

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 31 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::DumpContextDetailed()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202116)

Комментарий исходника

```
Dump the current thread context but with additional info.
```

<a id="sym-1228669"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 34 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterOtherThreads(bool bEnable)
```

Комментарий исходника

```
Means that races that doesn't involve the current thread will be filtered.
```

<a id="sym-1228670"></a>

## UE::Sanitizer::RaceDetector::ToggleRaceDetection

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 39 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleRaceDetection(bool bEnable,float GracePeriodSeconds=0.0f)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202165)

Комментарий исходника

```
Toggle race detection until a call to the same function that toggles it back off.
If multiple threads activate race detection at the same time, it will be turned off when all thread toggle it back to off.
The grace period is how much time to wait until race detection is really turned off. Can be used when toggling is expected to happen too often or too fast.
```

<a id="sym-1228671"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterDuplicateRaces

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 41 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterDuplicateRaces(bool bEnable)
```

Комментарий исходника

```
Toggle filter on duplicate races. Does not apply when a callback is set.
```

<a id="sym-1228672"></a>

## UE::Sanitizer::RaceDetector::ToggleRaceDetectionUntil

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 43 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleRaceDetectionUntil(UE::FTimeout Timeout)
```

Комментарий исходника

```
Activate race detection for certain time after which it will be automatically turned off.
```

<a id="sym-1228673"></a>

## UE::Sanitizer::RaceDetector::ToggleGlobalDetailedLog

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 46 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleGlobalDetailedLog(bool bEnable)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202167)

Комментарий исходника

```
Toggle detailed logging globally for all threads. Very slow!
```

<a id="sym-1228674"></a>

## UE::Sanitizer::RaceDetector::ToggleThreadDetailedLog

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 48 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleThreadDetailedLog(bool bEnable)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202166)

Комментарий исходника

```
Toggle detailed logging for the current thread.
```

<a id="sym-1228675"></a>

## UE::Sanitizer::RaceDetector::ToggleFilterDetailedLogOnAddress

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 51 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES void UE::Sanitizer::RaceDetector::ToggleFilterDetailedLogOnAddress(void * Ptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202168)

Комментарий исходника

```
Toggle detailed logging filter to only log activity for a specific address.
NOTE: Set to nullptr to remove filtering.
```

<a id="sym-1228676"></a>

## UE::Sanitizer::RaceDetector::IsActive

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 53 · prototype

```
INSTRUMENTATION_ENTRYPOINT_ATTRIBUTES bool UE::Sanitizer::RaceDetector::IsActive()
```

Комментарий исходника

```
Returns whether the race detector is currently active or not.
```

<a id="sym-1228677"></a>

## UE::Sanitizer::RaceDetector::FRaceDetectorScope::FRaceDetectorScope

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 60 · function

```
UE::Sanitizer::RaceDetector::FRaceDetectorScope::FRaceDetectorScope(bool bInConditionalActivation=true,float InGracePeriodSeconds=0.0f)
```

AST · строки 60–68

```
61 Инициализирует — : bConditionalActivation(bInConditionalActivation) , GracePeriodSeconds(InGracePeriodSeconds)
64 Если (bConditionalActivation)
66   Вызывает ToggleRaceDetection(true)
```

<a id="sym-1228678"></a>

## UE::Sanitizer::RaceDetector::FRaceDetectorScope::~FRaceDetectorScope

Source/Runtime/Core/Public/Sanitizer/RaceDetector.h, строка 70 · function

```
UE::Sanitizer::RaceDetector::FRaceDetectorScope::~FRaceDetectorScope()
```

AST · строки 70–76

```
72 Если (bConditionalActivation)
74   Вызывает ToggleRaceDetection(false, GracePeriodSeconds)
```

<a id="sym-1228679"></a>

## FArchiveBounds::operator ==

Source/Runtime/Core/Public/Serialization/Archive.h, строка 74 · prototype

```
bool FArchiveBounds::operator ==(const FArchiveBounds & Other) const
```

Явное объявление · строки 74–74

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1228680"></a>

## FArchiveBoundsScope::~FArchiveBoundsScope

Source/Runtime/Core/Public/Serialization/Archive.h, строка 83 · prototype

```
FArchiveBoundsScope::~FArchiveBoundsScope()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202325)

<a id="sym-1228681"></a>

## FArchiveBoundsScope::FArchiveBoundsScope

Source/Runtime/Core/Public/Serialization/Archive.h, строка 87 · prototype

```
FArchiveBoundsScope::FArchiveBoundsScope(FArchive * InOwner,FArchiveBounds Bounds)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202324)

<a id="sym-1228682"></a>

## FArchiveBoundsScope::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 91 · prototype

```
FArchiveBoundsScope & FArchiveBoundsScope::operator =(const FArchiveBoundsScope &)
```

Явное объявление · строки 91–91

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1228683"></a>

## FArchiveBoundsScope::FArchiveBoundsScope

Source/Runtime/Core/Public/Serialization/Archive.h, строка 92 · prototype

```
FArchiveBoundsScope::FArchiveBoundsScope(const FArchiveBoundsScope &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228684"></a>

## FArchiveBoundsScope::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 93 · prototype

```
FArchiveBoundsScope & FArchiveBoundsScope::operator =(FArchiveBoundsScope &&)
```

Явное объявление · строки 93–93

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1228685"></a>

## FArchiveBoundsScope::FArchiveBoundsScope

Source/Runtime/Core/Public/Serialization/Archive.h, строка 94 · prototype

```
FArchiveBoundsScope::FArchiveBoundsScope(FArchiveBoundsScope &&)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228686"></a>

## FArchiveState::FArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 104 · prototype

```
FArchiveState::FArchiveState()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202329)

<a id="sym-1228687"></a>

## FArchiveState::FArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 107 · prototype

```
FArchiveState::FArchiveState(const FArchiveState &)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202330)

Комментарий исходника

```
Copy constructor.
```

<a id="sym-1228688"></a>

## FArchiveState::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 114 · prototype

```
FArchiveState & FArchiveState::operator =(const FArchiveState & ArchiveToCopy)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202331)

Комментарий исходника

```
Copy assignment operator.

@param ArchiveToCopy The archive to copy from.
```

<a id="sym-1228689"></a>

## FArchiveState::~FArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 116 · prototype

```
FArchiveState::~FArchiveState()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202332)

<a id="sym-1228690"></a>

## FArchiveState::LinkProxy

Source/Runtime/Core/Public/Serialization/Archive.h, строка 119 · prototype

```
void FArchiveState::LinkProxy(FArchiveState & Inner,FArchiveState & Proxy)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202335)

<a id="sym-1228691"></a>

## FArchiveState::UnlinkProxy

Source/Runtime/Core/Public/Serialization/Archive.h, строка 120 · prototype

```
void FArchiveState::UnlinkProxy(FArchiveState & Inner,FArchiveState & Proxy)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202336)

<a id="sym-1228692"></a>

## FArchiveState::GetInnermostState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 126 · function

```
FArchiveState & FArchiveState::GetInnermostState()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 126–129

```
128 Возвращает *this
```

<a id="sym-1228693"></a>

## FArchiveState::SetArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 134 · prototype

```
void FArchiveState::SetArchiveState(const FArchiveState & InState)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202338)

Комментарий исходника

```
Modifies current archive state, can be used to override flags.
```

<a id="sym-1228694"></a>

## FArchiveState::SetError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 139 · prototype

```
void FArchiveState::SetError()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202340)

Комментарий исходника

```
Sets ArIsError to true. Also sets error in the proxy archiver if one is wrapping this.
```

<a id="sym-1228695"></a>

## FArchiveState::ClearError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 144 · prototype

```
void FArchiveState::ClearError()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202346)

Комментарий исходника

```
Sets ArIsError to false, this does not clear any CriticalErrors
```

<a id="sym-1228696"></a>

## FArchiveState::SetCriticalError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 149 · prototype

```
void FArchiveState::SetCriticalError()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202342)

Комментарий исходника

```
Sets the archiver IsCriticalError and IsError to true. Also sets CriticalError in the proxy archiver if one is wrapping this.
```

<a id="sym-1228697"></a>

## FArchiveState::ClearCriticalError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 155 · prototype

```
void FArchiveState::ClearCriticalError()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202344)

Комментарий исходника

```
Sets ArIsError and ArIsCriticalError to false, useful only if recoverable bounds are available
```

<a id="sym-1228698"></a>

## FArchiveState::CountBytes

Source/Runtime/Core/Public/Serialization/Archive.h, строка 161 · function

```
void FArchiveState::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

AST · строки 161–161

```
161 Пустое тело функции.
```

<a id="sym-1228699"></a>

## FArchiveState::GetArchiveName

Source/Runtime/Core/Public/Serialization/Archive.h, строка 169 · prototype

```
FString FArchiveState::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202348)

Комментарий исходника

```
Returns the name of the Archive.  Useful for getting the name of the package a struct or object
is in when a loading error occurs.

This is overridden for the specific Archive Types
```

<a id="sym-1228700"></a>

## FArchiveState::GetLinker

Source/Runtime/Core/Public/Serialization/Archive.h, строка 176 · function

```
FLinker * FArchiveState::GetLinker()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 176–179

```
178 Возвращает nullptr
```

<a id="sym-1228701"></a>

## FArchiveState::Tell

Source/Runtime/Core/Public/Serialization/Archive.h, строка 185 · function

```
int64 FArchiveState::Tell()
```

AST · строки 185–188

```
187 Возвращает INDEX_NONE
```

<a id="sym-1228702"></a>

## FArchiveState::TotalSize

Source/Runtime/Core/Public/Serialization/Archive.h, строка 191 · function

```
int64 FArchiveState::TotalSize()
```

AST · строки 191–194

```
193 Возвращает INDEX_NONE
```

<a id="sym-1228703"></a>

## FArchiveState::AtEnd

Source/Runtime/Core/Public/Serialization/Archive.h, строка 197 · function

```
bool FArchiveState::AtEnd()
```

AST · строки 197–202

```
199 Объявляет — int64 Pos = Tell();
201 Возвращает ((Pos != INDEX_NONE) && (Pos >= TotalSize()))
```

<a id="sym-1228704"></a>

## FArchiveState::IsByteSwapping

Source/Runtime/Core/Public/Serialization/Archive.h, строка 205 · function

```
bool FArchiveState::IsByteSwapping()
```

AST · строки 205–213

```
207 Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
208   Объявляет — bool SwapBytes = ArForceByteSwapping;
209   Ветка препроцессора — #else
210     Объявляет — bool SwapBytes = this->IsPersistent();
212 Возвращает SwapBytes
```

<a id="sym-1228705"></a>

## FArchiveState::ThisContainsCode

Source/Runtime/Core/Public/Serialization/Archive.h, строка 216 · function

```
void FArchiveState::ThisContainsCode()
```

Выполняет присваивание ArContainsCode из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в ArContainsCode значение true
```

<a id="sym-1228706"></a>

## FArchiveState::ThisContainsMap

Source/Runtime/Core/Public/Serialization/Archive.h, строка 222 · function

```
void FArchiveState::ThisContainsMap()
```

Выполняет присваивание ArContainsMap из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в ArContainsMap значение true
```

<a id="sym-1228707"></a>

## FArchiveState::ThisRequiresLocalizationGather

Source/Runtime/Core/Public/Serialization/Archive.h, строка 228 · prototype

```
void FArchiveState::ThisRequiresLocalizationGather()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202397)

Комментарий исходника

```
Sets a flag indicating that this archive contains data required to be gathered for localization.
```

<a id="sym-1228708"></a>

## FArchiveState::GetArchetypeFromLoader

Source/Runtime/Core/Public/Serialization/Archive.h, строка 234 · function

```
UObject * FArchiveState::GetArchetypeFromLoader(const UObject * Obj)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 234–237

```
236 Возвращает nullptr
```

<a id="sym-1228709"></a>

## FArchiveState::UEVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 240 · function

```
UE_FORCEINLINE_HINT FPackageFileVersion FArchiveState::UEVer() const
```

AST · строки 240–243

```
242 Возвращает ArUEVer
```

<a id="sym-1228710"></a>

## FArchiveState::LicenseeUEVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 246 · function

```
UE_FORCEINLINE_HINT int32 FArchiveState::LicenseeUEVer() const
```

AST · строки 246–249

```
248 Возвращает ArLicenseeUEVer
```

<a id="sym-1228711"></a>

## FArchiveState::EngineVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 252 · function

```
UE_FORCEINLINE_HINT FEngineVersionBase FArchiveState::EngineVer() const
```

AST · строки 252–255

```
254 Возвращает ArEngineVer
```

<a id="sym-1228712"></a>

## FArchiveState::EngineNetVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 258 · prototype

```
uint32 FArchiveState::EngineNetVer() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202403)

Комментарий исходника

```
Returns the engine-global network protocol version for this archive.
```

<a id="sym-1228713"></a>

## FArchiveState::GameNetVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 261 · prototype

```
uint32 FArchiveState::GameNetVer() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202405)

Комментарий исходника

```
Returns the game-specific network protocol version for this archive.
```

<a id="sym-1228714"></a>

## FArchiveState::CustomVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 269 · prototype

```
int32 FArchiveState::CustomVer(const struct FGuid & Key) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202371)

Комментарий исходника

```
Queries a custom version from the archive.  If the archive is being used to write, the custom version must have already been registered.

@param Key The guid of the custom version to query.
@return The version number, or -1 if the custom tag isn't stored in the archive.
```

<a id="sym-1228715"></a>

## FArchiveState::IsLoading

Source/Runtime/Core/Public/Serialization/Archive.h, строка 272 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsLoading() const
```

AST · строки 272–275

```
274 Возвращает ArIsLoading
```

<a id="sym-1228716"></a>

## FArchiveState::IsLoadingFromCookedPackage

Source/Runtime/Core/Public/Serialization/Archive.h, строка 278 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsLoadingFromCookedPackage() const
```

AST · строки 278–281

```
280 Возвращает ArIsLoadingFromCookedPackage
```

<a id="sym-1228717"></a>

## FArchiveState::IsSaving

Source/Runtime/Core/Public/Serialization/Archive.h, строка 284 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsSaving() const
```

AST · строки 284–287

```
286 Возвращает ArIsSaving
```

<a id="sym-1228718"></a>

## FArchiveState::IsTransacting

Source/Runtime/Core/Public/Serialization/Archive.h, строка 290 · function

```
bool FArchiveState::IsTransacting() const
```

AST · строки 290–300

```
292 Если (FPlatformProperties::HasEditorOnlyData())
294   Возвращает ArIsTransacting
296 Иначе
298   Возвращает false
```

<a id="sym-1228719"></a>

## FArchiveState::IsTextFormat

Source/Runtime/Core/Public/Serialization/Archive.h, строка 306 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsTextFormat() const
```

AST · строки 306–309

```
308 Возвращает (ArIsTextFormat && WITH_TEXT_ARCHIVE_SUPPORT)
```

<a id="sym-1228720"></a>

## FArchiveState::WantBinaryPropertySerialization

Source/Runtime/Core/Public/Serialization/Archive.h, строка 312 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::WantBinaryPropertySerialization() const
```

AST · строки 312–315

```
314 Возвращает ArWantBinaryPropertySerialization
```

<a id="sym-1228721"></a>

## FArchiveState::UseUnversionedPropertySerialization

Source/Runtime/Core/Public/Serialization/Archive.h, строка 321 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::UseUnversionedPropertySerialization() const
```

AST · строки 321–324

```
323 Возвращает ArUseUnversionedPropertySerialization
```

<a id="sym-1228722"></a>

## FArchiveState::IsForcingUnicode

Source/Runtime/Core/Public/Serialization/Archive.h, строка 327 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsForcingUnicode() const
```

AST · строки 327–330

```
329 Возвращает ArForceUnicode
```

<a id="sym-1228723"></a>

## FArchiveState::IsPersistent

Source/Runtime/Core/Public/Serialization/Archive.h, строка 336 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsPersistent() const
```

AST · строки 336–339

```
338 Возвращает ArIsPersistent
```

<a id="sym-1228724"></a>

## FArchiveState::SetShouldSkipCompilingAssets

Source/Runtime/Core/Public/Serialization/Archive.h, строка 346 · function

```
void FArchiveState::SetShouldSkipCompilingAssets(bool Enabled)
```

Выполняет присваивание ArShouldSkipCompilingAssets из Enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в ArShouldSkipCompilingAssets значение Enabled
```

<a id="sym-1228725"></a>

## FArchiveState::ShouldSkipCompilingAssets

Source/Runtime/Core/Public/Serialization/Archive.h, строка 354 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ShouldSkipCompilingAssets() const
```

AST · строки 354–357

```
356 Возвращает ArShouldSkipCompilingAssets
```

<a id="sym-1228726"></a>

## FArchiveState::SetShouldSkipUpdateCustomVersion

Source/Runtime/Core/Public/Serialization/Archive.h, строка 364 · prototype

```
void FArchiveState::SetShouldSkipUpdateCustomVersion(bool bShouldSkip)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202372)

Комментарий исходника

```
If set true, UsingCurrentVersion will not query the version registry to get the latest version data for the key if the version key is already set in the local container.
Querying the version registry is not cheap, and the look up time increases as more custom versions are registered, therefore if you don't change the registered custom version data once is set in the archive
Setting this to true should improve serialization performance by skipping the step entirely.
@param bShouldSkip Whether we should skip the checking the version registry for new version data if the version key is already set
```

<a id="sym-1228727"></a>

## FArchiveState::ShouldSkipUpdateCustomVersion

Source/Runtime/Core/Public/Serialization/Archive.h, строка 367 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ShouldSkipUpdateCustomVersion() const
```

AST · строки 367–370

```
369 Возвращает ArShouldSkipUpdateCustomVersion
```

<a id="sym-1228728"></a>

## FArchiveState::SetMigratingRemoteObjects

Source/Runtime/Core/Public/Serialization/Archive.h, строка 376 · prototype

```
void FArchiveState::SetMigratingRemoteObjects(bool bMigrating)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202374)

Комментарий исходника

```
If set true, this archive is migrating remote objects
@param bMigrating Whether this archive is migrating remote objects
```

<a id="sym-1228729"></a>

## FArchiveState::GetMigrationContext

Source/Runtime/Core/Public/Serialization/Archive.h, строка 379 · function

```
const FUObjectMigrationContext * FArchiveState::GetMigrationContext() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 379–382

```
381 Возвращает nullptr
```

<a id="sym-1228730"></a>

## FArchiveState::IsMigratingRemoteObjects

Source/Runtime/Core/Public/Serialization/Archive.h, строка 386 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsMigratingRemoteObjects() const
```

AST · строки 386–389

```
388 Возвращает ArIsMigratingRemoteObjects
```

<a id="sym-1228731"></a>

## FArchiveState::IsMigratingRemoteObjects

Source/Runtime/Core/Public/Serialization/Archive.h, строка 391 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsMigratingRemoteObjects() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 391–394

```
393 Возвращает false
```

<a id="sym-1228732"></a>

## FArchiveState::IsError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 398 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsError() const
```

AST · строки 398–401

```
400 Возвращает ArIsError
```

<a id="sym-1228733"></a>

## FArchiveState::GetError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 403 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::GetError() const
```

AST · строки 403–406

```
405 Возвращает ArIsError
```

<a id="sym-1228734"></a>

## FArchiveState::IsCriticalError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 409 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsCriticalError() const
```

AST · строки 409–412

```
411 Возвращает ArIsCriticalError
```

<a id="sym-1228735"></a>

## FArchiveState::ContainsCode

Source/Runtime/Core/Public/Serialization/Archive.h, строка 415 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ContainsCode() const
```

AST · строки 415–418

```
417 Возвращает ArContainsCode
```

<a id="sym-1228736"></a>

## FArchiveState::ContainsMap

Source/Runtime/Core/Public/Serialization/Archive.h, строка 421 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ContainsMap() const
```

AST · строки 421–424

```
423 Возвращает ArContainsMap
```

<a id="sym-1228737"></a>

## FArchiveState::RequiresLocalizationGather

Source/Runtime/Core/Public/Serialization/Archive.h, строка 427 · function

```
bool FArchiveState::RequiresLocalizationGather() const
```

AST с фрагментами · строки 427–432

```
429 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return ArRequiresLocalizationGather;
431 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1228738"></a>

## FArchiveState::ForceByteSwapping

Source/Runtime/Core/Public/Serialization/Archive.h, строка 435 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ForceByteSwapping() const
```

AST · строки 435–438

```
437 Возвращает ArForceByteSwapping
```

<a id="sym-1228739"></a>

## FArchiveState::IsSerializingDefaults

Source/Runtime/Core/Public/Serialization/Archive.h, строка 441 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsSerializingDefaults() const
```

AST · строки 441–444

```
443 Возвращает (ArSerializingDefaults > 0) ? true : false
```

<a id="sym-1228740"></a>

## FArchiveState::IsIgnoringArchetypeRef

Source/Runtime/Core/Public/Serialization/Archive.h, строка 447 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsIgnoringArchetypeRef() const
```

AST · строки 447–450

```
449 Возвращает ArIgnoreArchetypeRef
```

<a id="sym-1228741"></a>

## FArchiveState::DoDelta

Source/Runtime/Core/Public/Serialization/Archive.h, строка 453 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::DoDelta() const
```

Возвращает результат применения оператора ! к ArNoDelta.

AST · строки 453–456

```
455 Возвращает !ArNoDelta
```

<a id="sym-1228742"></a>

## FArchiveState::DoIntraPropertyDelta

Source/Runtime/Core/Public/Serialization/Archive.h, строка 459 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::DoIntraPropertyDelta() const
```

Возвращает результат применения оператора ! к ArNoIntraPropertyDelta.

AST · строки 459–462

```
461 Возвращает !ArNoIntraPropertyDelta
```

<a id="sym-1228743"></a>

## FArchiveState::IsIgnoringOuterRef

Source/Runtime/Core/Public/Serialization/Archive.h, строка 465 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsIgnoringOuterRef() const
```

AST · строки 465–468

```
467 Возвращает ArIgnoreOuterRef
```

<a id="sym-1228744"></a>

## FArchiveState::IsIgnoringClassGeneratedByRef

Source/Runtime/Core/Public/Serialization/Archive.h, строка 471 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsIgnoringClassGeneratedByRef() const
```

AST · строки 471–474

```
473 Возвращает ArIgnoreClassGeneratedByRef
```

<a id="sym-1228745"></a>

## FArchiveState::IsIgnoringClassRef

Source/Runtime/Core/Public/Serialization/Archive.h, строка 477 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsIgnoringClassRef() const
```

AST · строки 477–480

```
479 Возвращает ArIgnoreClassRef
```

<a id="sym-1228746"></a>

## FArchiveState::IsAllowingLazyLoading

Source/Runtime/Core/Public/Serialization/Archive.h, строка 483 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsAllowingLazyLoading() const
```

AST · строки 483–486

```
485 Возвращает ArAllowLazyLoading
```

<a id="sym-1228747"></a>

## FArchiveState::IsObjectReferenceCollector

Source/Runtime/Core/Public/Serialization/Archive.h, строка 492 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsObjectReferenceCollector() const
```

AST · строки 492–495

```
494 Возвращает ArIsObjectReferenceCollector
```

<a id="sym-1228748"></a>

## FArchiveState::IsModifyingWeakAndStrongReferences

Source/Runtime/Core/Public/Serialization/Archive.h, строка 498 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsModifyingWeakAndStrongReferences() const
```

AST · строки 498–501

```
500 Возвращает ArIsModifyingWeakAndStrongReferences
```

<a id="sym-1228749"></a>

## FArchiveState::IsCountingMemory

Source/Runtime/Core/Public/Serialization/Archive.h, строка 504 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsCountingMemory() const
```

AST · строки 504–507

```
506 Возвращает ArIsCountingMemory
```

<a id="sym-1228750"></a>

## FArchiveState::GetPortFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 510 · function

```
UE_FORCEINLINE_HINT uint32 FArchiveState::GetPortFlags() const
```

AST · строки 510–513

```
512 Возвращает ArPortFlags
```

<a id="sym-1228751"></a>

## FArchiveState::HasAnyPortFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 516 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::HasAnyPortFlags(uint32 Flags) const
```

AST · строки 516–519

```
518 Возвращает ((ArPortFlags & Flags) != 0)
```

<a id="sym-1228752"></a>

## FArchiveState::HasAllPortFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 522 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::HasAllPortFlags(uint32 Flags) const
```

AST · строки 522–525

```
524 Возвращает ((ArPortFlags & Flags) == Flags)
```

<a id="sym-1228753"></a>

## FArchiveState::GetDebugSerializationFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 528 · function

```
uint32 FArchiveState::GetDebugSerializationFlags() const
```

AST · строки 528–535

```
530 Ветка препроцессора — #if WITH_EDITOR
531   Возвращает ArDebugSerializationFlags
532   Ветка препроцессора — #else
533     Возвращает 0
```

<a id="sym-1228754"></a>

## FArchiveState::ShouldSkipBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 538 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::ShouldSkipBulkData() const
```

AST · строки 538–541

```
540 Возвращает ArShouldSkipBulkData
```

<a id="sym-1228755"></a>

## FArchiveState::GetMaxSerializeSize

Source/Runtime/Core/Public/Serialization/Archive.h, строка 544 · function

```
UE_FORCEINLINE_HINT int64 FArchiveState::GetMaxSerializeSize() const
```

AST · строки 544–547

```
546 Возвращает ArMaxSerializeSize
```

<a id="sym-1228756"></a>

## FArchiveState::GetCustomVersions

Source/Runtime/Core/Public/Serialization/Archive.h, строка 555 · prototype

```
const FCustomVersionContainer & FArchiveState::GetCustomVersions() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202367)

Комментарий исходника

```
Gets the custom version numbers for this archive.
These are used to check for system or game-specific version numbers.

@return The container of custom versions in the archive.
```

<a id="sym-1228757"></a>

## FArchiveState::SetCustomVersions

Source/Runtime/Core/Public/Serialization/Archive.h, строка 562 · prototype

```
void FArchiveState::SetCustomVersions(const FCustomVersionContainer & CustomVersionContainer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202368)

Комментарий исходника

```
Sets the custom version numbers for this archive.

@param CustomVersionContainer - The container of custom versions to copy into the archive.
```

<a id="sym-1228758"></a>

## FArchiveState::ResetCustomVersions

Source/Runtime/Core/Public/Serialization/Archive.h, строка 565 · prototype

```
void FArchiveState::ResetCustomVersions()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202369)

Комментарий исходника

```
Resets the custom version numbers for this archive.
```

<a id="sym-1228759"></a>

## FArchiveState::SetCustomVersion

Source/Runtime/Core/Public/Serialization/Archive.h, строка 574 · prototype

```
void FArchiveState::SetCustomVersion(const struct FGuid & Key,int32 Version,FName FriendlyName)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202376)

Комментарий исходника

```
Sets a specific custom version

@param Key - The guid of the custom version to query.
@param Version - The version number to set key to
@param FriendlyName - Friendly name corresponding to the key
```

<a id="sym-1228760"></a>

## FArchiveState::SetByteSwapping

Source/Runtime/Core/Public/Serialization/Archive.h, строка 582 · function

```
void FArchiveState::SetByteSwapping(bool Enabled)
```

Выполняет присваивание ArForceByteSwapping из Enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 582–585

```
584 Записывает в ArForceByteSwapping значение Enabled
```

<a id="sym-1228761"></a>

## FArchiveState::SetPortFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 592 · function

```
void FArchiveState::SetPortFlags(uint32 InPortFlags)
```

Выполняет присваивание ArPortFlags из InPortFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 592–595

```
594 Записывает в ArPortFlags значение InPortFlags
```

<a id="sym-1228762"></a>

## FArchiveState::SetDebugSerializationFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 602 · function

```
void FArchiveState::SetDebugSerializationFlags(uint32 InCustomFlags)
```

AST · строки 602–607

```
604 Ветка препроцессора — #if WITH_EDITOR
605   Записывает в ArDebugSerializationFlags значение InCustomFlags
```

<a id="sym-1228763"></a>

## FArchiveState::IsFilterEditorOnly

Source/Runtime/Core/Public/Serialization/Archive.h, строка 614 · function

```
bool FArchiveState::IsFilterEditorOnly() const
```

AST · строки 614–617

```
616 Возвращает ArIsFilterEditorOnly
```

<a id="sym-1228764"></a>

## FArchiveState::SetFilterEditorOnly

Source/Runtime/Core/Public/Serialization/Archive.h, строка 624 · function

```
void FArchiveState::SetFilterEditorOnly(bool InFilterEditorOnly)
```

Выполняет присваивание ArIsFilterEditorOnly из InFilterEditorOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–627

```
626 Записывает в ArIsFilterEditorOnly значение InFilterEditorOnly
```

<a id="sym-1228765"></a>

## FArchiveState::IsSavingOptionalObject

Source/Runtime/Core/Public/Serialization/Archive.h, строка 636 · function

```
bool FArchiveState::IsSavingOptionalObject() const
```

AST · строки 636–639

```
638 Возвращает ArIsSavingOptionalObject
```

<a id="sym-1228766"></a>

## FArchiveState::SetSavingOptionalObject

Source/Runtime/Core/Public/Serialization/Archive.h, строка 647 · function

```
void FArchiveState::SetSavingOptionalObject(bool InSavingOptionalObject)
```

AST · строки 647–651

```
649 Вызывает check(IsSaving())
650 Записывает в ArIsSavingOptionalObject значение InSavingOptionalObject
```

<a id="sym-1228767"></a>

## FArchiveState::IsSaveGame

Source/Runtime/Core/Public/Serialization/Archive.h, строка 659 · function

```
bool FArchiveState::IsSaveGame() const
```

AST · строки 659–662

```
661 Возвращает ArIsSaveGame
```

<a id="sym-1228768"></a>

## FArchiveState::IsNetArchive

Source/Runtime/Core/Public/Serialization/Archive.h, строка 667 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsNetArchive() const
```

AST · строки 667–670

```
669 Возвращает ArIsNetArchive
```

<a id="sym-1228769"></a>

## FArchiveState::IsCooking

Source/Runtime/Core/Public/Serialization/Archive.h, строка 677 · function

```
UE_FORCEINLINE_HINT bool FArchiveState::IsCooking() const
```

AST · строки 677–680

```
679 Возвращает SavePackageData && SavePackageData->CookContext
```

<a id="sym-1228770"></a>

## FArchiveState::SetSavePackageData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 688 · function

```
void FArchiveState::SetSavePackageData(FArchiveSavePackageData * InSavePackageData)
```

AST · строки 688–698

```
690 Вызывает checkf(!(InSavePackageData == nullptr && SavePackageData), TEXT("Can't turn off cooking once you turn it on!"))
692 Если (InSavePackageData)
694   Вызывает check(!IsLoading() && !IsTransacting() && IsSaving())
695   Записывает в SavePackageData значение InSavePackageData
```

<a id="sym-1228771"></a>

## FArchiveState::GetSavePackageData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 700 · function

```
FArchiveSavePackageData * FArchiveState::GetSavePackageData()
```

AST · строки 700–703

```
702 Возвращает SavePackageData
```

<a id="sym-1228772"></a>

## FArchiveState::GetCookContext

Source/Runtime/Core/Public/Serialization/Archive.h, строка 705 · function

```
UE_FORCEINLINE_HINT FArchiveCookContext * FArchiveState::GetCookContext()
```

Выбирает возвращаемое выражение по условию SavePackageData. При истинном условии вычисляется SavePackageData->CookContext, при ложном — nullptr.

Границы Ctags · строки 705–708

```
707 Возвращает SavePackageData ? SavePackageData->CookContext : nullptr
```

<a id="sym-1228773"></a>

## FArchiveState::CookingTarget

Source/Runtime/Core/Public/Serialization/Archive.h, строка 716 · function

```
UE_FORCEINLINE_HINT const ITargetPlatform * FArchiveState::CookingTarget() const
```

Выбирает возвращаемое выражение по условию SavePackageData. При истинном условии вычисляется SavePackageData->TargetPlatform, при ложном — nullptr.

AST · строки 716–719

```
718 Возвращает SavePackageData ? SavePackageData->TargetPlatform : nullptr
```

<a id="sym-1228774"></a>

## FArchiveState::GetSavePackageSerializeContext

Source/Runtime/Core/Public/Serialization/Archive.h, строка 725 · function

```
FObjectSavePackageSerializeContext * FArchiveState::GetSavePackageSerializeContext()
```

AST · строки 725–728

```
727 Возвращает SavePackageData ? &SavePackageData->SavePackageContext : nullptr
```

<a id="sym-1228775"></a>

## FArchiveState::UseToResolveEnumerators

Source/Runtime/Core/Public/Serialization/Archive.h, строка 736 · function

```
bool FArchiveState::UseToResolveEnumerators() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 736–739

```
738 Возвращает false
```

<a id="sym-1228776"></a>

## FArchiveState::ShouldSkipProperty

Source/Runtime/Core/Public/Serialization/Archive.h, строка 744 · function

```
bool FArchiveState::ShouldSkipProperty(const FProperty * InProperty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 744–747

```
746 Возвращает false
```

<a id="sym-1228777"></a>

## FArchiveState::SetSerializedProperty

Source/Runtime/Core/Public/Serialization/Archive.h, строка 755 · function

```
void FArchiveState::SetSerializedProperty(FProperty * InProperty)
```

Выполняет присваивание SerializedProperty из InProperty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 755–758

```
757 Записывает в SerializedProperty значение InProperty
```

<a id="sym-1228778"></a>

## FArchiveState::GetSerializedProperty

Source/Runtime/Core/Public/Serialization/Archive.h, строка 765 · function

```
UE_FORCEINLINE_HINT class FProperty * FArchiveState::GetSerializedProperty() const
```

AST · строки 765–768

```
767 Возвращает SerializedProperty
```

<a id="sym-1228779"></a>

## FArchiveState::GetSerializedPropertyChain

Source/Runtime/Core/Public/Serialization/Archive.h, строка 774 · prototype

```
void FArchiveState::GetSerializedPropertyChain(TArray<class FProperty * > & OutProperties) const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202349)

Комментарий исходника

```
Gets the chain of properties that are currently being serialized
@note This populates the array in stack order, so the 0th entry in the array is the top of the stack of properties
```

<a id="sym-1228780"></a>

## FArchiveState::GetSerializedPropertyChain

Source/Runtime/Core/Public/Serialization/Archive.h, строка 780 · function

```
UE_FORCEINLINE_HINT const FArchiveSerializedPropertyChain * FArchiveState::GetSerializedPropertyChain() const
```

AST · строки 780–783

```
782 Возвращает SerializedPropertyChain
```

<a id="sym-1228781"></a>

## FArchiveState::SetSerializedPropertyChain

Source/Runtime/Core/Public/Serialization/Archive.h, строка 788 · prototype

```
void FArchiveState::SetSerializedPropertyChain(const FArchiveSerializedPropertyChain * InSerializedPropertyChain,class FProperty * InSerializedPropertyOverride=nullptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202350)

Комментарий исходника

```
Set the raw serialized property chain for this archive, optionally overriding the serialized property too (or null to use the head of the property chain)
```

<a id="sym-1228782"></a>

## FArchiveState::IsEditorOnlyPropertyOnTheStack

Source/Runtime/Core/Public/Serialization/Archive.h, строка 792 · prototype

```
bool FArchiveState::IsEditorOnlyPropertyOnTheStack() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202353)

Комментарий исходника

```
Returns true if the stack of currently serialized properties contains an editor-only property
```

<a id="sym-1228783"></a>

## FArchiveState::SetLocalizationNamespace

Source/Runtime/Core/Public/Serialization/Archive.h, строка 800 · prototype

```
void FArchiveState::SetLocalizationNamespace(const FString & InLocalizationNamespace)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202356)

Комментарий исходника

```
Set the localization namespace that this archive should use when serializing text properties.
This is typically the namespace used by the package being serialized (if serializing a package, or an object within a package).
```

<a id="sym-1228784"></a>

## FArchiveState::GetLocalizationNamespace

Source/Runtime/Core/Public/Serialization/Archive.h, строка 806 · prototype

```
FString FArchiveState::GetLocalizationNamespace() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202357)

Комментарий исходника

```
Get the localization namespace that this archive should use when serializing text properties.
This is typically the namespace used by the package being serialized (if serializing a package, or an object within a package).
```

<a id="sym-1228785"></a>

## FArchiveState::Reset

Source/Runtime/Core/Public/Serialization/Archive.h, строка 810 · prototype

```
void FArchiveState::Reset()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202333)

Комментарий исходника

```
Resets all of the base archive members.
```

<a id="sym-1228786"></a>

## FArchiveState::FFastPathLoadBuffer::FFastPathLoadBuffer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 819 · function

```
UE_FORCEINLINE_HINT FArchiveState::FFastPathLoadBuffer::FFastPathLoadBuffer()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 819–822

```
821 Вызывает Reset()
```

<a id="sym-1228787"></a>

## FArchiveState::FFastPathLoadBuffer::Reset

Source/Runtime/Core/Public/Serialization/Archive.h, строка 823 · function

```
void FArchiveState::FFastPathLoadBuffer::Reset()
```

AST · строки 823–828

```
825 Записывает в StartFastPathLoadBuffer значение nullptr
826 Записывает в EndFastPathLoadBuffer значение nullptr
827 Записывает в OriginalFastPathLoadBuffer значение nullptr
```

<a id="sym-1228788"></a>

## FArchiveState::CopyTrivialFArchiveStatusMembers

Source/Runtime/Core/Public/Serialization/Archive.h, строка 839 · prototype

```
void FArchiveState::CopyTrivialFArchiveStatusMembers(const FArchiveState & ArchiveStatusToCopy)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202334)

Комментарий исходника

```
Copies all of the members except CustomVersionContainer
```

<a id="sym-1228789"></a>

## FArchiveState::SetIsLoading

Source/Runtime/Core/Public/Serialization/Archive.h, строка 970 · prototype

```
void FArchiveState::SetIsLoading(bool bInIsLoading)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202406)

Комментарий исходника

```
Sets whether this archive is for loading data.

@param bInIsLoading  true if this archive is for loading, false otherwise.
```

<a id="sym-1228790"></a>

## FArchiveState::SetIsLoadingFromCookedPackage

Source/Runtime/Core/Public/Serialization/Archive.h, строка 976 · prototype

```
void FArchiveState::SetIsLoadingFromCookedPackage(bool bInIsLoadingFromCookedPackage)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202407)

Комментарий исходника

```
Sets whether the archive is loading from a cooked package.
@param bInIsLoadingFromCookedPackage  true if this archive is loading from a cooked package, false otherwise
```

<a id="sym-1228791"></a>

## FArchiveState::SetIsSaving

Source/Runtime/Core/Public/Serialization/Archive.h, строка 983 · prototype

```
void FArchiveState::SetIsSaving(bool bInIsSaving)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202408)

Комментарий исходника

```
Sets whether this archive is for saving data.

@param bInIsSaving  true if this archive is for saving, false otherwise.
```

<a id="sym-1228792"></a>

## FArchiveState::SetIsTransacting

Source/Runtime/Core/Public/Serialization/Archive.h, строка 990 · prototype

```
void FArchiveState::SetIsTransacting(bool bInIsTransacting)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202409)

Комментарий исходника

```
Sets whether this archive is for transacting.

@param bInIsTransacting  true if this archive is for transacting, false otherwise.
```

<a id="sym-1228793"></a>

## FArchiveState::SetIsTextFormat

Source/Runtime/Core/Public/Serialization/Archive.h, строка 997 · prototype

```
void FArchiveState::SetIsTextFormat(bool bInIsTextFormat)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202410)

Комментарий исходника

```
Sets whether this archive is in text format.

@param bInIsTextFormat  true if this archive is in text format, false otherwise.
```

<a id="sym-1228794"></a>

## FArchiveState::SetWantBinaryPropertySerialization

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1004 · prototype

```
void FArchiveState::SetWantBinaryPropertySerialization(bool bInWantBinaryPropertySerialization)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202411)

Комментарий исходника

```
Sets whether this archive wants binary property serialization.

@param bInWantBinaryPropertySerialization  true if this archive wants binary serialization, false otherwise.
```

<a id="sym-1228795"></a>

## FArchiveState::SetUseUnversionedPropertySerialization

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1007 · prototype

```
void FArchiveState::SetUseUnversionedPropertySerialization(bool bInUseUnversioned)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202412)

Комментарий исходника

```
Sets whether tagged property serialization should be replaced by faster unversioned serialization. This assumes writer and reader share the same property definitions.
```

<a id="sym-1228796"></a>

## FArchiveState::SetForceUnicode

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1015 · prototype

```
void FArchiveState::SetForceUnicode(bool bInForceUnicode)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202413)

Комментарий исходника

```
Sets whether this archive wants to force saving as Unicode.
This is needed when we need to make sure ANSI strings are saved as Unicode.

@param bInForceUnicode  true if this archive wants to force saving as Unicode, false otherwise.
```

<a id="sym-1228797"></a>

## FArchiveState::SetIsPersistent

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1022 · prototype

```
void FArchiveState::SetIsPersistent(bool bInIsPersistent)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202414)

Комментарий исходника

```
Sets whether this archive is to persistent storage.

@param bInIsPersistent  true if this archive is to persistent storage, false otherwise.
```

<a id="sym-1228798"></a>

## FArchiveState::SetUEVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1030 · prototype

```
void FArchiveState::SetUEVer(FPackageFileVersion InVer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202399)

Комментарий исходника

```
Sets the archive version number. Used by the code that makes sure that FLinkerLoad's 
internal archive versions match the file reader it creates.

@param UEVer	new version number
```

<a id="sym-1228799"></a>

## FArchiveState::SetLicenseeUEVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1038 · prototype

```
void FArchiveState::SetLicenseeUEVer(int32 InVer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202400)

Комментарий исходника

```
Sets the archive licensee version number. Used by the code that makes sure that FLinkerLoad's 
internal archive versions match the file reader it creates.

@param Ver	new version number
```

<a id="sym-1228800"></a>

## FArchiveState::SetEngineVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1046 · prototype

```
void FArchiveState::SetEngineVer(const FEngineVersionBase & InVer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202401)

Комментарий исходника

```
Sets the archive engine version. Used by the code that makes sure that FLinkerLoad's
internal archive versions match the file reader it creates.

@param InVer	new version number
```

<a id="sym-1228801"></a>

## FArchiveState::SetEngineNetVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1051 · prototype

```
void FArchiveState::SetEngineNetVer(const uint32 InEngineNetVer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202402)

Комментарий исходника

```
Sets the archive engine network version.
```

<a id="sym-1228802"></a>

## FArchiveState::SetGameNetVer

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1056 · prototype

```
void FArchiveState::SetGameNetVer(const uint32 InGameNetVer)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202404)

Комментарий исходника

```
Sets the archive game network version.
```

<a id="sym-1228803"></a>

## FArchiveState::GetBaseLocalizationNamespace

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1108 · prototype

```
FString FArchiveState::GetBaseLocalizationNamespace() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202355)

Комментарий исходника

```
See GetLocalizationNamespace
```

<a id="sym-1228804"></a>

## FArchiveState::SetBaseLocalizationNamespace

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1111 · prototype

```
void FArchiveState::SetBaseLocalizationNamespace(const FString & InLocalizationNamespace)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202354)

Комментарий исходника

```
See SetLocalizationNamespace
```

<a id="sym-1228805"></a>

## FArchiveState::ForEachState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1124 · prototype

```
void FArchiveState::ForEachState(T Func)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202337)

<a id="sym-1228806"></a>

## TCheckedObjPtr::TCheckedObjPtr

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1137 · function

```
TCheckedObjPtr::TCheckedObjPtr()
```

AST · строки 1137–1141

```
1138 Инициализирует — : Object(nullptr) , bError(false)
1140 Пустое тело функции.
```

<a id="sym-1228807"></a>

## TCheckedObjPtr::TCheckedObjPtr

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1143 · function

```
TCheckedObjPtr::TCheckedObjPtr(T * InObject)
```

AST · строки 1143–1147

```
1144 Инициализирует — : Object(InObject) , bError(false)
1146 Пустое тело функции.
```

<a id="sym-1228808"></a>

## TCheckedObjPtr::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1154 · function

```
TCheckedObjPtr & TCheckedObjPtr::operator =(T * InObject)
```

Границы Ctags · строки 1154–1159

```
1156 Записывает в Object значение InObject
1158 Возвращает *this
```

<a id="sym-1228809"></a>

## TCheckedObjPtr::operator ->

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1166 · function

```
UE_FORCEINLINE_HINT T * TCheckedObjPtr::operator ->() const
```

AST · строки 1166–1169

```
1168 Возвращает Object
```

<a id="sym-1228810"></a>

## TCheckedObjPtr::Get

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1176 · function

```
UE_FORCEINLINE_HINT T * & TCheckedObjPtr::Get()
```

Границы Ctags · строки 1176–1179

```
1178 Возвращает Object
```

<a id="sym-1228811"></a>

## TCheckedObjPtr::IsValid

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1186 · function

```
UE_FORCEINLINE_HINT bool TCheckedObjPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 1186–1189

```
1188 Возвращает Object != nullptr
```

<a id="sym-1228812"></a>

## TCheckedObjPtr::IsError

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1198 · function

```
UE_FORCEINLINE_HINT bool TCheckedObjPtr::IsError() const
```

AST · строки 1198–1201

```
1200 Возвращает bError
```

<a id="sym-1228813"></a>

## FArchive::FArchive

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1219 · prototype

```
FArchive::FArchive()
```

Явное объявление · строки 1219–1219

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1228814"></a>

## FArchive::FArchive

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1220 · prototype

```
FArchive::FArchive(const FArchive &)
```

Явное объявление · строки 1220–1220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1228815"></a>

## FArchive::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1221 · prototype

```
FArchive & FArchive::operator =(const FArchive & ArchiveToCopy)
```

Явное объявление · строки 1221–1221

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1228816"></a>

## FArchive::~FArchive

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1222 · prototype

```
FArchive::~FArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202388)

<a id="sym-1228817"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1239 · function

```
FArchive & FArchive::operator <<(FName & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1239–1242

```
1241 Возвращает *this
```

<a id="sym-1228818"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1250 · prototype

```
FArchive & FArchive::operator <<(FText & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202360)

Комментарий исходника

```
Serializes an FText value from or into an archive.

@param Ar The archive to serialize from or to.
@param Value The value to serialize.
```

<a id="sym-1228819"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1260 · function

```
FArchive & FArchive::operator <<(UObject * & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1260–1263

```
1262 Возвращает *this
```

<a id="sym-1228820"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1273 · function

```
FArchive & FArchive::operator <<(FField * & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1273–1276

```
1275 Возвращает *this
```

<a id="sym-1228821"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1287 · function

```
FArchive & FArchive::operator <<(Verse::VCell * & Value)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 1287–1290

```
1289 Возвращает *this
```

<a id="sym-1228822"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1300 · function

```
FArchive & FArchive::operator <<(TCheckedObjPtr<T> & Value)
```

Границы Ctags · строки 1300–1334

```
1302 Записывает в Value.bError значение false
1304 Если (IsSaving())
1306   Объявляет — UObject* SerializeObj = nullptr;
1308   Если (Value.IsValid())
1310     Если (Value.Get()->IsA(T::StaticClass()))
1312       Записывает в SerializeObj значение Value.Get()
1314     Иначе
1316       Записывает в Value.bError значение true
1320   Операция — *this << SerializeObj
1322 Иначе
1324   Операция — *this << Value.Get()
1326   Если (IsLoading() && Value.IsValid() && !Value.Get()->IsA(T::StaticClass()))
1328     Записывает в Value.bError значение true
1329     Записывает в Value значение nullptr
1333 Возвращает *this
```

<a id="sym-1228823"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1344 · prototype

```
FArchive & FArchive::operator <<(struct FLazyObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202361)

Комментарий исходника

```
Serializes a lazy object pointer value from or into this archive.

Most of the time, FLazyObjectPtrs are serialized as UObject*, but some archives need to override this.

@param Value The value to serialize.
@return This instance.
```

<a id="sym-1228824"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1354 · prototype

```
FArchive & FArchive::operator <<(struct FObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202362)

Комментарий исходника

```
Serializes a wrapped object pointer value from or into this archive.

Most of the time, FObjectPtrs are serialized as UObject*, but some archives need to override this.

@param Value The value to serialize.
@return This instance.
```

<a id="sym-1228825"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1364 · prototype

```
FArchive & FArchive::operator <<(struct FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202363)

Комментарий исходника

```
Serializes asset pointer from or into this archive.

Most of the time, FSoftObjectPtr are serialized as UObject *, but some archives need to override this.

@param Value The asset pointer to serialize.
@return This instance.
```

<a id="sym-1228826"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1372 · prototype

```
FArchive & FArchive::operator <<(struct FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202364)

Комментарий исходника

```
Serializes soft object paths from or into this archive.

@param Value Soft object path to serialize.
@return This instance.
```

<a id="sym-1228827"></a>

## FArchive::operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1382 · prototype

```
FArchive & FArchive::operator <<(struct FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202365)

Комментарий исходника

```
Serializes FWeakObjectPtr value from or into this archive.

This operator can be implemented by sub-classes that wish to serialize FWeakObjectPtr instances.

@param Value The value to serialize.
@return This instance.
```

<a id="sym-1228828"></a>

## FArchive::ForceBlueprintFinalization

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1388 · function

```
void FArchive::ForceBlueprintFinalization()
```

AST · строки 1388–1388

```
1388 Пустое тело функции.
```

<a id="sym-1228829"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1396 · function

```
FArchive & operator <<(FArchive & Ar,ANSICHAR & Value)
```

Границы Ctags с фрагментами · строки 1396–1405

```
1398 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1399   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1399     Операция — 
1402 Вызывает Ar.Serialize(&Value, 1)
1404 Возвращает Ar
```

<a id="sym-1228830"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1413 · function

```
FArchive & operator <<(FArchive & Ar,WIDECHAR & Value)
```

Границы Ctags с фрагментами · строки 1413–1422

```
1415 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1416   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1416     Операция — 
1419 Вызывает Ar.ByteOrderSerialize(&Value, sizeof(Value))
1421 Возвращает Ar
```

<a id="sym-1228831"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1430 · function

```
FArchive & operator <<(FArchive & Ar,UTF32CHAR & Value)
```

Границы Ctags с фрагментами · строки 1430–1439

```
1432 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1433   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1433     Операция — 
1436 Вызывает Ar.ByteOrderSerialize(&Value, sizeof(Value))
1438 Возвращает Ar
```

<a id="sym-1228832"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1447 · function

```
FArchive & operator <<(FArchive & Ar,uint8 & Value)
```

Границы Ctags с фрагментами · строки 1447–1456

```
1449 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1450   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1450     Операция — 
1453 Вызывает Ar.Serialize(&Value, 1)
1455 Возвращает Ar
```

<a id="sym-1228833"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1464 · function

```
FArchive & operator <<(FArchive & Ar,int8 & Value)
```

Границы Ctags с фрагментами · строки 1464–1473

```
1466 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1467   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1467     Операция — 
1470 Вызывает Ar.Serialize(&Value, 1)
1472 Возвращает Ar
```

<a id="sym-1228834"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1481 · function

```
FArchive & operator <<(FArchive & Ar,uint16 & Value)
```

Границы Ctags с фрагментами · строки 1481–1490

```
1483 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1484   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1484     Операция — 
1487 Вызывает Ar.ByteOrderSerialize(Value)
1489 Возвращает Ar
```

<a id="sym-1228835"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1498 · function

```
FArchive & operator <<(FArchive & Ar,int16 & Value)
```

Границы Ctags с фрагментами · строки 1498–1507

```
1500 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1501   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1501     Операция — 
1504 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<uint16&>(Value))
1506 Возвращает Ar
```

<a id="sym-1228836"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1515 · function

```
FArchive & operator <<(FArchive & Ar,uint32 & Value)
```

Границы Ctags с фрагментами · строки 1515–1524

```
1517 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1518   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1518     Операция — 
1521 Вызывает Ar.ByteOrderSerialize(Value)
1523 Возвращает Ar
```

<a id="sym-1228837"></a>

## FArchive::SerializeBool

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1534 · prototype

```
void FArchive::SerializeBool(bool & D)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202366)

<a id="sym-1228838"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1536 · function

```
FArchive & operator <<(FArchive & Ar,bool & D)
```

Границы Ctags · строки 1536–1540

```
1538 Вызывает Ar.SerializeBool(D)
1539 Возвращает Ar
```

<a id="sym-1228839"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1542 · function

```
FArchive & operator <<(FArchive & Ar,bool & D)
```

Границы Ctags с фрагментами · строки 1542–1580

```
1545 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1546   Объявляет — const uint8 * RESTRICT Src = Ar.ActiveFPLB->StartFastPathLoadBuffer;
1547   Если (Src + sizeof(uint32) <= Ar.ActiveFPLB->EndFastPathLoadBuffer)
1549     Записывает в D значение !!FPlatformMemory::ReadUnaligned<uint32>(Src)
1550     Обновляет Ar.ActiveFPLB->StartFastPathLoadBuffer операцией += с 4
1552   Фрагмент с неоднозначным синтаксисом — else
1555 Объявляет — uint32 OldUBoolValue = 0;
1557 Если (!Ar.IsLoading())
1561   Записывает в OldUBoolValue значение D ? 1 : 0
1564 Вызывает Ar.Serialize(&OldUBoolValue, sizeof(OldUBoolValue))
1566 Если (OldUBoolValue > 1)
1568   Вызывает Ar.SetError()
1571 Если (Ar.IsLoading())
1576   Записывает в D значение !!OldUBoolValue
1579 Возвращает Ar
```

<a id="sym-1228840"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1589 · function

```
FArchive & operator <<(FArchive & Ar,int32 & Value)
```

Границы Ctags с фрагментами · строки 1589–1598

```
1591 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1592   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1592     Операция — 
1595 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<uint32&>(Value))
1597 Возвращает Ar
```

<a id="sym-1228841"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1607 · function

```
FArchive & operator <<(FArchive & Ar,long & Value)
```

Границы Ctags с фрагментами · строки 1607–1616

```
1609 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1610   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1610     Операция — 
1613 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<unsigned long&>(Value))
1615 Возвращает Ar
```

<a id="sym-1228842"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1625 · function

```
FArchive & operator <<(FArchive & Ar,float & Value)
```

Границы Ctags с фрагментами · строки 1625–1635

```
1627 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1628   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1628     Операция — 
1631 Операция — static_assert(sizeof(float) == sizeof(uint32), "Expected float to be 4 bytes to swap as uint32");
1632 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<uint32&>(Value))
1634 Возвращает Ar
```

<a id="sym-1228843"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1643 · function

```
FArchive & operator <<(FArchive & Ar,double & Value)
```

Границы Ctags с фрагментами · строки 1643–1653

```
1645 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1646   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1646     Операция — 
1649 Операция — static_assert(sizeof(double) == sizeof(uint64), "Expected double to be 8 bytes to swap as uint64");
1650 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<uint64&>(Value))
1652 Возвращает Ar
```

<a id="sym-1228844"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1661 · function

```
FArchive & operator <<(FArchive & Ar,uint64 & Value)
```

Границы Ctags с фрагментами · строки 1661–1670

```
1663 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1664   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1664     Операция — 
1667 Вызывает Ar.ByteOrderSerialize(Value)
1669 Возвращает Ar
```

<a id="sym-1228845"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1678 · function

```
FArchive & operator <<(FArchive & Ar,int64 & Value)
```

Границы Ctags с фрагментами · строки 1678–1687

```
1680 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
1681   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
1681     Операция — 
1684 Вызывает Ar.ByteOrderSerialize(reinterpret_cast<uint64&>(Value))
1686 Возвращает Ar
```

<a id="sym-1228846"></a>

## FArchive::Serialize

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1698 · function

```
void FArchive::Serialize(void * V,int64 Length)
```

AST · строки 1698–1707

```
1700 Ветка препроцессора — #if defined(__clang_analyzer__)
1705   Вызывает memset(V, 0, Length)
```

<a id="sym-1228847"></a>

## FArchive::SerializeBits

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1716 · function

```
void FArchive::SerializeBits(void * V,int64 LengthBits)
```

AST · строки 1716–1724

```
1718 Вызывает Serialize(V, (LengthBits + 7) / 8)
1720 Если (IsLoading() && (LengthBits % 8) != 0)
1722   Обновляет ((uint8*)V)[LengthBits / 8] операцией &= с ((1 << (LengthBits & 7)) - 1)
```

<a id="sym-1228848"></a>

## FArchive::SerializeInt

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1726 · function

```
void FArchive::SerializeInt(uint32 & Value,uint32 Max)
```

Передаёт управление ByteOrderSerialize с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1726–1729

```
1728 Вызывает ByteOrderSerialize(Value)
```

<a id="sym-1228849"></a>

## FArchive::SerializeIntPacked

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1732 · prototype

```
void FArchive::SerializeIntPacked(uint32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202394)

Комментарий исходника

```
Packs int value into bytes of 7 bits with 8th bit for 'more'
```

<a id="sym-1228850"></a>

## FArchive::SerializeIntPacked64

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1733 · prototype

```
void FArchive::SerializeIntPacked64(uint64 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202395)

<a id="sym-1228851"></a>

## FArchive::Preload

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1736 · function

```
void FArchive::Preload(UObject * Object)
```

AST · строки 1736–1736

```
1736 Пустое тело функции.
```

<a id="sym-1228852"></a>

## FArchive::GetArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1739 · function

```
FArchiveState & FArchive::GetArchiveState()
```

Границы Ctags · строки 1739–1742

```
1741 Возвращает ImplicitConv<FArchiveState&>(*this)
```

<a id="sym-1228853"></a>

## FArchive::GetArchiveState

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1744 · function

```
const FArchiveState & FArchive::GetArchiveState() const
```

Границы Ctags · строки 1744–1747

```
1746 Возвращает ImplicitConv<const FArchiveState&>(*this)
```

<a id="sym-1228854"></a>

## FArchive::Seek

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1765 · function

```
void FArchive::Seek(int64 InPos)
```

AST · строки 1765–1765

```
1765 Пустое тело функции.
```

<a id="sym-1228855"></a>

## FArchive::AttachBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1773 · function

```
void FArchive::AttachBulkData(UObject * Owner,FBulkData * BulkData)
```

AST · строки 1773–1773

```
1773 Пустое тело функции.
```

<a id="sym-1228856"></a>

## FArchive::AttachBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1774 · function

```
void FArchive::AttachBulkData(UE::Serialization::FEditorBulkData * BulkData)
```

AST · строки 1774–1774

```
1774 Пустое тело функции.
```

<a id="sym-1228857"></a>

## FArchive::DetachBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1782 · function

```
void FArchive::DetachBulkData(FBulkData * BulkData,bool bEnsureBulkDataIsLoaded)
```

AST · строки 1782–1782

```
1782 Пустое тело функции.
```

<a id="sym-1228858"></a>

## FArchive::DetachBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1783 · function

```
void FArchive::DetachBulkData(UE::Serialization::FEditorBulkData * BulkData,bool bEnsureBulkDataIsLoaded)
```

AST · строки 1783–1783

```
1783 Пустое тело функции.
```

<a id="sym-1228859"></a>

## FArchive::SerializeBulkData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1793 · function

```
bool FArchive::SerializeBulkData(FBulkData & BulkData,const FBulkDataSerializationParams & Params)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1793–1796

```
1795 Возвращает false
```

<a id="sym-1228860"></a>

## FArchive::IsProxyOf

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1806 · function

```
bool FArchive::IsProxyOf(FArchive * InOther) const
```

Результат определяет оператор == для левого операнда InOther и правого операнда this.

AST · строки 1806–1809

```
1808 Возвращает InOther == this
```

<a id="sym-1228861"></a>

## FArchive::Precache

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1826 · function

```
bool FArchive::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1826–1829

```
1828 Возвращает true
```

<a id="sym-1228862"></a>

## FArchive::FlushCache

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1834 · function

```
void FArchive::FlushCache()
```

AST · строки 1834–1834

```
1834 Пустое тело функции.
```

<a id="sym-1228863"></a>

## FArchive::SetCompressionMap

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1846 · function

```
bool FArchive::SetCompressionMap(TArray<FCompressedChunk> * CompressedChunks,ECompressionFlags CompressionFlags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1846–1849

```
1848 Возвращает false
```

<a id="sym-1228864"></a>

## FArchive::Flush

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1854 · function

```
void FArchive::Flush()
```

AST · строки 1854–1854

```
1854 Пустое тело функции.
```

<a id="sym-1228865"></a>

## FArchive::Close

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1859 · function

```
bool FArchive::Close()
```

AST · строки 1859–1862

```
1861 Возвращает !IsError()
```

<a id="sym-1228866"></a>

## FArchive::SerializeCompressed

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1876 · prototype

```
void FArchive::SerializeCompressed(void * V,int64 Length,FName CompressionFormatCannotChange,ECompressionFlags Flags=COMPRESS_NoFlags,bool bTreatBufferAsFileReader=false)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202385)

Комментарий исходника

```
Serializes and compresses/ uncompresses data. This is a shared helper function for compression support. 

Do not use SerializeCompressed in new code, prefer SerializeCompressedNew instead.
SerializeCompressedNew can be dropped in to any existing use of SerializeCompressed.

@param	V		Data pointer to serialize data from/ to
@param	Length	Length of source data if we're saving, unused otherwise
@param   CompressionFormatCannotChange  Compression Format to use for encoding & decoding - cannot be changed without breaking file compatibility
@param	Flags	Flags to control what method to use for [de]compression and optionally control memory vs speed when compressing
@param	bTreatBufferAsFileReader true if V is actually an FArchive, which is used when saving to read data - helps to avoid single huge allocations of source data
```

<a id="sym-1228867"></a>

## FArchive::SerializeCompressedNew

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1896 · prototype

```
void FArchive::SerializeCompressedNew(void * V,int64 Length,FName CompressionFormatToEncode,FName CompressionFormatToDecodeOldV1Files,ECompressionFlags Flags=COMPRESS_NoFlags,bool bTreatBufferAsFileReader=false,int64 * OutPartialReadLength=nullptr)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202387)

Комментарий исходника

```
Serializes and compresses/ uncompresses data. This is a shared helper function for compression support. 

call SerializeCompressedNew instead of SerializeCompressed
Typically you should not serializing data compressed if it will be packaged or stored in the DDC.
Prefer to allow the package/iostore system to do the compression for you instead.

SerializeCompressedNew can read existing data written by old SerializeCompressed calls.

@param	V		Data pointer to serialize data from/ to
@param	Length	Length of source data if we're saving, unused otherwise
@param   CompressionFormatToEncode  Compression Format to use for encoding, can be changed freely without breaking compatibility
@param   CompressionFormatToDecodeOldV1Files  Compression Format to decode old data with that didn't write compressor in header, cannot change, usually NAME_Zlib
@param	Flags	Flags to control what method to use for [de]compression and optionally control memory vs speed when compressing
@param	bTreatBufferAsFileReader true if V is actually an FArchive, which is used when saving to read data - helps to avoid single huge allocations of source data
@param	OutPartialReadLength if not null, partial reads are allowed and the size is filled here
```

<a id="sym-1228868"></a>

## FArchive::SerializeCompressedNew

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1908 · prototype

```
void FArchive::SerializeCompressedNew(void * V,int64 Length)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202386)

Комментарий исходника

```
Serializes and compresses/ uncompresses data with default compressor choices.

Default compressors are Oodle for new data and Zlib when loading legacy data.

@param	V		Data pointer to serialize data from/ to
@param	Length	Length of source data if we're saving, unused otherwise
```

<a id="sym-1228869"></a>

## FArchive::ByteSwap

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1914 · prototype

```
void FArchive::ByteSwap(void * V,int32 Length)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202389)

Комментарий исходника

```
Used to do byte swapping on small items. This does not happen usually, so we don't want it inline.
```

<a id="sym-1228870"></a>

## FArchive::ByteOrderSerialize

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1917 · function

```
FArchive & FArchive::ByteOrderSerialize(void * V,int32 Length)
```

Границы Ctags · строки 1917–1925

```
1919 Если (!IsByteSwapping())
1921   Вызывает Serialize(V, Length)
1922   Возвращает *this
1924 Возвращает SerializeByteOrderSwapped(V, Length)
```

<a id="sym-1228871"></a>

## FArchive::StartSerializingDefaults

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1932 · function

```
void FArchive::StartSerializingDefaults()
```

AST · строки 1932–1935

```
1934 Операция — ArSerializingDefaults++
```

<a id="sym-1228872"></a>

## FArchive::StopSerializingDefaults

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1938 · function

```
void FArchive::StopSerializingDefaults()
```

AST · строки 1938–1941

```
1940 Операция — ArSerializingDefaults--
```

<a id="sym-1228873"></a>

## FArchive::MarkScriptSerializationStart

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1946 · function

```
void FArchive::MarkScriptSerializationStart(const UObject * Obj)
```

AST · строки 1946–1946

```
1946 Пустое тело функции.
```

<a id="sym-1228874"></a>

## FArchive::MarkScriptSerializationEnd

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1951 · function

```
void FArchive::MarkScriptSerializationEnd(const UObject * Obj)
```

AST · строки 1951–1951

```
1951 Пустое тело функции.
```

<a id="sym-1228875"></a>

## FArchive::SetBounds

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1962 · prototype

```
FArchiveBoundsScope FArchive::SetBounds(int64_t Size)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202326)

Комментарий исходника

```
Update the bounds the archive should be reading from, this is meant to be a number
of expected bytes from the current archive position (established by Tell()).
Bounds are expected to be recursively narrowed by the FArchiveBoundsScope, with outer
bounds restored by inner scopes upon scope exit. This is currently only used in 
a UE_INTERNAL_LINKER_BOUNDS environment and implemented only by
FLinkerLoad, but it could be generally useful.
```

<a id="sym-1228876"></a>

## FArchive::MarkSearchableName

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1968 · function

```
void FArchive::MarkSearchableName(const TObjectPtr<const UObject> & TypeObject,const FName & ValueName) const
```

AST · строки 1968–1968

```
1968 Пустое тело функции.
```

<a id="sym-1228877"></a>

## FArchive::LogfImpl

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1973 · prototype

```
void VARARGS FArchive::LogfImpl(const TCHAR * Fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1991](symbols-1229.md#sym-1228880)

<a id="sym-1228878"></a>

## FArchive::SetBoundsImpl

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1978 · prototype

```
void FArchive::SetBoundsImpl(FArchiveBounds NewBounds)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202327)

Комментарий исходника

```
impl functions for archives that want to support bounds checking
this default implementation does nothing:
```

<a id="sym-1228879"></a>

## FArchive::GetBoundsImpl

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1979 · prototype

```
FArchiveBounds FArchive::GetBoundsImpl() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202328)

<a id="sym-1228880"></a>

## FArchive::Logf

Source/Runtime/Core/Public/Serialization/Archive.h, строка 1986 · function

```
void FArchive::Logf(const FmtType & Fmt,Types...Args)
```

AST · строки 1986–1992

```
1988 Операция — static_assert(TIsArrayOrRefOfTypeByPredicate<FmtType, TIsCharEncodingCompatibleWithTCHAR>::Value, "Formatting string must be a TCHAR array.");
1989 Операция — static_assert((TIsValidVariadicFunctionArg<Types>::Value && ...), "Invalid argument(s) passed to FArchive::Logf");
1991 Вызывает LogfImpl(Fmt, Args...)
```

<a id="sym-1228881"></a>

## FArchive::UsingCustomVersion

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2006 · prototype

```
void FArchive::UsingCustomVersion(const struct FGuid & Guid)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202370)

Комментарий исходника

```
Registers the custom version to the archive.  This is used to inform the archive that custom version information is about to be stored.
There is no effect when the archive is being loaded from.

@param Guid The guid of the custom version.  This must have previously been registered with FCustomVersionRegistration.
```

<a id="sym-1228882"></a>

## FArchive::GetCacheableArchive

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2016 · function

```
FArchive * FArchive::GetCacheableArchive()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2016–2019

```
2018 Возвращает this
```

<a id="sym-1228883"></a>

## FArchive::PushSerializedProperty

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2085 · prototype

```
void FArchive::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202351)

Комментарий исходника

```
Push a property that is currently being serialized onto the property stack

@param InProperty			Pointer to the property that is currently being serialized
@param bIsEditorOnlyProperty True if the property is editor only (call FProperty::IsEditorOnlyProperty to work this out, as the archive can't since it can't access CoreUObject types)
```

<a id="sym-1228884"></a>

## FArchive::PopSerializedProperty

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2093 · prototype

```
void FArchive::PopSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202352)

Комментарий исходника

```
Pop a property that was previously being serialized off the property stack

@param InProperty			Pointer to the property that was previously being serialized
@param bIsEditorOnlyProperty True if the property is editor only (call FProperty::IsEditorOnlyProperty to work this out, as the archive can't since it can't access CoreUObject types)
```

<a id="sym-1228885"></a>

## FArchive::AttachExternalReadDependency

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2104 · function

```
bool FArchive::AttachExternalReadDependency(FExternalReadCallback & ReadCallback)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2104–2104

```
2104 Возвращает false
```

<a id="sym-1228886"></a>

## FArchive::FastPathLoad

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2118 · function

```
bool FArchive::FastPathLoad(void * InDest)
```

AST с фрагментами · строки 2118–2150

```
2120 Объявляет — const uint8* RESTRICT Src = ActiveFPLB->StartFastPathLoadBuffer;
2121 Если (Src + Size <= ActiveFPLB->EndFastPathLoadBuffer)
2123   Если (Size == 2)
2125     Операция — uint16 * RESTRICT Dest = (uint16 * RESTRICT)
2126     Записывает в *Dest значение FPlatformMemory::ReadUnaligned<uint16>(Src)
2128   Иначе
2128     Если (Size == 4)
2130       Операция — uint32 * RESTRICT Dest = (uint32 * RESTRICT)
2131       Записывает в *Dest значение FPlatformMemory::ReadUnaligned<uint32>(Src)
2133     Иначе
2133       Если (Size == 8)
2135         Операция — uint64 * RESTRICT Dest = (uint64 * RESTRICT)
2136         Записывает в *Dest значение FPlatformMemory::ReadUnaligned<uint64>(Src)
2138       Иначе
2140         Операция — uint8 * RESTRICT Dest = (uint8 * RESTRICT)
2141         Цикл — for (SIZE_T Index = 0; Index < Size; Index++)
2143           Записывает в Dest[Index] значение Src[Index]
2146   Обновляет ActiveFPLB->StartFastPathLoadBuffer операцией += с Size
2147   Возвращает true
2149 Возвращает false
```

<a id="sym-1228887"></a>

## FArchive::ByteOrderSerialize

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2167 · function

```
FArchive & FArchive::ByteOrderSerialize(T & Value)
```

Границы Ctags · строки 2167–2177

```
2169 Операция — static_assert(!TIsSigned<T>::Value, "To reduce the number of template instances, cast 'Value' to a uint16&, uint32& or uint64& prior to the call or use ByteOrderSerialize(void*, int32).");
2171 Если (!IsByteSwapping())
2173   Вызывает Serialize(&Value, sizeof(T))
2174   Возвращает *this
2176 Возвращает SerializeByteOrderSwapped(Value)
```

<a id="sym-1228888"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2180 · prototype

```
FArchive & FArchive::SerializeByteOrderSwapped(void * V,int32 Length)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202390)

Комментарий исходника

```
Not inlined to keep ByteOrderSerialize(), small and fast.
```

<a id="sym-1228889"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2181 · prototype

```
FArchive & FArchive::SerializeByteOrderSwapped(uint16 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202391)

<a id="sym-1228890"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2182 · prototype

```
FArchive & FArchive::SerializeByteOrderSwapped(uint32 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202392)

<a id="sym-1228891"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2183 · prototype

```
FArchive & FArchive::SerializeByteOrderSwapped(uint64 & Value)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202393)

<a id="sym-1228892"></a>

## FArchive::SerializeByteOrderSwapped

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2185 · function

```
FArchive & FArchive::SerializeByteOrderSwapped(unsigned long & Value)
```

Границы Ctags · строки 2185–2189

```
2187 Операция — static_assert(sizeof(unsigned long) == sizeof(uint64), "Wrong unsigned long size assuption.");
2188 Возвращает SerializeByteOrderSwapped(reinterpret_cast<uint64&>(Value))
```

<a id="sym-1228893"></a>

## FArchive::FScopeSetDebugSerializationFlags::FScopeSetDebugSerializationFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2283 · function

```
FArchive::FScopeSetDebugSerializationFlags::FScopeSetDebugSerializationFlags(FArchive & InAr,uint32 NewFlags,bool Remove=false)
```

AST · строки 2283–2297

```
2284 Инициализирует — : Ar(InAr)
2287 Записывает в PreviousFlags значение Ar.GetDebugSerializationFlags()
2288 Если (Remove)
2290   Вызывает Ar.SetDebugSerializationFlags( PreviousFlags & ~NewFlags)
2292 Иначе
2294   Вызывает Ar.SetDebugSerializationFlags( PreviousFlags | NewFlags)
```

<a id="sym-1228894"></a>

## FArchive::FScopeSetDebugSerializationFlags::~FScopeSetDebugSerializationFlags

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2298 · function

```
FArchive::FScopeSetDebugSerializationFlags::~FScopeSetDebugSerializationFlags()
```

Передаёт управление Ar.SetDebugSerializationFlags с аргументами  PreviousFlags. Сам вызов записан как отдельная инструкция.

AST · строки 2298–2302

```
2301 Вызывает Ar.SetDebugSerializationFlags( PreviousFlags)
```

<a id="sym-1228895"></a>

## FArchive::PushDebugDataString

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2315 · prototype

```
void FArchive::PushDebugDataString(const FName & DebugData)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202359)

Комментарий исходника

```
Debug stack storage if you want to add data to the archive for usage further down the serialization stack this should be used in conjunction with the FScopeAddDebugData struct
```

<a id="sym-1228896"></a>

## FArchive::PopDebugDataString

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2316 · function

```
void FArchive::PopDebugDataString()
```

AST · строки 2316–2316

```
2316 Пустое тело функции.
```

<a id="sym-1228897"></a>

## FArchive::FScopeAddDebugData::FScopeAddDebugData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2323 · prototype

```
FArchive::FScopeAddDebugData::FScopeAddDebugData(FArchive & InAr,const FName & DebugData)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202358)

<a id="sym-1228898"></a>

## FArchive::FScopeAddDebugData::~FScopeAddDebugData

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2325 · function

```
FArchive::FScopeAddDebugData::~FScopeAddDebugData()
```

Передаёт управление Ar.PopDebugDataString без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2325–2328

```
2327 Вызывает Ar.PopDebugDataString()
```

<a id="sym-1228899"></a>

## FArchive::FScopeSeekTo::FScopeSeekTo

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2336 · function

```
FArchive::FScopeSeekTo::FScopeSeekTo(FArchive & InAr,int64 InPos)
```

AST · строки 2336–2341

```
2337 Инициализирует — : Ar(InAr) , SavedPos(InAr.Tell())
2340 Вызывает Ar.Seek(InPos)
```

<a id="sym-1228900"></a>

## FArchive::FScopeSeekTo::~FScopeSeekTo

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2343 · function

```
FArchive::FScopeSeekTo::~FScopeSeekTo()
```

Передаёт управление Ar.Seek с аргументами SavedPos. Сам вызов записан как отдельная инструкция.

AST · строки 2343–2346

```
2345 Вызывает Ar.Seek(SavedPos)
```

<a id="sym-1228901"></a>

## FArchive::FScopeSeekTo::FScopeSeekTo

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2348 · prototype

```
FArchive::FScopeSeekTo::FScopeSeekTo(const FScopeSeekTo &)
```

Явное объявление · строки 2348–2348

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228902"></a>

## FArchive::FScopeSeekTo::operator =

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2349 · prototype

```
FScopeSeekTo & FArchive::FScopeSeekTo::operator =(const FScopeSeekTo &)
```

Явное объявление · строки 2349–2349

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1228903"></a>

## FArchive::PushFileRegionType

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2357 · function

```
void FArchive::PushFileRegionType(EFileRegionType Type)
```

AST · строки 2357–2357

```
2357 Пустое тело функции.
```

<a id="sym-1228904"></a>

## FArchive::PopFileRegionType

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2358 · function

```
void FArchive::PopFileRegionType()
```

AST · строки 2358–2358

```
2358 Пустое тело функции.
```

<a id="sym-1228905"></a>

## Arctor

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2389 · function

```
T Arctor(FArchive & Ar)
```

AST · строки 2389–2395

```
2391 Объявляет — T Tmp;
2392 Операция — Ar << Tmp
2394 Возвращает Tmp
```

<a id="sym-1228906"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2404 · function

```
FArchive & operator <<(FArchive & Ar,TEnumAsByte<TEnum> & Value)
```

Границы Ctags с фрагментами · строки 2404–2413

```
2406 Ветка препроцессора — #if DEVIRTUALIZE_FLinkerLoad_Serialize
2407   Если (!Ar.FastPathLoad<sizeof(Value)>(&Value))
2407     Операция — 
2410 Вызывает Ar.Serialize(&Value, 1)
2412 Возвращает Ar
```

<a id="sym-1228907"></a>

## operator <<

Source/Runtime/Core/Public/Serialization/Archive.h, строка 2425 · function

```
UE_FORCEINLINE_HINT FArchive & operator <<(FArchive & Ar,EnumType & Value)
```

Границы Ctags · строки 2425–2428

```
2427 Возвращает Ar << (__underlying_type(EnumType)&)Value
```

<a id="sym-1228908"></a>

## FArchiveCookData::FArchiveCookData

Source/Runtime/Core/Public/Serialization/ArchiveCookData.h, строка 16 · function

```
FArchiveCookData::FArchiveCookData(const ITargetPlatform & InTargetPlatform,FArchiveCookContext & InCookContext)
```

AST · строки 16–19

```
16 Инициализирует — : TargetPlatform(InTargetPlatform), CookContext(InCookContext)
19 Пустое тело функции.
```

<a id="sym-1228909"></a>

## FArchiveLoadCompressedProxy::FArchiveLoadCompressedProxy

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 22 · prototype

```
FArchiveLoadCompressedProxy::FArchiveLoadCompressedProxy(const TArray<uint8> & InCompressedData,FName CompressionFormat,ECompressionFlags InCompressionFlags=COMPRESS_NoFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1228910"></a>

## FArchiveLoadCompressedProxy::~FArchiveLoadCompressedProxy

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 25 · prototype

```
FArchiveLoadCompressedProxy::~FArchiveLoadCompressedProxy()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202435)

Комментарий исходника

```
Destructor, freeing temporary memory.
```

<a id="sym-1228911"></a>

## FArchiveLoadCompressedProxy::Serialize

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 34 · prototype

```
void FArchiveLoadCompressedProxy::Serialize(void * Data,int64 Count)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202437)

Комментарий исходника

```
Serializes data from archive. This function is called recursively and determines where to serialize
from and how to do so based on internal state.

@param	Data	Pointer to serialize to
@param	Count	Number of bytes to read
```

<a id="sym-1228912"></a>

## FArchiveLoadCompressedProxy::Seek

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 40 · prototype

```
void FArchiveLoadCompressedProxy::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202438)

Комментарий исходника

```
Seeks to the passed in position in the stream. This archive only supports forward seeking
and implements it by serializing data till it reaches the position.
```

<a id="sym-1228913"></a>

## FArchiveLoadCompressedProxy::Tell

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 45 · prototype

```
int64 FArchiveLoadCompressedProxy::Tell()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202439)

Комментарий исходника

```
@return current position in uncompressed stream in bytes.
```

<a id="sym-1228914"></a>

## FArchiveLoadCompressedProxy::DecompressMoreData

Source/Runtime/Core/Public/Serialization/ArchiveLoadCompressedProxy.h, строка 51 · prototype

```
void FArchiveLoadCompressedProxy::DecompressMoreData()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202436)

Комментарий исходника

```
Flushes tmp data to array.
```

<a id="sym-1228915"></a>

## FArchiveProxy::FArchiveProxy

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 26 · prototype

```
FArchiveProxy::FArchiveProxy(FArchive & InInnerArchive)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202440)

Комментарий исходника

```
Creates and initializes a new instance of the archive proxy.

@param InInnerArchive The inner archive to proxy.
```

<a id="sym-1228916"></a>

## FArchiveProxy::~FArchiveProxy

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 27 · prototype

```
FArchiveProxy::~FArchiveProxy()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202441)

<a id="sym-1228917"></a>

## FArchiveProxy::FArchiveProxy

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 30 · prototype

```
FArchiveProxy::FArchiveProxy(FArchiveProxy &&)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228918"></a>

## FArchiveProxy::FArchiveProxy

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 31 · prototype

```
FArchiveProxy::FArchiveProxy(const FArchiveProxy &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1228919"></a>

## FArchiveProxy::operator =

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 32 · prototype

```
FArchiveProxy & FArchiveProxy::operator =(FArchiveProxy &&)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1228920"></a>

## FArchiveProxy::operator =

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 33 · prototype

```
FArchiveProxy & FArchiveProxy::operator =(const FArchiveProxy &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1228921"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 35 · function

```
FArchive & FArchiveProxy::operator <<(FName & Value)
```

Границы Ctags · строки 35–39

```
37 Операция — InnerArchive << Value
38 Возвращает *this
```

<a id="sym-1228922"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 41 · function

```
FArchive & FArchiveProxy::operator <<(FText & Value)
```

Границы Ctags · строки 41–45

```
43 Операция — InnerArchive << Value
44 Возвращает *this
```

<a id="sym-1228923"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 47 · function

```
FArchive & FArchiveProxy::operator <<(UObject * & Value)
```

Границы Ctags · строки 47–51

```
49 Операция — InnerArchive << Value
50 Возвращает *this
```

<a id="sym-1228924"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 53 · function

```
FArchive & FArchiveProxy::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 53–57

```
55 Операция — InnerArchive << Value
56 Возвращает *this
```

<a id="sym-1228925"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 59 · function

```
FArchive & FArchiveProxy::operator <<(FLazyObjectPtr & Value)
```

Границы Ctags · строки 59–63

```
61 Операция — InnerArchive << Value
62 Возвращает *this
```

<a id="sym-1228926"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 65 · function

```
FArchive & FArchiveProxy::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 65–69

```
67 Операция — InnerArchive << Value
68 Возвращает *this
```

<a id="sym-1228927"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 71 · function

```
FArchive & FArchiveProxy::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 71–75

```
73 Операция — InnerArchive << Value
74 Возвращает *this
```

<a id="sym-1228928"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 77 · function

```
FArchive & FArchiveProxy::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 77–81

```
79 Операция — InnerArchive << Value
80 Возвращает *this
```

<a id="sym-1228929"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 83 · function

```
FArchive & FArchiveProxy::operator <<(FField * & Value)
```

Границы Ctags · строки 83–87

```
85 Операция — InnerArchive << Value
86 Возвращает *this
```

<a id="sym-1228930"></a>

## FArchiveProxy::operator <<

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 90 · function

```
FArchive & FArchiveProxy::operator <<(Verse::VCell * & Value)
```

Границы Ctags · строки 90–94

```
92 Операция — InnerArchive << Value
93 Возвращает *this
```

<a id="sym-1228931"></a>

## FArchiveProxy::Serialize

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 97 · function

```
void FArchiveProxy::Serialize(void * V,int64 Length)
```

Передаёт управление InnerArchive.Serialize с аргументами V, Length. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает InnerArchive.Serialize(V, Length)
```

<a id="sym-1228932"></a>

## FArchiveProxy::SerializeBits

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 102 · function

```
void FArchiveProxy::SerializeBits(void * Bits,int64 LengthBits)
```

Передаёт управление InnerArchive.SerializeBits с аргументами Bits, LengthBits. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает InnerArchive.SerializeBits(Bits, LengthBits)
```

<a id="sym-1228933"></a>

## FArchiveProxy::SerializeInt

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 107 · function

```
void FArchiveProxy::SerializeInt(uint32 & Value,uint32 Max)
```

Передаёт управление InnerArchive.SerializeInt с аргументами Value, Max. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает InnerArchive.SerializeInt(Value, Max)
```

<a id="sym-1228934"></a>

## FArchiveProxy::SerializeIntPacked

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 112 · function

```
void FArchiveProxy::SerializeIntPacked(uint32 & Value)
```

Передаёт управление InnerArchive.SerializeIntPacked с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает InnerArchive.SerializeIntPacked(Value)
```

<a id="sym-1228935"></a>

## FArchiveProxy::Preload

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 117 · function

```
void FArchiveProxy::Preload(UObject * Object)
```

Передаёт управление InnerArchive.Preload с аргументами Object. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает InnerArchive.Preload(Object)
```

<a id="sym-1228936"></a>

## FArchiveProxy::CountBytes

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 122 · function

```
void FArchiveProxy::CountBytes(SIZE_T InNum,SIZE_T InMax)
```

Передаёт управление InnerArchive.CountBytes с аргументами InNum, InMax. Сам вызов записан как отдельная инструкция.

AST · строки 122–125

```
124 Вызывает InnerArchive.CountBytes(InNum, InMax)
```

<a id="sym-1228937"></a>

## FArchiveProxy::GetArchiveName

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 127 · prototype

```
FString FArchiveProxy::GetArchiveName() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202377)

<a id="sym-1228938"></a>

## FArchiveProxy::GetLinker

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 129 · function

```
FLinker * FArchiveProxy::GetLinker()
```

Возвращает результат InnerArchive.GetLinker без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает InnerArchive.GetLinker()
```

<a id="sym-1228939"></a>

## FArchiveProxy::SetLocalizationNamespace

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 135 · prototype

```
void FArchiveProxy::SetLocalizationNamespace(const FString & InLocalizationNamespace)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202378)

<a id="sym-1228940"></a>

## FArchiveProxy::GetLocalizationNamespace

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 136 · prototype

```
FString FArchiveProxy::GetLocalizationNamespace() const
```

[Разбор связанной реализации](symbols-1203.md#sym-1202379)

<a id="sym-1228941"></a>

## FArchiveProxy::Tell

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 139 · function

```
int64 FArchiveProxy::Tell()
```

Возвращает результат InnerArchive.Tell без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает InnerArchive.Tell()
```

<a id="sym-1228942"></a>

## FArchiveProxy::TotalSize

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 144 · function

```
int64 FArchiveProxy::TotalSize()
```

Возвращает результат InnerArchive.TotalSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–147

```
146 Возвращает InnerArchive.TotalSize()
```

<a id="sym-1228943"></a>

## FArchiveProxy::AtEnd

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 149 · function

```
bool FArchiveProxy::AtEnd()
```

Возвращает результат InnerArchive.AtEnd без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает InnerArchive.AtEnd()
```

<a id="sym-1228944"></a>

## FArchiveProxy::Seek

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 154 · function

```
void FArchiveProxy::Seek(int64 InPos)
```

Передаёт управление InnerArchive.Seek с аргументами InPos. Сам вызов записан как отдельная инструкция.

AST · строки 154–157

```
156 Вызывает InnerArchive.Seek(InPos)
```

<a id="sym-1228945"></a>

## FArchiveProxy::AttachBulkData

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 159 · function

```
void FArchiveProxy::AttachBulkData(UObject * Owner,FBulkData * BulkData)
```

Передаёт управление InnerArchive.AttachBulkData с аргументами Owner, BulkData. Сам вызов записан как отдельная инструкция.

AST · строки 159–162

```
161 Вызывает InnerArchive.AttachBulkData(Owner, BulkData)
```

<a id="sym-1228946"></a>

## FArchiveProxy::DetachBulkData

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 164 · function

```
void FArchiveProxy::DetachBulkData(FBulkData * BulkData,bool bEnsureBulkDataIsLoaded)
```

Передаёт управление InnerArchive.DetachBulkData с аргументами BulkData, bEnsureBulkDataIsLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает InnerArchive.DetachBulkData(BulkData, bEnsureBulkDataIsLoaded)
```

<a id="sym-1228947"></a>

## FArchiveProxy::SerializeBulkData

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 169 · function

```
bool FArchiveProxy::SerializeBulkData(FBulkData & BulkData,const FBulkDataSerializationParams & Params)
```

Возвращает результат InnerArchive.SerializeBulkData с аргументами BulkData, Params. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает InnerArchive.SerializeBulkData(BulkData, Params)
```

<a id="sym-1228948"></a>

## FArchiveProxy::Precache

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 174 · function

```
bool FArchiveProxy::Precache(int64 PrecacheOffset,int64 PrecacheSize)
```

Возвращает результат InnerArchive.Precache с аргументами PrecacheOffset, PrecacheSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает InnerArchive.Precache(PrecacheOffset, PrecacheSize)
```

<a id="sym-1228949"></a>

## FArchiveProxy::SetCompressionMap

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 179 · function

```
bool FArchiveProxy::SetCompressionMap(TArray<FCompressedChunk> * CompressedChunks,ECompressionFlags CompressionFlags)
```

Возвращает результат InnerArchive.SetCompressionMap с аргументами CompressedChunks, CompressionFlags. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает InnerArchive.SetCompressionMap(CompressedChunks, CompressionFlags)
```

<a id="sym-1228950"></a>

## FArchiveProxy::Flush

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 184 · function

```
void FArchiveProxy::Flush()
```

Передаёт управление InnerArchive.Flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает InnerArchive.Flush()
```

<a id="sym-1228951"></a>

## FArchiveProxy::Close

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 189 · function

```
bool FArchiveProxy::Close()
```

Возвращает результат InnerArchive.Close без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает InnerArchive.Close()
```

<a id="sym-1228952"></a>

## FArchiveProxy::MarkScriptSerializationStart

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 194 · function

```
void FArchiveProxy::MarkScriptSerializationStart(const UObject * Obj)
```

Передаёт управление InnerArchive.MarkScriptSerializationStart с аргументами Obj. Сам вызов записан как отдельная инструкция.

AST · строки 194–197

```
196 Вызывает InnerArchive.MarkScriptSerializationStart(Obj)
```

<a id="sym-1228953"></a>

## FArchiveProxy::MarkScriptSerializationEnd

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 199 · function

```
void FArchiveProxy::MarkScriptSerializationEnd(const UObject * Obj)
```

Передаёт управление InnerArchive.MarkScriptSerializationEnd с аргументами Obj. Сам вызов записан как отдельная инструкция.

AST · строки 199–202

```
201 Вызывает InnerArchive.MarkScriptSerializationEnd(Obj)
```

<a id="sym-1228954"></a>

## FArchiveProxy::GetCustomVersions

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 204 · function

```
const FCustomVersionContainer & FArchiveProxy::GetCustomVersions() const
```

Возвращает результат InnerArchive.GetCustomVersions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 204–207

```
206 Возвращает InnerArchive.GetCustomVersions()
```

<a id="sym-1228955"></a>

## FArchiveProxy::SetCustomVersions

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 209 · function

```
void FArchiveProxy::SetCustomVersions(const FCustomVersionContainer & NewVersions)
```

Передаёт управление InnerArchive.SetCustomVersions с аргументами NewVersions. Сам вызов записан как отдельная инструкция.

AST · строки 209–212

```
211 Вызывает InnerArchive.SetCustomVersions(NewVersions)
```

<a id="sym-1228956"></a>

## FArchiveProxy::ResetCustomVersions

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 214 · function

```
void FArchiveProxy::ResetCustomVersions()
```

Передаёт управление InnerArchive.ResetCustomVersions без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 214–217

```
216 Вызывает InnerArchive.ResetCustomVersions()
```

<a id="sym-1228957"></a>

## FArchiveProxy::MarkSearchableName

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 219 · function

```
void FArchiveProxy::MarkSearchableName(const TObjectPtr<const UObject> & TypeObject,const FName & ValueName) const
```

Передаёт управление InnerArchive.MarkSearchableName с аргументами TypeObject, ValueName. Сам вызов записан как отдельная инструкция.

AST · строки 219–222

```
221 Вызывает InnerArchive.MarkSearchableName(TypeObject, ValueName)
```

<a id="sym-1228958"></a>

## FArchiveProxy::GetArchetypeFromLoader

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 224 · function

```
UObject * FArchiveProxy::GetArchetypeFromLoader(const UObject * Obj)
```

Возвращает результат InnerArchive.GetArchetypeFromLoader с аргументами Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–227

```
226 Возвращает InnerArchive.GetArchetypeFromLoader(Obj)
```

<a id="sym-1228959"></a>

## FArchiveProxy::AttachExternalReadDependency

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 229 · function

```
bool FArchiveProxy::AttachExternalReadDependency(FExternalReadCallback & ReadCallback)
```

Возвращает результат InnerArchive.AttachExternalReadDependency с аргументами ReadCallback. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–232

```
231 Возвращает InnerArchive.AttachExternalReadDependency(ReadCallback)
```

<a id="sym-1228960"></a>

## FArchiveProxy::ShouldSkipProperty

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 234 · function

```
bool FArchiveProxy::ShouldSkipProperty(const FProperty * InProperty) const
```

Возвращает результат InnerArchive.ShouldSkipProperty с аргументами InProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 234–237

```
236 Возвращает InnerArchive.ShouldSkipProperty(InProperty)
```

<a id="sym-1228961"></a>

## FArchiveProxy::UseToResolveEnumerators

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 239 · function

```
bool FArchiveProxy::UseToResolveEnumerators() const
```

Возвращает результат InnerArchive.UseToResolveEnumerators без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 239–242

```
241 Возвращает InnerArchive.UseToResolveEnumerators()
```

<a id="sym-1228962"></a>

## FArchiveProxy::FlushCache

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 244 · function

```
void FArchiveProxy::FlushCache()
```

Передаёт управление InnerArchive.FlushCache без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 244–247

```
246 Вызывает InnerArchive.FlushCache()
```

<a id="sym-1228963"></a>

## FArchiveProxy::ForceBlueprintFinalization

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 249 · function

```
void FArchiveProxy::ForceBlueprintFinalization()
```

Передаёт управление InnerArchive.ForceBlueprintFinalization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 249–252

```
251 Вызывает InnerArchive.ForceBlueprintFinalization()
```

<a id="sym-1228964"></a>

## FArchiveProxy::SetDebugSerializationFlags

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 254 · function

```
void FArchiveProxy::SetDebugSerializationFlags(uint32 InCustomFlags)
```

AST · строки 254–258

```
256 Вызывает FArchive::SetDebugSerializationFlags(InCustomFlags)
257 Вызывает InnerArchive.SetDebugSerializationFlags(InCustomFlags)
```

<a id="sym-1228965"></a>

## FArchiveProxy::SetFilterEditorOnly

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 260 · function

```
void FArchiveProxy::SetFilterEditorOnly(bool InFilterEditorOnly)
```

AST · строки 260–264

```
262 Вызывает FArchive::SetFilterEditorOnly(InFilterEditorOnly)
263 Вызывает InnerArchive.SetFilterEditorOnly(InFilterEditorOnly)
```

<a id="sym-1228966"></a>

## FArchiveProxy::PushDebugDataString

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 267 · function

```
void FArchiveProxy::PushDebugDataString(const FName & DebugData)
```

Передаёт управление InnerArchive.PushDebugDataString с аргументами DebugData. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает InnerArchive.PushDebugDataString(DebugData)
```

<a id="sym-1228967"></a>

## FArchiveProxy::PopDebugDataString

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 271 · function

```
void FArchiveProxy::PopDebugDataString()
```

Передаёт управление InnerArchive.PopDebugDataString без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 271–274

```
273 Вызывает InnerArchive.PopDebugDataString()
```

<a id="sym-1228968"></a>

## FArchiveProxy::SetSerializedProperty

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 277 · function

```
void FArchiveProxy::SetSerializedProperty(FProperty * InProperty)
```

AST · строки 277–281

```
279 Вызывает FArchive::SetSerializedProperty(InProperty)
280 Вызывает InnerArchive.SetSerializedProperty(InProperty)
```

<a id="sym-1228969"></a>

## FArchiveProxy::SetSerializedPropertyChain

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 283 · function

```
void FArchiveProxy::SetSerializedPropertyChain(const FArchiveSerializedPropertyChain * InSerializedPropertyChain,class FProperty * InSerializedPropertyOverride=nullptr)
```

AST · строки 283–287

```
285 Вызывает FArchive::SetSerializedPropertyChain(InSerializedPropertyChain, InSerializedPropertyOverride)
286 Вызывает InnerArchive.SetSerializedPropertyChain(InSerializedPropertyChain, InSerializedPropertyOverride)
```

<a id="sym-1228970"></a>

## FArchiveProxy::PushSerializedProperty

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 290 · function

```
void FArchiveProxy::PushSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 290–294

```
292 Вызывает FArchive::PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
293 Вызывает InnerArchive.PushSerializedProperty(InProperty, bIsEditorOnlyProperty)
```

<a id="sym-1228971"></a>

## FArchiveProxy::PopSerializedProperty

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 296 · function

```
void FArchiveProxy::PopSerializedProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST · строки 296–300

```
298 Вызывает FArchive::PopSerializedProperty(InProperty, bIsEditorOnlyProperty)
299 Вызывает InnerArchive.PopSerializedProperty(InProperty, bIsEditorOnlyProperty)
```

<a id="sym-1228972"></a>

## FArchiveProxy::IsEditorOnlyPropertyOnTheStack

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 303 · function

```
UE_FORCEINLINE_HINT bool FArchiveProxy::IsEditorOnlyPropertyOnTheStack() const
```

Возвращает результат InnerArchive.IsEditorOnlyPropertyOnTheStack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает InnerArchive.IsEditorOnlyPropertyOnTheStack()
```

<a id="sym-1228973"></a>

## FArchiveProxy::IsProxyOf

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 309 · function

```
UE_FORCEINLINE_HINT bool FArchiveProxy::IsProxyOf(FArchive * InOther) const
```

AST · строки 309–312

```
311 Возвращает InOther == this || InOther == &InnerArchive || InnerArchive.IsProxyOf(InOther)
```

<a id="sym-1228974"></a>

## FArchiveProxy::GetCacheableArchive

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 314 · function

```
FArchive * FArchiveProxy::GetCacheableArchive()
```

Возвращает результат InnerArchive.GetCacheableArchive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает InnerArchive.GetCacheableArchive()
```

<a id="sym-1228975"></a>

## FArchiveProxy::GetInnermostState

Source/Runtime/Core/Public/Serialization/ArchiveProxy.h, строка 319 · function

```
::FArchiveState & FArchiveProxy::GetInnermostState()
```

Возвращает результат InnerArchive.GetInnermostState без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 319–322

```
321 Возвращает InnerArchive.GetInnermostState()
```

<a id="sym-1228976"></a>

## FArchiveSaveCompressedProxy::FArchiveSaveCompressedProxy

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 28 · prototype

```
FArchiveSaveCompressedProxy::FArchiveSaveCompressedProxy(TArray<uint8> & InCompressedData,FName InCompressionFormat,ECompressionFlags InCompressionFlags=COMPRESS_None)
```

Комментарий исходника

```
Constructor, initializing all member variables and allocating temp memory.

@param	InCompressedData [ref]	Array of bytes that is going to hold compressed data
@param	InCompressionFormat		Compression format to use
```

<a id="sym-1228977"></a>

## FArchiveSaveCompressedProxy::~FArchiveSaveCompressedProxy

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 31 · prototype

```
FArchiveSaveCompressedProxy::~FArchiveSaveCompressedProxy()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202443)

Комментарий исходника

```
Destructor, flushing array if needed. Also frees temporary memory.
```

<a id="sym-1228978"></a>

## FArchiveSaveCompressedProxy::Flush

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 36 · prototype

```
void FArchiveSaveCompressedProxy::Flush()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202444)

Комментарий исходника

```
Flushes tmp data to array.
```

<a id="sym-1228979"></a>

## FArchiveSaveCompressedProxy::Serialize

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 45 · prototype

```
void FArchiveSaveCompressedProxy::Serialize(void * Data,int64 Count)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202445)

Комментарий исходника

```
Serializes data to archive. This function is called recursively and determines where to serialize
to and how to do so based on internal state.

@param	Data	Pointer to serialize to
@param	Count	Number of bytes to read
```

<a id="sym-1228980"></a>

## FArchiveSaveCompressedProxy::Seek

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 52 · prototype

```
void FArchiveSaveCompressedProxy::Seek(int64 InPos)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202446)

Комментарий исходника

```
Seeking is only implemented internally for writing out compressed data and asserts otherwise.

@param	InPos	Position to seek to
```

<a id="sym-1228981"></a>

## FArchiveSaveCompressedProxy::Tell

Source/Runtime/Core/Public/Serialization/ArchiveSaveCompressedProxy.h, строка 57 · prototype

```
int64 FArchiveSaveCompressedProxy::Tell()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202447)

Комментарий исходника

```
@return current position in uncompressed stream in bytes.
```

<a id="sym-1228982"></a>

## FArchiveSavePackageData::FArchiveSavePackageData

Source/Runtime/Core/Public/Serialization/ArchiveSavePackageData.h, строка 12 · function

```
FArchiveSavePackageData::FArchiveSavePackageData(FObjectSavePackageSerializeContext & InSavePackageContext,const ITargetPlatform * InTargetPlatform,FArchiveCookContext * InCookContext)
```

AST · строки 12–19

```
14 Инициализирует — : SavePackageContext(InSavePackageContext) , TargetPlatform(InTargetPlatform) , CookContext(InCookContext)
17 Пустое тело функции.
```

<a id="sym-1228983"></a>

## FArchiveSerializedPropertyChain::FArchiveSerializedPropertyChain

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 24 · function

```
FArchiveSerializedPropertyChain::FArchiveSerializedPropertyChain()
```

AST · строки 24–31

```
25 Инициализирует — : SerializedPropertyChainUpdateCount(0) #if WITH_EDITORONLY_DATA , EditorOnlyPropertyStack(0) , UnknownPropertyStack(0)
30 Пустое тело функции.
```

<a id="sym-1228984"></a>

## FArchiveSerializedPropertyChain::PushProperty

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 39 · function

```
void FArchiveSerializedPropertyChain::PushProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST с фрагментами · строки 39–58

```
41 Вызывает check(InProperty)
42 Вызывает SerializedPropertyChain.Push(InProperty)
44 Вызывает IncrementUpdateCount()
46 Ветка препроцессора — #if WITH_EDITORONLY_DATA
47   Если (bIsEditorOnlyProperty)
49     Операция — ++EditorOnlyPropertyStack
51   Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS if (UE::IDOHelpers::GIsUnknownPropertyFunc.IsSet() && UE::IDOHelpers::GIsUnknownPropertyFunc(InProperty))
54   Операция — ++UnknownPropertyStack
56   Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1228985"></a>

## FArchiveSerializedPropertyChain::PopProperty

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 66 · function

```
void FArchiveSerializedPropertyChain::PopProperty(class FProperty * InProperty,const bool bIsEditorOnlyProperty)
```

AST с фрагментами · строки 66–87

```
68 Вызывает check(InProperty)
69 Вызывает check(SerializedPropertyChain.Num() > 0 && SerializedPropertyChain.Last() == InProperty)
70 Вызывает SerializedPropertyChain.Pop(EAllowShrinking::No)
72 Вызывает IncrementUpdateCount()
74 Ветка препроцессора — #if WITH_EDITORONLY_DATA
75   Если (bIsEditorOnlyProperty)
77     Операция — --EditorOnlyPropertyStack
78     Вызывает check(EditorOnlyPropertyStack >= 0)
80   Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS if (UE::IDOHelpers::GIsUnknownPropertyFunc.IsSet() && UE::IDOHelpers::GIsUnknownPropertyFunc(InProperty))
83   Операция — --UnknownPropertyStack
85   Операция — PRAGMA_ENABLE_INTERNAL_WARNINGS
```

<a id="sym-1228986"></a>

## FArchiveSerializedPropertyChain::GetPropertyFromStack

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 93 · function

```
class:FProperty * FArchiveSerializedPropertyChain::GetPropertyFromStack(const int32 InStackIndex) const
```

Возвращает результат SerializedPropertyChain.Last с аргументами InStackIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает SerializedPropertyChain.Last(InStackIndex)
```

<a id="sym-1228987"></a>

## FArchiveSerializedPropertyChain::GetPropertyFromRoot

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 102 · function

```
class:FProperty * FArchiveSerializedPropertyChain::GetPropertyFromRoot(const int32 InRootIndex) const
```

Возвращает результат индексирования SerializedPropertyChain значением InRootIndex. Проверка допустимости индекса внутри оператора [] зависит от типа SerializedPropertyChain.

AST · строки 102–105

```
104 Возвращает SerializedPropertyChain[InRootIndex]
```

<a id="sym-1228988"></a>

## FArchiveSerializedPropertyChain::GetNumProperties

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 110 · function

```
int32 FArchiveSerializedPropertyChain::GetNumProperties() const
```

Возвращает результат SerializedPropertyChain.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает SerializedPropertyChain.Num()
```

<a id="sym-1228989"></a>

## FArchiveSerializedPropertyChain::GetUpdateCount

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 118 · function

```
uint32 FArchiveSerializedPropertyChain::GetUpdateCount() const
```

AST · строки 118–121

```
120 Возвращает SerializedPropertyChainUpdateCount
```

<a id="sym-1228990"></a>

## FArchiveSerializedPropertyChain::HasEditorOnlyProperty

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 126 · function

```
bool FArchiveSerializedPropertyChain::HasEditorOnlyProperty() const
```

AST · строки 126–133

```
128 Ветка препроцессора — #if WITH_EDITORONLY_DATA
129   Возвращает EditorOnlyPropertyStack > 0
130   Ветка препроцессора — #else
131     Возвращает false
```

<a id="sym-1228991"></a>

## FArchiveSerializedPropertyChain::HasUnknownProperty

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 138 · function

```
bool FArchiveSerializedPropertyChain::HasUnknownProperty() const
```

AST с фрагментами · строки 138–148

```
140 Ветка препроцессора — #if WITH_EDITORONLY_DATA
141   Объявляет — PRAGMA_DISABLE_INTERNAL_WARNINGS checkf(UE::IDOHelpers::GIsUnknownPropertyFunc.IsSet(), TEXT("There was no function pointer provided to retrieve this information, so the result will not be correctly returned."))
143   Объявляет — PRAGMA_ENABLE_INTERNAL_WARNINGS return UnknownPropertyStack > 0;
145   Ветка препроцессора — #else // WITH_EDITORONLY_DATA
146     Возвращает false
```

<a id="sym-1228992"></a>

## FArchiveSerializedPropertyChain::GetRootIterator

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 150 · function

```
UE_FORCEINLINE_HINT TArray<class FProperty *,TInlineAllocator<8>>::TConstIterator FArchiveSerializedPropertyChain::GetRootIterator() const
```

Возвращает результат SerializedPropertyChain.CreateConstIterator без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–153

```
152 Возвращает SerializedPropertyChain.CreateConstIterator()
```

<a id="sym-1228993"></a>

## FArchiveSerializedPropertyChain::IncrementUpdateCount

Source/Runtime/Core/Public/Serialization/ArchiveSerializedPropertyChain.h, строка 155 · function

```
void FArchiveSerializedPropertyChain::IncrementUpdateCount()
```

AST · строки 155–158

```
157 Цикл с условием — while (++SerializedPropertyChainUpdateCount == 0)
```

<a id="sym-1228994"></a>

## FArrayReader::FArrayReader

Source/Runtime/Core/Public/Serialization/ArrayReader.h, строка 14 · function

```
FArrayReader::FArrayReader(bool bIsPersistent=false)
```

AST · строки 14–18

```
16 Вызывает this->SetIsLoading(true)
17 Вызывает this->SetIsPersistent(bIsPersistent)
```

<a id="sym-1228995"></a>

## FArrayReader::GetArchiveName

Source/Runtime/Core/Public/Serialization/ArrayReader.h, строка 26 · function

```
FString FArrayReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArrayReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–26

```
26 Возвращает TEXT("FArrayReader")
```

<a id="sym-1228996"></a>

## FArrayReader::TotalSize

Source/Runtime/Core/Public/Serialization/ArrayReader.h, строка 28 · function

```
int64 FArrayReader::TotalSize()
```

AST · строки 28–31

```
30 Возвращает (int64)Num()
```

<a id="sym-1228997"></a>

## FArrayReader::Serialize

Source/Runtime/Core/Public/Serialization/ArrayReader.h, строка 33 · function

```
void FArrayReader::Serialize(void * Data,int64 Count)
```

AST · строки 33–48

```
35 Если (Count && !IsError())
38   Если (Offset + Count <= Num())
40     Вызывает FMemory::Memcpy(Data, &((*this)[(int32)Offset]), Count)
41     Обновляет Offset операцией += с Count
43   Иначе
45     Вызывает SetError()
```

<a id="sym-1228998"></a>

## FBitArchive::FBitArchive

Source/Runtime/Core/Public/Serialization/BitArchive.h, строка 18 · prototype

```
FBitArchive::FBitArchive()
```

[Разбор связанной реализации](symbols-1203.md#sym-1202448)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1228999"></a>

## FBitArchive::SerializeBitsWithOffset

Source/Runtime/Core/Public/Serialization/BitArchive.h, строка 20 · prototype

```
void FBitArchive::SerializeBitsWithOffset(void * Src,int32 SourceBit,int64 LengthBits)
```

Явное объявление · строки 20–20

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1229000"></a>

## appBitsCpy

Source/Runtime/Core/Public/Serialization/BitReader.h, строка 13 · prototype

```
void appBitsCpy(uint8 * Dest,int32 DestBit,uint8 * Src,int32 SrcBit,int32 BitCount)
```

[Разбор связанной реализации](symbols-1203.md#sym-1202449)

