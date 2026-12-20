# Записи 1231001–1232000

[По модулям](README.md) · [Предыдущий том](symbols-1231.md) · [Следующий том](symbols-1233.md)

<a id="sym-1231001"></a>

## TStatMessage::TStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 848 · function

```
TStatMessage::TStatMessage(const FStatMessage & Other)
```

AST · строки 848–854

```
849 Инициализирует — : NameAndInfo(Other.NameAndInfo)
852 Вызывает NameAndInfo.SetField<EStatDataType>(EStatDataType::ST_None)
853 Вызывает Clear()
```

<a id="sym-1231002"></a>

## TStatMessage::operator =

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 857 · function

```
TStatMessage & TStatMessage::operator =(const FStatMessage & Other)
```

Границы Ctags · строки 857–864

```
859 Записывает в NameAndInfo значение Other.NameAndInfo
861 Вызывает NameAndInfo.SetField<EStatDataType>(EStatDataType::ST_None)
862 Вызывает Clear()
863 Возвращает *this
```

<a id="sym-1231003"></a>

## TStatMessage::FixStatData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 867 · function

```
void TStatMessage::FixStatData(const EStatDataType::Type NewType)
```

AST · строки 867–906

```
869 Объявляет — const EStatDataType::Type OldType = NameAndInfo.GetField<EStatDataType>();
870 Если (OldType != NewType)
873   Если (OldType == EStatDataType::ST_int64 && NewType == EStatDataType::ST_double)
876     Объявляет — int64 OldValues[TEnum::Num];
877     Цикл — for (int32 FieldIndex = 0; FieldIndex < EnumCount; ++FieldIndex)
879       Записывает в OldValues[FieldIndex] значение GetValue_int64((typename TEnum::Type)FieldIndex)
883     Вызывает NameAndInfo.SetField<EStatDataType>(NewType)
884     Цикл — for (int32 FieldIndex = 0; FieldIndex < EnumCount; ++FieldIndex)
886       Записывает в GetValue_double((typename TEnum::Type)FieldIndex) значение (double)OldValues[FieldIndex]
889   Иначе
889     Если (OldType == EStatDataType::ST_double && NewType == EStatDataType::ST_int64)
892       Объявляет — double OldValues[TEnum::Num];
893       Цикл — for (int32 FieldIndex = 0; FieldIndex < EnumCount; ++FieldIndex)
895         Записывает в OldValues[FieldIndex] значение GetValue_double((typename TEnum::Type)FieldIndex)
899       Вызывает NameAndInfo.SetField<EStatDataType>(NewType)
900       Цикл — for (int32 FieldIndex = 0; FieldIndex < EnumCount; ++FieldIndex)
902         Записывает в GetValue_int64((typename TEnum::Type)FieldIndex) значение (int64)OldValues[FieldIndex]
```

<a id="sym-1231004"></a>

## TStatMessage::Clear

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 911 · function

```
void TStatMessage::Clear()
```

AST · строки 911–919

```
913 Операция — static_assert(sizeof(uint64) == DATA_SIZE / EnumCount, "Bad clear.");
915 Цикл — for (int32 FieldIndex = 0; FieldIndex < EnumCount; ++FieldIndex)
917   Записывает в *((int64*)&StatData + FieldIndex) значение 0
```

<a id="sym-1231005"></a>

## TStatMessage::GetValue_int64

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 924 · function

```
int64 & TStatMessage::GetValue_int64(typename TEnum::Type Index)
```

Границы Ctags · строки 924–931

```
926 Операция — static_assert(sizeof(int64) <= DATA_SIZE && alignof(int64) <= DATA_ALIGN, "Bad data for stat message.");
927 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
928 Вызывает checkStats(Index < EnumCount)
929 Объявляет — int64& Value = *((int64*)&StatData + (uint32)Index);
930 Возвращает Value
```

<a id="sym-1231006"></a>

## TStatMessage::GetValue_int64

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 932 · function

```
int64 TStatMessage::GetValue_int64(typename TEnum::Type Index) const
```

AST · строки 932–938

```
934 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
935 Вызывает checkStats(Index < EnumCount)
936 Объявляет — const int64 Value = *((int64*)&StatData + (uint32)Index);
937 Возвращает Value
```

<a id="sym-1231007"></a>

## TStatMessage::GetValue_Duration

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 940 · function

```
int64 TStatMessage::GetValue_Duration(typename TEnum::Type Index) const
```

AST · строки 940–951

```
942 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
943 Вызывает checkStats(Index < EnumCount)
944 Если (NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration))
946   Объявляет — const uint32 Value = FromPackedCallCountDuration_Duration(*((int64 const*)&StatData + (uint32)Index));
947   Возвращает Value
949 Объявляет — const int64 Value = *((int64 const*)&StatData + (uint32)Index);
950 Возвращает Value
```

<a id="sym-1231008"></a>

## TStatMessage::GetValue_CallCount

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 953 · function

```
uint32 TStatMessage::GetValue_CallCount(typename TEnum::Type Index) const
```

AST · строки 953–959

```
955 Вызывает checkStats(NameAndInfo.GetFlag(EStatMetaFlags::IsPackedCCAndDuration) && NameAndInfo.GetFlag(EStatMetaFlags::IsCycle) && NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_int64)
956 Вызывает checkStats(Index < EnumCount)
957 Объявляет — const uint32 Value = FromPackedCallCountDuration_CallCount(*((int64 const*)&StatData + (uint32)Index));
958 Возвращает Value
```

<a id="sym-1231009"></a>

## TStatMessage::GetValue_double

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 961 · function

```
double & TStatMessage::GetValue_double(typename TEnum::Type Index)
```

Границы Ctags · строки 961–968

```
963 Операция — static_assert(sizeof(double) <= DATA_SIZE && alignof(double) <= DATA_ALIGN, "Bad data for stat message.");
964 Вызывает checkStats(Index < EnumCount)
965 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
966 Объявляет — double& Value = *((double*)&StatData + (uint32)Index);
967 Возвращает Value
```

<a id="sym-1231010"></a>

## TStatMessage::GetValue_double

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 970 · function

```
double TStatMessage::GetValue_double(typename TEnum::Type Index) const
```

AST · строки 970–976

```
972 Вызывает checkStats(NameAndInfo.GetField<EStatDataType>() == EStatDataType::ST_double)
973 Вызывает checkStats(Index < EnumCount)
974 Объявляет — const double Value = *((double const*)&StatData + (uint32)Index);
975 Возвращает Value
```

<a id="sym-1231011"></a>

## TStatMessage::GetShortName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 978 · function

```
UE_FORCEINLINE_HINT FName TStatMessage::GetShortName() const
```

Возвращает результат NameAndInfo.GetShortName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает NameAndInfo.GetShortName()
```

<a id="sym-1231012"></a>

## TStatMessage::GetDescription

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 983 · function

```
UE_FORCEINLINE_HINT FString TStatMessage::GetDescription() const
```

Возвращает результат NameAndInfo.GetDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 983–986

```
985 Возвращает NameAndInfo.GetDescription()
```

<a id="sym-1231013"></a>

## FStatPacket::FStatPacket

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1057 · function

```
FStatPacket::FStatPacket(EThreadType::Type InThreadType=EThreadType::Invalid)
```

AST · строки 1057–1060

```
1058 Инициализирует — : ThreadType(InThreadType)
1059 Пустое тело функции.
```

<a id="sym-1231014"></a>

## FStatPacket::FStatPacket

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1063 · function

```
FStatPacket::FStatPacket(FStatPacket const & Other)
```

AST · строки 1063–1070

```
1064 Инициализирует — : Frame(Other.Frame) , ThreadId(Other.ThreadId) , ThreadType(Other.ThreadType) , bBrokenCallstacks(false) , StatMessagesPresize(Other.StatMessagesPresize)
1069 Пустое тело функции.
```

<a id="sym-1231015"></a>

## FStatPacket::SetThreadProperties

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1073 · function

```
void FStatPacket::SetThreadProperties()
```

AST с фрагментами · строки 1073–1090

```
1075 Записывает в ThreadId значение FPlatformTLS::GetCurrentThreadId()
1076 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (ThreadId == GGameThreadId)
1079 Записывает в ThreadType значение EThreadType::Game
1081 Объявляет — else if (ThreadId == GRenderThreadId)
1083 Записывает в ThreadType значение EThreadType::Renderer
1085 Операция — else { ThreadType = EThreadType::Other
```

<a id="sym-1231016"></a>

## FStatPacket::AssignFrame

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1092 · function

```
void FStatPacket::AssignFrame(int64 InFrame)
```

Выполняет присваивание Frame из InFrame. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1092–1095

```
1094 Записывает в Frame значение InFrame
```

<a id="sym-1231017"></a>

## FStatMessageLock::FStatMessageLock

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1101 · function

```
FStatMessageLock::FStatMessageLock(int32 & InMessageScope)
```

AST · строки 1101–1105

```
1102 Инициализирует — : MessageScope(InMessageScope)
1104 Операция — MessageScope++
```

<a id="sym-1231018"></a>

## FStatMessageLock::~FStatMessageLock

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1107 · function

```
FStatMessageLock::~FStatMessageLock()
```

AST · строки 1107–1110

```
1109 Операция — MessageScope--
```

<a id="sym-1231019"></a>

## FThreadStatsPool::FThreadStatsPool

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1125 · prototype

```
FThreadStatsPool::FThreadStatsPool()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203273)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1231020"></a>

## FThreadStatsPool::Get

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1128 · prototype

```
FThreadStatsPool & FThreadStatsPool::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203274)

Комментарий исходника

```
Singleton accessor.
```

<a id="sym-1231021"></a>

## FThreadStatsPool::GetFromPool

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1131 · prototype

```
FThreadStats * FThreadStatsPool::GetFromPool()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203275)

Комментарий исходника

```
Gets an instance from the pool and call the default constructor on it.
```

<a id="sym-1231022"></a>

## FThreadStatsPool::ReturnToPool

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1134 · prototype

```
void FThreadStatsPool::ReturnToPool(FThreadStats * Instance)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203276)

Комментарий исходника

```
Return an instance to the pool.
```

<a id="sym-1231023"></a>

## FThreadStats::SendMessage_Async

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1187 · prototype

```
void FThreadStats::SendMessage_Async(FStatPacket * ToSend)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203281)

<a id="sym-1231024"></a>

## FThreadStats::FThreadStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1191 · prototype

```
FThreadStats::FThreadStats(EThreadType::Type InThreadType=EThreadType::Invalid)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203277)

Комментарий исходника

```
Gathers information about the current thread and sets up the TLS value. *
```

<a id="sym-1231025"></a>

## FThreadStats::GetThreadStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1195 · function

```
FThreadStats * FThreadStats::GetThreadStats()
```

AST · строки 1195–1203

```
1197 Объявляет — FThreadStats* Stats = (FThreadStats*)FPlatformTLS::GetTlsValue(TlsSlot);
1198 Если (!Stats)
1200   Записывает в Stats значение FThreadStatsPool::Get().GetFromPool()
1202 Возвращает Stats
```

<a id="sym-1231026"></a>

## FThreadStats::CheckEnable

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1206 · prototype

```
void FThreadStats::CheckEnable()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203278)

Комментарий исходника

```
This should be called when conditions have changed such that stat collection may now be enabled or not *
```

<a id="sym-1231027"></a>

## FThreadStats::DetectAndUpdateCurrentGameFrame

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1213 · prototype

```
bool FThreadStats::DetectAndUpdateCurrentGameFrame()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203279)

Комментарий исходника

```
Checks if the game frame has changed and updates the current game frame.
Used by the flushing mechanism to optimize the memory usage, only valid for packets from other threads.
@return true, if the frame has changed
```

<a id="sym-1231028"></a>

## FThreadStats::UpdateExplicitFlush

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1216 · function

```
void FThreadStats::UpdateExplicitFlush()
```

AST · строки 1216–1224

```
1218 Если (Packet.ThreadType != EThreadType::Other && bSawExplicitFlush)
1220   Записывает в bSawExplicitFlush значение false
1221   Записывает в bWaitForExplicitFlush значение 1
1222   Операция — ScopeCount++
```

<a id="sym-1231029"></a>

## FThreadStats::Flush

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1227 · prototype

```
void FThreadStats::Flush(bool bHasBrokenCallstacks=false,bool bForceFlush=false)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203280)

Комментарий исходника

```
Send any outstanding packets to the stats thread. *
```

<a id="sym-1231030"></a>

## FThreadStats::FlushRegularStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1230 · prototype

```
void FThreadStats::FlushRegularStats(bool bHasBrokenCallstacks,bool bForceFlush)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203284)

Комментарий исходника

```
Flushes the regular stats, the realtime stats.
```

<a id="sym-1231031"></a>

## FThreadStats::FlushRawStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1233 · prototype

```
void FThreadStats::FlushRawStats(bool bHasBrokenCallstacks=false,bool bForceFlush=false)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203285)

Комментарий исходника

```
Flushes the raw stats, low memory and performance overhead, but not realtime.
```

<a id="sym-1231032"></a>

## FThreadStats::CheckForCollectingStartupStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1236 · prototype

```
void FThreadStats::CheckForCollectingStartupStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203286)

Комментарий исходника

```
Checks the command line whether we want to enable collecting startup stats.
```

<a id="sym-1231033"></a>

## FThreadStats::AddStatMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1239 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FThreadStats::AddStatMessage(const FStatMessage & StatMessage)
```

AST · строки 1239–1244

```
1241 Вызывает LLM_SCOPE(ELLMTag::Stats)
1242 Объявляет — FStatMessageLock MessageLock(MemoryMessageScope);
1243 Вызывает Packet.StatMessages.AddElement(StatMessage)
```

<a id="sym-1231034"></a>

## FThreadStats::AddMessageInner

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1249 · function

```
void FThreadStats::AddMessageInner(FName InStatName,EStatOperation::Type InStatOperation,TValue Value,bool bIsCycle=false)
```

AST · строки 1249–1271

```
1251 Вызывает AddStatMessage(FStatMessage(InStatName, InStatOperation, Value, bIsCycle))
1253 Если (std::is_same_v<std::decay_t<TValue>, double> || std::is_same_v<std::decay_t<TValue>, int64>)
1255   Выбор ветви — switch (InStatOperation)
1257     Ветка EStatOperation::Set
1257       Вызывает TRACE_STAT_SET(InStatName, Value)
1257       Выходит из ближайшего цикла или switch — break;
1258     Ветка EStatOperation::Add
1258       Вызывает TRACE_STAT_ADD(InStatName, Value)
1258       Выходит из ближайшего цикла или switch — break;
1259     Ветка EStatOperation::Subtract
1259       Вызывает TRACE_STAT_ADD(InStatName, -Value)
1259       Выходит из ближайшего цикла или switch — break;
1263 Если (!ScopeCount)
1265   Вызывает Flush()
1267 Иначе
1267   Если (bIsRawStatsActive)
1269     Вызывает FlushRawStats()
```

<a id="sym-1231035"></a>

## FThreadStats::AddMessageInner

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1275 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FThreadStats::AddMessageInner(FName InStatName,EStatOperation::Type InStatOperation)
```

AST · строки 1275–1307

```
1277 Вызывает checkStats((InStatOperation == EStatOperation::CycleScopeStart || InStatOperation == EStatOperation::CycleScopeEnd))
1280 Если (InStatOperation == EStatOperation::CycleScopeStart)
1282   Операция — ScopeCount++
1283   Вызывает AddStatMessage(FStatMessage(InStatName, InStatOperation))
1285   Если (bIsRawStatsActive)
1287     Вызывает FlushRawStats()
1290 Иначе
1290   Если (InStatOperation == EStatOperation::CycleScopeEnd)
1292     Если (ScopeCount > bWaitForExplicitFlush)
1294       Вызывает AddStatMessage(FStatMessage(InStatName, InStatOperation))
1295       Операция — ScopeCount--
1296       Если (!ScopeCount)
1298         Вызывает Flush()
1300       Иначе
1300         Если (bIsRawStatsActive)
1302           Вызывает FlushRawStats()
```

<a id="sym-1231036"></a>

## FThreadStats::Shutdown

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1311 · function

```
void FThreadStats::Shutdown()
```

AST · строки 1311–1321

```
1313 Объявляет — FThreadStats* Stats = IsThreadingReady() ? (FThreadStats*)FPlatformTLS::GetTlsValue(TlsSlot) : nullptr;
1314 Если (Stats)
1317   Вызывает Stats->Flush(false, true)
1318   Вызывает FPlatformTLS::SetTlsValue(TlsSlot, nullptr)
1319   Вызывает FThreadStatsPool::Get().ReturnToPool(Stats)
```

<a id="sym-1231037"></a>

## FThreadStats::AddMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1324 · function

```
void FThreadStats::AddMessage(FName InStatName,EStatOperation::Type InStatOperation)
```

AST · строки 1324–1330

```
1326 Если (!InStatName.IsNone() && WillEverCollectData() && IsThreadingReady())
1328   Вызывает GetThreadStats()->AddMessageInner(InStatName, InStatOperation)
```

<a id="sym-1231038"></a>

## FThreadStats::AddMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1334 · function

```
void FThreadStats::AddMessage(FName InStatName,EStatOperation::Type InStatOperation,TValue Value,bool bIsCycle=false)
```

AST · строки 1334–1340

```
1336 Если (!InStatName.IsNone() && WillEverCollectData() && IsThreadingReady())
1338   Вызывает GetThreadStats()->AddMessageInner(InStatName, InStatOperation, Value, bIsCycle)
```

<a id="sym-1231039"></a>

## FThreadStats::ExplicitFlush

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1346 · prototype

```
void FThreadStats::ExplicitFlush(bool DiscardCallstack=false)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203287)

Комментарий исходника

```
Used to force a flush at the next available opportunity. This is not useful for threads other than the main and render thread.
if DiscardCallstack is true, we also dump call stacks, making the next available opportunity at the next stat or stat close.
```

<a id="sym-1231040"></a>

## FThreadStats::IsCollectingData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1349 · function

```
UE_FORCEINLINE_HINT bool FThreadStats::IsCollectingData()
```

AST · строки 1349–1352

```
1351 Возвращает bPrimaryEnable
```

<a id="sym-1231041"></a>

## FThreadStats::IsCollectingData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1353 · function

```
UE_FORCEINLINE_HINT bool FThreadStats::IsCollectingData(TStatId StatId)
```

AST · строки 1353–1357

```
1356 Возвращает !StatId.IsNone() && IsCollectingData()
```

<a id="sym-1231042"></a>

## FThreadStats::WillEverCollectData

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1360 · function

```
UE_FORCEINLINE_HINT bool FThreadStats::WillEverCollectData()
```

Возвращает результат применения оператора ! к bPrimaryDisableForever.

AST · строки 1360–1363

```
1362 Возвращает !bPrimaryDisableForever
```

<a id="sym-1231043"></a>

## FThreadStats::IsThreadingReady

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1366 · function

```
UE_FORCEINLINE_HINT bool FThreadStats::IsThreadingReady()
```

Возвращает результат FPlatformTLS::IsValidTlsSlot с аргументами TlsSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1366–1369

```
1368 Возвращает FPlatformTLS::IsValidTlsSlot(TlsSlot)
```

<a id="sym-1231044"></a>

## FThreadStats::PrimaryEnableAdd

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1372 · function

```
void FThreadStats::PrimaryEnableAdd(int32 Value=1)
```

AST · строки 1372–1376

```
1374 Вызывает PrimaryEnableCounter.Add(Value)
1375 Вызывает CheckEnable()
```

<a id="sym-1231045"></a>

## FThreadStats::PrimaryEnableSubtract

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1379 · function

```
void FThreadStats::PrimaryEnableSubtract(int32 Value=1)
```

AST · строки 1379–1383

```
1381 Вызывает PrimaryEnableCounter.Subtract(Value)
1382 Вызывает CheckEnable()
```

<a id="sym-1231046"></a>

## FThreadStats::PrimaryDisableForever

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1386 · function

```
void FThreadStats::PrimaryDisableForever()
```

AST · строки 1386–1390

```
1388 Записывает в bPrimaryDisableForever значение true
1389 Вызывает CheckEnable()
```

<a id="sym-1231047"></a>

## FThreadStats::PrimaryDisableChangeTagLockAdd

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1393 · function

```
void FThreadStats::PrimaryDisableChangeTagLockAdd(int32 Value=1)
```

AST · строки 1393–1398

```
1395 Вызывает PrimaryDisableChangeTagLock.Add(Value)
1396 Вызывает FPlatformMisc::MemoryBarrier()
1397 Вызывает PrimaryEnableUpdateNumber.Increment()
```

<a id="sym-1231048"></a>

## FThreadStats::PrimaryDisableChangeTagLockSubtract

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1401 · function

```
void FThreadStats::PrimaryDisableChangeTagLockSubtract(int32 Value=1)
```

AST · строки 1401–1407

```
1403 Вызывает FPlatformMisc::MemoryBarrier()
1404 Вызывает PrimaryEnableUpdateNumber.Increment()
1405 Вызывает FPlatformMisc::MemoryBarrier()
1406 Вызывает PrimaryDisableChangeTagLock.Subtract(Value)
```

<a id="sym-1231049"></a>

## FThreadStats::PrimaryDisableChangeTag

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1410 · function

```
int32 FThreadStats::PrimaryDisableChangeTag()
```

AST · строки 1410–1418

```
1412 Если (PrimaryDisableChangeTagLock.GetValue())
1415   Возвращает PrimaryEnableUpdateNumber.Increment()
1417 Возвращает PrimaryEnableUpdateNumber.GetValue()
```

<a id="sym-1231050"></a>

## FThreadStats::FrameDataIsIncomplete

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1421 · function

```
void FThreadStats::FrameDataIsIncomplete()
```

AST · строки 1421–1426

```
1423 Вызывает FPlatformMisc::MemoryBarrier()
1424 Вызывает PrimaryEnableUpdateNumber.Increment()
1425 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1231051"></a>

## FThreadStats::EnableRawStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1429 · function

```
void FThreadStats::EnableRawStats()
```

AST · строки 1429–1433

```
1431 Записывает в bIsRawStatsActive значение true
1432 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1231052"></a>

## FThreadStats::DisableRawStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1436 · function

```
void FThreadStats::DisableRawStats()
```

AST · строки 1436–1440

```
1438 Записывает в bIsRawStatsActive значение false
1439 Вызывает FPlatformMisc::MemoryBarrier()
```

<a id="sym-1231053"></a>

## FThreadStats::StartThread

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1443 · prototype

```
void FThreadStats::StartThread()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203288)

Комментарий исходника

```
Called by launch engine loop to start the stats thread *
```

<a id="sym-1231054"></a>

## FThreadStats::StopThread

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1445 · prototype

```
void FThreadStats::StopThread()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203289)

Комментарий исходника

```
Called by launch engine loop to stop the stats thread *
```

<a id="sym-1231055"></a>

## FThreadStats::WaitForStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1447 · prototype

```
void FThreadStats::WaitForStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203290)

Комментарий исходника

```
Called by the engine loop to make sure the stats thread isn't getting too far behind. *
```

<a id="sym-1231056"></a>

## FEndOfPipeStats::FEndOfPipeStats

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1465 · function

```
FEndOfPipeStats::FEndOfPipeStats()
```

AST · строки 1465–1467

```
1466 Инициализирует — : FThreadStats(EThreadType::EndOfPipe)
1467 Пустое тело функции.
```

<a id="sym-1231057"></a>

## FEndOfPipeStats::Get

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1470 · function

```
FEndOfPipeStats * FEndOfPipeStats::Get()
```

Применяет унарный оператор & к EndOfPipeStats и возвращает результат.

AST · строки 1470–1473

```
1472 Возвращает &EndOfPipeStats
```

<a id="sym-1231058"></a>

## FEndOfPipeStats::AddMessage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1476 · function

```
void FEndOfPipeStats::AddMessage(FName InStatName,EStatOperation::Type InStatOperation,TValue Value,bool bIsCycle=false)
```

AST · строки 1476–1483

```
1478 Если (!InStatName.IsNone() && WillEverCollectData() && IsThreadingReady())
1480   Объявляет — UE::TScopeLock Lock(PacketCriticalSection);
1481   Вызывает FThreadStats::AddMessageInner(InStatName, InStatOperation, Value, bIsCycle)
```

<a id="sym-1231059"></a>

## FEndOfPipeStats::Flush

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1485 · function

```
void FEndOfPipeStats::Flush()
```

AST · строки 1485–1489

```
1487 Объявляет — UE::TScopeLock Lock(PacketCriticalSection);
1488 Вызывает FThreadStats::Flush(false, true)
```

<a id="sym-1231060"></a>

## FCycleCounter::Start

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1517 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FCycleCounter::Start(TStatId InStatId,EStatFlags InStatFlags,bool bAlways=false,UE::FSourceLocation SourceLocation=UE::FSourceLocation::Current ())
```

AST · строки 1517–1553

```
1519 Объявляет — FMinimalName StatMinimalName = InStatId.GetMinimalName(EMemoryOrder::Relaxed);
1520 Если (StatMinimalName.IsNone())
1522   Завершает вызов без значения
1526 Если (GCycleStatsShouldEmitNamedEvents && (GShouldEmitVerboseNamedEvents || !EnumHasAnyFlags(InStatFlags, EStatFlags::Verbose)))
1529   Ветка препроцессора — #if PLATFORM_USES_ANSI_STRING_FOR_EXTERNAL_PROFILING
1530     Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), InStatId.GetStatDescriptionANSI())
1531     Ветка препроцессора — #else
1532       Вызывает FPlatformMisc::BeginNamedEvent(FColor(0), InStatId.GetStatDescriptionWIDE())
1534   Обновляет EmittedEvent операцией |= с NamedEventFlag
1536   Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1537     Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
1539       Объявляет — FName StatName = MinimalNameToName(StatMinimalName);
1540       Вызывает FCpuProfilerTrace::OutputBeginDynamicEventWithId(StatName, InStatId.GetStatDescriptionWIDE(), SourceLocation.GetFileName(), SourceLocation.GetLine())
1541       Обновляет EmittedEvent операцией |= с TraceEventFlag
1546 Если ((bAlways && FThreadStats::WillEverCollectData()) || FThreadStats::IsCollectingData())
1548   Объявляет — FName StatName = MinimalNameToName(StatMinimalName);
1549   Записывает в StatId значение StatName
1550   Вызывает FThreadStats::AddMessage(StatName, EStatOperation::CycleScopeStart)
1551   Обновляет EmittedEvent операцией |= с ThreadStatsEventFlag
```

<a id="sym-1231061"></a>

## FCycleCounter::Start

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1556 · function

```
UE_AUTORTFM_ALWAYS_OPEN UE_FORCEINLINE_HINT void FCycleCounter::Start(TStatId InStatId,bool bAlways=false,UE::FSourceLocation SourceLocation=UE::FSourceLocation::Current ())
```

Передаёт управление Start с аргументами InStatId, EStatFlags::None, bAlways, SourceLocation. Сам вызов записан как отдельная инструкция.

AST · строки 1556–1559

```
1558 Вызывает Start(InStatId, EStatFlags::None, bAlways, SourceLocation)
```

<a id="sym-1231062"></a>

## FCycleCounter::StartTrace

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1562 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FCycleCounter::StartTrace(const FName Name)
```

AST · строки 1562–1571

```
1564 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1565   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
1567     Вызывает FCpuProfilerTrace::OutputBeginDynamicEvent(Name)
1568     Обновляет EmittedEvent операцией |= с TraceEventFlag
```

<a id="sym-1231063"></a>

## FCycleCounter::StartTrace

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1574 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FCycleCounter::StartTrace(const FName Name,const TCHAR * Desc)
```

AST · строки 1574–1583

```
1576 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1577   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(CpuChannel))
1579     Вызывает FCpuProfilerTrace::OutputBeginDynamicEventWithId(Name, Desc)
1580     Обновляет EmittedEvent операцией |= с TraceEventFlag
```

<a id="sym-1231064"></a>

## FCycleCounter::Stop

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1589 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FCycleCounter::Stop()
```

AST · строки 1589–1609

```
1591 Если (EmittedEvent & NamedEventFlag)
1593   Вызывает FPlatformMisc::EndNamedEvent()
1596 Ветка препроцессора — #if CPUPROFILERTRACE_ENABLED
1597   Если (EmittedEvent & TraceEventFlag)
1599     Вызывает FCpuProfilerTrace::OutputEndEvent()
1603 Если (EmittedEvent & ThreadStatsEventFlag)
1605   Вызывает FThreadStats::AddMessage(StatId, EStatOperation::CycleScopeEnd)
1608 Записывает в EmittedEvent значение 0
```

<a id="sym-1231065"></a>

## FCycleCounter::StopAndResetStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1615 · function

```
UE_AUTORTFM_ALWAYS_OPEN void FCycleCounter::StopAndResetStatId()
```

AST · строки 1615–1619

```
1617 Вызывает Stop()
1618 Записывает в StatId значение NAME_None
```

<a id="sym-1231066"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1634 · function

```
FScopeCycleCounter::FScopeCycleCounter(TStatId StatId,EStatFlags StatFlags,bool bAlways=false,UE::FSourceLocation SourceLocation=UE::FSourceLocation::Current ())
```

AST · строки 1634–1638

```
1636 Вызывает Start(StatId, StatFlags, bAlways, SourceLocation)
1637 Вызывает AutoRTFM::PushOnAbortHandler(this, [this]() { this->Stop(); })
```

<a id="sym-1231067"></a>

## FScopeCycleCounter::FScopeCycleCounter::__anon92e8e3db0902

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1637 · function

```
FScopeCycleCounter::FScopeCycleCounter::__anon92e8e3db0902()
```

Лямбда AST · строки 1637–1637

```
1637 Захват лямбды — [this]
1637 Вызывает this->Stop()
```

<a id="sym-1231068"></a>

## FScopeCycleCounter::FScopeCycleCounter

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1640 · function

```
UE_FORCEINLINE_HINT FScopeCycleCounter::FScopeCycleCounter(TStatId StatId,bool bAlways=false,UE::FSourceLocation SourceLocation=UE::FSourceLocation::Current ())
```

AST · строки 1640–1643

```
1642 Пустое тело функции.
```

<a id="sym-1231069"></a>

## FScopeCycleCounter::~FScopeCycleCounter

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1648 · function

```
FScopeCycleCounter::~FScopeCycleCounter()
```

AST · строки 1648–1652

```
1650 Вызывает AutoRTFM::PopOnAbortHandler(this)
1651 Вызывает Stop()
```

<a id="sym-1231070"></a>

## StatsPrimaryEnableAdd

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1656 · function

```
UE_FORCEINLINE_HINT void StatsPrimaryEnableAdd(int32 Value=1)
```

Передаёт управление FThreadStats::PrimaryEnableAdd с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1656–1659

```
1658 Вызывает FThreadStats::PrimaryEnableAdd(Value)
```

<a id="sym-1231071"></a>

## StatsPrimaryEnableSubtract

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1660 · function

```
UE_FORCEINLINE_HINT void StatsPrimaryEnableSubtract(int32 Value=1)
```

Передаёт управление FThreadStats::PrimaryEnableSubtract с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 1660–1663

```
1662 Вызывает FThreadStats::PrimaryEnableSubtract(Value)
```

<a id="sym-1231072"></a>

## FSimpleScopeSecondsStat::FSimpleScopeSecondsStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1669 · function

```
FSimpleScopeSecondsStat::FSimpleScopeSecondsStat(TStatId InStatId,double InScale=1.0)
```

AST · строки 1669–1675

```
1670 Инициализирует — : StartTime(FPlatformTime::Seconds()) , StatId(InStatId) , Scale(InScale)
1673 Пустое тело функции.
```

<a id="sym-1231073"></a>

## FSimpleScopeSecondsStat::~FSimpleScopeSecondsStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1677 · function

```
FSimpleScopeSecondsStat::~FSimpleScopeSecondsStat()
```

AST · строки 1677–1681

```
1679 Объявляет — double TotalTime = (FPlatformTime::Seconds() - StartTime) * Scale;
1680 Вызывает FThreadStats::AddMessage(StatId.GetName(), EStatOperation::Add, TotalTime)
```

<a id="sym-1231074"></a>

## FStartupMessages::AddThreadMetadata

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1700 · prototype

```
AUTORTFM_DISABLE void FStartupMessages::AddThreadMetadata(const FName InThreadFName,uint32 InThreadID)
```

Комментарий исходника

```
Adds a thread metadata.
```

<a id="sym-1231075"></a>

## FStartupMessages::AddMetadata

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1703 · prototype

```
AUTORTFM_DISABLE void FStartupMessages::AddMetadata(FName InStatName,const TCHAR * InStatDesc,const char * InGroupName,const char * InGroupCategory,const TCHAR * InGroupDesc,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion InMemoryRegion=FPlatformMemory::MCR_Invalid)
```

Комментарий исходника

```
Adds a regular metadata.
```

<a id="sym-1231076"></a>

## FStartupMessages::Get

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1706 · prototype

```
FStartupMessages & FStartupMessages::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203241)

Комментарий исходника

```
Access the singleton.
```

<a id="sym-1231077"></a>

## IStatGroupEnableManager::Get

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1716 · prototype

```
IStatGroupEnableManager & IStatGroupEnableManager::Get()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203257)

Комментарий исходника

```
Return the singleton, must be called from the main thread. *
```

<a id="sym-1231078"></a>

## IStatGroupEnableManager::~IStatGroupEnableManager

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1719 · prototype

```
IStatGroupEnableManager::~IStatGroupEnableManager()
```

Явное объявление · строки 1719–1719

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231079"></a>

## IStatGroupEnableManager::GetHighPerformanceEnableForStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1731 · prototype

```
TStatId IStatGroupEnableManager::GetHighPerformanceEnableForStat(FName StatShortName,const char * InGroup,const char * InCategory,bool bDefaultEnable,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,TCHAR const * InDescription,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion MemoryRegion=FPlatformMemory::MCR_Invalid)
```

Явное объявление · строки 1731–1731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231080"></a>

## IStatGroupEnableManager::SetHighPerformanceEnableForGroup

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1739 · prototype

```
void IStatGroupEnableManager::SetHighPerformanceEnableForGroup(FName Group,bool Enable)
```

Явное объявление · строки 1739–1739

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231081"></a>

## IStatGroupEnableManager::SetHighPerformanceEnableForAllGroups

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1746 · prototype

```
void IStatGroupEnableManager::SetHighPerformanceEnableForAllGroups(bool Enable)
```

Явное объявление · строки 1746–1746

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231082"></a>

## IStatGroupEnableManager::ResetHighPerformanceEnableForAllGroups

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1751 · prototype

```
void IStatGroupEnableManager::ResetHighPerformanceEnableForAllGroups()
```

Явное объявление · строки 1751–1751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231083"></a>

## IStatGroupEnableManager::StatGroupEnableManagerCommand

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1757 · prototype

```
void IStatGroupEnableManager::StatGroupEnableManagerCommand(FString const & Cmd)
```

Явное объявление · строки 1757–1757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231084"></a>

## IStatGroupEnableManager::UpdateMemoryUsage

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1760 · prototype

```
void IStatGroupEnableManager::UpdateMemoryUsage()
```

Явное объявление · строки 1760–1760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231085"></a>

## FThreadSafeStaticStatBase::DoSetup

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1771 · prototype

```
AUTORTFM_OPEN const TStatIdData * FThreadSafeStaticStatBase::DoSetup(FName InStatName,const TCHAR * InStatDesc,const char * InGroupName,const char * InGroupCategory,const TCHAR * InGroupDesc,bool bDefaultEnable,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion InMemoryRegion) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1231086"></a>

## FThreadSafeStaticStatInner::GetStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1777 · function

```
TStatId FThreadSafeStaticStatInner::GetStatId() const
```

AST · строки 1777–1797

```
1779 Объявляет — const TStatIdData* LocalHighPerformanceEnable = HighPerformanceEnable.Load(EMemoryOrder::Relaxed);
1780 Если (!LocalHighPerformanceEnable)
1782   Записывает в LocalHighPerformanceEnable значение DoSetup( FName(TStatData::GetStatName()), TStatData::GetDescription(), TStatData::TGroup::GetGroupName(), TStatData::TGroup::GetGroupCategory(), TStatData::TGroup::GetDescription(), TStatData::TGroup::IsDefaultEnabled(), TStatData::IsClearEveryFrame(), TStatData::GetStatType(), TStatData::IsCycleStat(), TStatData::TGroup::GetSortByName(), TStatData::GetMemoryRegion() )
1796 Возвращает TStatId(LocalHighPerformanceEnable)
```

<a id="sym-1231087"></a>

## FThreadSafeStaticStatInner::GetStatFName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1799 · function

```
UE_FORCEINLINE_HINT FName FThreadSafeStaticStatInner::GetStatFName() const
```

AST · строки 1799–1802

```
1801 Возвращает GetStatId().GetName()
```

<a id="sym-1231088"></a>

## FDynamicStat::FDynamicStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1807 · function

```
FDynamicStat::FDynamicStat(FName InStatName,const TCHAR * InStatDesc,const char * InGroupName,const char * InGroupCategory,const TCHAR * InGroupDesc,bool bDefaultEnable,bool bShouldClearEveryFrame,EStatDataType::Type InStatType,bool bCycleStat,bool bSortByName,FPlatformMemory::EMemoryCounterRegion InMemoryRegion)
```

AST · строки 1807–1834

```
1821 Записывает в HighPerformanceEnable значение DoSetup( InStatName, InStatDesc, InGroupName, InGroupCategory, InGroupDesc, bDefaultEnable, bShouldClearEveryFrame, InStatType, bCycleStat, bSortByName, InMemoryRegion )
```

<a id="sym-1231089"></a>

## FDynamicStat::GetStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1836 · function

```
UE_FORCEINLINE_HINT TStatId FDynamicStat::GetStatId() const
```

AST · строки 1836–1839

```
1838 Возвращает TStatId(HighPerformanceEnable.Load(EMemoryOrder::Relaxed))
```

<a id="sym-1231090"></a>

## FDynamicStat::GetStatFName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1841 · function

```
UE_FORCEINLINE_HINT FName FDynamicStat::GetStatFName() const
```

AST · строки 1841–1844

```
1843 Возвращает GetStatId().GetName()
```

<a id="sym-1231091"></a>

## FThreadSafeStaticStatInner::GetStatId

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1850 · function

```
UE_FORCEINLINE_HINT TStatId FThreadSafeStaticStatInner::GetStatId()
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1850–1853

```
1852 Возвращает TStatId()
```

<a id="sym-1231092"></a>

## FThreadSafeStaticStatInner::GetStatFName

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1854 · function

```
UE_FORCEINLINE_HINT FName FThreadSafeStaticStatInner::GetStatFName() const
```

Возвращает результат FName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1854–1857

```
1856 Возвращает FName()
```

<a id="sym-1231093"></a>

## FThreadSafeStaticStat::FThreadSafeStaticStat

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1863 · function

```
FThreadSafeStaticStat::FThreadSafeStaticStat()
```

AST · строки 1863–1871

```
1870 Вызывает FThreadSafeStaticStatInner<TStatData, TStatData::TGroup::CompileTimeEnable>::GetStatId()
```

<a id="sym-1231094"></a>

## StatsPrimaryEnableAdd

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1876 · function

```
void StatsPrimaryEnableAdd(int32 Value=1)
```

AST · строки 1876–1878

```
1877 Пустое тело функции.
```

<a id="sym-1231095"></a>

## StatsPrimaryEnableSubtract

Source/Runtime/Core/Public/Stats/StatsSystemTypes.h, строка 1879 · function

```
void StatsPrimaryEnableSubtract(int32 Value=1)
```

AST · строки 1879–1881

```
1880 Пустое тело функции.
```

<a id="sym-1231096"></a>

## FStatsTrace::DeclareStat

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 23 · prototype

```
void FStatsTrace::DeclareStat(const FName & Stat,const ANSICHAR * Name,const TCHAR * Description,const ANSICHAR * Group,bool IsFloatingPoint,bool IsMemory,bool ShouldClearEveryFrame)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203300)

<a id="sym-1231097"></a>

## FStatsTrace::Increment

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 24 · prototype

```
void FStatsTrace::Increment(const FName & Stat)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203301)

<a id="sym-1231098"></a>

## FStatsTrace::Decrement

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 25 · prototype

```
void FStatsTrace::Decrement(const FName & Stat)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203302)

<a id="sym-1231099"></a>

## FStatsTrace::Add

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 26 · prototype

```
void FStatsTrace::Add(const FName & Stat,int64 Amount)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203303)

<a id="sym-1231100"></a>

## FStatsTrace::Add

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 27 · prototype

```
void FStatsTrace::Add(const FName & Stat,double Amount)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203304)

<a id="sym-1231101"></a>

## FStatsTrace::Set

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 28 · prototype

```
void FStatsTrace::Set(const FName & Stat,int64 Value)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203305)

<a id="sym-1231102"></a>

## FStatsTrace::Set

Source/Runtime/Core/Public/Stats/StatsTrace.h, строка 29 · prototype

```
void FStatsTrace::Set(const FName & Stat,double Value)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203306)

<a id="sym-1231103"></a>

## CSV_DECLARE_CATEGORY_EXTERN

Source/Runtime/Core/Public/Stats/ThermalStats.h, строка 29 · prototype

```
CSV_DECLARE_CATEGORY_EXTERN(Thermal)
```

[Одноимённые определения макроса](macros.md#macro-198)

<a id="sym-1231104"></a>

## CSV_DECLARE_STAT_EXTERN

Source/Runtime/Core/Public/Stats/ThermalStats.h, строка 30 · prototype

```
CSV_DECLARE_STAT_EXTERN(Thermal,DeviceTemperature)
```

[Одноимённые определения макроса](macros.md#macro-199)

<a id="sym-1231105"></a>

## CSV_DECLARE_STAT_EXTERN

Source/Runtime/Core/Public/Stats/ThermalStats.h, строка 31 · prototype

```
CSV_DECLARE_STAT_EXTERN(Thermal,ThermalState)
```

[Одноимённые определения макроса](macros.md#macro-199)

<a id="sym-1231106"></a>

## UE::ThermalStats::GetAndPushStats

Source/Runtime/Core/Public/Stats/ThermalStats.h, строка 39 · prototype

```
void UE::ThermalStats::GetAndPushStats()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203312)

Комментарий исходника

```
One option is to call the following function to pull the stats using FPlatformMisc accessors,
then push them out to stats.
```

<a id="sym-1231107"></a>

## UE::Stats::FThreadIdleStats::FThreadIdleStats

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 26 · function

```
UE::Stats::FThreadIdleStats::FThreadIdleStats()
```

AST · строки 26–31

```
27 Инициализирует — : Waits(0) , WaitsCriticalPath(0) , IsCriticalPathCounter(1) , bInIdleScope(false)
31 Пустое тело функции.
```

<a id="sym-1231108"></a>

## UE::Stats::FThreadIdleStats::BeginCriticalPath

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 44 · function

```
void UE::Stats::FThreadIdleStats::BeginCriticalPath()
```

AST · строки 44–47

```
46 Операция — FThreadIdleStats::Get().IsCriticalPathCounter++
```

<a id="sym-1231109"></a>

## UE::Stats::FThreadIdleStats::EndCriticalPath

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 49 · function

```
void UE::Stats::FThreadIdleStats::EndCriticalPath()
```

AST · строки 49–52

```
51 Операция — FThreadIdleStats::Get().IsCriticalPathCounter--
```

<a id="sym-1231110"></a>

## UE::Stats::FThreadIdleStats::FScopeNonCriticalPath::FScopeNonCriticalPath

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 56 · function

```
UE::Stats::FThreadIdleStats::FScopeNonCriticalPath::FScopeNonCriticalPath()
```

AST · строки 56–59

```
58 Операция — FThreadIdleStats::Get().IsCriticalPathCounter--
```

<a id="sym-1231111"></a>

## UE::Stats::FThreadIdleStats::FScopeNonCriticalPath::~FScopeNonCriticalPath

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 60 · function

```
UE::Stats::FThreadIdleStats::FScopeNonCriticalPath::~FScopeNonCriticalPath()
```

AST · строки 60–63

```
62 Операция — FThreadIdleStats::Get().IsCriticalPathCounter++
```

<a id="sym-1231112"></a>

## UE::Stats::FThreadIdleStats::IsCriticalPath

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 66 · function

```
bool UE::Stats::FThreadIdleStats::IsCriticalPath() const
```

Результат определяет оператор > для левого операнда IsCriticalPathCounter и правого операнда 0.

AST · строки 66–69

```
68 Возвращает IsCriticalPathCounter > 0
```

<a id="sym-1231113"></a>

## UE::Stats::FThreadIdleStats::Reset

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 71 · function

```
void UE::Stats::FThreadIdleStats::Reset()
```

AST · строки 71–76

```
73 Записывает в Waits значение 0
74 Записывает в WaitsCriticalPath значение 0
75 Записывает в IsCriticalPathCounter значение 1
```

<a id="sym-1231114"></a>

## UE::Stats::FThreadIdleStats::FScopeIdle::FScopeIdle

Source/Runtime/Core/Public/Stats/ThreadIdleStats.h, строка 83 · function

```
UE::Stats::FThreadIdleStats::FScopeIdle::FScopeIdle(bool bInIgnore=false)
```

AST · строки 83–84

```
84 Пустое тело функции.
```

<a id="sym-1231115"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 19 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,ANSICHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203317)

Комментарий исходника

```
Convert an array of bytes to a non-null-terminated string of hex digits.

@param Bytes Array of bytes to convert.
@param OutHex [out] Array of at least 2*Bytes.Len() output characters.
```

<a id="sym-1231116"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 20 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,WIDECHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203318)

<a id="sym-1231117"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 21 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,UTF8CHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203319)

<a id="sym-1231118"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 22 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,ANSICHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203320)

<a id="sym-1231119"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 23 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,WIDECHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203321)

<a id="sym-1231120"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 24 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,UTF8CHAR * OutHex)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203322)

<a id="sym-1231121"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 32 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FAnsiStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203323)

Комментарий исходника

```
Append an array of bytes to a string builder as hex digits.

@param Bytes Array of bytes to convert.
@param Builder Builder to append the converted string to.
```

<a id="sym-1231122"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 33 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203324)

<a id="sym-1231123"></a>

## UE::String::BytesToHex

Source/Runtime/Core/Public/String/BytesToHex.h, строка 34 · prototype

```
void UE::String::BytesToHex(TConstArrayView<uint8> Bytes,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203325)

<a id="sym-1231124"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 35 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FAnsiStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203326)

<a id="sym-1231125"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 36 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FWideStringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203327)

<a id="sym-1231126"></a>

## UE::String::BytesToHexLower

Source/Runtime/Core/Public/String/BytesToHex.h, строка 37 · prototype

```
void UE::String::BytesToHexLower(TConstArrayView<uint8> Bytes,FUtf8StringBuilderBase & Builder)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203328)

<a id="sym-1231127"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 38 · prototype

```
void UE::String::UpperCaseTo(FAnsiStringView Input,FAnsiStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203334)

Комментарий исходника

```
Convert the string to uppercase and append to the string builder.

@note Only ASCII characters will be converted, similar to CRT to[w]upper() with the standard C locale.
@param Input   The string to convert to uppercase.
@param Output  The string builder to append the converted string to.

@code
UpperCaseTo(TEXTVIEW("example"), Output); // Output now contains "EXAMPLE"
@endcode
```

<a id="sym-1231128"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 39 · prototype

```
void UE::String::UpperCaseTo(FUtf8StringView Input,FUtf8StringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203335)

<a id="sym-1231129"></a>

## UE::String::UpperCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 40 · prototype

```
void UE::String::UpperCaseTo(FWideStringView Input,FWideStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203336)

<a id="sym-1231130"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 53 · prototype

```
void UE::String::LowerCaseTo(FAnsiStringView Input,FAnsiStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203337)

Комментарий исходника

```
Convert the string to lowercase and append to the string builder.

@note Only ASCII characters will be converted, similar to CRT to[w]upper() with the standard C locale.
@param Input   The string to convert to lowercase.
@param Output  The string builder to append the converted string to.

@code
LowerCaseTo(TEXTVIEW("EXAMPLE"), Output); // Output now contains "example"
@endcode
```

<a id="sym-1231131"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 54 · prototype

```
void UE::String::LowerCaseTo(FUtf8StringView Input,FUtf8StringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203338)

<a id="sym-1231132"></a>

## UE::String::LowerCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 55 · prototype

```
void UE::String::LowerCaseTo(FWideStringView Input,FWideStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203339)

<a id="sym-1231133"></a>

## UE::String::PascalCaseTo

Source/Runtime/Core/Public/String/CaseConversion.h, строка 68 · prototype

```
void UE::String::PascalCaseTo(FStringView Input,FStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203340)

Комментарий исходника

```
Convert the string to PascalCase and append to the string builder.

@note Only ASCII characters will be converted.
@param Input   The string to convert to PascalCase.
@param Output  The string builder to append the converted string to.

@code
PascalCaseTo(TEXTVIEW("EXAMPLE TEXT"), Output); // Output now contains "ExampleText"
@endcode
```

<a id="sym-1231134"></a>

## UE::String::UpperCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 81 · function

```
Private::TUpperCase<ANSICHAR> UE::String::UpperCase(FAnsiStringView Input)
```

AST · строки 81–84

```
83 Возвращает {Input}
```

<a id="sym-1231135"></a>

## UE::String::UpperCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 85 · function

```
Private::TUpperCase<UTF8CHAR> UE::String::UpperCase(FUtf8StringView Input)
```

AST · строки 85–88

```
87 Возвращает {Input}
```

<a id="sym-1231136"></a>

## UE::String::UpperCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 89 · function

```
Private::TUpperCase<WIDECHAR> UE::String::UpperCase(FWideStringView Input)
```

AST · строки 89–92

```
91 Возвращает {Input}
```

<a id="sym-1231137"></a>

## UE::String::LowerCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 105 · function

```
Private::TLowerCase<ANSICHAR> UE::String::LowerCase(FAnsiStringView Input)
```

AST · строки 105–108

```
107 Возвращает {Input}
```

<a id="sym-1231138"></a>

## UE::String::LowerCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 109 · function

```
Private::TLowerCase<UTF8CHAR> UE::String::LowerCase(FUtf8StringView Input)
```

AST · строки 109–112

```
111 Возвращает {Input}
```

<a id="sym-1231139"></a>

## UE::String::LowerCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 113 · function

```
Private::TLowerCase<WIDECHAR> UE::String::LowerCase(FWideStringView Input)
```

AST · строки 113–116

```
115 Возвращает {Input}
```

<a id="sym-1231140"></a>

## UE::String::PascalCase

Source/Runtime/Core/Public/String/CaseConversion.h, строка 129 · function

```
Private::TPascalCase<TCHAR> UE::String::PascalCase(FStringView Input)
```

AST · строки 129–132

```
131 Возвращает {Input}
```

<a id="sym-1231141"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/CaseConversion.h, строка 140 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,const TUpperCase<CharType> & Adapter)
```

Границы Ctags · строки 140–144

```
142 Вызывает UpperCaseTo(Adapter.Input, Builder)
143 Возвращает Builder
```

<a id="sym-1231142"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/CaseConversion.h, строка 147 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,const TLowerCase<CharType> & Adapter)
```

Границы Ctags · строки 147–151

```
149 Вызывает LowerCaseTo(Adapter.Input, Builder)
150 Возвращает Builder
```

<a id="sym-1231143"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/CaseConversion.h, строка 154 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,const TPascalCase<CharType> & Adapter)
```

Границы Ctags · строки 154–158

```
156 Вызывает PascalCaseTo(Adapter.Input, Builder)
157 Возвращает Builder
```

<a id="sym-1231144"></a>

## UE::String::EscapeTo

Source/Runtime/Core/Public/String/Escape.h, строка 25 · prototype

```
void UE::String::EscapeTo(FStringView Input,FStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203341)

Комментарий исходника

```
Escape the string into the string builder.

Example: Escape("Tab is \t and \" is a quote.", Output) -> "Tab is \\t and \\\" is a quote."
```

<a id="sym-1231145"></a>

## UE::String::Escape

Source/Runtime/Core/Public/String/Escape.h, строка 32 · function

```
Private::FEscape UE::String::Escape(FStringView Input)
```

AST · строки 32–32

```
32 Возвращает {Input}
```

<a id="sym-1231146"></a>

## UE::String::QuoteEscapeTo

Source/Runtime/Core/Public/String/Escape.h, строка 39 · prototype

```
void UE::String::QuoteEscapeTo(FStringView Input,FStringBuilderBase & Output)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203342)

Комментарий исходника

```
Quote and escape the string into the string builder.

Example: QuoteEscape("Tab is \t and \" is a quote.", Output) -> "\"Tab is \\t and \\\" is a quote.\""
```

<a id="sym-1231147"></a>

## UE::String::QuoteEscape

Source/Runtime/Core/Public/String/Escape.h, строка 46 · function

```
Private::FQuoteEscape UE::String::QuoteEscape(FStringView Input)
```

AST · строки 46–46

```
46 Возвращает {Input}
```

<a id="sym-1231148"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Escape.h, строка 53 · function

```
FStringBuilderBase & UE::String::Private::operator <<(FStringBuilderBase & Builder,const FEscape & Adapter)
```

Границы Ctags · строки 53–57

```
55 Вызывает EscapeTo(Adapter.Input, Builder)
56 Возвращает Builder
```

<a id="sym-1231149"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Escape.h, строка 59 · function

```
FStringBuilderBase & UE::String::Private::operator <<(FStringBuilderBase & Builder,const FQuoteEscape & Adapter)
```

Границы Ctags · строки 59–63

```
61 Вызывает QuoteEscapeTo(Adapter.Input, Builder)
62 Возвращает Builder
```

<a id="sym-1231150"></a>

## UE::String::FindFirst

Source/Runtime/Core/Public/String/Find.h, строка 22 · prototype

```
int32 UE::String::FindFirst(FUtf8StringView View,FUtf8StringView Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203357)

Комментарий исходника

```
Search the view for the first occurrence of the search string.

@param View The string to search within.
@param Search The string to search for.
@param SearchCase Whether the comparison should ignore case.
@return The position at which the search string was found, or INDEX_NONE if not found.
```

<a id="sym-1231151"></a>

## UE::String::FindFirst

Source/Runtime/Core/Public/String/Find.h, строка 23 · prototype

```
int32 UE::String::FindFirst(FWideStringView View,FWideStringView Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203358)

<a id="sym-1231152"></a>

## UE::String::FindLast

Source/Runtime/Core/Public/String/Find.h, строка 33 · prototype

```
int32 UE::String::FindLast(FUtf8StringView View,FUtf8StringView Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203359)

Комментарий исходника

```
Search the view for the last occurrence of the search string.

@param View The string to search within.
@param Search The string to search for.
@param SearchCase Whether the comparison should ignore case.
@return The position at which the search string was found, or INDEX_NONE if not found.
```

<a id="sym-1231153"></a>

## UE::String::FindLast

Source/Runtime/Core/Public/String/Find.h, строка 34 · prototype

```
int32 UE::String::FindLast(FWideStringView View,FWideStringView Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203360)

<a id="sym-1231154"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Public/String/Find.h, строка 45 · prototype

```
int32 UE::String::FindFirstOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203361)

Комментарий исходника

```
Search the view for the first occurrence of any search string.

@param View The string to search within.
@param Search The strings to search for.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search string that matched.
@return The position at which any search string was found, or INDEX_NONE if not found.
```

<a id="sym-1231155"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Public/String/Find.h, строка 46 · prototype

```
int32 UE::String::FindFirstOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203362)

<a id="sym-1231156"></a>

## UE::String::FindFirstOfAny

Source/Runtime/Core/Public/String/Find.h, строка 47 · prototype

```
int32 UE::String::FindFirstOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203363)

<a id="sym-1231157"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Public/String/Find.h, строка 58 · prototype

```
int32 UE::String::FindLastOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203364)

Комментарий исходника

```
Search the view for the last occurrence of any search string.

@param View The string to search within.
@param Search The strings to search for.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search string that matched.
@return The position at which any search string was found, or INDEX_NONE if not found.
```

<a id="sym-1231158"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Public/String/Find.h, строка 59 · prototype

```
int32 UE::String::FindLastOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203365)

<a id="sym-1231159"></a>

## UE::String::FindLastOfAny

Source/Runtime/Core/Public/String/Find.h, строка 60 · prototype

```
int32 UE::String::FindLastOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203366)

<a id="sym-1231160"></a>

## UE::String::FindFirstChar

Source/Runtime/Core/Public/String/Find.h, строка 70 · prototype

```
int32 UE::String::FindFirstChar(FUtf8StringView View,UTF8CHAR Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203367)

Комментарий исходника

```
Search the view for the first occurrence of the search character.

@param View The string to search within.
@param Search The character to search for.
@param SearchCase Whether the comparison should ignore case.
@return The position at which the search character was found, or INDEX_NONE if not found.
```

<a id="sym-1231161"></a>

## UE::String::FindFirstChar

Source/Runtime/Core/Public/String/Find.h, строка 71 · prototype

```
int32 UE::String::FindFirstChar(FWideStringView View,WIDECHAR Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203368)

<a id="sym-1231162"></a>

## UE::String::FindLastChar

Source/Runtime/Core/Public/String/Find.h, строка 81 · prototype

```
int32 UE::String::FindLastChar(FUtf8StringView View,UTF8CHAR Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203369)

Комментарий исходника

```
Search the view for the last occurrence of the search character.

@param View The string to search within.
@param Search The character to search for.
@param SearchCase Whether the comparison should ignore case.
@return The position at which the search character was found, or INDEX_NONE if not found.
```

<a id="sym-1231163"></a>

## UE::String::FindLastChar

Source/Runtime/Core/Public/String/Find.h, строка 82 · prototype

```
int32 UE::String::FindLastChar(FWideStringView View,WIDECHAR Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203370)

<a id="sym-1231164"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 93 · prototype

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,std::initializer_list<UTF8CHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203371)

Комментарий исходника

```
Search the view for the first occurrence of any search character.

@param View The string to search within.
@param Search The characters to search for.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search character that matched.
@return The position at which any search character was found, or INDEX_NONE if not found.
```

<a id="sym-1231165"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 94 · prototype

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,TConstArrayView<ANSICHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203372)

<a id="sym-1231166"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 95 · prototype

```
int32 UE::String::FindFirstOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203373)

<a id="sym-1231167"></a>

## UE::String::FindFirstOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 96 · prototype

```
int32 UE::String::FindFirstOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203374)

<a id="sym-1231168"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 107 · prototype

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,std::initializer_list<UTF8CHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203375)

Комментарий исходника

```
Search the view for the last occurrence of any search character.

@param View The string to search within.
@param Search The characters to search for.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search character that matched.
@return The position at which any search character was found, or INDEX_NONE if not found.
```

<a id="sym-1231169"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 108 · prototype

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,TConstArrayView<ANSICHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203376)

<a id="sym-1231170"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 109 · prototype

```
int32 UE::String::FindLastOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203377)

<a id="sym-1231171"></a>

## UE::String::FindLastOfAnyChar

Source/Runtime/Core/Public/String/Find.h, строка 110 · prototype

```
int32 UE::String::FindLastOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203378)

<a id="sym-1231172"></a>

## UE::Core::Private::FormatStringSan::AssertFormatStatus

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 53 · function

```
void UE::Core::Private::FormatStringSan::AssertFormatStatus()
```

AST · строки 53–64

```
55 Выбор ветви — switch (Err)
57   Ветка EFormatStringSanStatus::Ok
57     Выходит из ближайшего цикла или switch — break;
59   Операция — #define X(Name, Desc) \ case EFormatStringSanStatus::Name: static_assert(Err != EFormatStringSanStatus::Name, Desc); break;
61   Операция — #include "FormatStringSanErrors.inl"
62   Операция — #undef X
```

<a id="sym-1231173"></a>

## UE::Core::Private::FormatStringSan::GetFmtArgCheckerType

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 85 · prototype

```
TCheckFormatString<CharType,std::decay_t<Ts>...> UE::Core::Private::FormatStringSan::GetFmtArgCheckerType(const CharType *,Ts...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231174"></a>

## UE::Core::Private::FormatStringSan::CharIsDigit

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 88 · function

```
bool UE::Core::Private::FormatStringSan::CharIsDigit(CharType Char)
```

AST · строки 88–91

```
90 Возвращает Char >= (CharType)'0' && Char <= (CharType)'9'
```

<a id="sym-1231175"></a>

## UE::Core::Private::FormatStringSan::SkipInteger

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 94 · function

```
const CharType * UE::Core::Private::FormatStringSan::SkipInteger(const CharType * Fmt)
```

AST · строки 94–101

```
96 Цикл с условием — while (CharIsDigit(*Fmt))
98   Операция — ++Fmt
100 Возвращает Fmt
```

<a id="sym-1231176"></a>

## UE::Core::Private::FormatStringSan::CharIsIntegerFormatSpecifier

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 104 · function

```
bool UE::Core::Private::FormatStringSan::CharIsIntegerFormatSpecifier(CharType Char)
```

AST · строки 104–113

```
106 Выбор ветви — switch (Char)
108   Ветка (CharType)'i'
108   Ветка (CharType)'d'
108   Ветка (CharType)'u'
108   Ветка (CharType)'X'
108   Ветка (CharType)'x'
109     Возвращает true
110   Ветка default
111     Возвращает false
```

<a id="sym-1231177"></a>

## UE::Core::Private::FormatStringSan::TCheckFormatString::HandleDynamicLengthSpecifier

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 118 · function

```
FResult UE::Core::Private::FormatStringSan::TCheckFormatString::HandleDynamicLengthSpecifier(int CurArgPos,const CharType * Fmt)
```

AST · строки 118–128

```
120 Если (!(std::is_integral_v<Arg> || TIsIntegralEnum_V<Arg>))
122   Возвращает {EFormatStringSanStatus::DynamicLengthSpecNeedsIntegerArg, CurArgPos}
124 Иначе
126   Возвращает TCheckFormatString<CharType, Args...>::Check(true, CurArgPos + 1, Fmt + 1)
```

<a id="sym-1231178"></a>

## UE::Core::Private::FormatStringSan::TCheckFormatString::Check

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 130 · function

```
FResult UE::Core::Private::FormatStringSan::TCheckFormatString::Check(bool bInsideFormatSpec,int CurArgPos,const CharType * Fmt)
```

AST · строки 130–442

```
132 Операция — using ArgPointeeType = std::remove_pointer_t<Arg>;
134 Если (!bInsideFormatSpec)
136   Цикл с условием — while (*Fmt != (CharType)'\0' && *Fmt != (CharType)'%')
138     Операция — ++Fmt
141   Если (Fmt[0] == (CharType)'\0')
143     Возвращает { EFormatStringSanStatus::NotEnoughSpecifiers, CurArgPos }
146   Если (*Fmt == (CharType)'%')
148     Операция — ++Fmt
152 Если (*Fmt == (CharType)'\0')
154   Если (Fmt[-1] == (CharType)'%' || bInsideFormatSpec)
156     Возвращает {EFormatStringSanStatus::IncompleteFormatSpecifierOrUnescapedPercent, CurArgPos}
158   Иначе
160     Возвращает {EFormatStringSanStatus::Ok, 0}
164 Цикл с условием — while (*Fmt == (CharType)'+' || *Fmt == (CharType)'#' || *Fmt == (CharType)' ' || *Fmt == (CharType)'0')
166   Операция — ++Fmt
169 Если (*Fmt == (CharType)'-')
171   Операция — ++Fmt
173 Если (*Fmt == (CharType)'*')
175   Возвращает HandleDynamicLengthSpecifier(CurArgPos, Fmt)
177 Иначе
177   Если (CharIsDigit(*Fmt))
179     Записывает в Fmt значение SkipInteger(Fmt)
182 Если (*Fmt == (CharType)'.')
184   Операция — ++Fmt
186 Если (*Fmt == (CharType)'*')
188   Возвращает HandleDynamicLengthSpecifier(CurArgPos, Fmt)
190 Иначе
190   Если (CharIsDigit(*Fmt))
192     Записывает в Fmt значение SkipInteger(Fmt)
195 Если (Fmt[0] == (CharType)'l' && Fmt[1] == (CharType)'s')
197   Если (TIsTString_V<Arg>)
199     Возвращает {EFormatStringSanStatus::LSNeedsDereferencedWideString, CurArgPos}
201   Иначе
201     Если (TIsCharType_V<Arg>)
203       Возвращает {EFormatStringSanStatus::LSNeedsPtrButGotChar, CurArgPos}
205     Иначе
205       Если (!std::is_pointer_v<Arg> || !TIsCharType_V<ArgPointeeType>)
207         Возвращает {EFormatStringSanStatus::LSNeedsWideCharPtrArg, CurArgPos}
209       Иначе
209         Если (sizeof(ArgPointeeType) != sizeof(WIDECHAR))
211           Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::LSNeedsWideCharPtrArgButGotNarrowOnNarrowString : EFormatStringSanStatus::LSNeedsWideCharPtrArgButGotNarrowOnWideString, CurArgPos}
213         Иначе
215           Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 2)
218 Иначе
218   Если (Fmt[0] == (CharType)'h' && Fmt[1] == (CharType)'s')
220     Если (TIsTString_V<Arg>)
222       Возвращает {EFormatStringSanStatus::HSNeedsDereferencedNarrowString, CurArgPos}
224     Иначе
224       Если (TIsCharType_V<Arg>)
226         Возвращает {EFormatStringSanStatus::HSNeedsPtrButGotChar, CurArgPos}
228       Иначе
228         Если (!std::is_pointer_v<Arg> || !TIsCharType_V<ArgPointeeType>)
230           Возвращает {EFormatStringSanStatus::HSNeedsNarrowCharPtrArg, CurArgPos}
232         Иначе
232           Если (sizeof(ArgPointeeType) != sizeof(ANSICHAR))
234             Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::HSNeedsNarrowCharPtrArgButGotWideOnNarrowString : EFormatStringSanStatus::HSNeedsNarrowCharPtrArgButGotWideOnWideString, CurArgPos}
236           Иначе
238             Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 2)
241   Иначе
241     Если (Fmt[0] == (CharType)'s')
243       Если (TIsTString_V<Arg>)
245         Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::SNeedsDereferencedNarrowString : EFormatStringSanStatus::SNeedsDereferencedWideString, CurArgPos}
247       Иначе
247         Если (TIsCharType_V<Arg>)
249           Возвращает {EFormatStringSanStatus::SNeedsPtrButGotChar, CurArgPos}
251         Иначе
251           Если (!std::is_pointer_v<Arg> || !TIsCharType_V<ArgPointeeType>)
253             Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::SNeedsNarrowCharPtrArg : EFormatStringSanStatus::SNeedsWideCharPtrArg, CurArgPos}
255           Иначе
255             Если (sizeof(ArgPointeeType) != sizeof(CharType))
257               Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::SNeedsNarrowCharPtrArgButGotWide : EFormatStringSanStatus::SNeedsWideCharPtrArgButGotNarrow, CurArgPos}
259             Иначе
261               Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
264     Иначе
264       Если (Fmt[0] == (CharType)'S')
266         Если (TIsTString_V<Arg>)
268           Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::CapitalSNeedsDereferencedWideString : EFormatStringSanStatus::CapitalSNeedsDereferencedNarrowString, CurArgPos}
270         Иначе
270           Если (TIsCharType_V<Arg>)
272             Возвращает {EFormatStringSanStatus::CapitalSNeedsPtrButGotChar, CurArgPos}
274           Иначе
274             Если (!std::is_pointer_v<Arg> || !TIsCharType_V<ArgPointeeType>)
276               Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::CapitalSNeedsWideCharPtrArg : EFormatStringSanStatus::CapitalSNeedsNarrowCharPtrArg, CurArgPos}
278             Иначе
278               Если (sizeof(ArgPointeeType) == sizeof(CharType))
280                 Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::CapitalSNeedsWideCharPtrArgButGotNarrow : EFormatStringSanStatus::CapitalSNeedsNarrowCharPtrArgButGotWide, CurArgPos}
282               Иначе
284                 Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
288 Выбор ветви — switch (Fmt[0])
290   Ветка (CharType)'%'
291     Возвращает TCheckFormatString<CharType, Arg, Args...>::Check(false, CurArgPos, Fmt + 1)
292   Ветка (CharType)'c'
293     Если (!std::is_same_v<Arg, UTF8CHAR> && !(std::is_integral_v<Arg> && sizeof(Arg) <= sizeof(int)))
295       Возвращает {(sizeof(CharType) == 1) ? EFormatStringSanStatus::CNeedsCharArgOnNarrowString : EFormatStringSanStatus::CNeedsCharArgOnWideString, CurArgPos}
297     Иначе
299       Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
301   Ветка (CharType)'d'
302   Ветка (CharType)'i'
303   Ветка (CharType)'X'
304   Ветка (CharType)'x'
305   Ветка (CharType)'u'
306     Если (std::is_pointer_v<Arg> && TIsCharType_V<ArgPointeeType>)
308       Возвращает {EFormatStringSanStatus::DNeedsIntegerArg, CurArgPos}
310     Иначе
310       Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg> || std::is_pointer_v<Arg>))
312         Возвращает {EFormatStringSanStatus::DNeedsIntegerArg, CurArgPos}
314       Иначе
316         Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
318   Ветка (CharType)'z'
319     Если (!CharIsIntegerFormatSpecifier(Fmt[1]))
321       Возвращает {EFormatStringSanStatus::ZNeedsIntegerSpec, CurArgPos}
323     Иначе
323       Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg>))
325         Возвращает {EFormatStringSanStatus::ZNeedsIntegerArg, CurArgPos}
327       Иначе
329         Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
331   Ветка (CharType)'p'
332     Если (!std::is_pointer_v<Arg>)
334       Возвращает {EFormatStringSanStatus::PNeedsPointerArg, CurArgPos}
336     Иначе
338       Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
340   Ветка (CharType)'I'
341     Если (!(Fmt[1] == (CharType)'6' && Fmt[2] == (CharType)'4'))
343       Возвращает {EFormatStringSanStatus::I64BadSpec, CurArgPos}
345     Иначе
345       Если (!CharIsIntegerFormatSpecifier(Fmt[3]))
347         Возвращает {EFormatStringSanStatus::I64BadSpec, CurArgPos}
349       Иначе
349         Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg>))
351           Возвращает {EFormatStringSanStatus::I64NeedsIntegerArg, CurArgPos}
353         Иначе
355           Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 4)
358   Ветка (CharType)'l'
359     Если (CharIsIntegerFormatSpecifier(Fmt[1]))
361       Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg>))
363         Возвращает {EFormatStringSanStatus::LNeedsIntegerArg, CurArgPos}
365       Иначе
367         Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 2)
370     Иначе
370       Если (Fmt[1] == (CharType)'f')
372         Если (!TIsFloatOrDouble_V<Arg>)
374           Возвращает {EFormatStringSanStatus::FNeedsFloatOrDoubleArg, CurArgPos}
376         Иначе
378           Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 2)
381       Иначе
381         Если (Fmt[1] != (CharType)'l')
383           Возвращает {EFormatStringSanStatus::InvalidFormatSpec, CurArgPos}
385         Иначе
385           Если (!CharIsIntegerFormatSpecifier(Fmt[2]))
387             Возвращает {EFormatStringSanStatus::LLNeedsIntegerSpec, CurArgPos}
389           Иначе
389             Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg> || std::is_pointer_v<Arg>))
391               Возвращает {EFormatStringSanStatus::LLNeedsIntegerArg, CurArgPos}
393             Иначе
395               Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 3)
398   Ветка (CharType)'h'
399     Если (CharIsIntegerFormatSpecifier(Fmt[1]))
401       Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg>))
403         Возвращает {EFormatStringSanStatus::HNeedsIntegerArg, CurArgPos}
405       Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 2)
407     Иначе
407       Если (Fmt[1] != (CharType)'h')
409         Возвращает {EFormatStringSanStatus::InvalidFormatSpec, CurArgPos}
411       Иначе
411         Если (!CharIsIntegerFormatSpecifier(Fmt[2]))
413           Возвращает {EFormatStringSanStatus::HHNeedsIntegerSpec, CurArgPos}
415         Иначе
415           Если (!(TIsIntegralEnum_V<Arg> || std::is_integral_v<Arg>))
417             Возвращает {EFormatStringSanStatus::HHNeedsIntegerArg, CurArgPos}
419           Иначе
421             Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 3)
424   Ветка (CharType)'f'
425   Ветка (CharType)'e'
426   Ветка (CharType)'g'
427     Если (!TIsFloatOrDouble_V<Arg>)
429       Возвращает {EFormatStringSanStatus::FNeedsFloatOrDoubleArg, CurArgPos}
431     Иначе
433       Возвращает TCheckFormatString<CharType, Args...>::Check(false, CurArgPos + 1, Fmt + 1)
436   Ветка (CharType)' '
437     Возвращает {EFormatStringSanStatus::IncompleteFormatSpecifierOrUnescapedPercent, CurArgPos}
439   Ветка default
440     Возвращает {EFormatStringSanStatus::InvalidFormatSpec, CurArgPos}
```

<a id="sym-1231179"></a>

## UE::Core::Private::FormatStringSan::TCheckFormatString::Check

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 448 · function

```
FResult UE::Core::Private::FormatStringSan::TCheckFormatString::Check(bool bInsideFormatSpec,int CurArgPos,const CharType * Fmt)
```

AST · строки 448–478

```
450 Если (bInsideFormatSpec)
452   Возвращает {EFormatStringSanStatus::IncompleteFormatSpecifierOrUnescapedPercent, CurArgPos}
455 Цикл с условием — while (*Fmt)
457   Если (Fmt[0] != (CharType)'%')
459     Операция — ++Fmt
460     Переходит к следующей итерации — continue;
463   Если (Fmt[1] == (CharType)'%')
465     Обновляет Fmt операцией += с 2
466     Переходит к следующей итерации — continue;
469   Если (Fmt[1] == (CharType)'\0')
471     Возвращает {EFormatStringSanStatus::IncompleteFormatSpecifierOrUnescapedPercent, CurArgPos}
474   Возвращает {EFormatStringSanStatus::NotEnoughArguments, CurArgPos}
477 Возвращает {EFormatStringSanStatus::Ok, 0}
```

<a id="sym-1231180"></a>

## UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::TCheckedFormatStringPrivate

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 488 · function

```
UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::TCheckedFormatStringPrivate(const CharType (& Fmt)[N])
```

AST · строки 488–503

```
489 Инициализирует — : FormatString{Fmt}
491 Операция — using Checker = TCheckFormatString<CharType, std::decay_t<ArgTypes>...>;
492 Объявляет — FResult Result = Checker::Check(false, 0, Fmt);
494 Выбор ветви — switch (Result.Status)
496   Ветка EFormatStringSanStatus::Ok
496     Выходит из ближайшего цикла или switch — break;
498   Операция — #define X(Name, Desc) \ case EFormatStringSanStatus::Name: PRINTF_FORMAT_STRING_ERROR(Desc); break;
500   Операция — #include "FormatStringSanErrors.inl"
501   Операция — #undef X
```

<a id="sym-1231181"></a>

## UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::PRINTF_FORMAT_STRING_ERROR

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 505 · function

```
void UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::PRINTF_FORMAT_STRING_ERROR(const char *)
```

AST · строки 505–509

```
506 Пустое тело функции.
```

<a id="sym-1231182"></a>

## UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::TCheckedFormatStringPrivate

Source/Runtime/Core/Public/String/FormatStringSan.h, строка 514 · function

```
UE::Core::Private::FormatStringSan::TCheckedFormatStringPrivate::TCheckedFormatStringPrivate(const CharType (& Fmt)[N])
```

AST · строки 514–518

```
515 Инициализирует — : FormatString{Fmt}
517 Операция — static_assert((TIsValidVariadicFunctionArg<ArgTypes>::Value && ...), "Invalid argument(s) passed to Printf");
```

<a id="sym-1231183"></a>

## UE::String::HexToBytes

Source/Runtime/Core/Public/String/HexToBytes.h, строка 19 · prototype

```
int32 UE::String::HexToBytes(FWideStringView Hex,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203380)

Комментарий исходника

```
Convert an array of hex digits into an array of bytes.

@param Hex Array of hex digits to convert.
@param OutBytes [out] Array of at least (Hex.Len()+1)/2 output bytes.

@return Number of bytes written to the output.
```

<a id="sym-1231184"></a>

## UE::String::HexToBytes

Source/Runtime/Core/Public/String/HexToBytes.h, строка 20 · prototype

```
int32 UE::String::HexToBytes(FUtf8StringView Hex,uint8 * OutBytes)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203381)

<a id="sym-1231185"></a>

## UE::String::JoinQuotedBy

Source/Runtime/Core/Public/String/Join.h, строка 67 · function

```
Private::TJoinQuotedBy<RangeType,ProjectionType,DelimiterType,QuoteType> UE::String::JoinQuotedBy(RangeType && Range,ProjectionType Projection,DelimiterType && Delimiter,QuoteType && Quote)
```

AST · строки 67–71

```
70 Возвращает {Forward<RangeType>(Range), MoveTemp(Projection), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote)}
```

<a id="sym-1231186"></a>

## UE::String::JoinQuotedByTo

Source/Runtime/Core/Public/String/Join.h, строка 86 · function

```
TStringBuilderBase<CharType> & UE::String::JoinQuotedByTo(RangeType && Range,ProjectionType Projection,DelimiterType && Delimiter,QuoteType && Quote,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 86–107

```
93 Объявляет — bool bFirst = true;
94 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
96   Если (bFirst)
98     Записывает в bFirst значение false
100   Иначе
102     Операция — Builder << Delimiter
104   Операция — Builder << Quote << Invoke(Projection, Elem) << Quote
106 Возвращает Builder
```

<a id="sym-1231187"></a>

## UE::String::JoinQuoted

Source/Runtime/Core/Public/String/Join.h, строка 121 · function

```
Private::TJoinQuotedBy<RangeType,FIdentityFunctor,DelimiterType,QuoteType> UE::String::JoinQuoted(RangeType && Range,DelimiterType && Delimiter,QuoteType && Quote)
```

AST · строки 121–125

```
124 Возвращает {Forward<RangeType>(Range), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote)}
```

<a id="sym-1231188"></a>

## UE::String::JoinQuotedTo

Source/Runtime/Core/Public/String/Join.h, строка 139 · function

```
TStringBuilderBase<CharType> & UE::String::JoinQuotedTo(RangeType && Range,DelimiterType && Delimiter,QuoteType && Quote,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 139–146

```
145 Возвращает JoinQuotedByTo(Forward<RangeType>(Range), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote), Builder)
```

<a id="sym-1231189"></a>

## UE::String::JoinBy

Source/Runtime/Core/Public/String/Join.h, строка 159 · function

```
Private::TJoinBy<RangeType,ProjectionType,DelimiterType> UE::String::JoinBy(RangeType && Range,ProjectionType Projection,DelimiterType && Delimiter)
```

AST · строки 159–163

```
162 Возвращает {Forward<RangeType>(Range), MoveTemp(Projection), Forward<DelimiterType>(Delimiter)}
```

<a id="sym-1231190"></a>

## UE::String::JoinByTo

Source/Runtime/Core/Public/String/Join.h, строка 176 · function

```
TStringBuilderBase<CharType> & UE::String::JoinByTo(RangeType && Range,ProjectionType Projection,DelimiterType && Delimiter,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 176–196

```
182 Объявляет — bool bFirst = true;
183 Перебор — for (auto&& Elem : Forward<RangeType>(Range))
185   Если (bFirst)
187     Записывает в bFirst значение false
189   Иначе
191     Операция — Builder << Delimiter
193   Операция — Builder << Invoke(Projection, Elem)
195 Возвращает Builder
```

<a id="sym-1231191"></a>

## UE::String::Join

Source/Runtime/Core/Public/String/Join.h, строка 208 · function

```
Private::TJoinBy<RangeType,FIdentityFunctor,DelimiterType> UE::String::Join(RangeType && Range,DelimiterType && Delimiter)
```

AST · строки 208–212

```
211 Возвращает {Forward<RangeType>(Range), FIdentityFunctor(), Forward<DelimiterType>(Delimiter)}
```

<a id="sym-1231192"></a>

## UE::String::JoinTo

Source/Runtime/Core/Public/String/Join.h, строка 224 · function

```
TStringBuilderBase<CharType> & UE::String::JoinTo(RangeType && Range,DelimiterType && Delimiter,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 224–227

```
226 Возвращает JoinByTo(Forward<RangeType>(Range), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Builder)
```

<a id="sym-1231193"></a>

## UE::String::JoinTupleQuotedBy

Source/Runtime/Core/Public/String/Join.h, строка 242 · function

```
Private::TJoinTupleQuotedBy<TupleType,ProjectionType,DelimiterType,QuoteType> UE::String::JoinTupleQuotedBy(TupleType && Tuple,ProjectionType Projection,DelimiterType && Delimiter,QuoteType && Quote)
```

AST · строки 242–246

```
245 Возвращает {Forward<TupleType>(Tuple), MoveTemp(Projection), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote)}
```

<a id="sym-1231194"></a>

## UE::String::JoinTupleQuotedByTo

Source/Runtime/Core/Public/String/Join.h, строка 262 · function

```
TStringBuilderBase<CharType> & UE::String::JoinTupleQuotedByTo(TupleType && Tuple,ProjectionType Projection,DelimiterType && Delimiter,QuoteType && Quote,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 262–283

```
269 Объявляет — bool bFirst = true;
270 Вызывает VisitTupleElements([&bFirst, &Projection, &Delimiter, &Quote, &Builder](auto&& Elem) { if (bFirst) { bFirst = false; } else { Builder << Delimiter; } Builder << Quote << Invoke(Projection, Elem) << Quote; }, Tuple)
282 Возвращает Builder
```

<a id="sym-1231195"></a>

## UE::String::JoinTupleQuotedByTo::__anond9a5268a0102

Source/Runtime/Core/Public/String/Join.h, строка 271 · function

```
UE::String::JoinTupleQuotedByTo::__anond9a5268a0102(auto&& Elem)
```

Лямбда AST · строки 271–281

```
270 Захват лямбды — [&bFirst, &Projection, &Delimiter, &Quote, &Builder]
272 Если (bFirst)
274   Записывает в bFirst значение false
276 Иначе
278   Операция — Builder << Delimiter
280 Операция — Builder << Quote << Invoke(Projection, Elem) << Quote
```

<a id="sym-1231196"></a>

## UE::String::JoinTupleQuoted

Source/Runtime/Core/Public/String/Join.h, строка 297 · function

```
Private::TJoinTupleQuotedBy<TupleType,FIdentityFunctor,DelimiterType,QuoteType> UE::String::JoinTupleQuoted(TupleType && Tuple,DelimiterType && Delimiter,QuoteType && Quote)
```

AST · строки 297–301

```
300 Возвращает {Forward<TupleType>(Tuple), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote)}
```

<a id="sym-1231197"></a>

## UE::String::JoinTupleQuotedTo

Source/Runtime/Core/Public/String/Join.h, строка 315 · function

```
TStringBuilderBase<CharType> & UE::String::JoinTupleQuotedTo(TupleType && Tuple,DelimiterType && Delimiter,QuoteType && Quote,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 315–322

```
321 Возвращает JoinTupleQuotedByTo(Forward<TupleType>(Tuple), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Forward<QuoteType>(Quote), Builder)
```

<a id="sym-1231198"></a>

## UE::String::JoinTupleBy

Source/Runtime/Core/Public/String/Join.h, строка 335 · function

```
Private::TJoinTupleBy<TupleType,ProjectionType,DelimiterType> UE::String::JoinTupleBy(TupleType && Tuple,ProjectionType Projection,DelimiterType && Delimiter)
```

AST · строки 335–339

```
338 Возвращает {Forward<TupleType>(Tuple), MoveTemp(Projection), Forward<DelimiterType>(Delimiter)}
```

<a id="sym-1231199"></a>

## UE::String::JoinTupleByTo

Source/Runtime/Core/Public/String/Join.h, строка 353 · function

```
TStringBuilderBase<CharType> & UE::String::JoinTupleByTo(TupleType && Tuple,ProjectionType Projection,DelimiterType && Delimiter,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 353–373

```
359 Объявляет — bool bFirst = true;
360 Вызывает VisitTupleElements([&bFirst, &Projection, &Delimiter, &Builder](auto&& Elem) { if (bFirst) { bFirst = false; } else { Builder << Delimiter; } Builder << Invoke(Projection, Elem); }, Tuple)
372 Возвращает Builder
```

<a id="sym-1231200"></a>

## UE::String::JoinTupleByTo::__anond9a5268a0202

Source/Runtime/Core/Public/String/Join.h, строка 361 · function

```
UE::String::JoinTupleByTo::__anond9a5268a0202(auto&& Elem)
```

Лямбда AST · строки 361–371

```
360 Захват лямбды — [&bFirst, &Projection, &Delimiter, &Builder]
362 Если (bFirst)
364   Записывает в bFirst значение false
366 Иначе
368   Операция — Builder << Delimiter
370 Операция — Builder << Invoke(Projection, Elem)
```

<a id="sym-1231201"></a>

## UE::String::JoinTuple

Source/Runtime/Core/Public/String/Join.h, строка 385 · function

```
Private::TJoinTupleBy<TupleType,FIdentityFunctor,DelimiterType> UE::String::JoinTuple(TupleType && Tuple,DelimiterType && Delimiter)
```

AST · строки 385–389

```
388 Возвращает {Forward<TupleType>(Tuple), FIdentityFunctor(), Forward<DelimiterType>(Delimiter)}
```

<a id="sym-1231202"></a>

## UE::String::JoinTupleTo

Source/Runtime/Core/Public/String/Join.h, строка 401 · function

```
TStringBuilderBase<CharType> & UE::String::JoinTupleTo(TupleType && Tuple,DelimiterType && Delimiter,TStringBuilderBase<CharType> & Builder)
```

Границы Ctags · строки 401–404

```
403 Возвращает JoinTupleByTo(Forward<TupleType>(Tuple), FIdentityFunctor(), Forward<DelimiterType>(Delimiter), Builder)
```

<a id="sym-1231203"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Join.h, строка 412 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,Private::TJoinQuotedBy<RangeType,ProjectionType,DelimiterType,QuoteType> && Adapter)
```

Границы Ctags · строки 412–422

```
416 Возвращает JoinQuotedByTo( Forward<RangeType>(Adapter.Range), MoveTemp(Adapter.Projection), Forward<DelimiterType>(Adapter.Delimiter), Forward<QuoteType>(Adapter.Quote), Builder)
```

<a id="sym-1231204"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Join.h, строка 425 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,Private::TJoinBy<RangeType,ProjectionType,DelimiterType> && Adapter)
```

Границы Ctags · строки 425–430

```
429 Возвращает JoinByTo(Forward<RangeType>(Adapter.Range), MoveTemp(Adapter.Projection), Forward<DelimiterType>(Adapter.Delimiter), Builder)
```

<a id="sym-1231205"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Join.h, строка 433 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,Private::TJoinTupleQuotedBy<TupleType,ProjectionType,DelimiterType,QuoteType> && Adapter)
```

Границы Ctags · строки 433–443

```
437 Возвращает JoinTupleQuotedByTo( Forward<TupleType>(Adapter.Tuple), MoveTemp(Adapter.Projection), Forward<DelimiterType>(Adapter.Delimiter), Forward<QuoteType>(Adapter.Quote), Builder)
```

<a id="sym-1231206"></a>

## UE::String::Private::operator <<

Source/Runtime/Core/Public/String/Join.h, строка 446 · function

```
TStringBuilderBase<CharType> & UE::String::Private::operator <<(TStringBuilderBase<CharType> & Builder,Private::TJoinTupleBy<TupleType,ProjectionType,DelimiterType> && Adapter)
```

Границы Ctags · строки 446–451

```
450 Возвращает JoinTupleByTo(Forward<TupleType>(Adapter.Tuple), MoveTemp(Adapter.Projection), Forward<DelimiterType>(Adapter.Delimiter), Builder)
```

<a id="sym-1231207"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 8 · prototype

```
void LexFromString(int8 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203382)

<a id="sym-1231208"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 9 · prototype

```
void LexFromString(int16 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203383)

<a id="sym-1231209"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 10 · prototype

```
void LexFromString(int32 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203384)

<a id="sym-1231210"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 11 · prototype

```
void LexFromString(int64 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203385)

<a id="sym-1231211"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 12 · prototype

```
void LexFromString(uint8 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203386)

<a id="sym-1231212"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 13 · prototype

```
void LexFromString(uint16 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203387)

<a id="sym-1231213"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 14 · prototype

```
void LexFromString(uint32 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203388)

<a id="sym-1231214"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 15 · prototype

```
void LexFromString(uint64 & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203389)

<a id="sym-1231215"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 16 · prototype

```
void LexFromString(float & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203390)

<a id="sym-1231216"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 17 · prototype

```
void LexFromString(double & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203391)

<a id="sym-1231217"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 18 · prototype

```
void LexFromString(bool & OutValue,const FStringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203392)

<a id="sym-1231218"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 20 · prototype

```
void LexFromString(int8 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203393)

<a id="sym-1231219"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 21 · prototype

```
void LexFromString(int16 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203394)

<a id="sym-1231220"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 22 · prototype

```
void LexFromString(int32 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203395)

<a id="sym-1231221"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 23 · prototype

```
void LexFromString(int64 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203396)

<a id="sym-1231222"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 24 · prototype

```
void LexFromString(uint8 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203397)

<a id="sym-1231223"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 25 · prototype

```
void LexFromString(uint16 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203398)

<a id="sym-1231224"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 26 · prototype

```
void LexFromString(uint32 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203399)

<a id="sym-1231225"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 27 · prototype

```
void LexFromString(uint64 & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203400)

<a id="sym-1231226"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 28 · prototype

```
void LexFromString(float & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203401)

<a id="sym-1231227"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 29 · prototype

```
void LexFromString(double & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203402)

<a id="sym-1231228"></a>

## LexFromString

Source/Runtime/Core/Public/String/LexFromString.h, строка 30 · prototype

```
void LexFromString(bool & OutValue,const FUtf8StringView & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203403)

<a id="sym-1231229"></a>

## UE::String::FromHostLineEndings

Source/Runtime/Core/Public/String/LineEndings.h, строка 11 · prototype

```
FString UE::String::FromHostLineEndings(const FString & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203404)

Комментарий исходника

```
Replaces all Line Endings with "\n" line terminator
```

<a id="sym-1231230"></a>

## UE::String::FromHostLineEndings

Source/Runtime/Core/Public/String/LineEndings.h, строка 12 · prototype

```
FString UE::String::FromHostLineEndings(FString && InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203405)

<a id="sym-1231231"></a>

## UE::String::FromHostLineEndingsInline

Source/Runtime/Core/Public/String/LineEndings.h, строка 13 · prototype

```
void UE::String::FromHostLineEndingsInline(FString & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203406)

<a id="sym-1231232"></a>

## UE::String::ToHostLineEndings

Source/Runtime/Core/Public/String/LineEndings.h, строка 16 · prototype

```
FString UE::String::ToHostLineEndings(const FString & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203407)

Комментарий исходника

```
Replaces all Line Endings with the host platform line terminator
```

<a id="sym-1231233"></a>

## UE::String::ToHostLineEndings

Source/Runtime/Core/Public/String/LineEndings.h, строка 17 · prototype

```
FString UE::String::ToHostLineEndings(FString && InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203408)

<a id="sym-1231234"></a>

## UE::String::ToHostLineEndingsInline

Source/Runtime/Core/Public/String/LineEndings.h, строка 18 · prototype

```
void UE::String::ToHostLineEndingsInline(FString & InString)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203409)

<a id="sym-1231235"></a>

## UE::String::IsNumeric

Source/Runtime/Core/Public/String/Numeric.h, строка 17 · prototype

```
bool UE::String::IsNumeric(FWideStringView View)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203412)

Комментарий исходника

```
Checks if the passed in string contains only digits, at most one dot, and optionally a +/- sign at the start.

@param View The string to check.

@return True if the string looks like a valid floating point number.
```

<a id="sym-1231236"></a>

## UE::String::IsNumeric

Source/Runtime/Core/Public/String/Numeric.h, строка 18 · prototype

```
bool UE::String::IsNumeric(FUtf8StringView View)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203413)

<a id="sym-1231237"></a>

## UE::String::IsNumericOnlyDigits

Source/Runtime/Core/Public/String/Numeric.h, строка 27 · prototype

```
bool UE::String::IsNumericOnlyDigits(FWideStringView View)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203414)

Комментарий исходника

```
Checks if the passed in string contains only digits.

@param View The string to check.

@return True if the string only contains numeric characters.
```

<a id="sym-1231238"></a>

## UE::String::IsNumericOnlyDigits

Source/Runtime/Core/Public/String/Numeric.h, строка 28 · prototype

```
bool UE::String::IsNumericOnlyDigits(FUtf8StringView View)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203415)

<a id="sym-1231239"></a>

## UE::String::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/String/ParseLines.h, строка 26 · prototype

```
UE::String::ENUM_CLASS_FLAGS(EParseLinesOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1231240"></a>

## UE::String::ParseLines

Source/Runtime/Core/Public/String/ParseLines.h, строка 37 · prototype

```
void UE::String::ParseLines(FWideStringView View,TFunctionRef<void (FWideStringView)> Visitor,EParseLinesOptions Options=EParseLinesOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203417)

Комментарий исходника

```
Visit every line in the input string as terminated by any of CRLF, CR, LF.

By default, empty lines are visited.

@param View      A view of the string to split into lines.
@param Visitor   A function that is called for each line.
@param Options   Flags to modify the default behavior.
```

<a id="sym-1231241"></a>

## UE::String::ParseLines

Source/Runtime/Core/Public/String/ParseLines.h, строка 41 · prototype

```
void UE::String::ParseLines(FUtf8StringView View,TFunctionRef<void (FUtf8StringView)> Visitor,EParseLinesOptions Options=EParseLinesOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203418)

<a id="sym-1231242"></a>

## UE::String::ParseLines

Source/Runtime/Core/Public/String/ParseLines.h, строка 57 · function

```
void UE::String::ParseLines(const StringViewType View,OutputType & Output,const EParseLinesOptions Options=EParseLinesOptions::None)
```

AST · строки 57–63

```
62 Вызывает ParseLines(View, [&Output](StringViewType Line) { Output.Add(Line); }, Options)
```

<a id="sym-1231243"></a>

## UE::String::ParseLines::__anonfe7196700102

Source/Runtime/Core/Public/String/ParseLines.h, строка 62 · function

```
UE::String::ParseLines::__anonfe7196700102(StringViewType Line)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [&Output]
62 Вызывает Output.Add(Line)
```

<a id="sym-1231244"></a>

## UE::String::ENUM_CLASS_FLAGS

Source/Runtime/Core/Public/String/ParseTokens.h, строка 30 · prototype

```
UE::String::ENUM_CLASS_FLAGS(EParseTokensOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1231245"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 42 · prototype

```
void UE::String::ParseTokens(FAnsiStringView View,ANSICHAR Delimiter,TFunctionRef<void (FAnsiStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203430)

Комментарий исходника

```
Visit every token in the input string, as separated by the delimiter.

By default, comparisons with the delimiter are case-sensitive and empty tokens are visited.

@param View        A view of the string to split into tokens.
@param Delimiter   A delimiter character to split on.
@param Visitor     A function that is called for each token.
@param Options     Flags to modify the default behavior.
```

<a id="sym-1231246"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 47 · prototype

```
void UE::String::ParseTokens(FWideStringView View,WIDECHAR Delimiter,TFunctionRef<void (FWideStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203431)

<a id="sym-1231247"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 52 · prototype

```
void UE::String::ParseTokens(FUtf8StringView View,UTF8CHAR Delimiter,TFunctionRef<void (FUtf8StringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203432)

<a id="sym-1231248"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 70 · function

```
void UE::String::ParseTokens(const FAnsiStringView View,const ANSICHAR Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 70–77

```
76 Возвращает ParseTokens(View, Delimiter, [&Output](FAnsiStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231249"></a>

## UE::String::ParseTokens::__anonf58f5ea90102

Source/Runtime/Core/Public/String/ParseTokens.h, строка 76 · function

```
UE::String::ParseTokens::__anonf58f5ea90102(FAnsiStringView Token)
```

Лямбда AST · строки 76–76

```
76 Захват лямбды — [&Output]
76 Вызывает Output.Add(Token)
```

<a id="sym-1231250"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 79 · function

```
void UE::String::ParseTokens(const FWideStringView View,const WIDECHAR Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 79–86

```
85 Возвращает ParseTokens(View, Delimiter, [&Output](FWideStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231251"></a>

## UE::String::ParseTokens::__anonf58f5ea90202

Source/Runtime/Core/Public/String/ParseTokens.h, строка 85 · function

```
UE::String::ParseTokens::__anonf58f5ea90202(FWideStringView Token)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&Output]
85 Вызывает Output.Add(Token)
```

<a id="sym-1231252"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 88 · function

```
void UE::String::ParseTokens(const FUtf8StringView View,const UTF8CHAR Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 88–95

```
94 Возвращает ParseTokens(View, Delimiter, [&Output](FUtf8StringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231253"></a>

## UE::String::ParseTokens::__anonf58f5ea90302

Source/Runtime/Core/Public/String/ParseTokens.h, строка 94 · function

```
UE::String::ParseTokens::__anonf58f5ea90302(FUtf8StringView Token)
```

Лямбда AST · строки 94–94

```
94 Захват лямбды — [&Output]
94 Вызывает Output.Add(Token)
```

<a id="sym-1231254"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 107 · prototype

```
void UE::String::ParseTokens(FAnsiStringView View,FAnsiStringView Delimiter,TFunctionRef<void (FAnsiStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203433)

Комментарий исходника

```
Visit every token in the input string, as separated by the delimiter.

By default, comparisons with the delimiter are case-sensitive and empty tokens are visited.

@param View        A view of the string to split into tokens.
@param Delimiter   A non-empty delimiter to split on.
@param Visitor     A function that is called for each token.
@param Options     Flags to modify the default behavior.
```

<a id="sym-1231255"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 112 · prototype

```
void UE::String::ParseTokens(FWideStringView View,FWideStringView Delimiter,TFunctionRef<void (FWideStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203434)

<a id="sym-1231256"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 117 · prototype

```
void UE::String::ParseTokens(FUtf8StringView View,FUtf8StringView Delimiter,TFunctionRef<void (FUtf8StringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203435)

<a id="sym-1231257"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 135 · function

```
void UE::String::ParseTokens(const FAnsiStringView View,const FAnsiStringView Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 135–142

```
141 Возвращает ParseTokens(View, Delimiter, [&Output](FAnsiStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231258"></a>

## UE::String::ParseTokens::__anonf58f5ea90402

Source/Runtime/Core/Public/String/ParseTokens.h, строка 141 · function

```
UE::String::ParseTokens::__anonf58f5ea90402(FAnsiStringView Token)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [&Output]
141 Вызывает Output.Add(Token)
```

<a id="sym-1231259"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 144 · function

```
void UE::String::ParseTokens(const FWideStringView View,const FWideStringView Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 144–151

```
150 Возвращает ParseTokens(View, Delimiter, [&Output](FWideStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231260"></a>

## UE::String::ParseTokens::__anonf58f5ea90502

Source/Runtime/Core/Public/String/ParseTokens.h, строка 150 · function

```
UE::String::ParseTokens::__anonf58f5ea90502(FWideStringView Token)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — [&Output]
150 Вызывает Output.Add(Token)
```

<a id="sym-1231261"></a>

## UE::String::ParseTokens

Source/Runtime/Core/Public/String/ParseTokens.h, строка 153 · function

```
void UE::String::ParseTokens(const FUtf8StringView View,const FUtf8StringView Delimiter,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 153–160

```
159 Возвращает ParseTokens(View, Delimiter, [&Output](FUtf8StringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231262"></a>

## UE::String::ParseTokens::__anonf58f5ea90602

Source/Runtime/Core/Public/String/ParseTokens.h, строка 159 · function

```
UE::String::ParseTokens::__anonf58f5ea90602(FUtf8StringView Token)
```

Лямбда AST · строки 159–159

```
159 Захват лямбды — [&Output]
159 Вызывает Output.Add(Token)
```

<a id="sym-1231263"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 172 · prototype

```
void UE::String::ParseTokensMultiple(FAnsiStringView View,TConstArrayView<ANSICHAR> Delimiters,TFunctionRef<void (FAnsiStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203436)

Комментарий исходника

```
Visit every token in the input string, as separated by any of the delimiters.

By default, comparisons with delimiters are case-sensitive and empty tokens are visited.

@param View         A view of the string to split into tokens.
@param Delimiters   An array of delimiter characters to split on.
@param Visitor      A function that is called for each token.
@param Options      Flags to modify the default behavior.
```

<a id="sym-1231264"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 177 · prototype

```
void UE::String::ParseTokensMultiple(FWideStringView View,TConstArrayView<WIDECHAR> Delimiters,TFunctionRef<void (FWideStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203437)

<a id="sym-1231265"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 182 · prototype

```
void UE::String::ParseTokensMultiple(FUtf8StringView View,TConstArrayView<UTF8CHAR> Delimiters,TFunctionRef<void (FUtf8StringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203438)

<a id="sym-1231266"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 200 · function

```
void UE::String::ParseTokensMultiple(const FAnsiStringView View,const TConstArrayView<ANSICHAR> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 200–207

```
206 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FAnsiStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231267"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90702

Source/Runtime/Core/Public/String/ParseTokens.h, строка 206 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90702(FAnsiStringView Token)
```

Лямбда AST · строки 206–206

```
206 Захват лямбды — [&Output]
206 Вызывает Output.Add(Token)
```

<a id="sym-1231268"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 209 · function

```
void UE::String::ParseTokensMultiple(const FWideStringView View,const TConstArrayView<WIDECHAR> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 209–216

```
215 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FWideStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231269"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90802

Source/Runtime/Core/Public/String/ParseTokens.h, строка 215 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90802(FWideStringView Token)
```

Лямбда AST · строки 215–215

```
215 Захват лямбды — [&Output]
215 Вызывает Output.Add(Token)
```

<a id="sym-1231270"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 218 · function

```
void UE::String::ParseTokensMultiple(const FUtf8StringView View,const TConstArrayView<UTF8CHAR> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 218–225

```
224 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FUtf8StringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231271"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90902

Source/Runtime/Core/Public/String/ParseTokens.h, строка 224 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90902(FUtf8StringView Token)
```

Лямбда AST · строки 224–224

```
224 Захват лямбды — [&Output]
224 Вызывает Output.Add(Token)
```

<a id="sym-1231272"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 239 · prototype

```
void UE::String::ParseTokensMultiple(FAnsiStringView View,TConstArrayView<FAnsiStringView> Delimiters,TFunctionRef<void (FAnsiStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203439)

Комментарий исходника

```
Visit every token in the input string, as separated by any of the delimiters.

By default, comparisons with delimiters are case-sensitive and empty tokens are visited.
Behavior is undefined when delimiters overlap each other, such as the delimiters
("AB, "BC") and the input string "1ABC2".

@param View         A view of the string to split into tokens.
@param Delimiters   An array of non-overlapping non-empty delimiters to split on.
@param Visitor      A function that is called for each token.
@param Options      Flags to modify the default behavior.
```

<a id="sym-1231273"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 244 · prototype

```
void UE::String::ParseTokensMultiple(FWideStringView View,TConstArrayView<FWideStringView> Delimiters,TFunctionRef<void (FWideStringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203440)

<a id="sym-1231274"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 249 · prototype

```
void UE::String::ParseTokensMultiple(FUtf8StringView View,TConstArrayView<FUtf8StringView> Delimiters,TFunctionRef<void (FUtf8StringView)> Visitor,EParseTokensOptions Options=EParseTokensOptions::None)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203441)

<a id="sym-1231275"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 269 · function

```
void UE::String::ParseTokensMultiple(const FAnsiStringView View,const TConstArrayView<FAnsiStringView> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 269–276

```
275 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FAnsiStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231276"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90a02

Source/Runtime/Core/Public/String/ParseTokens.h, строка 275 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90a02(FAnsiStringView Token)
```

Лямбда AST · строки 275–275

```
275 Захват лямбды — [&Output]
275 Вызывает Output.Add(Token)
```

<a id="sym-1231277"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 278 · function

```
void UE::String::ParseTokensMultiple(const FWideStringView View,const TConstArrayView<FWideStringView> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 278–285

```
284 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FWideStringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231278"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90b02

Source/Runtime/Core/Public/String/ParseTokens.h, строка 284 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90b02(FWideStringView Token)
```

Лямбда AST · строки 284–284

```
284 Захват лямбды — [&Output]
284 Вызывает Output.Add(Token)
```

<a id="sym-1231279"></a>

## UE::String::ParseTokensMultiple

Source/Runtime/Core/Public/String/ParseTokens.h, строка 287 · function

```
void UE::String::ParseTokensMultiple(const FUtf8StringView View,const TConstArrayView<FUtf8StringView> Delimiters,OutputType & Output,const EParseTokensOptions Options=EParseTokensOptions::None)
```

AST · строки 287–294

```
293 Вызывает ParseTokensMultiple(View, Delimiters, [&Output](FUtf8StringView Token) { Output.Add(Token); }, Options)
```

<a id="sym-1231280"></a>

## UE::String::ParseTokensMultiple::__anonf58f5ea90c02

Source/Runtime/Core/Public/String/ParseTokens.h, строка 293 · function

```
UE::String::ParseTokensMultiple::__anonf58f5ea90c02(FUtf8StringView Token)
```

Лямбда AST · строки 293–293

```
293 Захват лямбды — [&Output]
293 Вызывает Output.Add(Token)
```

<a id="sym-1231281"></a>

## UE::String::RemoveFromStart

Source/Runtime/Core/Public/String/RemoveFrom.h, строка 12 · function

```
TStringView<CharType> UE::String::RemoveFromStart(const TStringView<CharType> View,const TStringView<CharType> Prefix,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

AST · строки 12–15

```
14 Возвращает View.StartsWith(Prefix, SearchCase) ? View.RightChop(Prefix.Len()) : View
```

<a id="sym-1231282"></a>

## UE::String::RemoveFromEnd

Source/Runtime/Core/Public/String/RemoveFrom.h, строка 18 · function

```
TStringView<CharType> UE::String::RemoveFromEnd(const TStringView<CharType> View,const TStringView<CharType> Prefix,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

AST · строки 18–21

```
20 Возвращает View.EndsWith(Prefix, SearchCase) ? View.LeftChop(Prefix.Len()) : View
```

<a id="sym-1231283"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Public/String/Split.h, строка 23 · prototype

```
bool UE::String::SplitFirst(FAnsiStringView View,FAnsiStringView Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203451)

Комментарий исходника

```
Split the view on the first occurrence of the search string.

@param View The string to split.
@param Search The string to search for and split on.
@param OutLeft Receives the part of the view to the left of the search string if it is found.
@param OutRight Receives the part of the view to the right of the search string if it is found.
@param SearchCase Whether the comparison should ignore case.
@return true if the search string was found and the outputs were written, otherwise false.
```

<a id="sym-1231284"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Public/String/Split.h, строка 24 · prototype

```
bool UE::String::SplitFirst(FUtf8StringView View,FUtf8StringView Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203452)

<a id="sym-1231285"></a>

## UE::String::SplitFirst

Source/Runtime/Core/Public/String/Split.h, строка 25 · prototype

```
bool UE::String::SplitFirst(FWideStringView View,FWideStringView Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203453)

<a id="sym-1231286"></a>

## UE::String::SplitLast

Source/Runtime/Core/Public/String/Split.h, строка 37 · prototype

```
bool UE::String::SplitLast(FAnsiStringView View,FAnsiStringView Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203454)

Комментарий исходника

```
Split the view on the last occurrence of the search string.

@param View The string to split.
@param Search The string to search for and split on.
@param OutLeft Receives the part of the view to the left of the search string if it is found.
@param OutRight Receives the part of the view to the right of the search string if it is found.
@param SearchCase Whether the comparison should ignore case.
@return true if the search string was found and the outputs were written, otherwise false.
```

<a id="sym-1231287"></a>

## UE::String::SplitLast

Source/Runtime/Core/Public/String/Split.h, строка 38 · prototype

```
bool UE::String::SplitLast(FUtf8StringView View,FUtf8StringView Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203455)

<a id="sym-1231288"></a>

## UE::String::SplitLast

Source/Runtime/Core/Public/String/Split.h, строка 39 · prototype

```
bool UE::String::SplitLast(FWideStringView View,FWideStringView Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203456)

<a id="sym-1231289"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Public/String/Split.h, строка 52 · prototype

```
bool UE::String::SplitFirstOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203457)

Комментарий исходника

```
Split the view on the first occurrence of any search string.

@param View The string to split.
@param Search The strings to search for and split on.
@param OutLeft Receives the part of the view to the left of the search string if it is found.
@param OutRight Receives the part of the view to the right of the search string if it is found.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search string that matched.
@return true if the search string was found and the outputs were written, otherwise false.
```

<a id="sym-1231290"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Public/String/Split.h, строка 53 · prototype

```
bool UE::String::SplitFirstOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203458)

<a id="sym-1231291"></a>

## UE::String::SplitFirstOfAny

Source/Runtime/Core/Public/String/Split.h, строка 54 · prototype

```
bool UE::String::SplitFirstOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203459)

<a id="sym-1231292"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Public/String/Split.h, строка 67 · prototype

```
bool UE::String::SplitLastOfAny(FAnsiStringView View,TConstArrayView<FAnsiStringView> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203460)

Комментарий исходника

```
Split the view on the last occurrence of any search string.

@param View The string to split.
@param Search The strings to search for and split on.
@param OutLeft Receives the part of the view to the left of the search string if it is found.
@param OutRight Receives the part of the view to the right of the search string if it is found.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search string that matched.
@return true if the search string was found and the outputs were written, otherwise false.
```

<a id="sym-1231293"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Public/String/Split.h, строка 68 · prototype

```
bool UE::String::SplitLastOfAny(FUtf8StringView View,TConstArrayView<FUtf8StringView> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203461)

<a id="sym-1231294"></a>

## UE::String::SplitLastOfAny

Source/Runtime/Core/Public/String/Split.h, строка 69 · prototype

```
bool UE::String::SplitLastOfAny(FWideStringView View,TConstArrayView<FWideStringView> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203462)

<a id="sym-1231295"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Public/String/Split.h, строка 81 · prototype

```
bool UE::String::SplitFirstChar(FAnsiStringView View,ANSICHAR Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203463)

Комментарий исходника

```
Split the view on the first occurrence of the search character.

@param View The string to split.
@param Search The character to search for and split on.
@param OutLeft Receives the part of the view to the left of the search character if it is found.
@param OutRight Receives the part of the view to the right of the search character if it is found.
@param SearchCase Whether the comparison should ignore case.
@return true if the search character was found and the outputs were written, otherwise false.
```

<a id="sym-1231296"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Public/String/Split.h, строка 82 · prototype

```
bool UE::String::SplitFirstChar(FUtf8StringView View,UTF8CHAR Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203464)

<a id="sym-1231297"></a>

## UE::String::SplitFirstChar

Source/Runtime/Core/Public/String/Split.h, строка 83 · prototype

```
bool UE::String::SplitFirstChar(FWideStringView View,WIDECHAR Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203465)

<a id="sym-1231298"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Public/String/Split.h, строка 95 · prototype

```
bool UE::String::SplitLastChar(FAnsiStringView View,ANSICHAR Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203466)

Комментарий исходника

```
Split the view on the last occurrence of the search character.

@param View The string to split.
@param Search The character to search for and split on.
@param OutLeft Receives the part of the view to the left of the search character if it is found.
@param OutRight Receives the part of the view to the right of the search character if it is found.
@param SearchCase Whether the comparison should ignore case.
@return true if the search character was found and the outputs were written, otherwise false.
```

<a id="sym-1231299"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Public/String/Split.h, строка 96 · prototype

```
bool UE::String::SplitLastChar(FUtf8StringView View,UTF8CHAR Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203467)

<a id="sym-1231300"></a>

## UE::String::SplitLastChar

Source/Runtime/Core/Public/String/Split.h, строка 97 · prototype

```
bool UE::String::SplitLastChar(FWideStringView View,WIDECHAR Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203468)

<a id="sym-1231301"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 110 · prototype

```
bool UE::String::SplitFirstOfAnyChar(FAnsiStringView View,TConstArrayView<ANSICHAR> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203469)

Комментарий исходника

```
Split the view on the first occurrence of any search character.

@param View The string to split.
@param Search The characters to search for and split on.
@param OutLeft Receives the part of the view to the left of the search character if it is found.
@param OutRight Receives the part of the view to the right of the search character if it is found.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search character that matched.
@return true if the search character was found and the outputs were written, otherwise false.
```

<a id="sym-1231302"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 111 · prototype

```
bool UE::String::SplitFirstOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203470)

<a id="sym-1231303"></a>

## UE::String::SplitFirstOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 112 · prototype

```
bool UE::String::SplitFirstOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203471)

<a id="sym-1231304"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 125 · prototype

```
bool UE::String::SplitLastOfAnyChar(FAnsiStringView View,TConstArrayView<ANSICHAR> Search,FAnsiStringView & OutLeft,FAnsiStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203472)

Комментарий исходника

```
Split the view on the last occurrence of any search character.

@param View The string to split.
@param Search The characters to search for and split on.
@param OutLeft Receives the part of the view to the left of the search character if it is found.
@param OutRight Receives the part of the view to the right of the search character if it is found.
@param SearchCase Whether the comparison should ignore case.
@param OutMatchIndex Receives the index of the search character that matched.
@return true if the search character was found and the outputs were written, otherwise false.
```

<a id="sym-1231305"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 126 · prototype

```
bool UE::String::SplitLastOfAnyChar(FUtf8StringView View,TConstArrayView<UTF8CHAR> Search,FUtf8StringView & OutLeft,FUtf8StringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203473)

<a id="sym-1231306"></a>

## UE::String::SplitLastOfAnyChar

Source/Runtime/Core/Public/String/Split.h, строка 127 · prototype

```
bool UE::String::SplitLastOfAnyChar(FWideStringView View,TConstArrayView<WIDECHAR> Search,FWideStringView & OutLeft,FWideStringView & OutRight,ESearchCase::Type SearchCase=ESearchCase::CaseSensitive,int32 * OutMatchIndex=nullptr)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203474)

<a id="sym-1231307"></a>

## UE::Tasks::FPipe::UE_NONCOPYABLE

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 31 · prototype

```
UE::Tasks::FPipe::UE_NONCOPYABLE(FPipe)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231308"></a>

## UE::Tasks::FPipe::FPipe

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 35 · function

```
UE::Tasks::FPipe::FPipe(const TCHAR * InDebugName)
```

AST · строки 35–38

```
36 Инициализирует — : EmptyEventRef(MakeShared<UE::FEventCount>()) , DebugName(InDebugName)
38 Пустое тело функции.
```

<a id="sym-1231309"></a>

## UE::Tasks::FPipe::~FPipe

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 40 · function

```
UE::Tasks::FPipe::~FPipe()
```

AST · строки 40–43

```
42 Вызывает check(!HasWork())
```

<a id="sym-1231310"></a>

## UE::Tasks::FPipe::HasWork

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 46 · function

```
bool UE::Tasks::FPipe::HasWork() const
```

AST · строки 46–49

```
48 Возвращает TaskCount.load(std::memory_order_relaxed) != 0
```

<a id="sym-1231311"></a>

## UE::Tasks::FPipe::WaitUntilEmpty

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 53 · prototype

```
bool UE::Tasks::FPipe::WaitUntilEmpty(FTimespan Timeout=FTimespan::MaxValue ())
```

[Разбор связанной реализации](symbols-1204.md#sym-1203477)

Комментарий исходника

```
waits until the pipe is empty (its last task is executed)
should be used only after no more tasks are launched in the pipe, e.g. preparing for the pipe destruction
```

<a id="sym-1231312"></a>

## UE::Tasks::FPipe::Launch

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 63 · function

```
TTask<TInvokeResult_T<TaskBodyType>> UE::Tasks::FPipe::Launch(const TCHAR * InDebugName,TaskBodyType && TaskBody,ETaskPriority Priority=ETaskPriority::Default,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 63–80

```
72 Операция — using FResult = TInvokeResult_T<TaskBodyType>;
73 Операция — using FExecutableTask = Private::TExecutableTask<std::decay_t<TaskBodyType>>;
75 Объявляет — FExecutableTask* Task = FExecutableTask::Create(InDebugName, Forward<TaskBodyType>(TaskBody), Priority, ExtendedPriority, Flags);
76 Вызывает TaskCount.fetch_add(1, std::memory_order_acq_rel)
77 Вызывает Task->SetPipe(*this)
78 Вызывает Task->TryLaunch(sizeof(*Task))
79 Возвращает TTask<FResult>{ Task }
```

<a id="sym-1231313"></a>

## UE::Tasks::FPipe::Launch

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 90 · function

```
TTask<TInvokeResult_T<TaskBodyType>> UE::Tasks::FPipe::Launch(const TCHAR * InDebugName,TaskBodyType && TaskBody,PrerequisitesCollectionType && Prerequisites,ETaskPriority Priority=ETaskPriority::Default,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 90–113

```
100 Операция — using FResult = TInvokeResult_T<TaskBodyType>;
101 Операция — using FExecutableTask = Private::TExecutableTask<std::decay_t<TaskBodyType>>;
103 Объявляет — FExecutableTask* Task = FExecutableTask::Create(InDebugName, Forward<TaskBodyType>(TaskBody), Priority, ExtendedPriority, Flags);
104 Вызывает TaskCount.fetch_add(1, std::memory_order_acq_rel)
109 Вызывает Task->SetPipe(*this)
110 Вызывает Task->AddPrerequisites(Forward<PrerequisitesCollectionType>(Prerequisites))
111 Вызывает Task->TryLaunch(sizeof(*Task))
112 Возвращает TTask<FResult>{ Task }
```

<a id="sym-1231314"></a>

## UE::Tasks::FPipe::IsInContext

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 117 · prototype

```
bool UE::Tasks::FPipe::IsInContext() const
```

[Разбор связанной реализации](symbols-1204.md#sym-1203483)

Комментарий исходника

```
checks if pipe's task is being executed by the current thread. Allows to check if accessing a resource protected by a pipe
is thread-safe
```

<a id="sym-1231315"></a>

## UE::Tasks::FPipe::PushIntoPipe

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 125 · prototype

```
Private::FTaskBase * UE::Tasks::FPipe::PushIntoPipe(Private::FTaskBase & Task)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203475)

Комментарий исходника

```
pushes given task into the pipe: adds the task as a subsequent to the last task if any and sets it as the new last task
returns the accounted reference to the previous piped task if we managed to register the given task as its subsequent, otherwise nullptr.
the reference must be released by the caller when not needed anymore
```

<a id="sym-1231316"></a>

## UE::Tasks::FPipe::ClearTask

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 129 · prototype

```
void UE::Tasks::FPipe::ClearTask(Private::FTaskBase & Task)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203476)

Комментарий исходника

```
pipe holds a "weak" reference to a task. the task must be cleared from the pipe when its execution finished before its completion,
otherwise the next piped task can try to add itself as a subsequent to an already destroyed task.
```

<a id="sym-1231317"></a>

## UE::Tasks::FPipe::ExecutionStarted

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 132 · prototype

```
void UE::Tasks::FPipe::ExecutionStarted()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203481)

Комментарий исходника

```
notifications about pipe's task execution
```

<a id="sym-1231318"></a>

## UE::Tasks::FPipe::ExecutionFinished

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 133 · prototype

```
void UE::Tasks::FPipe::ExecutionFinished()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203482)

<a id="sym-1231319"></a>

## UE::Tasks::FPipe::GetDebugName

Source/Runtime/Core/Public/Tasks/Pipe.h, строка 140 · function

```
FORCENOINLINE const TCHAR * UE::Tasks::FPipe::GetDebugName() const
```

AST · строки 140–143

```
142 Возвращает DebugName
```

<a id="sym-1231320"></a>

## UE::Tasks::Private::FTaskHandle::FTaskHandle

Source/Runtime/Core/Public/Tasks/Task.h, строка 41 · prototype

```
UE::Tasks::Private::FTaskHandle::FTaskHandle()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231321"></a>

## UE::Tasks::Private::FTaskHandle::IsValid

Source/Runtime/Core/Public/Tasks/Task.h, строка 44 · function

```
bool UE::Tasks::Private::FTaskHandle::IsValid() const
```

Возвращает результат Pimpl.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Pimpl.IsValid()
```

<a id="sym-1231322"></a>

## UE::Tasks::Private::FTaskHandle::IsCompleted

Source/Runtime/Core/Public/Tasks/Task.h, строка 50 · function

```
bool UE::Tasks::Private::FTaskHandle::IsCompleted() const
```

AST · строки 50–53

```
52 Возвращает !IsValid() || Pimpl->IsCompleted()
```

<a id="sym-1231323"></a>

## UE::Tasks::Private::FTaskHandle::Wait

Source/Runtime/Core/Public/Tasks/Task.h, строка 60 · function

```
bool UE::Tasks::Private::FTaskHandle::Wait(FTimespan Timeout) const
```

AST · строки 60–63

```
62 Возвращает !IsValid() || Pimpl->Wait(FTimeout{ Timeout })
```

<a id="sym-1231324"></a>

## UE::Tasks::Private::FTaskHandle::Wait

Source/Runtime/Core/Public/Tasks/Task.h, строка 70 · function

```
bool UE::Tasks::Private::FTaskHandle::Wait() const
```

AST · строки 70–80

```
72 Если (IsValid())
74   Вызывает Pimpl->Wait()
79 Возвращает true
```

<a id="sym-1231325"></a>

## UE::Tasks::Private::FTaskHandle::TryRetractAndExecute

Source/Runtime/Core/Public/Tasks/Task.h, строка 86 · function

```
bool UE::Tasks::Private::FTaskHandle::TryRetractAndExecute()
```

AST · строки 86–90

```
88 Вызывает Pimpl->TryRetractAndExecute(FTimeout::Never())
89 Возвращает IsCompleted()
```

<a id="sym-1231326"></a>

## UE::Tasks::Private::FTaskHandle::Launch

Source/Runtime/Core/Public/Tasks/Task.h, строка 102 · function

```
void UE::Tasks::Private::FTaskHandle::Launch(const TCHAR * DebugName,TaskBodyType && TaskBody,ETaskPriority Priority=ETaskPriority::Normal,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 102–116

```
109 Вызывает check(!IsValid())
111 Операция — using FExecutableTask = Private::TExecutableTask<std::decay_t<TaskBodyType>>;
112 Объявляет — FExecutableTask* Task = FExecutableTask::Create(DebugName, Forward<TaskBodyType>(TaskBody), Priority, ExtendedPriority, Flags);
114 Записывает в *Pimpl.GetInitReference() значение Task
115 Вызывает Task->TryLaunch(sizeof(*Task))
```

<a id="sym-1231327"></a>

## UE::Tasks::Private::FTaskHandle::Launch

Source/Runtime/Core/Public/Tasks/Task.h, строка 130 · function

```
void UE::Tasks::Private::FTaskHandle::Launch(const TCHAR * DebugName,TaskBodyType && TaskBody,PrerequisitesCollectionType && Prerequisites,ETaskPriority Priority=ETaskPriority::Normal,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 130–146

```
138 Вызывает check(!IsValid())
140 Операция — using FExecutableTask = Private::TExecutableTask<std::decay_t<TaskBodyType>>;
141 Объявляет — FExecutableTask* Task = FExecutableTask::Create(DebugName, Forward<TaskBodyType>(TaskBody), Priority, ExtendedPriority, Flags);
142 Вызывает Task->AddPrerequisites(Forward<PrerequisitesCollectionType>(Prerequisites))
144 Записывает в *Pimpl.GetInitReference() значение Task
145 Вызывает Task->TryLaunch(sizeof(*Task))
```

<a id="sym-1231328"></a>

## UE::Tasks::Private::FTaskHandle::IsAwaitable

Source/Runtime/Core/Public/Tasks/Task.h, строка 149 · function

```
bool UE::Tasks::Private::FTaskHandle::IsAwaitable() const
```

AST · строки 149–152

```
151 Возвращает IsValid() && Pimpl->IsAwaitable()
```

<a id="sym-1231329"></a>

## UE::Tasks::Private::FTaskHandle::GetPriority

Source/Runtime/Core/Public/Tasks/Task.h, строка 155 · function

```
ETaskPriority UE::Tasks::Private::FTaskHandle::GetPriority() const
```

Возвращает результат Pimpl->GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–158

```
157 Возвращает Pimpl->GetPriority()
```

<a id="sym-1231330"></a>

## UE::Tasks::Private::FTaskHandle::GetExtendedPriority

Source/Runtime/Core/Public/Tasks/Task.h, строка 161 · function

```
EExtendedTaskPriority UE::Tasks::Private::FTaskHandle::GetExtendedPriority() const
```

Возвращает результат Pimpl->GetExtendedPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Pimpl->GetExtendedPriority()
```

<a id="sym-1231331"></a>

## UE::Tasks::Private::FTaskHandle::operator ==

Source/Runtime/Core/Public/Tasks/Task.h, строка 166 · function

```
bool UE::Tasks::Private::FTaskHandle::operator ==(const FTaskHandle & Other) const
```

Результат определяет оператор == для левого операнда Pimpl и правого операнда Other.Pimpl.

AST · строки 166–169

```
168 Возвращает Pimpl == Other.Pimpl
```

<a id="sym-1231332"></a>

## UE::Tasks::Private::FTaskHandle::operator !=

Source/Runtime/Core/Public/Tasks/Task.h, строка 171 · function

```
bool UE::Tasks::Private::FTaskHandle::operator !=(const FTaskHandle & Other) const
```

Результат определяет оператор != для левого операнда Pimpl и правого операнда Other.Pimpl.

AST · строки 171–174

```
173 Возвращает Pimpl != Other.Pimpl
```

<a id="sym-1231333"></a>

## UE::Tasks::Private::FTaskHandle::FTaskHandle

Source/Runtime/Core/Public/Tasks/Task.h, строка 199 · function

```
UE::Tasks::Private::FTaskHandle::FTaskHandle(FTaskBase * Other)
```

AST · строки 199–201

```
200 Инициализирует — : Pimpl(Other, /*bAddRef = */false)
201 Пустое тело функции.
```

<a id="sym-1231334"></a>

## UE::Tasks::TTask::TTask

Source/Runtime/Core/Public/Tasks/Task.h, строка 218 · prototype

```
UE::Tasks::TTask::TTask()
```

Явное объявление · строки 218–218

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231335"></a>

## UE::Tasks::TTask::GetResult

Source/Runtime/Core/Public/Tasks/Task.h, строка 221 · function

```
ResultType & UE::Tasks::TTask::GetResult()
```

Границы Ctags · строки 221–226

```
223 Вызывает check(IsValid())
224 Вызывает FTaskHandle::Wait()
225 Возвращает static_cast<Private::TTaskWithResult<ResultType>*>(Pimpl.GetReference())->GetResult()
```

<a id="sym-1231336"></a>

## UE::Tasks::TTask::TTask

Source/Runtime/Core/Public/Tasks/Task.h, строка 232 · function

```
UE::Tasks::TTask::TTask(Private::FTaskBase * Other)
```

AST · строки 232–234

```
233 Инициализирует — : FTaskHandle(Other)
234 Пустое тело функции.
```

<a id="sym-1231337"></a>

## UE::Tasks::TTask::TTask

Source/Runtime/Core/Public/Tasks/Task.h, строка 242 · prototype

```
UE::Tasks::TTask::TTask()
```

Явное объявление · строки 242–242

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231338"></a>

## UE::Tasks::TTask::GetResult

Source/Runtime/Core/Public/Tasks/Task.h, строка 245 · function

```
void UE::Tasks::TTask::GetResult()
```

AST · строки 245–249

```
247 Вызывает check(IsValid())
248 Вызывает Wait()
```

<a id="sym-1231339"></a>

## UE::Tasks::TTask::TTask

Source/Runtime/Core/Public/Tasks/Task.h, строка 255 · function

```
UE::Tasks::TTask::TTask(Private::FTaskBase * Other)
```

AST · строки 255–257

```
256 Инициализирует — : FTaskHandle(Other)
257 Пустое тело функции.
```

<a id="sym-1231340"></a>

## UE::Tasks::FTaskEvent::FTaskEvent

Source/Runtime/Core/Public/Tasks/Task.h, строка 267 · function

```
UE::Tasks::FTaskEvent::FTaskEvent(const TCHAR * DebugName)
```

AST · строки 267–270

```
268 Инициализирует — : Private::FTaskHandle(Private::FTaskEventBase::Create(DebugName))
269 Пустое тело функции.
```

<a id="sym-1231341"></a>

## UE::Tasks::FTaskEvent::AddPrerequisites

Source/Runtime/Core/Public/Tasks/Task.h, строка 274 · function

```
void UE::Tasks::FTaskEvent::AddPrerequisites(const PrerequisitesType & Prerequisites)
```

Передаёт управление Pimpl->AddPrerequisites с аргументами Prerequisites. Сам вызов записан как отдельная инструкция.

AST · строки 274–277

```
276 Вызывает Pimpl->AddPrerequisites(Prerequisites)
```

<a id="sym-1231342"></a>

## UE::Tasks::FTaskEvent::Trigger

Source/Runtime/Core/Public/Tasks/Task.h, строка 280 · function

```
void UE::Tasks::FTaskEvent::Trigger()
```

AST · строки 280–286

```
282 Если (!IsCompleted())
284   Вызывает Pimpl->Trigger(sizeof(*Pimpl))
```

<a id="sym-1231343"></a>

## UE::Tasks::Launch

Source/Runtime/Core/Public/Tasks/Task.h, строка 299 · function

```
TTask<TInvokeResult_T<TaskBodyType>> UE::Tasks::Launch(const TCHAR * DebugName,TaskBodyType && TaskBody,ETaskPriority Priority=ETaskPriority::Normal,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 299–310

```
306 Операция — using FResult = TInvokeResult_T<TaskBodyType>;
307 Объявляет — TTask<FResult> Task;
308 Вызывает Task.Launch(DebugName, Forward<TaskBodyType>(TaskBody), Priority, ExtendedPriority, Flags)
309 Возвращает Task
```

<a id="sym-1231344"></a>

## UE::Tasks::Launch

Source/Runtime/Core/Public/Tasks/Task.h, строка 324 · function

```
TTask<TInvokeResult_T<TaskBodyType>> UE::Tasks::Launch(const TCHAR * DebugName,TaskBodyType && TaskBody,PrerequisitesCollectionType && Prerequisites,ETaskPriority Priority=ETaskPriority::Normal,EExtendedTaskPriority ExtendedPriority=EExtendedTaskPriority::None,ETaskFlags Flags=ETaskFlags::None)
```

AST · строки 324–336

```
332 Операция — using FResult = TInvokeResult_T<TaskBodyType>;
333 Объявляет — TTask<FResult> Task;
334 Вызывает Task.Launch(DebugName, Forward<TaskBodyType>(TaskBody), Forward<PrerequisitesCollectionType>(Prerequisites), Priority, ExtendedPriority, Flags)
335 Возвращает Task
```

<a id="sym-1231345"></a>

## UE::Tasks::Private::PrerequisitesUnpacker

Source/Runtime/Core/Public/Tasks/Task.h, строка 341 · function

```
void UE::Tasks::Private::PrerequisitesUnpacker(ArrayType & Array,FirstTaskType & FirstTask,OtherTasksTypes &...OtherTasks)
```

AST · строки 341–345

```
343 Записывает в Array[Index] значение FirstTask.Pimpl.GetReference()
344 Вызывает PrerequisitesUnpacker<Index + 1>(Array, OtherTasks...)
```

<a id="sym-1231346"></a>

## UE::Tasks::Private::PrerequisitesUnpacker

Source/Runtime/Core/Public/Tasks/Task.h, строка 348 · function

```
void UE::Tasks::Private::PrerequisitesUnpacker(ArrayType & Array,TaskType & Task)
```

AST · строки 348–351

```
350 Записывает в Array[Index] значение Task.Pimpl.GetReference()
```

<a id="sym-1231347"></a>

## UE::Tasks::Private::IsCompleted

Source/Runtime/Core/Public/Tasks/Task.h, строка 354 · function

```
bool UE::Tasks::Private::IsCompleted(const HigherLevelTaskType & Prerequisite)
```

Возвращает результат Prerequisite.IsCompleted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает Prerequisite.IsCompleted()
```

<a id="sym-1231348"></a>

## UE::Tasks::Private::IsCompleted

Source/Runtime/Core/Public/Tasks/Task.h, строка 360 · function

```
bool UE::Tasks::Private::IsCompleted(const HigherLevelTaskType & Prerequisite)
```

AST · строки 360–363

```
362 Возвращает Prerequisite.IsValid() ? Prerequisite->IsCompleted() : false
```

<a id="sym-1231349"></a>

## UE::Tasks::Prerequisites

Source/Runtime/Core/Public/Tasks/Task.h, строка 369 · function

```
TStaticArray<Private::FTaskBase *,sizeof...(TaskTypes)> UE::Tasks::Prerequisites(TaskTypes &...Tasks)
```

AST · строки 369–374

```
371 Объявляет — TStaticArray<Private::FTaskBase*, sizeof...(TaskTypes)> Res;
372 Вызывает Private::PrerequisitesUnpacker<0>(Res, Tasks...)
373 Возвращает Res
```

<a id="sym-1231350"></a>

## UE::Tasks::Prerequisites

Source/Runtime/Core/Public/Tasks/Task.h, строка 377 · function

```
const TaskCollectionType & UE::Tasks::Prerequisites(const TaskCollectionType & Tasks)
```

Границы Ctags · строки 377–380

```
379 Возвращает Tasks
```

<a id="sym-1231351"></a>

## UE::Tasks::Wait

Source/Runtime/Core/Public/Tasks/Task.h, строка 383 · function

```
void UE::Tasks::Wait(FTask & Task)
```

Передаёт управление Task.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает Task.Wait()
```

<a id="sym-1231352"></a>

## UE::Tasks::Wait

Source/Runtime/Core/Public/Tasks/Task.h, строка 393 · function

```
bool UE::Tasks::Wait(const TaskCollectionType & Tasks,FTimespan InTimeout)
```

AST · строки 393–405

```
395 Объявляет — TaskTrace::FWaitingScope WaitingScope(Private::GetTraceIds(Tasks));
396 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(Tasks::Wait)
398 Возвращает UE::Tasks::Launch( TEXT("Waiting Task"), [](){}, UE::Tasks::Prerequisites(Tasks), ETaskPriority::Default /* doesn't matter */, EExtendedTaskPriority::Inline ).Wait(InTimeout)
```

<a id="sym-1231353"></a>

## UE::Tasks::Wait::__anon9b3a699c0102

Source/Runtime/Core/Public/Tasks/Task.h, строка 400 · function

```
UE::Tasks::Wait::__anon9b3a699c0102()
```

Лямбда AST · строки 400–400

```
400 Захват лямбды — []
400 Пустое тело функции.
```

<a id="sym-1231354"></a>

## UE::Tasks::WaitAny

Source/Runtime/Core/Public/Tasks/Task.h, строка 417 · function

```
int32 UE::Tasks::WaitAny(const TaskCollectionType & Tasks,FTimespan Timeout=FTimespan::MaxValue ())
```

AST · строки 417–464

```
419 Если (UNLIKELY(Tasks.Num() == 0))
421   Возвращает INDEX_NONE
425 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
427   Если (Private::IsCompleted(Tasks[Index]))
429     Возвращает Index
433 Операция — struct FSharedData { UE::FManualResetEvent Event; std::atomic<int32> CompletedTaskIndex{ 0 }; }
442 Объявляет — TSharedRef<FSharedData> SharedData = MakeShared<FSharedData>();
444 Цикл — for (int32 Index = 0; Index < Tasks.Num(); ++Index)
446   Вызывает Launch(UE_SOURCE_LOCATION, [SharedData, Index] { SharedData->CompletedTaskIndex.store(Index, std::memory_order_relaxed); SharedData->Event.Notify(); }, Prerequisites(Tasks[Index]), ETaskPriority::Default, EExtendedTaskPriority::Inline )
458 Если (SharedData->Event.WaitFor(UE::FMonotonicTimeSpan::FromMilliseconds(Timeout.GetTotalMilliseconds())))
460   Возвращает SharedData->CompletedTaskIndex.load(std::memory_order_relaxed)
463 Возвращает INDEX_NONE
```

<a id="sym-1231355"></a>

## UE::Tasks::WaitAny::__anon9b3a699c0202

Source/Runtime/Core/Public/Tasks/Task.h, строка 448 · function

```
UE::Tasks::WaitAny::__anon9b3a699c0202
```

Лямбда AST · строки 448–451

```
447 Захват лямбды — [SharedData, Index]
449 Вызывает SharedData->CompletedTaskIndex.store(Index, std::memory_order_relaxed)
450 Вызывает SharedData->Event.Notify()
```

<a id="sym-1231356"></a>

## UE::Tasks::Any

Source/Runtime/Core/Public/Tasks/Task.h, строка 468 · function

```
FTask UE::Tasks::Any(const TaskCollectionType & Tasks)
```

AST · строки 468–516

```
470 Если (UNLIKELY(Tasks.Num() == 0))
472   Возвращает FTask{}
475 Операция — struct FSharedData { explicit FSharedData(uint32 InitRefCount) : RefCount(InitRefCount) { } FTaskEvent Event{ UE_SOURCE_LOCATION }; std::atomic<uint32> RefCount; }
486 Объявляет — FSharedData* SharedData = new FSharedData(Tasks.Num());
488 Объявляет — FTaskEvent Result = SharedData->Event;
490 Перебор — for (const FTask& Task : Tasks)
492   Вызывает Launch(UE_SOURCE_LOCATION, [SharedData, Num = Tasks.Num()] { // cache the local copy as `SharedData` can be concurrently deleted right after decrementing the ref counter FTaskEvent Event = SharedData->Event; uint32 PrevRefCount = SharedData->RefCount.fetch_sub(1, std::memory_order_acq_rel); // acq_rel to sync between tasks if (UNLIKELY(PrevRefCount == Num)) { // the first completed task Event.Trigger(); } if (UNLIKELY(PrevRefCount == 1)) { // the last completed task delete SharedData; } }, Prerequisites(Task), ETaskPriority::Default, EExtendedTaskPriority::Inline )
515 Возвращает Result
```

<a id="sym-1231357"></a>

## UE::Tasks::Any::FSharedData::FSharedData

Source/Runtime/Core/Public/Tasks/Task.h, строка 477 · function

```
UE::Tasks::Any::FSharedData::FSharedData(uint32 InitRefCount)
```

AST · строки 477–480

```
478 Инициализирует — : RefCount(InitRefCount)
479 Пустое тело функции.
```

<a id="sym-1231358"></a>

## UE::Tasks::Any::__anon9b3a699c0302

Source/Runtime/Core/Public/Tasks/Task.h, строка 494 · function

```
UE::Tasks::Any::__anon9b3a699c0302
```

Лямбда AST · строки 494–508

```
493 Захват лямбды — [SharedData, Num = Tasks.Num()]
496 Объявляет — FTaskEvent Event = SharedData->Event;
497 Объявляет — uint32 PrevRefCount = SharedData->RefCount.fetch_sub(1, std::memory_order_acq_rel);
499 Если (UNLIKELY(PrevRefCount == Num))
501   Вызывает Event.Trigger()
504 Если (UNLIKELY(PrevRefCount == 1))
506   Операция — delete SharedData
```

<a id="sym-1231359"></a>

## UE::Tasks::AddNested

Source/Runtime/Core/Public/Tasks/Task.h, строка 524 · function

```
void UE::Tasks::AddNested(const TaskType & Nested)
```

AST · строки 524–529

```
526 Объявляет — Private::FTaskBase* Parent = Private::GetCurrentTask();
527 Вызывает check(Parent != nullptr)
528 Вызывает Parent->AddNested(*Nested.Pimpl)
```

<a id="sym-1231360"></a>

## UE::Tasks::MakeCompletedTask

Source/Runtime/Core/Public/Tasks/Task.h, строка 533 · function

```
TTask<ResultType> UE::Tasks::MakeCompletedTask(ArgTypes &&...Args)
```

AST · строки 533–540

```
535 Возвращает Launch( UE_SOURCE_LOCATION, [&] { return ResultType(Forward<ArgTypes>(Args)...); }, ETaskPriority::Default, // doesn't matter EExtendedTaskPriority::Inline)
```

<a id="sym-1231361"></a>

## UE::Tasks::MakeCompletedTask::__anon9b3a699c0402

Source/Runtime/Core/Public/Tasks/Task.h, строка 537 · function

```
UE::Tasks::MakeCompletedTask::__anon9b3a699c0402
```

Лямбда AST · строки 537–537

```
537 Захват лямбды — [&]
537 Возвращает ResultType(Forward<ArgTypes>(Args)...)
```

<a id="sym-1231362"></a>

## UE::Tasks::FTaskPriorityCVar::FTaskPriorityCVar

Source/Runtime/Core/Public/Tasks/Task.h, строка 551 · prototype

```
UE::Tasks::FTaskPriorityCVar::FTaskPriorityCVar(const TCHAR * Name,const TCHAR * Help,ETaskPriority DefaultPriority,EExtendedTaskPriority DefaultExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203515)

<a id="sym-1231363"></a>

## UE::Tasks::FTaskPriorityCVar::GetTaskPriority

Source/Runtime/Core/Public/Tasks/Task.h, строка 553 · function

```
ETaskPriority UE::Tasks::FTaskPriorityCVar::GetTaskPriority() const
```

AST · строки 553–556

```
555 Возвращает Priority
```

<a id="sym-1231364"></a>

## UE::Tasks::FTaskPriorityCVar::GetExtendedTaskPriority

Source/Runtime/Core/Public/Tasks/Task.h, строка 558 · function

```
EExtendedTaskPriority UE::Tasks::FTaskPriorityCVar::GetExtendedTaskPriority() const
```

AST · строки 558–561

```
560 Возвращает ExtendedPriority
```

<a id="sym-1231365"></a>

## UE::Tasks::FTaskPriorityCVar::CreateFullHelpText

Source/Runtime/Core/Public/Tasks/Task.h, строка 564 · prototype

```
FString UE::Tasks::FTaskPriorityCVar::CreateFullHelpText(const TCHAR * Name,const TCHAR * OriginalHelp)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203516)

<a id="sym-1231366"></a>

## UE::Tasks::FTaskPriorityCVar::ConfigStringFromPriorities

Source/Runtime/Core/Public/Tasks/Task.h, строка 565 · prototype

```
FString UE::Tasks::FTaskPriorityCVar::ConfigStringFromPriorities(ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203517)

<a id="sym-1231367"></a>

## UE::Tasks::FTaskPriorityCVar::OnSettingChanged

Source/Runtime/Core/Public/Tasks/Task.h, строка 566 · prototype

```
void UE::Tasks::FTaskPriorityCVar::OnSettingChanged(IConsoleVariable * Variable)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203518)

<a id="sym-1231368"></a>

## UE::Tasks::FCancellationToken::UE_NONCOPYABLE

Source/Runtime/Core/Public/Tasks/Task.h, строка 592 · prototype

```
UE::Tasks::FCancellationToken::UE_NONCOPYABLE(FCancellationToken)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231369"></a>

## UE::Tasks::FCancellationToken::FCancellationToken

Source/Runtime/Core/Public/Tasks/Task.h, строка 593 · prototype

```
UE::Tasks::FCancellationToken::FCancellationToken()
```

Явное объявление · строки 593–593

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231370"></a>

## UE::Tasks::FCancellationToken::Cancel

Source/Runtime/Core/Public/Tasks/Task.h, строка 595 · function

```
void UE::Tasks::FCancellationToken::Cancel()
```

Передаёт управление bCanceled.store с аргументами true, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает bCanceled.store(true, std::memory_order_relaxed)
```

<a id="sym-1231371"></a>

## UE::Tasks::FCancellationToken::IsCanceled

Source/Runtime/Core/Public/Tasks/Task.h, строка 600 · function

```
bool UE::Tasks::FCancellationToken::IsCanceled() const
```

Возвращает результат bCanceled.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 600–603

```
602 Возвращает bCanceled.load(std::memory_order_relaxed)
```

<a id="sym-1231372"></a>

## UE::Tasks::FCancellationTokenScope::FCancellationTokenScope

Source/Runtime/Core/Public/Tasks/Task.h, строка 612 · prototype

```
UE::Tasks::FCancellationTokenScope::FCancellationTokenScope(FCancellationToken & CancellationToken)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203525)

<a id="sym-1231373"></a>

## UE::Tasks::FCancellationTokenScope::FCancellationTokenScope

Source/Runtime/Core/Public/Tasks/Task.h, строка 613 · prototype

```
UE::Tasks::FCancellationTokenScope::FCancellationTokenScope(FCancellationToken * CancellationToken)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203526)

<a id="sym-1231374"></a>

## UE::Tasks::FCancellationTokenScope::~FCancellationTokenScope

Source/Runtime/Core/Public/Tasks/Task.h, строка 614 · prototype

```
UE::Tasks::FCancellationTokenScope::~FCancellationTokenScope()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203527)

<a id="sym-1231375"></a>

## UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken

Source/Runtime/Core/Public/Tasks/Task.h, строка 616 · prototype

```
FCancellationToken * UE::Tasks::FCancellationTokenScope::GetCurrentCancellationToken()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203528)

<a id="sym-1231376"></a>

## UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled

Source/Runtime/Core/Public/Tasks/Task.h, строка 618 · function

```
bool UE::Tasks::FCancellationTokenScope::IsCurrentWorkCanceled()
```

AST · строки 618–626

```
620 Если (FCancellationToken* CurrentCancellationToken = GetCurrentCancellationToken())
622   Возвращает CurrentCancellationToken->IsCanceled()
625 Возвращает false
```

<a id="sym-1231377"></a>

## UE::Tasks::FCancellationTokenScope::SetToken

Source/Runtime/Core/Public/Tasks/Task.h, строка 629 · prototype

```
void UE::Tasks::FCancellationTokenScope::SetToken(FCancellationToken * CancellationToken)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203524)

<a id="sym-1231378"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::FConcurrencySlots

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 20 · function

```
UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::FConcurrencySlots(uint32 MaxConcurrency)
```

AST · строки 20–27

```
21 Инициализирует — : FreeSlots(MaxConcurrency)
23 Цикл — for (uint32 Index = IndexOffset; Index < MaxConcurrency + IndexOffset; ++Index)
25   Вызывает FreeSlots.push(Index)
```

<a id="sym-1231379"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::Alloc

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 29 · function

```
bool UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::Alloc(uint32 & Slot)
```

AST · строки 29–38

```
31 Если (FreeSlots.try_pop(Slot))
33   Обновляет Slot операцией -= с IndexOffset
34   Возвращает true
37 Возвращает false
```

<a id="sym-1231380"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::Release

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 40 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FConcurrencySlots::Release(uint32 Slot)
```

Передаёт управление FreeSlots.push с аргументами Slot + IndexOffset. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FreeSlots.push(Slot + IndexOffset)
```

<a id="sym-1231381"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::FPimpl

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 63 · function

```
UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::FPimpl(uint32 InMaxConcurrency,ETaskPriority InTaskPriority)
```

AST · строки 63–68

```
64 Инициализирует — : ConcurrencySlots(InMaxConcurrency) , TaskPriority(InTaskPriority)
67 Вызывает ScheduledTasks.SetNum(InMaxConcurrency)
```

<a id="sym-1231382"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::~FPimpl

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 70 · prototype

```
UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::~FPimpl()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203484)

<a id="sym-1231383"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 73 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push(const TCHAR * DebugName,TaskFunctionType && TaskFunction)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231390)

<a id="sym-1231384"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Wait

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 75 · prototype

```
bool UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Wait(FTimespan Timeout)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203486)

<a id="sym-1231385"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::AddWorkItem

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 78 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::AddWorkItem(FLimiterTask * Task)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203485)

<a id="sym-1231386"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueue

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 79 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueue(uint32 ConcurrencySlot,bool bSkipFirstWakeUp)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203487)

<a id="sym-1231387"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromWorker

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 80 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromWorker(uint32 ConcurrencySlot)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203488)

<a id="sym-1231388"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromPush

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 81 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::ProcessQueueFromPush(uint32 ConcurrencySlot)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203489)

<a id="sym-1231389"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::CompleteWorkItem

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 82 · prototype

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::CompleteWorkItem(uint32 ConcurrencySlot)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203490)

<a id="sym-1231390"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 103 · function

```
void UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push(const TCHAR * DebugName,TaskFunctionType && TaskFunction)
```

AST · строки 103–158

```
105 Объявляет — FLimiterTask* LimiterTask = new FLimiterTask();
106 Объявляет — LowLevelTasks::FTask& Task = LimiterTask->Task;
107 Вызывает Task.Init( DebugName, TaskPriority, [ TaskFunction = MoveTemp(TaskFunction), this, // Assign Pimpl to keep the TaskConcurrenyLimiter alive as long as the Task we created is alive. Pimpl = TSharedFromThis<FPimpl>::AsShared(), // Assign FLimiterTask wrapper into a TRefCountPtr to keep the LimiterTask alive as long as its inner Task is alive. LimiterTask = TRefCountPtr<FLimiterTask>(LimiterTask) ]() { LowLevelTasks::FTask& Task = LimiterTask->Task; // We can't pass the ConcurrencySlot in the lambda during creation as
			// it's not actually acquired yet. The value is assigned during ProcessQueue // after we have called Alloc and received a ConcurrencySlot for it. uint32 ConcurrencySlot = (uint32)(UPTRINT)Task.GetUserData(); // This task is now executing, either on a taskthread that received the task we created, or on // the thread that called Wait if the waitthread reached the TryExpedite call before the // taskthread started the Task. // In the case that we are in the taskthread, we need to implement our two contracts: // 1. Remove Task from ScheduledTasks as soon as it starts. // This prevent waitthread wastefully calling TryExpedite in most cases. // Note a useless TryExpedite will still occur and be a noop if the threads are racing. // Remove the pointer so that we can later safely free the Tasks's memory. // 2. Call Release on Task when removing it from ScheduledTasks. // This balances AddRef done in ProcessQueue. // Note that if we reach here in the waitthread, then we have already removed the task from // ScheduledTasks and this call to exchange is a noop and we set bOwnLimiterTask=false. bool bOwnLimiterTask = ScheduledTasks[ConcurrencySlot].Task.exchange(nullptr, std::memory_order_release) != nullptr; if (bOwnLimiterTask) { // Whomever obtains the task from ScheduledTasks must release the reference LimiterTask->Release(); } TaskFunction(ConcurrencySlot); // Finish bookkeeping for the current task and look for more tasks to launch. // If we find another task to launch, have it use the ConcurrencySlot we just finished // with; note this means use of a ConcurrencySlot may shift around between threads. // For the first task we find, bias it towards the current worker thread if possible. // If we find more than one, kick off a new Task for the global scheduler to schedule, // for every task after the first. CompleteWorkItem(ConcurrencySlot); } )
157 Вызывает AddWorkItem(LimiterTask)
```

<a id="sym-1231391"></a>

## UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push::__anon4d29d97d0102

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 118 · function

```
UE::Tasks::TaskConcurrencyLimiter_Private::FPimpl::Push::__anon4d29d97d0102()
```

Лямбда AST · строки 118–154

```
110 Захват лямбды — [ TaskFunction = MoveTemp(TaskFunction), this, // Assign Pimpl to keep the TaskConcurrenyLimiter alive as long as the Task we created is alive. Pimpl = TSharedFromThis<FPimpl>::AsShared(), // Assign FLimiterTask wrapper into a TRefCountPtr to keep the LimiterTask alive as long as its inner Task is alive. LimiterTask = TRefCountPtr<FLimiterTask>(LimiterTask) ]
119 Объявляет — LowLevelTasks::FTask& Task = LimiterTask->Task;
124 Объявляет — uint32 ConcurrencySlot = (uint32)(UPTRINT)Task.GetUserData();
138 Объявляет — bool bOwnLimiterTask = ScheduledTasks[ConcurrencySlot].Task.exchange(nullptr, std::memory_order_release) != nullptr;
139 Если (bOwnLimiterTask)
142   Вызывает LimiterTask->Release()
145 Вызывает TaskFunction(ConcurrencySlot)
153 Вызывает CompleteWorkItem(ConcurrencySlot)
```

<a id="sym-1231392"></a>

## UE::Tasks::FTaskConcurrencyLimiter::FTaskConcurrencyLimiter

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 180 · function

```
UE::Tasks::FTaskConcurrencyLimiter::FTaskConcurrencyLimiter(uint32 MaxConcurrency,ETaskPriority TaskPriority=ETaskPriority::Default)
```

AST · строки 180–183

```
181 Инициализирует — : Pimpl(MakeShared<TaskConcurrencyLimiter_Private::FPimpl>(MaxConcurrency, TaskPriority))
182 Пустое тело функции.
```

<a id="sym-1231393"></a>

## UE::Tasks::FTaskConcurrencyLimiter::Push

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 195 · function

```
void UE::Tasks::FTaskConcurrencyLimiter::Push(const TCHAR * DebugName,TaskFunctionType && TaskFunction)
```

AST · строки 195–198

```
197 Вызывает Pimpl->Push(DebugName, MoveTemp(TaskFunction))
```

<a id="sym-1231394"></a>

## UE::Tasks::FTaskConcurrencyLimiter::Wait

Source/Runtime/Core/Public/Tasks/TaskConcurrencyLimiter.h, строка 210 · function

```
bool UE::Tasks::FTaskConcurrencyLimiter::Wait(FTimespan Timeout=FTimespan::MaxValue ())
```

Возвращает результат Pimpl->Wait с аргументами Timeout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает Pimpl->Wait(Timeout)
```

<a id="sym-1231395"></a>

## UE::Tasks::ToString

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 85 · prototype

```
const TCHAR * UE::Tasks::ToString(EExtendedTaskPriority ExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203513)

<a id="sym-1231396"></a>

## UE::Tasks::ToExtendedTaskPriority

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 86 · prototype

```
bool UE::Tasks::ToExtendedTaskPriority(const TCHAR * ExtendedPriorityStr,EExtendedTaskPriority & OutExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203514)

<a id="sym-1231397"></a>

## UE::Tasks::Wait

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 100 · prototype

```
bool UE::Tasks::Wait(const TaskCollectionType & Tasks,FTimespan InTimeout=FTimespan::MaxValue ())
```

[Разбор связанной реализации](symbols-1232.md#sym-1231352)

<a id="sym-1231398"></a>

## UE::Tasks::AddNested

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 102 · prototype

```
void UE::Tasks::AddNested(const TaskType & Nested)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231359)

<a id="sym-1231399"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 109 · prototype

```
void UE::Tasks::Private::TranslatePriority(ENamedThreads::Type ThreadType,ETaskPriority & OutPriority,EExtendedTaskPriority & OutExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203519)

<a id="sym-1231400"></a>

## UE::Tasks::Private::TranslatePriority

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 110 · prototype

```
ENamedThreads::Type UE::Tasks::Private::TranslatePriority(ETaskPriority Priority,EExtendedTaskPriority ExtendedPriority)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203522)

<a id="sym-1231401"></a>

## UE::Tasks::Private::GetCurrentTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 113 · prototype

```
FTaskBase * UE::Tasks::Private::GetCurrentTask()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203509)

Комментарий исходника

```
returns the task (if any) that is being executed by the current thread
```

<a id="sym-1231402"></a>

## UE::Tasks::Private::ExchangeCurrentTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 115 · prototype

```
FTaskBase * UE::Tasks::Private::ExchangeCurrentTask(FTaskBase * Task)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203510)

Комментарий исходника

```
sets the current task and returns the previous current task
```

<a id="sym-1231403"></a>

## UE::Tasks::Private::IsThreadRetractingTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 119 · prototype

```
bool UE::Tasks::Private::IsThreadRetractingTask()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203494)

Комментарий исходника

```
Returns true if called from inside a task that is being retracted
```

<a id="sym-1231404"></a>

## UE::Tasks::Private::FTaskBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 127 · prototype

```
UE::Tasks::Private::FTaskBase::UE_NONCOPYABLE(FTaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231405"></a>

## UE::Tasks::Private::FTaskBase::AddRef

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 137 · function

```
void UE::Tasks::Private::FTaskBase::AddRef()
```

Передаёт управление RefCount.fetch_add с аргументами 1, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 137–140

```
139 Вызывает RefCount.fetch_add(1, std::memory_order_relaxed)
```

<a id="sym-1231406"></a>

## UE::Tasks::Private::FTaskBase::Release

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 142 · function

```
void UE::Tasks::Private::FTaskBase::Release()
```

AST · строки 142–151

```
144 Объявляет — uint32 LocalRefCount = RefCount.fetch_sub(1, std::memory_order_acq_rel) - 1;
145 Если (LocalRefCount == 0)
147   Ветка препроцессора — #if !defined(__clang_analyzer__)
148     Операция — delete this
```

<a id="sym-1231407"></a>

## UE::Tasks::Private::FTaskBase::GetRefCount

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 153 · function

```
uint32 UE::Tasks::Private::FTaskBase::GetRefCount(std::memory_order MemoryOrder=std::memory_order_relaxed) const
```

Возвращает результат RefCount.load с аргументами MemoryOrder. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает RefCount.load(MemoryOrder)
```

<a id="sym-1231408"></a>

## UE::Tasks::Private::FTaskBase::FTaskBase

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 163 · function

```
UE::Tasks::Private::FTaskBase::FTaskBase(uint32 InitRefCount,bool bUnlockPrerequisites=true)
```

AST · строки 163–170

```
164 Инициализирует — : RefCount(InitRefCount)
166 Если (bUnlockPrerequisites)
168   Вызывает Prerequisites.Unlock()
```

<a id="sym-1231409"></a>

## UE::Tasks::Private::FTaskBase::Init

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 172 · function

```
void UE::Tasks::Private::FTaskBase::Init(const TCHAR * InDebugName,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,ETaskFlags Flags)
```

AST · строки 172–193

```
176 Объявляет — LowLevelTasks::ETaskFlags LowLevelTaskFlags = LowLevelTasks::ETaskFlags::DefaultFlags;
177 Вызывает LowLevelTask.Init(InDebugName, InPriority, [ this, // releasing scheduler's task reference can cause task's automatic destruction and so must be done after the low-level task // task is flagged as completed. The task is flagged as completed after the continuation is executed but before its destroyed. // `Deleter` is captured by value and is destroyed along with the continuation, calling the given functor on destruction Deleter = LowLevelTasks::TDeleter<FTaskBase, &FTaskBase::Release>{ this } ] { TryExecuteTask(); }, LowLevelTaskFlags )
190 Записывает в ExtendedPriority значение InExtendedPriority
192 Вызывает CaptureInheritedContext()
```

<a id="sym-1231410"></a>

## UE::Tasks::Private::FTaskBase::Init::__anonce8193370102

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 185 · function

```
UE::Tasks::Private::FTaskBase::Init::__anonce8193370102
```

Лямбда AST · строки 185–187

```
178 Захват лямбды — [ this, // releasing scheduler's task reference can cause task's automatic destruction and so must be done after the low-level task // task is flagged as completed. The task is flagged as completed after the continuation is executed but before its destroyed. // `Deleter` is captured by value and is destroyed along with the continuation, calling the given functor on destruction Deleter = LowLevelTasks::TDeleter<FTaskBase, &FTaskBase::Release>{ this } ]
186 Вызывает TryExecuteTask()
```

<a id="sym-1231411"></a>

## UE::Tasks::Private::FTaskBase::~FTaskBase

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 195 · function

```
UE::Tasks::Private::FTaskBase::~FTaskBase()
```

AST · строки 195–199

```
197 Вызывает check(IsCompleted())
198 Вызывает TaskTrace::Destroyed(GetTraceId())
```

<a id="sym-1231412"></a>

## UE::Tasks::Private::FTaskBase::ExecuteTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 201 · prototype

```
void UE::Tasks::Private::FTaskBase::ExecuteTask()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231413"></a>

## UE::Tasks::Private::FTaskBase::IsAwaitable

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 206 · function

```
bool UE::Tasks::Private::FTaskBase::IsAwaitable() const
```

AST · строки 206–209

```
208 Возвращает FPlatformTLS::GetCurrentThreadId() != ExecutingThreadId.load(std::memory_order_relaxed)
```

<a id="sym-1231414"></a>

## UE::Tasks::Private::FTaskBase::IsNamedThreadTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 211 · function

```
bool UE::Tasks::Private::FTaskBase::IsNamedThreadTask() const
```

Результат определяет оператор >= для левого операнда ExtendedPriority и правого операнда EExtendedTaskPriority::GameThreadNormalPri.

AST · строки 211–214

```
213 Возвращает ExtendedPriority >= EExtendedTaskPriority::GameThreadNormalPri
```

<a id="sym-1231415"></a>

## UE::Tasks::Private::FTaskBase::GetPriority

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 216 · function

```
ETaskPriority UE::Tasks::Private::FTaskBase::GetPriority() const
```

Возвращает результат LowLevelTask.GetPriority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает LowLevelTask.GetPriority()
```

<a id="sym-1231416"></a>

## UE::Tasks::Private::FTaskBase::GetExtendedPriority

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 221 · function

```
EExtendedTaskPriority UE::Tasks::Private::FTaskBase::GetExtendedPriority() const
```

AST · строки 221–224

```
223 Возвращает ExtendedPriority
```

<a id="sym-1231417"></a>

## UE::Tasks::Private::FTaskBase::AddPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 229 · function

```
bool UE::Tasks::Private::FTaskBase::AddPrerequisites(FTaskBase & Prerequisite)
```

AST · строки 229–252

```
231 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::AddPrerequisites_Single)
233 Вызывает checkf(NumLocks.load(std::memory_order_relaxed) >= NumInitialLocks && NumLocks.load(std::memory_order_relaxed) < ExecutionFlag, TEXT("Prerequisites can be added only before the task is launched"))
238 Объявляет — uint32 PrevNumLocks = NumLocks.fetch_add(1, std::memory_order_relaxed);
240 Вызывает checkf(PrevNumLocks + 1 < ExecutionFlag, TEXT("Max number of task prerequisites reached: %d"), ExecutionFlag)
242 Если (!Prerequisite.AddSubsequent(*this))
245   Вызывает NumLocks.fetch_sub(1, std::memory_order_relaxed)
246   Возвращает false
249 Вызывает Prerequisite.AddRef()
250 Вызывает Prerequisites.Push(&Prerequisite)
251 Возвращает true
```

<a id="sym-1231418"></a>

## UE::Tasks::Private::FTaskBase::AddPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 258 · function

```
bool UE::Tasks::Private::FTaskBase::AddPrerequisites(const HigherLevelTaskType & Prerequisite)
```

AST · строки 258–261

```
260 Возвращает Prerequisite.IsValid() ? AddPrerequisites(*Prerequisite.Pimpl) : false
```

<a id="sym-1231419"></a>

## UE::Tasks::Private::FTaskBase::AddPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 266 · function

```
bool UE::Tasks::Private::FTaskBase::AddPrerequisites(const HigherLevelTaskType & Prerequisite)
```

AST · строки 266–269

```
268 Возвращает Prerequisite.IsValid() ? AddPrerequisites(*Prerequisite.GetReference()) : false
```

<a id="sym-1231420"></a>

## UE::Tasks::Private::FTaskBase::AddPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 276 · function

```
void UE::Tasks::Private::FTaskBase::AddPrerequisites(const PrerequisiteCollectionType & InPrerequisites,bool bLockPrerequisite)
```

AST · строки 276–356

```
278 Объявляет — const int32 PrerequisiteCount = GetNum(InPrerequisites);
279 Если (UNLIKELY(PrerequisiteCount <= 0))
281   Завершает вызов без значения
284 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::AddPrerequisites_Collection)
286 Вызывает checkf(NumLocks.load(std::memory_order_relaxed) >= NumInitialLocks && NumLocks.load(std::memory_order_relaxed) < ExecutionFlag, TEXT("Prerequisites can be added only before the task is launched"))
291 Объявляет — uint32 PrevNumLocks = NumLocks.fetch_add(PrerequisiteCount, std::memory_order_relaxed);
294 Объявляет — bool bUnlockPrerequisites = false;
296 Объявляет — uint32 NumCompletedPrerequisites = 0;
297 Перебор — for (auto& Prereq : InPrerequisites)
300   Объявляет — FTaskBase* Prerequisite;
301   Операция — using FPrerequisiteType = std::decay_t<decltype(*std::declval<PrerequisiteCollectionType>().begin())>;
302   Если (std::is_same_v<FPrerequisiteType, FTaskBase*>)
304     Записывает в Prerequisite значение Prereq
306   Иначе
306     Если (std::is_same_v<FPrerequisiteType, FGraphEventRef>)
308       Записывает в Prerequisite значение Prereq.GetReference()
310     Иначе
310       Если (std::is_pointer_v<FPrerequisiteType>)
312         Записывает в Prerequisite значение Prereq->Pimpl
314       Иначе
316         Записывает в Prerequisite значение Prereq.Pimpl
319   Если (Prerequisite == nullptr)
321     Операция — ++NumCompletedPrerequisites
322     Переходит к следующей итерации — continue;
325   Если (Prerequisite->AddSubsequent(*this))
327     Вызывает Prerequisite->AddRef()
328     Если (bLockPrerequisite)
330       Вызывает Prerequisites.Lock()
331       Записывает в bLockPrerequisite значение false
332       Записывает в bUnlockPrerequisites значение true
335     Вызывает Prerequisites.PushNoLock(Prerequisite)
337   Иначе
339     Операция — ++NumCompletedPrerequisites
344 Вызывает checkf(PrevNumLocks + GetNum(InPrerequisites) < ExecutionFlag, TEXT("Max number of nested tasks reached: %d"), ExecutionFlag)
346 Если (bUnlockPrerequisites)
348   Вызывает Prerequisites.Unlock()
352 Если (NumCompletedPrerequisites)
354   Вызывает NumLocks.fetch_sub(NumCompletedPrerequisites, std::memory_order_release)
```

<a id="sym-1231421"></a>

## UE::Tasks::Private::FTaskBase::AddPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 362 · function

```
void UE::Tasks::Private::FTaskBase::AddPrerequisites(const PrerequisiteCollectionType & InPrerequisites)
```

Передаёт управление AddPrerequisites с аргументами InPrerequisites, true /* bLockPrerequisites */. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает AddPrerequisites(InPrerequisites, true /* bLockPrerequisites */)
```

<a id="sym-1231422"></a>

## UE::Tasks::Private::FTaskBase::AddSubsequent

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 369 · function

```
bool UE::Tasks::Private::FTaskBase::AddSubsequent(FTaskBase & Subsequent)
```

AST · строки 369–377

```
371 Если (Subsequents.PushIfNotClosed(&Subsequent))
373   Вызывает TaskTrace::SubsequentAdded(GetTraceId(), Subsequent.GetTraceId())
374   Возвращает true
376 Возвращает false
```

<a id="sym-1231423"></a>

## UE::Tasks::Private::FTaskBase::SetPipe

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 382 · function

```
void UE::Tasks::Private::FTaskBase::SetPipe(FPipe & InPipe)
```

AST · строки 382–387

```
385 Вызывает NumLocks.fetch_add(1, std::memory_order_relaxed)
386 Записывает в Pipe значение &InPipe
```

<a id="sym-1231424"></a>

## UE::Tasks::Private::FTaskBase::GetPipe

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 389 · function

```
FPipe * UE::Tasks::Private::FTaskBase::GetPipe() const
```

AST · строки 389–392

```
391 Возвращает Pipe
```

<a id="sym-1231425"></a>

## UE::Tasks::Private::FTaskBase::Trigger

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 398 · function

```
bool UE::Tasks::Private::FTaskBase::Trigger(uint64 TaskSize)
```

AST · строки 398–411

```
400 Если (TaskTriggered.exchange(true, std::memory_order_relaxed))
403   Возвращает false
409 Вызывает AddRef()
410 Возвращает TryLaunch(TaskSize)
```

<a id="sym-1231426"></a>

## UE::Tasks::Private::FTaskBase::TryLaunch

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 415 · function

```
bool UE::Tasks::Private::FTaskBase::TryLaunch(uint64 TaskSize)
```

AST · строки 415–427

```
417 Ветка препроцессора — #if UE_TASK_TRACE_ENABLED
418   Если (UE_TRACE_CHANNELEXPR_IS_ENABLED(TaskTrace::TaskChannel))
421     Вызывает TaskTrace::Launched(GetTraceId(), LowLevelTask.GetDebugName(), true, TranslatePriority(LowLevelTask.GetPriority(), ExtendedPriority), TaskSize)
425 Объявляет — bool bWakeUpWorker = true;
426 Возвращает TryUnlock(bWakeUpWorker)
```

<a id="sym-1231427"></a>

## UE::Tasks::Private::FTaskBase::IsCompleted

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 430 · function

```
bool UE::Tasks::Private::FTaskBase::IsCompleted() const
```

Возвращает результат Subsequents.IsClosed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает Subsequents.IsClosed()
```

<a id="sym-1231428"></a>

## UE::Tasks::Private::FTaskBase::TryRetractAndExecute

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 440 · prototype

```
bool UE::Tasks::Private::FTaskBase::TryRetractAndExecute(FTimeout Timeout,uint32 RecursionDepth=0)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203497)

Комментарий исходника

```
Tries to pull out the task from the system and execute it. If the task is locked by either prerequisites or nested tasks, tries to
retract and execute them recursively.
WARNING: the function can return `true` even if the task is not completed yet. The `true` means only that the task is already
executed and has no other pending dependencies, but can be in the process of completion (concurrently). The caller still needs
to wait for completion explicitly.
```

<a id="sym-1231429"></a>

## UE::Tasks::Private::FTaskBase::ReleaseInternalReference

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 444 · function

```
void UE::Tasks::Private::FTaskBase::ReleaseInternalReference()
```

AST · строки 444–447

```
446 Вызывает verify(LowLevelTask.TryCancel())
```

<a id="sym-1231430"></a>

## UE::Tasks::Private::FTaskBase::AddNested

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 450 · function

```
void UE::Tasks::Private::FTaskBase::AddNested(FTaskBase & Nested)
```

AST · строки 450–468

```
452 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::AddNested)
454 Объявляет — uint32 PrevNumLocks = NumLocks.fetch_add(1, std::memory_order_relaxed);
456 Вызывает checkf(PrevNumLocks + 1 < TNumericLimits<uint32>::Max(), TEXT("Max number of nested tasks reached: %d"), TNumericLimits<uint32>::Max() - ExecutionFlag)
457 Вызывает checkf(PrevNumLocks > ExecutionFlag, TEXT("Internal error: nested tasks can be added only during parent's execution (%u)"), PrevNumLocks)
459 Если (Nested.AddSubsequent(*this))
461   Вызывает Nested.AddRef()
462   Вызывает Prerequisites.Push(&Nested)
464 Иначе
466   Вызывает NumLocks.fetch_sub(1, std::memory_order_relaxed)
```

<a id="sym-1231431"></a>

## UE::Tasks::Private::FTaskBase::Wait

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 475 · prototype

```
bool UE::Tasks::Private::FTaskBase::Wait(FTimeout Timeout)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203499)

Комментарий исходника

```
waits for task's completion, with optional timeout. Tries to retract the task and execute it in-place, if failed - blocks until the task
is completed by another thread. If timeout is zero, tries to retract the task and returns immedially after that.
`Wait(FTimespan::Zero())` still tries to retract and execute the task, use `IsCompleted()` to check for completeness.
The version w/o timeout is slightly more efficient.
@return true if the task is completed
```

<a id="sym-1231432"></a>

## UE::Tasks::Private::FTaskBase::Wait

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 479 · prototype

```
void UE::Tasks::Private::FTaskBase::Wait()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203501)

Комментарий исходника

```
waits for task's completion. Tries to retract the task and execute it in-place, if failed - blocks until the task
is completed by another thread.
```

<a id="sym-1231433"></a>

## UE::Tasks::Private::FTaskBase::WaitWithNamedThreadsSupport

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 483 · prototype

```
void UE::Tasks::Private::FTaskBase::WaitWithNamedThreadsSupport()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203502)

Комментарий исходника

```
mimics the old tasks (TaskGraph) behaviour on named threads: waiting for a task on a named thread pulls other tasks from this
named thread queue and executes them
```

<a id="sym-1231434"></a>

## UE::Tasks::Private::FTaskBase::GetTraceId

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 485 · function

```
TaskTrace::FId UE::Tasks::Private::FTaskBase::GetTraceId() const
```

AST · строки 485–492

```
487 Ветка препроцессора — #if UE_TASK_TRACE_ENABLED
488   Возвращает TraceId.load(std::memory_order_relaxed)
489   Ветка препроцессора — #else
490     Возвращает TaskTrace::InvalidId
```

<a id="sym-1231435"></a>

## UE::Tasks::Private::FTaskBase::TryExecuteTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 498 · function

```
bool UE::Tasks::Private::FTaskBase::TryExecuteTask()
```

AST · строки 498–546

```
500 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::TryExecuteTask)
502 Если (!TrySetExecutionFlag())
504   Возвращает false
507 Вызывает AddRef()
510 Вызывает ReleasePrerequisites()
512 Объявляет — FTaskBase* PrevTask = ExchangeCurrentTask(this);
513 Вызывает ExecutingThreadId.store(FPlatformTLS::GetCurrentThreadId(), std::memory_order_relaxed)
515 Если (GetPipe() != nullptr)
517   Вызывает StartPipeExecution()
521 Объявляет — UE::FInheritedContextScope InheritedContextScope = RestoreInheritedContext();
522 Объявляет — TaskTrace::FTaskTimingEventScope TaskEventScope(GetTraceId());
523 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::ExecuteTask)
524 Вызывает ExecuteTask()
527 Если (GetPipe() != nullptr)
529   Вызывает FinishPipeExecution()
532 Вызывает ExecutingThreadId.store(FThread::InvalidThreadId, std::memory_order_relaxed)
534 Вызывает ExchangeCurrentTask(PrevTask)
537 Объявляет — uint32 LocalNumLocks = NumLocks.fetch_sub(1, std::memory_order_acq_rel) - 1;
539 Если (LocalNumLocks == ExecutionFlag)
541   Вызывает Close()
542   Вызывает Release()
545 Возвращает true
```

<a id="sym-1231436"></a>

## UE::Tasks::Private::FTaskBase::Close

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 549 · prototype

```
void UE::Tasks::Private::FTaskBase::Close()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203508)

Комментарий исходника

```
closes task by unlocking its subsequents and flagging it as completed
```

<a id="sym-1231437"></a>

## UE::Tasks::Private::FTaskBase::ClearPipe

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 551 · prototype

```
void UE::Tasks::Private::FTaskBase::ClearPipe()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203507)

<a id="sym-1231438"></a>

## UE::Tasks::Private::FTaskBase::TryUnlock

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 556 · function

```
bool UE::Tasks::Private::FTaskBase::TryUnlock(bool & bWakeUpWorker)
```

AST · строки 556–649

```
558 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::TryUnlock)
560 Объявляет — FPipe* LocalPipe = GetPipe();
562 Объявляет — uint32 PrevNumLocks = NumLocks.fetch_sub(1, std::memory_order_acq_rel);
568 Объявляет — uint32 LocalNumLocks = PrevNumLocks - 1;
570 Если (PrevNumLocks < ExecutionFlag)
574   Вызывает checkf(PrevNumLocks != 0, TEXT("The task is not locked"))
576   Объявляет — bool bPrerequisitesCompleted = LocalPipe == nullptr ? LocalNumLocks == 0 : LocalNumLocks <= 1;
577   Если (!bPrerequisitesCompleted)
579     Возвращает false
584   Если (LocalPipe != nullptr)
586     Объявляет — bool bFirstPipingAttempt = LocalNumLocks == 1;
587     Если (bFirstPipingAttempt)
589       Объявляет — FTaskBase* PrevPipedTask = TryPushIntoPipe();
590       Если (PrevPipedTask != nullptr)
594         Вызывает Prerequisites.Push(PrevPipedTask)
595         Возвращает false
598       Вызывает NumLocks.store(0, std::memory_order_release)
602   Если (ExtendedPriority == EExtendedTaskPriority::Inline)
605     Вызывает TryExecuteTask()
607     Вызывает ReleaseInternalReference()
611   Иначе
611     Если (ExtendedPriority == EExtendedTaskPriority::TaskEvent)
615       Если (TrySetExecutionFlag())
618         Вызывает ReleasePrerequisites()
619         Вызывает Close()
620         Вызывает ReleaseInternalReference()
625     Иначе
627       Вызывает Schedule(bWakeUpWorker)
632   Возвращает true
636 Вызывает checkf(PrevNumLocks != ExecutionFlag, TEXT("The task is not locked"))
637 Если (LocalNumLocks != ExecutionFlag)
639   Возвращает false
643 Вызывает Close()
644 Вызывает Release()
648 Возвращает true
```

<a id="sym-1231439"></a>

## UE::Tasks::Private::FTaskBase::Schedule

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 651 · prototype

```
void UE::Tasks::Private::FTaskBase::Schedule(bool & bWakeUpWorker)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203493)

<a id="sym-1231440"></a>

## UE::Tasks::Private::FTaskBase::TryPushIntoPipe

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 654 · prototype

```
FTaskBase * UE::Tasks::Private::FTaskBase::TryPushIntoPipe()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203504)

Комментарий исходника

```
is called when the task has no pending prerequisites. Returns the previous piped task if any
```

<a id="sym-1231441"></a>

## UE::Tasks::Private::FTaskBase::TrySetExecutionFlag

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 658 · function

```
bool UE::Tasks::Private::FTaskBase::TrySetExecutionFlag()
```

AST · строки 658–664

```
660 Объявляет — uint32 ExpectedUnlocked = 0;
662 Возвращает NumLocks.compare_exchange_strong(ExpectedUnlocked, ExecutionFlag + 1, std::memory_order_acq_rel, std::memory_order_relaxed)
```

<a id="sym-1231442"></a>

## UE::Tasks::Private::FTaskBase::ReleasePrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 666 · function

```
void UE::Tasks::Private::FTaskBase::ReleasePrerequisites()
```

AST · строки 666–674

```
668 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::ReleasePrerequisites)
669 Перебор — for (FTaskBase* Prerequisite : Prerequisites.PopAll())
671   Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FTaskBase::ReleasePrerequisite)
672   Вызывает Prerequisite->Release()
```

<a id="sym-1231443"></a>

## UE::Tasks::Private::FTaskBase::StartPipeExecution

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 676 · prototype

```
void UE::Tasks::Private::FTaskBase::StartPipeExecution()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203505)

<a id="sym-1231444"></a>

## UE::Tasks::Private::FTaskBase::FinishPipeExecution

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 677 · prototype

```
void UE::Tasks::Private::FTaskBase::FinishPipeExecution()
```

[Разбор связанной реализации](symbols-1204.md#sym-1203506)

<a id="sym-1231445"></a>

## UE::Tasks::Private::FTaskBase::WaitImpl

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 679 · prototype

```
bool UE::Tasks::Private::FTaskBase::WaitImpl(FTimeout Timeout)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203503)

<a id="sym-1231446"></a>

## UE::Tasks::Private::FTaskBase::FPrerequisites::Push

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 715 · function

```
void UE::Tasks::Private::FTaskBase::FPrerequisites::Push(FTaskBase * Prerequisite)
```

AST · строки 715–720

```
717 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FPrerequisites::Push)
718 Объявляет — UE::TUniqueLock Lock(Mutex);
719 Вызывает Prerequisites.Emplace(Prerequisite)
```

<a id="sym-1231447"></a>

## UE::Tasks::Private::FTaskBase::FPrerequisites::PushNoLock

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 722 · function

```
void UE::Tasks::Private::FTaskBase::FPrerequisites::PushNoLock(FTaskBase * Prerequisite)
```

AST · строки 722–726

```
724 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FPrerequisites::PushNoLock)
725 Вызывает Prerequisites.Emplace(Prerequisite)
```

<a id="sym-1231448"></a>

## UE::Tasks::Private::FTaskBase::FPrerequisites::PopAll

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 728 · function

```
TArray<FTaskBase *,AllocatorType> UE::Tasks::Private::FTaskBase::FPrerequisites::PopAll()
```

AST · строки 728–733

```
730 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FPrerequisites::PopAll)
731 Объявляет — UE::TUniqueLock Lock(Mutex);
732 Возвращает MoveTemp(Prerequisites)
```

<a id="sym-1231449"></a>

## UE::Tasks::Private::FTaskBase::FPrerequisites::Lock

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 735 · function

```
void UE::Tasks::Private::FTaskBase::FPrerequisites::Lock()
```

Передаёт управление Mutex.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 735–738

```
737 Вызывает Mutex.Lock()
```

<a id="sym-1231450"></a>

## UE::Tasks::Private::FTaskBase::FPrerequisites::Unlock

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 740 · function

```
void UE::Tasks::Private::FTaskBase::FPrerequisites::Unlock()
```

Передаёт управление Mutex.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 740–743

```
742 Вызывает Mutex.Unlock()
```

<a id="sym-1231451"></a>

## UE::Tasks::Private::FTaskBase::FSubsequents::PushIfNotClosed

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 758 · function

```
bool UE::Tasks::Private::FTaskBase::FSubsequents::PushIfNotClosed(FTaskBase * NewItem)
```

AST · строки 758–775

```
760 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FSubsequents::PushIfNotClosed)
764 Если (bIsClosed.load(std::memory_order_acquire))
766   Возвращает false
768 Объявляет — UE::TUniqueLock Lock(Mutex);
769 Если (bIsClosed)
771   Возвращает false
773 Вызывает Subsequents.Emplace(NewItem)
774 Возвращает true
```

<a id="sym-1231452"></a>

## UE::Tasks::Private::FTaskBase::FSubsequents::Close

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 777 · function

```
TArray<FTaskBase *,AllocatorType> UE::Tasks::Private::FTaskBase::FSubsequents::Close()
```

AST · строки 777–783

```
779 Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(FSubsequents::Close)
780 Объявляет — UE::TUniqueLock Lock(Mutex);
781 Записывает в bIsClosed значение true
782 Возвращает MoveTemp(Subsequents)
```

<a id="sym-1231453"></a>

## UE::Tasks::Private::FTaskBase::FSubsequents::IsClosed

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 785 · function

```
bool UE::Tasks::Private::FTaskBase::FSubsequents::IsClosed() const
```

AST · строки 785–788

```
787 Возвращает bIsClosed
```

<a id="sym-1231454"></a>

## UE::Tasks::Private::FTaskBase::UnlockPrerequisites

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 800 · function

```
void UE::Tasks::Private::FTaskBase::UnlockPrerequisites()
```

Передаёт управление Prerequisites.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 800–803

```
802 Вызывает Prerequisites.Unlock()
```

<a id="sym-1231455"></a>

## UE::Tasks::Private::TTaskWithResult::TTaskWithResult

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 812 · function

```
UE::Tasks::Private::TTaskWithResult::TTaskWithResult(const TCHAR * InDebugName,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,uint32 InitRefCount,ETaskFlags Flags)
```

AST · строки 812–816

```
813 Инициализирует — : FTaskBase(InitRefCount)
815 Вызывает Init(InDebugName, InPriority, InExtendedPriority, Flags)
```

<a id="sym-1231456"></a>

## UE::Tasks::Private::TTaskWithResult::~TTaskWithResult

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 818 · function

```
UE::Tasks::Private::TTaskWithResult::~TTaskWithResult()
```

AST · строки 818–821

```
820 Вызывает DestructItem(ResultStorage.GetTypedPtr())
```

<a id="sym-1231457"></a>

## UE::Tasks::Private::TTaskWithResult::GetResult

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 824 · function

```
ResultType & UE::Tasks::Private::TTaskWithResult::GetResult()
```

Границы Ctags · строки 824–828

```
826 Вызывает checkf(IsCompleted(), TEXT("The task must be completed to obtain its result"))
827 Возвращает *ResultStorage.GetTypedPtr()
```

<a id="sym-1231458"></a>

## UE::Tasks::Private::TExecutableTaskBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 839 · prototype

```
UE::Tasks::Private::TExecutableTaskBase::UE_NONCOPYABLE(TExecutableTaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231459"></a>

## UE::Tasks::Private::TExecutableTaskBase::ExecuteTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 842 · function

```
void UE::Tasks::Private::TExecutableTaskBase::ExecuteTask()
```

AST · строки 842–848

```
844 Операция — new(&this->ResultStorage) ResultType{ Invoke(*TaskBodyStorage.GetTypedPtr()) }
847 Вызывает DestructItem(TaskBodyStorage.GetTypedPtr())
```

<a id="sym-1231460"></a>

## UE::Tasks::Private::TExecutableTaskBase::TExecutableTaskBase

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 851 · function

```
UE::Tasks::Private::TExecutableTaskBase::TExecutableTaskBase(const TCHAR * InDebugName,TaskBodyType && TaskBody,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,ETaskFlags Flags)
```

AST · строки 851–858

```
852 Инициализирует — : TTaskWithResult<ResultType>(InDebugName, InPriority, InExtendedPriority, 2, Flags)
857 Операция — new(&TaskBodyStorage) TaskBodyType(MoveTemp(TaskBody))
```

<a id="sym-1231461"></a>

## UE::Tasks::Private::TExecutableTaskBase::UE_NONCOPYABLE

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 868 · prototype

```
UE::Tasks::Private::TExecutableTaskBase::UE_NONCOPYABLE(TExecutableTaskBase)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231462"></a>

## UE::Tasks::Private::TExecutableTaskBase::ExecuteTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 871 · function

```
void UE::Tasks::Private::TExecutableTaskBase::ExecuteTask()
```

AST · строки 871–877

```
873 Вызывает Invoke(*TaskBodyStorage.GetTypedPtr())
876 Вызывает DestructItem(TaskBodyStorage.GetTypedPtr())
```

<a id="sym-1231463"></a>

## UE::Tasks::Private::TExecutableTaskBase::TExecutableTaskBase

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 880 · function

```
UE::Tasks::Private::TExecutableTaskBase::TExecutableTaskBase(const TCHAR * InDebugName,TaskBodyType && TaskBody,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,ETaskFlags Flags)
```

AST · строки 880–887

```
880 Инициализирует — : FTaskBase(2)
885 Вызывает Init(InDebugName, InPriority, InExtendedPriority, Flags)
886 Операция — new(&TaskBodyStorage) TaskBodyType(MoveTemp(TaskBody))
```

<a id="sym-1231464"></a>

## UE::Tasks::Private::TExecutableTask::TExecutableTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 902 · function

```
UE::Tasks::Private::TExecutableTask::TExecutableTask(const TCHAR * InDebugName,TaskBodyType && TaskBody,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,ETaskFlags Flags)
```

AST · строки 902–905

```
903 Инициализирует — : TExecutableTaskBase<TaskBodyType>(InDebugName, MoveTemp(TaskBody), InPriority, InExtendedPriority, Flags)
904 Пустое тело функции.
```

<a id="sym-1231465"></a>

## UE::Tasks::Private::TExecutableTask::Create

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 908 · function

```
TExecutableTask * UE::Tasks::Private::TExecutableTask::Create(const TCHAR * InDebugName,TaskBodyType && TaskBody,ETaskPriority InPriority,EExtendedTaskPriority InExtendedPriority,ETaskFlags Flags)
```

AST · строки 908–911

```
910 Возвращает new TExecutableTask(InDebugName, MoveTemp(TaskBody), InPriority, InExtendedPriority, Flags)
```

<a id="sym-1231466"></a>

## UE::Tasks::Private::TExecutableTask::operator new

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 913 · function

```
void * UE::Tasks::Private::TExecutableTask::operator new(size_t Size)
```

AST · строки 913–924

```
915 Если (Size <= SmallTaskSize)
917   Возвращает SmallTaskAllocator.Allocate()
919 Иначе
921   Вызывает TASKGRAPH_VERBOSE_EVENT_SCOPE(TExecutableTask::LargeAlloc)
922   Возвращает FMemory::Malloc(sizeof(TExecutableTask), alignof(TExecutableTask))
```

<a id="sym-1231467"></a>

## UE::Tasks::Private::TExecutableTask::operator delete

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 926 · function

```
void UE::Tasks::Private::TExecutableTask::operator delete(void * Ptr,size_t Size)
```

AST · строки 926–929

```
928 Операция — Size <= SmallTaskSize ? SmallTaskAllocator.Free(Ptr) : FMemory::Free(Ptr)
```

<a id="sym-1231468"></a>

## UE::Tasks::Private::TryWaitOnNamedThread

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 934 · prototype

```
bool UE::Tasks::Private::TryWaitOnNamedThread(FTaskBase & Task)
```

[Разбор связанной реализации](symbols-1204.md#sym-1203511)

Комментарий исходника

```
waiting on named threads that replicates TaskGraph logic
returns true if called on a named thread
```

<a id="sym-1231469"></a>

## UE::Tasks::Private::FTaskEventBase::Create

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 941 · function

```
FTaskEventBase * UE::Tasks::Private::FTaskEventBase::Create(const TCHAR * DebugName)
```

AST · строки 941–944

```
943 Возвращает new FTaskEventBase(DebugName)
```

<a id="sym-1231470"></a>

## UE::Tasks::Private::FTaskEventBase::operator new

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 946 · prototype

```
void * UE::Tasks::Private::FTaskEventBase::operator new(size_t Size)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231474)

<a id="sym-1231471"></a>

## UE::Tasks::Private::FTaskEventBase::operator delete

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 947 · prototype

```
void UE::Tasks::Private::FTaskEventBase::operator delete(void * Ptr)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231475)

<a id="sym-1231472"></a>

## UE::Tasks::Private::FTaskEventBase::FTaskEventBase

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 950 · function

```
UE::Tasks::Private::FTaskEventBase::FTaskEventBase(const TCHAR * InDebugName)
```

AST · строки 950–955

```
951 Инициализирует — : FTaskBase(/*InitRefCount=*/ 1)
953 Вызывает TaskTrace::Created(GetTraceId(), sizeof(*this))
954 Вызывает Init(InDebugName, ETaskPriority::Normal, EExtendedTaskPriority::TaskEvent, ETaskFlags::None)
```

<a id="sym-1231473"></a>

## UE::Tasks::Private::FTaskEventBase::ExecuteTask

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 957 · function

```
void UE::Tasks::Private::FTaskEventBase::ExecuteTask()
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает checkNoEntry()
```

<a id="sym-1231474"></a>

## UE::Tasks::Private::FTaskEventBase::operator new

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 966 · function

```
void * UE::Tasks::Private::FTaskEventBase::operator new(size_t Size)
```

Возвращает результат TaskEventBaseAllocator.Allocate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 966–969

```
968 Возвращает TaskEventBaseAllocator.Allocate()
```

<a id="sym-1231475"></a>

## UE::Tasks::Private::FTaskEventBase::operator delete

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 971 · function

```
void UE::Tasks::Private::FTaskEventBase::operator delete(void * Ptr)
```

Передаёт управление TaskEventBaseAllocator.Free с аргументами Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 971–974

```
973 Вызывает TaskEventBaseAllocator.Free(Ptr)
```

<a id="sym-1231476"></a>

## UE::Tasks::Private::TryRetractAndExecute

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 982 · function

```
bool UE::Tasks::Private::TryRetractAndExecute(const TaskCollectionType & Tasks,FTimeout Timeout)
```

AST · строки 982–1000

```
984 Объявляет — bool bResult = true;
986 Перебор — for (auto& Task : Tasks)
988   Если (Task.IsValid() && !Task.Pimpl->TryRetractAndExecute(Timeout))
990     Записывает в bResult значение false
993   Если (Timeout.IsExpired())
995     Возвращает false
999 Возвращает bResult
```

<a id="sym-1231477"></a>

## UE::Tasks::Private::GetTraceIds

Source/Runtime/Core/Public/Tasks/TaskPrivate.h, строка 1003 · function

```
TArray<TaskTrace::FId> UE::Tasks::Private::GetTraceIds(const TaskCollectionType & Tasks)
```

AST · строки 1003–1021

```
1005 Ветка препроцессора — #if UE_TASK_TRACE_ENABLED
1006   Объявляет — TArray<TaskTrace::FId> TasksIds;
1007   Вызывает TasksIds.Reserve(Tasks.Num())
1009   Перебор — for (auto& Task : Tasks)
1011     Если (Task.IsValid())
1013       Вызывает TasksIds.Add(Task.Pimpl->GetTraceId())
1017   Возвращает TasksIds
1018   Ветка препроцессора — #else
1019     Возвращает {}
```

<a id="sym-1231478"></a>

## DataSizeOf

Source/Runtime/Core/Public/Templates/AlignmentTemplates.h, строка 84 · function

```
std::size_t DataSizeOf()
```

AST с фрагментами · строки 84–114

```
86 Если (std::is_final_v<T>)
89   Возвращает sizeof(T)
91 Иначе
91   Если (std::is_polymorphic_v<T>)
94     Ветка препроцессора — #if defined(_MSC_VER) && (_MSC_VER < 1950)
96       Объявляет — __pragma(warning(push))
96       Вызывает __pragma(warning(disable : 5288))
98     Вложенное определение — struct PLATFORM_EMPTY_BASES Derived : T { virtual ~Derived() = 0; char Byte; }
98     Операция — ;
99     Ветка препроцессора — #if defined(_MSC_VER) && (_MSC_VER < 1950)
100       Объявляет — __pragma(warning(pop))
102     Объявляет — constexpr std::size_t DataSize = offsetof(Derived, Byte);
103     Операция — static_assert(DataSize <= sizeof(T));
104     Возвращает (DataSize < 1) ? std::size_t(1) : DataSize
106   Иначе
109     Вложенное определение — struct PLATFORM_EMPTY_BASES Derived : T { ~Derived() = delete; char Byte; }
109     Операция — ;
110     Объявляет — constexpr std::size_t DataSize = offsetof(Derived, Byte);
111     Операция — static_assert(DataSize <= sizeof(T));
112     Возвращает (DataSize < 1) ? std::size_t(1) : DataSize
```

<a id="sym-1231479"></a>

## DataSizeOf::Derived::~Derived

Source/Runtime/Core/Public/Templates/AlignmentTemplates.h, строка 98 · prototype

```
DataSizeOf::Derived::~Derived()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231480"></a>

## DataSizeOf::Derived::~Derived

Source/Runtime/Core/Public/Templates/AlignmentTemplates.h, строка 109 · prototype

```
DataSizeOf::Derived::~Derived()
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231481"></a>

## UE::Core::Private::Atomic::LoadRelaxed

Source/Runtime/Core/Public/Templates/Atomic.h, строка 60 · function

```
T UE::Core::Private::Atomic::LoadRelaxed(const volatile T * Element)
```

AST · строки 60–69

```
62 Ветка препроцессора — #ifdef __clang__
63   Объявляет — TUnderlyingIntegerType_T<T> Result;
64   Вызывает __atomic_load((volatile TUnderlyingIntegerType_T<T>*)Element, &Result, __ATOMIC_RELAXED)
65   Ветка препроцессора — #else
66     Объявляет — auto Result = *(volatile TUnderlyingIntegerType_T<T>*)Element;
68 Возвращает *(const T*)&Result
```

<a id="sym-1231482"></a>

## UE::Core::Private::Atomic::Load

Source/Runtime/Core/Public/Templates/Atomic.h, строка 72 · function

```
T UE::Core::Private::Atomic::Load(const volatile T * Element)
```

AST · строки 72–76

```
74 Объявляет — auto Result = FPlatformAtomics::AtomicRead((volatile TUnderlyingIntegerType_T<T>*)Element);
75 Возвращает *(const T*)&Result
```

<a id="sym-1231483"></a>

## UE::Core::Private::Atomic::StoreRelaxed

Source/Runtime/Core/Public/Templates/Atomic.h, строка 79 · function

```
void UE::Core::Private::Atomic::StoreRelaxed(const volatile T * Element,T Value)
```

AST · строки 79–86

```
81 Ветка препроцессора — #ifdef __clang__
82   Вызывает __atomic_store((volatile TUnderlyingIntegerType_T<T>*)Element, (TUnderlyingIntegerType_T<T>*)&Value, __ATOMIC_RELAXED)
83   Ветка препроцессора — #else
84     Записывает в *(volatile TUnderlyingIntegerType_T<T>*)Element значение *(TUnderlyingIntegerType_T<T>*)&Value
```

<a id="sym-1231484"></a>

## UE::Core::Private::Atomic::Store

Source/Runtime/Core/Public/Templates/Atomic.h, строка 89 · function

```
void UE::Core::Private::Atomic::Store(const volatile T * Element,T Value)
```

AST · строки 89–92

```
91 Вызывает FPlatformAtomics::InterlockedExchange((volatile TUnderlyingIntegerType_T<T>*)Element, *(const TUnderlyingIntegerType_T<T>*)&Value)
```

<a id="sym-1231485"></a>

## UE::Core::Private::Atomic::Exchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 95 · function

```
T UE::Core::Private::Atomic::Exchange(volatile T * Element,T Value)
```

AST · строки 95–99

```
97 Объявляет — auto Result = FPlatformAtomics::InterlockedExchange((volatile TUnderlyingIntegerType_T<T>*)Element, *(const TUnderlyingIntegerType_T<T>*)&Value);
98 Возвращает *(const T*)&Result
```

<a id="sym-1231486"></a>

## UE::Core::Private::Atomic::IncrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 102 · function

```
T UE::Core::Private::Atomic::IncrementExchange(volatile T * Element)
```

AST · строки 102–106

```
104 Объявляет — auto Result = FPlatformAtomics::InterlockedIncrement((volatile TUnderlyingIntegerType_T<T>*)Element) - 1;
105 Возвращает *(const T*)&Result
```

<a id="sym-1231487"></a>

## UE::Core::Private::Atomic::IncrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 109 · function

```
T * UE::Core::Private::Atomic::IncrementExchange(T * volatile * Element)
```

AST · строки 109–113

```
111 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T*>*)Element, sizeof(T));
112 Возвращает *(T* const*)&Result
```

<a id="sym-1231488"></a>

## UE::Core::Private::Atomic::AddExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 116 · function

```
T UE::Core::Private::Atomic::AddExchange(volatile T * Element,DiffType Diff)
```

AST · строки 116–120

```
118 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T>*)Element, (TUnderlyingIntegerType_T<T>)Diff);
119 Возвращает *(const T*)&Result
```

<a id="sym-1231489"></a>

## UE::Core::Private::Atomic::AddExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 123 · function

```
T * UE::Core::Private::Atomic::AddExchange(T * volatile * Element,DiffType Diff)
```

AST · строки 123–127

```
125 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T*>*)Element, (TUnderlyingIntegerType_T<T*>)(Diff * sizeof(T)));
126 Возвращает *(T* const*)&Result
```

<a id="sym-1231490"></a>

## UE::Core::Private::Atomic::DecrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 130 · function

```
T UE::Core::Private::Atomic::DecrementExchange(volatile T * Element)
```

AST · строки 130–134

```
132 Объявляет — auto Result = FPlatformAtomics::InterlockedDecrement((volatile TUnderlyingIntegerType_T<T>*)Element) + 1;
133 Возвращает *(const T*)&Result
```

<a id="sym-1231491"></a>

## UE::Core::Private::Atomic::DecrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 137 · function

```
T * UE::Core::Private::Atomic::DecrementExchange(T * volatile * Element)
```

AST · строки 137–141

```
139 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T*>*)Element, -(TUnderlyingIntegerType_T<T*>)sizeof(T));
140 Возвращает *(T* const*)&Result
```

<a id="sym-1231492"></a>

## UE::Core::Private::Atomic::SubExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 144 · function

```
T UE::Core::Private::Atomic::SubExchange(volatile T * Element,DiffType Diff)
```

AST · строки 144–148

```
146 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T>*)Element, -(TUnderlyingIntegerType_T<T>)Diff);
147 Возвращает *(const T*)&Result
```

<a id="sym-1231493"></a>

## UE::Core::Private::Atomic::SubExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 151 · function

```
T * UE::Core::Private::Atomic::SubExchange(T * volatile * Element,DiffType Diff)
```

AST · строки 151–155

```
153 Объявляет — auto Result = FPlatformAtomics::InterlockedAdd((volatile TUnderlyingIntegerType_T<T*>*)Element, -(TUnderlyingIntegerType_T<T*>)(Diff * sizeof(T)));
154 Возвращает *(T* const*)&Result
```

<a id="sym-1231494"></a>

## UE::Core::Private::Atomic::CompareExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 158 · function

```
T UE::Core::Private::Atomic::CompareExchange(volatile T * Element,T ExpectedValue,T NewValue)
```

AST · строки 158–162

```
160 Объявляет — auto Result = FPlatformAtomics::InterlockedCompareExchange((volatile TUnderlyingIntegerType_T<T>*)Element, *(const TUnderlyingIntegerType_T<T>*)&NewValue, *(const TUnderlyingIntegerType_T<T>*)&ExpectedValue);
161 Возвращает *(const T*)&Result
```

<a id="sym-1231495"></a>

## UE::Core::Private::Atomic::AndExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 165 · function

```
T UE::Core::Private::Atomic::AndExchange(volatile T * Element,T AndValue)
```

AST · строки 165–169

```
167 Объявляет — auto Result = FPlatformAtomics::InterlockedAnd((volatile TUnderlyingIntegerType_T<T>*)Element, (TUnderlyingIntegerType_T<T>)AndValue);
168 Возвращает *(const T*)&Result
```

<a id="sym-1231496"></a>

## UE::Core::Private::Atomic::OrExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 172 · function

```
T UE::Core::Private::Atomic::OrExchange(volatile T * Element,T OrValue)
```

AST · строки 172–176

```
174 Объявляет — auto Result = FPlatformAtomics::InterlockedOr((volatile TUnderlyingIntegerType_T<T>*)Element, (TUnderlyingIntegerType_T<T>)OrValue);
175 Возвращает *(const T*)&Result
```

<a id="sym-1231497"></a>

## UE::Core::Private::Atomic::XorExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 179 · function

```
T UE::Core::Private::Atomic::XorExchange(volatile T * Element,T XorValue)
```

AST · строки 179–183

```
181 Объявляет — auto Result = FPlatformAtomics::InterlockedXor((volatile TUnderlyingIntegerType_T<T>*)Element, (TUnderlyingIntegerType_T<T>)XorValue);
182 Возвращает *(const T*)&Result
```

<a id="sym-1231498"></a>

## TAtomicBase_Basic::Load

Source/Runtime/Core/Public/Templates/Atomic.h, строка 227 · function

```
T TAtomicBase_Basic::Load(EMemoryOrder Order=EMemoryOrder::SequentiallyConsistent) const
```

AST · строки 227–230

```
229 Возвращает Element.load(ToStd(Order))
```

<a id="sym-1231499"></a>

## TAtomicBase_Basic::Store

Source/Runtime/Core/Public/Templates/Atomic.h, строка 238 · function

```
void TAtomicBase_Basic::Store(T Value,EMemoryOrder Order=EMemoryOrder::SequentiallyConsistent)
```

AST · строки 238–241

```
240 Вызывает Element.store(Value, ToStd(Order))
```

<a id="sym-1231500"></a>

## TAtomicBase_Basic::Exchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 250 · function

```
T TAtomicBase_Basic::Exchange(T Value)
```

Возвращает результат Element.exchange с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает Element.exchange(Value)
```

<a id="sym-1231501"></a>

## TAtomicBase_Basic::CompareExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 277 · function

```
bool TAtomicBase_Basic::CompareExchange(T & Expected,T Value)
```

Возвращает результат Element.compare_exchange_strong с аргументами Expected, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Element.compare_exchange_strong(Expected, Value)
```

<a id="sym-1231502"></a>

## TAtomicBase_Basic::TAtomicBase_Basic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 283 · prototype

```
TAtomicBase_Basic::TAtomicBase_Basic()
```

Явное объявление · строки 283–283

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231503"></a>

## TAtomicBase_Basic::TAtomicBase_Basic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 285 · function

```
TAtomicBase_Basic::TAtomicBase_Basic(T Value)
```

AST · строки 285–288

```
286 Инициализирует — : Element(Value)
287 Пустое тело функции.
```

<a id="sym-1231504"></a>

## TAtomicBase_Basic::ToStd

Source/Runtime/Core/Public/Templates/Atomic.h, строка 293 · function

```
std::memory_order TAtomicBase_Basic::ToStd(EMemoryOrder Order)
```

AST · строки 293–297

```
295 Объявляет — std::memory_order Map[(int)EMemoryOrder::Count] = { std::memory_order_relaxed, std::memory_order_seq_cst };
296 Возвращает Map[(int)Order]
```

<a id="sym-1231505"></a>

## TAtomicBase_Arithmetic::operator ++

Source/Runtime/Core/Public/Templates/Atomic.h, строка 315 · function

```
T TAtomicBase_Arithmetic::operator ++()
```

AST · строки 315–318

```
317 Возвращает this->Element.fetch_add(1) + 1
```

<a id="sym-1231506"></a>

## TAtomicBase_Arithmetic::operator ++

Source/Runtime/Core/Public/Templates/Atomic.h, строка 325 · function

```
T TAtomicBase_Arithmetic::operator ++(int)
```

Возвращает результат this->Element.fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает this->Element.fetch_add(1)
```

<a id="sym-1231507"></a>

## TAtomicBase_Arithmetic::operator +=

Source/Runtime/Core/Public/Templates/Atomic.h, строка 337 · function

```
T TAtomicBase_Arithmetic::operator +=(DiffType Value)
```

AST · строки 337–340

```
339 Возвращает this->Element.fetch_add(Value) + Value
```

<a id="sym-1231508"></a>

## TAtomicBase_Arithmetic::operator --

Source/Runtime/Core/Public/Templates/Atomic.h, строка 347 · function

```
T TAtomicBase_Arithmetic::operator --()
```

AST · строки 347–350

```
349 Возвращает this->Element.fetch_sub(1) - 1
```

<a id="sym-1231509"></a>

## TAtomicBase_Arithmetic::operator --

Source/Runtime/Core/Public/Templates/Atomic.h, строка 357 · function

```
T TAtomicBase_Arithmetic::operator --(int)
```

Возвращает результат this->Element.fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает this->Element.fetch_sub(1)
```

<a id="sym-1231510"></a>

## TAtomicBase_Arithmetic::operator -=

Source/Runtime/Core/Public/Templates/Atomic.h, строка 369 · function

```
T TAtomicBase_Arithmetic::operator -=(DiffType Value)
```

AST · строки 369–372

```
371 Возвращает this->Element.fetch_sub(Value) - Value
```

<a id="sym-1231511"></a>

## TAtomicBase_Arithmetic::IncrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 379 · function

```
T TAtomicBase_Arithmetic::IncrementExchange()
```

Возвращает результат this->Element.fetch_add с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–382

```
381 Возвращает this->Element.fetch_add(1)
```

<a id="sym-1231512"></a>

## TAtomicBase_Arithmetic::DecrementExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 389 · function

```
T TAtomicBase_Arithmetic::DecrementExchange()
```

Возвращает результат this->Element.fetch_sub с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 389–392

```
391 Возвращает this->Element.fetch_sub(1)
```

<a id="sym-1231513"></a>

## TAtomicBase_Arithmetic::AddExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 401 · function

```
T TAtomicBase_Arithmetic::AddExchange(DiffType Value)
```

Возвращает результат this->Element.fetch_add с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 401–404

```
403 Возвращает this->Element.fetch_add(Value)
```

<a id="sym-1231514"></a>

## TAtomicBase_Arithmetic::SubExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 413 · function

```
T TAtomicBase_Arithmetic::SubExchange(DiffType Value)
```

Возвращает результат this->Element.fetch_sub с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает this->Element.fetch_sub(Value)
```

<a id="sym-1231515"></a>

## TAtomicBase_Arithmetic::TAtomicBase_Arithmetic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 419 · prototype

```
TAtomicBase_Arithmetic::TAtomicBase_Arithmetic()
```

Явное объявление · строки 419–419

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231516"></a>

## TAtomicBase_Arithmetic::TAtomicBase_Arithmetic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 421 · function

```
TAtomicBase_Arithmetic::TAtomicBase_Arithmetic(T Value)
```

AST · строки 421–424

```
422 Инициализирует — : TAtomicBase_Basic<T>(Value)
423 Пустое тело функции.
```

<a id="sym-1231517"></a>

## TAtomicBase_Pointer::TAtomicBase_Pointer

Source/Runtime/Core/Public/Templates/Atomic.h, строка 432 · prototype

```
TAtomicBase_Pointer::TAtomicBase_Pointer()
```

Явное объявление · строки 432–432

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231518"></a>

## TAtomicBase_Pointer::TAtomicBase_Pointer

Source/Runtime/Core/Public/Templates/Atomic.h, строка 434 · function

```
TAtomicBase_Pointer::TAtomicBase_Pointer(T Value)
```

AST · строки 434–437

```
435 Инициализирует — : TAtomicBase_Arithmetic<T, PTRINT>(Value)
436 Пустое тело функции.
```

<a id="sym-1231519"></a>

## TAtomicBase_Integral::operator &=

Source/Runtime/Core/Public/Templates/Atomic.h, строка 452 · function

```
T TAtomicBase_Integral::operator &=(const T Value)
```

AST · строки 452–455

```
454 Возвращает this->Element.fetch_and(Value) & Value
```

<a id="sym-1231520"></a>

## TAtomicBase_Integral::operator |=

Source/Runtime/Core/Public/Templates/Atomic.h, строка 464 · function

```
T TAtomicBase_Integral::operator |=(const T Value)
```

AST · строки 464–467

```
466 Возвращает this->Element.fetch_or(Value) | Value
```

<a id="sym-1231521"></a>

## TAtomicBase_Integral::operator ^=

Source/Runtime/Core/Public/Templates/Atomic.h, строка 476 · function

```
T TAtomicBase_Integral::operator ^=(const T Value)
```

AST · строки 476–479

```
478 Возвращает this->Element.fetch_xor(Value) ^ Value
```

<a id="sym-1231522"></a>

## TAtomicBase_Integral::AndExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 488 · function

```
T TAtomicBase_Integral::AndExchange(const T Value)
```

Возвращает результат this->Element.fetch_and с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 488–491

```
490 Возвращает this->Element.fetch_and(Value)
```

<a id="sym-1231523"></a>

## TAtomicBase_Integral::OrExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 500 · function

```
T TAtomicBase_Integral::OrExchange(const T Value)
```

Возвращает результат this->Element.fetch_or с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает this->Element.fetch_or(Value)
```

<a id="sym-1231524"></a>

## TAtomicBase_Integral::XorExchange

Source/Runtime/Core/Public/Templates/Atomic.h, строка 512 · function

```
T TAtomicBase_Integral::XorExchange(const T Value)
```

Возвращает результат this->Element.fetch_xor с аргументами Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 512–515

```
514 Возвращает this->Element.fetch_xor(Value)
```

<a id="sym-1231525"></a>

## TAtomicBase_Integral::TAtomicBase_Integral

Source/Runtime/Core/Public/Templates/Atomic.h, строка 519 · prototype

```
TAtomicBase_Integral::TAtomicBase_Integral()
```

Явное объявление · строки 519–519

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231526"></a>

## TAtomicBase_Integral::TAtomicBase_Integral

Source/Runtime/Core/Public/Templates/Atomic.h, строка 521 · function

```
TAtomicBase_Integral::TAtomicBase_Integral(T Value)
```

AST · строки 521–524

```
522 Инициализирует — : TAtomicBase_Arithmetic<T, T>(Value)
523 Пустое тело функции.
```

<a id="sym-1231527"></a>

## TAtomic::TAtomic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 547 · prototype

```
TAtomic::TAtomic()
```

Явное объявление · строки 547–547

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231528"></a>

## TAtomic::TAtomic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 556 · function

```
TAtomic::TAtomic(T Arg)
```

AST · строки 556–559

```
557 Инициализирует — : UE::Core::Private::Atomic::TAtomicBaseType_T<T>(Arg)
558 Пустое тело функции.
```

<a id="sym-1231529"></a>

## TAtomic::operator T

Source/Runtime/Core/Public/Templates/Atomic.h, строка 566 · function

```
TAtomic::operator T() const
```

Возвращает результат this->Load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 566–569

```
568 Возвращает this->Load()
```

<a id="sym-1231530"></a>

## TAtomic::operator =

Source/Runtime/Core/Public/Templates/Atomic.h, строка 578 · function

```
T TAtomic::operator =(T Value)
```

AST · строки 578–582

```
580 Вызывает this->Exchange(Value)
581 Возвращает Value
```

<a id="sym-1231531"></a>

## TAtomic::TAtomic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 586 · prototype

```
TAtomic::TAtomic(TAtomic &&)
```

Явное объявление · строки 586–586

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231532"></a>

## TAtomic::TAtomic

Source/Runtime/Core/Public/Templates/Atomic.h, строка 587 · prototype

```
TAtomic::TAtomic(const TAtomic &)
```

Явное объявление · строки 587–587

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231533"></a>

## TAtomic::operator =

Source/Runtime/Core/Public/Templates/Atomic.h, строка 588 · prototype

```
TAtomic & TAtomic::operator =(TAtomic &&)
```

Явное объявление · строки 588–588

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231534"></a>

## TAtomic::operator =

Source/Runtime/Core/Public/Templates/Atomic.h, строка 589 · prototype

```
TAtomic & TAtomic::operator =(const TAtomic &)
```

Явное объявление · строки 589–589

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231535"></a>

## TDontCopy::TDontCopy

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 14 · prototype

```
TDontCopy::TDontCopy()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231536"></a>

## TDontCopy::~TDontCopy

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 15 · prototype

```
TDontCopy::~TDontCopy()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231537"></a>

## TDontCopy::TDontCopy

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 16 · function

```
TDontCopy::TDontCopy(TDontCopy &&)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1231538"></a>

## TDontCopy::TDontCopy

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 17 · function

```
TDontCopy::TDontCopy(const TDontCopy &)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1231539"></a>

## TDontCopy::operator =

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 18 · function

```
TDontCopy & TDontCopy::operator =(TDontCopy &&)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 18–18

```
18 Возвращает *this
```

<a id="sym-1231540"></a>

## TDontCopy::operator =

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 19 · function

```
TDontCopy & TDontCopy::operator =(const TDontCopy &)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 19–19

```
19 Возвращает *this
```

<a id="sym-1231541"></a>

## TDontCopy::Get

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 21 · function

```
T & TDontCopy::Get()
```

Границы Ctags · строки 21–21

```
21 Возвращает Value
```

<a id="sym-1231542"></a>

## TDontCopy::Get

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 22 · function

```
const T & TDontCopy::Get() const
```

Границы Ctags · строки 22–22

```
22 Возвращает Value
```

<a id="sym-1231543"></a>

## TDontCopy::operator ->

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 24 · function

```
T * TDontCopy::operator ->()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 24–24

```
24 Возвращает &Value
```

<a id="sym-1231544"></a>

## TDontCopy::operator ->

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 25 · function

```
const T * TDontCopy::operator ->() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 25–25

```
25 Возвращает &Value
```

<a id="sym-1231545"></a>

## TDontCopy::operator *

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 27 · function

```
T & TDontCopy::operator *()
```

Границы Ctags · строки 27–27

```
27 Возвращает Value
```

<a id="sym-1231546"></a>

## TDontCopy::operator *

Source/Runtime/Core/Public/Templates/DontCopy.h, строка 28 · function

```
const T & TDontCopy::operator *() const
```

Границы Ctags · строки 28–28

```
28 Возвращает Value
```

<a id="sym-1231547"></a>

## TEqualTo::operator ()

Source/Runtime/Core/Public/Templates/EqualTo.h, строка 19 · function

```
UE_REWRITE bool TEqualTo::operator ()(const T & Lhs,const T & Rhs) const
```

AST · строки 19–29

```
21 Если (requires { { Lhs == Rhs } -> UE::CSameAs<bool>; })
23   Возвращает Lhs == Rhs
25 Иначе
27   Операция — static_assert(sizeof(T) == 0, "Trying to use TEqualTo<T> where T doesn't have an appropriate operator== overload. Please add bool operator==(T, T), do not specialize TEqualTo.");
```

<a id="sym-1231548"></a>

## TEqualTo::operator ()

Source/Runtime/Core/Public/Templates/EqualTo.h, строка 36 · function

```
UE_REWRITE bool TEqualTo::operator ()(T && Lhs,U && Rhs) const
```

AST · строки 36–46

```
38 Если (requires { { Forward<T>(Lhs) == Forward<U>(Rhs) } -> UE::CSameAs<bool>; })
40   Возвращает Forward<T>(Lhs) == Forward<U>(Rhs)
42 Иначе
44   Операция — static_assert(sizeof(T) == 0, "Trying to use TEqualTo<void> with types without an appropriate operator== overload. Please add bool operator==(T, U), do not specialize TEqualTo.");
```

<a id="sym-1231549"></a>

## UE::Core::Private::Function::IFunction_OwnedObject::CloneToEmptyStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 54 · prototype

```
void * UE::Core::Private::Function::IFunction_OwnedObject::CloneToEmptyStorage(FFunctionStorage * Storage) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231550"></a>

## UE::Core::Private::Function::IFunction_OwnedObject::GetAddress

Source/Runtime/Core/Public/Templates/Function.h, строка 59 · prototype

```
void * UE::Core::Private::Function::IFunction_OwnedObject::GetAddress()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231551"></a>

## UE::Core::Private::Function::IFunction_OwnedObject::Destroy

Source/Runtime/Core/Public/Templates/Function.h, строка 64 · prototype

```
void UE::Core::Private::Function::IFunction_OwnedObject::Destroy()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231552"></a>

## UE::Core::Private::Function::IFunction_OwnedObject::~IFunction_OwnedObject

Source/Runtime/Core/Public/Templates/Function.h, строка 69 · prototype

```
UE::Core::Private::Function::IFunction_OwnedObject::~IFunction_OwnedObject()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231553"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::TFunction_OwnedObject

Source/Runtime/Core/Public/Templates/Function.h, строка 76 · function

```
UE::Core::Private::Function::TFunction_OwnedObject::TFunction_OwnedObject(ArgType && Arg)
```

AST · строки 76–79

```
77 Инициализирует — : Obj(Forward<ArgType>(Arg))
78 Пустое тело функции.
```

<a id="sym-1231554"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::GetAddress

Source/Runtime/Core/Public/Templates/Function.h, строка 81 · function

```
void * UE::Core::Private::Function::TFunction_OwnedObject::GetAddress()
```

Применяет унарный оператор & к Obj и возвращает результат.

AST · строки 81–84

```
83 Возвращает &Obj
```

<a id="sym-1231555"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::CloneToEmptyStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 86 · prototype

```
void * UE::Core::Private::Function::TFunction_OwnedObject::CloneToEmptyStorage(FFunctionStorage * UntypedStorage) const
```

[Разбор связанной реализации](symbols-1232.md#sym-1231571)

<a id="sym-1231556"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::Destroy

Source/Runtime/Core/Public/Templates/Function.h, строка 88 · function

```
void UE::Core::Private::Function::TFunction_OwnedObject::Destroy()
```

AST · строки 88–100

```
90 Если (bOnHeap)
92   Объявляет — void* This = this;
93   Вызывает this->~TFunction_OwnedObject()
94   Вызывает FMemory::Free(This)
96 Иначе
98   Вызывает this->~TFunction_OwnedObject()
```

<a id="sym-1231557"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::~TFunction_OwnedObject

Source/Runtime/Core/Public/Templates/Function.h, строка 102 · function

```
UE::Core::Private::Function::TFunction_OwnedObject::~TFunction_OwnedObject()
```

AST · строки 102–106

```
103 Пустое тело функции.
```

<a id="sym-1231558"></a>

## UE::Core::Private::Function::IsBound

Source/Runtime/Core/Public/Templates/Function.h, строка 112 · function

```
bool UE::Core::Private::Function::IsBound(const T & Func)
```

AST · строки 112–125

```
114 Если (std::is_pointer_v<T> || std::is_member_pointer_v<T> || ::TIsTFunction<T>::Value)
118   Возвращает !!Func
120 Иначе
123   Возвращает true
```

<a id="sym-1231559"></a>

## UE::Core::Private::Function::FFunctionStorage::FFunctionStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 131 · function

```
UE::Core::Private::Function::FFunctionStorage::FFunctionStorage()
```

AST · строки 131–134

```
132 Инициализирует — : HeapAllocation(nullptr)
133 Пустое тело функции.
```

<a id="sym-1231560"></a>

## UE::Core::Private::Function::FFunctionStorage::FFunctionStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 136 · function

```
UE::Core::Private::Function::FFunctionStorage::FFunctionStorage(FFunctionStorage && Other)
```

AST · строки 136–143

```
137 Инициализирует — : HeapAllocation(Other.HeapAllocation)
139 Записывает в Other.HeapAllocation значение nullptr
140 Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
141   Вызывает FMemory::Memcpy(&InlineAllocation, &Other.InlineAllocation, sizeof(InlineAllocation))
```

<a id="sym-1231561"></a>

## UE::Core::Private::Function::FFunctionStorage::FFunctionStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 145 · prototype

```
UE::Core::Private::Function::FFunctionStorage::FFunctionStorage(const FFunctionStorage & Other)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231562"></a>

## UE::Core::Private::Function::FFunctionStorage::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 146 · prototype

```
FFunctionStorage & UE::Core::Private::Function::FFunctionStorage::operator =(FFunctionStorage && Other)
```

Явное объявление · строки 146–146

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231563"></a>

## UE::Core::Private::Function::FFunctionStorage::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 147 · prototype

```
FFunctionStorage & UE::Core::Private::Function::FFunctionStorage::operator =(const FFunctionStorage & Other)
```

Явное объявление · строки 147–147

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231564"></a>

## UE::Core::Private::Function::FFunctionStorage::BindCopy

Source/Runtime/Core/Public/Templates/Function.h, строка 149 · function

```
void UE::Core::Private::Function::FFunctionStorage::BindCopy(const FFunctionStorage & Other)
```

AST · строки 149–152

```
151 Вызывает Other.GetBoundObject()->CloneToEmptyStorage(this)
```

<a id="sym-1231565"></a>

## UE::Core::Private::Function::FFunctionStorage::GetBoundObject

Source/Runtime/Core/Public/Templates/Function.h, строка 154 · function

```
IFunction_OwnedObject * UE::Core::Private::Function::FFunctionStorage::GetBoundObject() const
```

AST · строки 154–165

```
156 Объявляет — IFunction_OwnedObject* Result = (IFunction_OwnedObject*)HeapAllocation;
157 Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
158   Если (!Result)
160     Записывает в Result значение (IFunction_OwnedObject*)&InlineAllocation
164 Возвращает Result
```

<a id="sym-1231566"></a>

## UE::Core::Private::Function::FFunctionStorage::GetPtr

Source/Runtime/Core/Public/Templates/Function.h, строка 170 · function

```
void * UE::Core::Private::Function::FFunctionStorage::GetPtr() const
```

AST · строки 170–183

```
172 Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
173   Объявляет — IFunction_OwnedObject* Owned = (IFunction_OwnedObject*)HeapAllocation;
174   Если (!Owned)
176     Записывает в Owned значение (IFunction_OwnedObject*)&InlineAllocation
179   Возвращает Owned->GetAddress()
180   Ветка препроцессора — #else
181     Возвращает ((IFunction_OwnedObject*)HeapAllocation)->GetAddress()
```

<a id="sym-1231567"></a>

## UE::Core::Private::Function::FFunctionStorage::Unbind

Source/Runtime/Core/Public/Templates/Function.h, строка 188 · function

```
void UE::Core::Private::Function::FFunctionStorage::Unbind()
```

AST · строки 188–192

```
190 Объявляет — IFunction_OwnedObject* Owned = GetBoundObject();
191 Вызывает Owned->Destroy()
```

<a id="sym-1231568"></a>

## UE::Core::Private::Function::TFunctionStorage::TFunctionStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 205 · prototype

```
UE::Core::Private::Function::TFunctionStorage::TFunctionStorage()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231569"></a>

## UE::Core::Private::Function::TFunctionStorage::TFunctionStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 207 · function

```
UE::Core::Private::Function::TFunctionStorage::TFunctionStorage(FFunctionStorage && Other)
```

AST · строки 207–210

```
208 Инициализирует — : FFunctionStorage(MoveTemp(Other))
209 Пустое тело функции.
```

<a id="sym-1231570"></a>

## UE::Core::Private::Function::TFunctionStorage::Bind

Source/Runtime/Core/Public/Templates/Function.h, строка 213 · function

```
std::decay_t<FunctorType> * UE::Core::Private::Function::TFunctionStorage::Bind(FunctorType && InFunc)
```

AST с фрагментами · строки 213–246

```
215 Операция — using DecayedFunctorType = std::decay_t<FunctorType>;
217 Если (!IsBound(InFunc))
219   Возвращает nullptr
222 Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
223   Объявляет — constexpr bool bOnHeap = sizeof(TFunction_OwnedObject<DecayedFunctorType, bUnique, false>) > TFUNCTION_INLINE_SIZE;
224   Ветка препроцессора — #else
225     Объявляет — constexpr bool bOnHeap = true;
228 Операция — using OwnedType = TFunction_OwnedObject<DecayedFunctorType, bUnique, bOnHeap>;
230 Объявляет — void* NewAlloc;
231 Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
232   Если (!bOnHeap)
234     Записывает в NewAlloc значение &InlineAllocation
236   Фрагмент с неоднозначным синтаксисом — else
239 Записывает в NewAlloc значение FMemory::Malloc(sizeof(OwnedType), alignof(OwnedType))
240 Записывает в HeapAllocation значение NewAlloc
243 Вызывает CA_ASSUME(NewAlloc)
244 Объявляет — auto* NewOwned = ::new (NewAlloc) OwnedType(Forward<FunctorType>(InFunc));
245 Возвращает &NewOwned->Obj
```

<a id="sym-1231571"></a>

## UE::Core::Private::Function::TFunction_OwnedObject::CloneToEmptyStorage

Source/Runtime/Core/Public/Templates/Function.h, строка 250 · function

```
void * UE::Core::Private::Function::TFunction_OwnedObject::CloneToEmptyStorage(FFunctionStorage * UntypedStorage) const
```

AST с фрагментами · строки 250–280

```
252 Если (bUnique)
255   Вызывает check(false)
256   Возвращает nullptr
258 Иначе
260   Объявляет — TFunctionStorage<false>& Storage = *static_cast<TFunctionStorage<false>*>(UntypedStorage);
262   Объявляет — void* NewAlloc;
263   Ветка препроцессора — #if TFUNCTION_USES_INLINE_STORAGE
264     Если (!bOnHeap)
266       Записывает в NewAlloc значение &Storage.InlineAllocation
268     Фрагмент с неоднозначным синтаксисом — else
271   Записывает в NewAlloc значение FMemory::Malloc(sizeof(TFunction_OwnedObject), alignof(TFunction_OwnedObject))
272   Записывает в Storage.HeapAllocation значение NewAlloc
273   Вызывает CA_ASSUME(NewAlloc)
276   Объявляет — auto* NewOwned = ::new (NewAlloc) TFunction_OwnedObject(this->Obj);
278   Возвращает &NewOwned->Obj
```

<a id="sym-1231572"></a>

## UE::Core::Private::Function::TFunctionRefCaller::Call

Source/Runtime/Core/Public/Templates/Function.h, строка 288 · function

```
Ret UE::Core::Private::Function::TFunctionRefCaller::Call(void * Obj,ParamTypes &...Params)
```

AST · строки 288–298

```
290 Если (std::is_void_v<Ret>)
292   Вызывает ::Invoke(*(Functor*)Obj, Forward<ParamTypes>(Params)...)
294 Иначе
296   Возвращает ::Invoke(*(Functor*)Obj, Forward<ParamTypes>(Params)...)
```

<a id="sym-1231573"></a>

## UE::Core::Private::Function::CheckCallable

Source/Runtime/Core/Public/Templates/Function.h, строка 305 · prototype

```
void UE::Core::Private::Function::CheckCallable(void * Callable)
```

Комментарий исходника

```
Move all of the assert code out of line.
This takes a void* to avoid multiple template instantiations - the caller should
explicitly cast the Callable function pointer to void* to call this function.
```

<a id="sym-1231574"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 320 · prototype

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase()
```

Явное объявление · строки 320–320

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231575"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 322 · function

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase(TFunctionRefBase && Other)
```

AST · строки 322–332

```
323 Инициализирует — : Callable(Other.Callable) , Storage (MoveTemp(Other.Storage))
326 Операция — static_assert(StorageType::bCanBeNull, "Unable to move non-nullable storage");
328 Если (Callable)
330   Записывает в Other.Callable значение nullptr
```

<a id="sym-1231576"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 335 · function

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase(TFunctionRefBase<OtherStorage,Ret (ParamTypes...)> && Other)
```

AST · строки 335–346

```
336 Инициализирует — : Callable(Other.Callable) , Storage (MoveTemp(Other.Storage))
339 Операция — static_assert(OtherStorage::bCanBeNull, "Unable to move from non-nullable storage");
340 Операция — static_assert(StorageType::bCanBeNull, "Unable to move into non-nullable storage");
342 Если (Callable)
344   Записывает в Other.Callable значение nullptr
```

<a id="sym-1231577"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 349 · function

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase(const TFunctionRefBase<OtherStorage,Ret (ParamTypes...)> & Other)
```

AST · строки 349–363

```
350 Инициализирует — : Callable(Other.Callable)
352 Если (OtherStorage::bCanBeNull)
354   Операция — static_assert(StorageType::bCanBeNull, "Unable to copy from nullable storage into non-nullable storage");
356   Если (!Callable)
358     Завершает вызов без значения
362 Вызывает Storage.BindCopy(Other.Storage)
```

<a id="sym-1231578"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 365 · function

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase(const TFunctionRefBase & Other)
```

AST · строки 365–377

```
366 Инициализирует — : Callable(Other.Callable)
368 Если (StorageType::bCanBeNull)
370   Если (!Callable)
372     Завершает вызов без значения
376 Вызывает Storage.BindCopy(Other.Storage)
```

<a id="sym-1231579"></a>

## UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 380 · function

```
UE::Core::Private::Function::TFunctionRefBase::TFunctionRefBase(FunctorType && InFunc)
```

AST · строки 380–395

```
382 Объявляет — auto* Binding = Storage.Bind(Forward<FunctorType>(InFunc));
384 Если (StorageType::bCanBeNull)
386   Если (!Binding)
388     Завершает вызов без значения
392 Операция — using DecayedFunctorType = typename ::TRemovePointer<decltype(Binding)>::Type;
394 Записывает в Callable значение &TFunctionRefCaller<DecayedFunctorType, Ret, ParamTypes...>::Call
```

<a id="sym-1231580"></a>

## UE::Core::Private::Function::TFunctionRefBase::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 397 · prototype

```
TFunctionRefBase & UE::Core::Private::Function::TFunctionRefBase::operator =(TFunctionRefBase &&)
```

Явное объявление · строки 397–397

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231581"></a>

## UE::Core::Private::Function::TFunctionRefBase::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 398 · prototype

```
TFunctionRefBase & UE::Core::Private::Function::TFunctionRefBase::operator =(const TFunctionRefBase &)
```

Явное объявление · строки 398–398

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231582"></a>

## UE::Core::Private::Function::TFunctionRefBase::CheckCallable

Source/Runtime/Core/Public/Templates/Function.h, строка 401 · function

```
FORCENOINLINE void UE::Core::Private::Function::TFunctionRefBase::CheckCallable() const
```

AST · строки 401–404

```
403 Вызывает checkf(Callable, TEXT("Attempting to call an unbound TFunction!"))
```

<a id="sym-1231583"></a>

## UE::Core::Private::Function::TFunctionRefBase::operator ()

Source/Runtime/Core/Public/Templates/Function.h, строка 406 · function

```
Ret UE::Core::Private::Function::TFunctionRefBase::operator ()(ParamTypes...Params) const
```

AST · строки 406–415

```
408 Ветка препроцессора — #if DO_CHECK
409   Если (StorageType::bCanBeNull)
411     Вызывает UE::Core::Private::Function::CheckCallable((void*)Callable)
414 Возвращает Callable(Storage.GetPtr(), Params...)
```

<a id="sym-1231584"></a>

## UE::Core::Private::Function::TFunctionRefBase::~TFunctionRefBase

Source/Runtime/Core/Public/Templates/Function.h, строка 417 · function

```
UE::Core::Private::Function::TFunctionRefBase::~TFunctionRefBase()
```

AST · строки 417–427

```
419 Если (StorageType::bCanBeNull)
421   Если (!Callable)
423     Завершает вызов без значения
426 Вызывает Storage.Unbind()
```

<a id="sym-1231585"></a>

## UE::Core::Private::Function::TFunctionRefBase::Reset

Source/Runtime/Core/Public/Templates/Function.h, строка 432 · function

```
void UE::Core::Private::Function::TFunctionRefBase::Reset()
```

AST · строки 432–439

```
434 Если (Callable)
436   Вызывает Storage.Unbind()
437   Записывает в Callable значение nullptr
```

<a id="sym-1231586"></a>

## UE::Core::Private::Function::TFunctionRefBase::IsSet

Source/Runtime/Core/Public/Templates/Function.h, строка 442 · function

```
bool UE::Core::Private::Function::TFunctionRefBase::IsSet() const
```

AST · строки 442–448

```
447 Возвращает !!Callable
```

<a id="sym-1231587"></a>

## UE::Core::Private::Function::FFunctionRefStoragePolicy::Bind

Source/Runtime/Core/Public/Templates/Function.h, строка 462 · function

```
std::remove_reference_t<FunctorType> * UE::Core::Private::Function::FFunctionRefStoragePolicy::Bind(FunctorType && InFunc)
```

AST · строки 462–468

```
464 Вызывает checkf(IsBound(InFunc), TEXT("Cannot bind a null/unbound callable to a TFunctionRef"))
466 Записывает в Ptr значение (void*)&InFunc
467 Возвращает &InFunc
```

<a id="sym-1231588"></a>

## UE::Core::Private::Function::FFunctionRefStoragePolicy::BindCopy

Source/Runtime/Core/Public/Templates/Function.h, строка 470 · function

```
void UE::Core::Private::Function::FFunctionRefStoragePolicy::BindCopy(const FFunctionRefStoragePolicy & Other)
```

Выполняет присваивание Ptr из Other.Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 470–473

```
472 Записывает в Ptr значение Other.Ptr
```

<a id="sym-1231589"></a>

## UE::Core::Private::Function::FFunctionRefStoragePolicy::GetPtr

Source/Runtime/Core/Public/Templates/Function.h, строка 478 · function

```
void * UE::Core::Private::Function::FFunctionRefStoragePolicy::GetPtr() const
```

AST · строки 478–481

```
480 Возвращает Ptr
```

<a id="sym-1231590"></a>

## UE::Core::Private::Function::FFunctionRefStoragePolicy::Unbind

Source/Runtime/Core/Public/Templates/Function.h, строка 486 · function

```
void UE::Core::Private::Function::FFunctionRefStoragePolicy::Unbind() const
```

AST · строки 486–489

```
487 Пустое тело функции.
```

<a id="sym-1231591"></a>

## UE::Core::Private::Function::ResolveFuncPtrTypeIfPossible

Source/Runtime/Core/Public/Templates/Function.h, строка 496 · prototype

```
decltype(+std::declval<FunctorType> ()) UE::Core::Private::Function::ResolveFuncPtrTypeIfPossible(FunctorType &&,int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231592"></a>

## UE::Core::Private::Function::ResolveFuncPtrTypeIfPossible

Source/Runtime/Core/Public/Templates/Function.h, строка 497 · prototype

```
FunctorType && UE::Core::Private::Function::ResolveFuncPtrTypeIfPossible(FunctorType &&,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231593"></a>

## TFunctionRef::TFunctionRef

Source/Runtime/Core/Public/Templates/Function.h, строка 566 · function

```
requires (!::TIsTFunctionRef<std::decay_t<FunctorType>>::Value && std::is_invocable_r_v<Ret,std::decay_t<FunctorType>,ParamTypes...>) TFunctionRef::TFunctionRef(FunctorType && InFunc UE_LIFETIMEBOUND)
```

Границы Ctags · строки 566–573

```
568 Пустое тело функции.
```

<a id="sym-1231594"></a>

## TFunctionRef::TFunctionRef

Source/Runtime/Core/Public/Templates/Function.h, строка 581 · function

```
TFunctionRef::TFunctionRef(FIntrusiveUnsetOptionalState)
```

AST · строки 581–583

```
582 Пустое тело функции.
```

<a id="sym-1231595"></a>

## TFunctionRef::operator ==

Source/Runtime/Core/Public/Templates/Function.h, строка 584 · function

```
bool TFunctionRef::operator ==(FIntrusiveUnsetOptionalState) const
```

AST · строки 584–587

```
586 Возвращает !Super::IsSet()
```

<a id="sym-1231596"></a>

## TFunctionRef::TFunctionRef

Source/Runtime/Core/Public/Templates/Function.h, строка 592 · prototype

```
TFunctionRef::TFunctionRef(const TFunctionRef &)
```

Явное объявление · строки 592–592

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231597"></a>

## TFunctionRef::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 597 · prototype

```
TFunctionRef & TFunctionRef::operator =(const TFunctionRef &) const
```

Явное объявление · строки 597–597

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231598"></a>

## TFunctionRef::~TFunctionRef

Source/Runtime/Core/Public/Templates/Function.h, строка 598 · prototype

```
TFunctionRef::~TFunctionRef()
```

Явное объявление · строки 598–598

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231599"></a>

## TFunction::TFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 647 · function

```
TFunction::TFunction(TYPE_OF_NULLPTR=nullptr)
```

AST · строки 647–649

```
648 Пустое тело функции.
```

<a id="sym-1231600"></a>

## TFunction::TFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 656 · function

```
requires (!::TIsTFunction<std::decay_t<FunctorType>>::Value && std::is_invocable_r_v<Ret,std::decay_t<FunctorType>,ParamTypes...>) TFunction::TFunction(FunctorType && InFunc)
```

AST · строки 656–670

```
657 Инициализирует — : Super(static_cast<UE::Core::Private::Function::TFuncPtrTypeIfPossible_T<FunctorType>>(InFunc))
669 Операция — static_assert(!::TIsTFunctionRef<std::decay_t<FunctorType>>::Value, "Cannot construct a TFunction from a TFunctionRef");
```

<a id="sym-1231601"></a>

## TFunction::TFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 672 · prototype

```
TFunction::TFunction(TFunction &&)
```

Явное объявление · строки 672–672

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231602"></a>

## TFunction::TFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 673 · prototype

```
TFunction::TFunction(const TFunction & Other)
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231603"></a>

## TFunction::~TFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 674 · prototype

```
TFunction::~TFunction()
```

Явное объявление · строки 674–674

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231604"></a>

## TFunction::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 679 · function

```
TFunction & TFunction::operator =(TFunction && Other)
```

Границы Ctags · строки 679–683

```
681 Вызывает Swap(*this, Other)
682 Возвращает *this
```

<a id="sym-1231605"></a>

## TFunction::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 688 · function

```
TFunction & TFunction::operator =(const TFunction & Other)
```

Границы Ctags · строки 688–693

```
690 Объявляет — TFunction Temp = Other;
691 Вызывает Swap(*this, Temp)
692 Возвращает *this
```

<a id="sym-1231606"></a>

## TFunction::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 698 · function

```
TFunction & TFunction::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 698–702

```
700 Вызывает Super::Reset()
701 Возвращает *this
```

<a id="sym-1231607"></a>

## TFunction::operator bool

Source/Runtime/Core/Public/Templates/Function.h, строка 707 · function

```
TFunction::operator bool() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 707–710

```
709 Возвращает Super::IsSet()
```

<a id="sym-1231608"></a>

## TFunction::IsSet

Source/Runtime/Core/Public/Templates/Function.h, строка 715 · function

```
bool TFunction::IsSet() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 715–718

```
717 Возвращает Super::IsSet()
```

<a id="sym-1231609"></a>

## TFunction::operator ==

Source/Runtime/Core/Public/Templates/Function.h, строка 723 · function

```
bool TFunction::operator ==(TYPE_OF_NULLPTR) const
```

AST · строки 723–726

```
725 Возвращает !*this
```

<a id="sym-1231610"></a>

## TFunction::operator !=

Source/Runtime/Core/Public/Templates/Function.h, строка 731 · function

```
bool TFunction::operator !=(TYPE_OF_NULLPTR) const
```

AST · строки 731–734

```
733 Возвращает (bool)*this
```

<a id="sym-1231611"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 762 · function

```
TUniqueFunction::TUniqueFunction(TYPE_OF_NULLPTR=nullptr)
```

AST · строки 762–764

```
763 Пустое тело функции.
```

<a id="sym-1231612"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 771 · function

```
requires (!::TIsTUniqueFunction<std::decay_t<FunctorType>>::Value &&!::TIsTFunction<std::decay_t<FunctorType>>::Value && std::is_invocable_r_v<Ret,std::decay_t<FunctorType>,ParamTypes...>) TUniqueFunction::TUniqueFunction(FunctorType && InFunc)
```

AST · строки 771–785

```
772 Инициализирует — : Super(static_cast<UE::Core::Private::Function::TFuncPtrTypeIfPossible_T<FunctorType>>(InFunc))
784 Операция — static_assert(!::TIsTFunctionRef<std::decay_t<FunctorType>>::Value, "Cannot construct a TUniqueFunction from a TFunctionRef");
```

<a id="sym-1231613"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 790 · function

```
TUniqueFunction::TUniqueFunction(TFunction<Ret (ParamTypes...)> && Other)
```

AST · строки 790–793

```
791 Инициализирует — : Super(MoveTemp(*(UE::Core::Private::Function::TFunctionRefBase<UE::Core::Private::Function::TFunctionStorage<false>, Ret(ParamTypes...)>*)&Other))
792 Пустое тело функции.
```

<a id="sym-1231614"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 798 · function

```
TUniqueFunction::TUniqueFunction(const TFunction<Ret (ParamTypes...)> & Other)
```

AST · строки 798–801

```
799 Инициализирует — : Super(*(const UE::Core::Private::Function::TFunctionRefBase<UE::Core::Private::Function::TFunctionStorage<false>, Ret(ParamTypes...)>*)&Other)
800 Пустое тело функции.
```

<a id="sym-1231615"></a>

## TUniqueFunction::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 806 · function

```
TUniqueFunction & TUniqueFunction::operator =(TUniqueFunction && Other)
```

Границы Ctags · строки 806–810

```
808 Вызывает Swap(*this, Other)
809 Возвращает *this
```

<a id="sym-1231616"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 812 · prototype

```
TUniqueFunction::TUniqueFunction(TUniqueFunction &&)
```

Явное объявление · строки 812–812

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231617"></a>

## TUniqueFunction::TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 813 · prototype

```
TUniqueFunction::TUniqueFunction(const TUniqueFunction & Other)
```

Явное объявление · строки 813–813

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231618"></a>

## TUniqueFunction::operator =

Source/Runtime/Core/Public/Templates/Function.h, строка 814 · prototype

```
TUniqueFunction & TUniqueFunction::operator =(const TUniqueFunction & Other)
```

Явное объявление · строки 814–814

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231619"></a>

## TUniqueFunction::~TUniqueFunction

Source/Runtime/Core/Public/Templates/Function.h, строка 815 · prototype

```
TUniqueFunction::~TUniqueFunction()
```

Явное объявление · строки 815–815

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231620"></a>

## TUniqueFunction::Reset

Source/Runtime/Core/Public/Templates/Function.h, строка 820 · function

```
void TUniqueFunction::Reset()
```

AST · строки 820–823

```
822 Записывает в *this значение nullptr
```

<a id="sym-1231621"></a>

## TUniqueFunction::operator bool

Source/Runtime/Core/Public/Templates/Function.h, строка 828 · function

```
TUniqueFunction::operator bool() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 828–831

```
830 Возвращает Super::IsSet()
```

<a id="sym-1231622"></a>

## TUniqueFunction::IsSet

Source/Runtime/Core/Public/Templates/Function.h, строка 836 · function

```
bool TUniqueFunction::IsSet() const
```

Возвращает результат Super::IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 836–839

```
838 Возвращает Super::IsSet()
```

<a id="sym-1231623"></a>

## operator ==

Source/Runtime/Core/Public/Templates/Function.h, строка 848 · function

```
bool operator ==(TYPE_OF_NULLPTR,const TFunction<FuncType> & Func)
```

Возвращает результат применения оператора ! к Func.

AST · строки 848–851

```
850 Возвращает !Func
```

<a id="sym-1231624"></a>

## operator !=

Source/Runtime/Core/Public/Templates/Function.h, строка 857 · function

```
bool operator !=(TYPE_OF_NULLPTR,const TFunction<FuncType> & Func)
```

AST · строки 857–860

```
859 Возвращает (bool)Func
```

<a id="sym-1231625"></a>

## UE::TFunctionWithContext::TFunctionWithContext

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 47 · function

```
UE::TFunctionWithContext::TFunctionWithContext(CallableType && Callable UE_LIFETIMEBOUND)
```

AST · строки 47–53

```
50 Инициализирует — : Function(&Call<std::remove_pointer_t<std::decay_t<CallableType>>>) , Context((void*)&Callable)
52 Пустое тело функции.
```

<a id="sym-1231626"></a>

## UE::TFunctionWithContext::operator =

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 57 · function

```
TFunctionWithContext & UE::TFunctionWithContext::operator =(CallableType && Callable UE_LIFETIMEBOUND)
```

Границы Ctags · строки 57–64

```
61 Записывает в Function значение &Call<std::remove_pointer_t<std::decay_t<CallableType>>>
62 Записывает в Context значение (void*)&Callable
63 Возвращает *this
```

<a id="sym-1231627"></a>

## UE::TFunctionWithContext::TFunctionWithContext

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 67 · function

```
UE::TFunctionWithContext::TFunctionWithContext(FunctionType * InFunction,void * InContext)
```

AST · строки 67–71

```
68 Инициализирует — : Function(InFunction) , Context(InContext)
70 Пустое тело функции.
```

<a id="sym-1231628"></a>

## UE::TFunctionWithContext::TFunctionWithContext

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 74 · function

```
UE::TFunctionWithContext::TFunctionWithContext(decltype(nullptr) )
```

AST · строки 74–76

```
75 Пустое тело функции.
```

<a id="sym-1231629"></a>

## UE::TFunctionWithContext::operator bool

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 79 · function

```
UE::TFunctionWithContext::operator bool() const
```

Границы Ctags · строки 79–82

```
81 Возвращает !!Function
```

<a id="sym-1231630"></a>

## UE::TFunctionWithContext::operator ()

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 85 · function

```
ReturnType UE::TFunctionWithContext::operator ()(ArgTypes...Args) const
```

AST · строки 85–88

```
87 Возвращает Function(Context, (ArgTypes&&)Args...)
```

<a id="sym-1231631"></a>

## UE::TFunctionWithContext::GetFunction

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 90 · function

```
FunctionType * UE::TFunctionWithContext::GetFunction() const
```

AST · строки 90–93

```
92 Возвращает Function
```

<a id="sym-1231632"></a>

## UE::TFunctionWithContext::GetContext

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 95 · function

```
void * UE::TFunctionWithContext::GetContext() const
```

AST · строки 95–98

```
97 Возвращает Context
```

<a id="sym-1231633"></a>

## UE::TFunctionWithContext::Call

Source/Runtime/Core/Public/Templates/FunctionWithContext.h, строка 102 · function

```
ReturnType UE::TFunctionWithContext::Call(void * Callable,ArgTypes...Args)
```

AST · строки 102–105

```
104 Возвращает Invoke(*(CallableType*)Callable, (ArgTypes&&)Args...)
```

<a id="sym-1231634"></a>

## GetRawPointerOrNull

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 14 · function

```
ObjectType * GetRawPointerOrNull(const TOptional<gsl::not_null<ObjectType * >> & Optional)
```

AST · строки 14–17

```
16 Возвращает Optional.IsSet() ? static_cast<ObjectType*>(Optional.GetValue()) : nullptr
```

<a id="sym-1231635"></a>

## GetRawPointerOrNull

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 21 · function

```
ObjectType * GetRawPointerOrNull(const TOptional<gsl::strict_not_null<ObjectType * >> & Optional)
```

AST · строки 21–24

```
23 Возвращает Optional.IsSet() ? static_cast<ObjectType*>(Optional.GetValue()) : nullptr
```

<a id="sym-1231636"></a>

## operator <<

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 29 · function

```
FArchive & operator <<(FArchive & Ar,gsl::not_null<ObjectType> & NotNull)
```

Границы Ctags · строки 29–33

```
31 Операция — Ar << *NotNull
32 Возвращает Ar
```

<a id="sym-1231637"></a>

## operator <<

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 37 · function

```
FArchive & operator <<(FArchive & Ar,gsl::strict_not_null<ObjectType> & NotNull)
```

Границы Ctags · строки 37–41

```
39 Операция — Ar << *NotNull
40 Возвращает Ar
```

<a id="sym-1231638"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 45 · function

```
decltype(GetTypeHash (* NotNull)) GetTypeHash(const gsl::not_null<ObjectType> & NotNull)
```

Возвращает результат GetTypeHash с аргументами *NotNull. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–48

```
47 Возвращает GetTypeHash(*NotNull)
```

<a id="sym-1231639"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/GSLNotNull.h, строка 52 · function

```
decltype(GetTypeHash (* NotNull)) GetTypeHash(const gsl::strict_not_null<ObjectType> & NotNull)
```

Возвращает результат GetTypeHash с аргументами *NotNull. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает GetTypeHash(*NotNull)
```

<a id="sym-1231640"></a>

## TGreater::operator ()

Source/Runtime/Core/Public/Templates/Greater.h, строка 20 · function

```
UE_REWRITE bool TGreater::operator ()(const T & A,const T & B) const
```

AST · строки 20–30

```
22 Если (requires { { B < A } -> UE::CSameAs<bool>; })
24   Возвращает B < A
26 Иначе
28   Операция — static_assert(sizeof(T) == 0, "Trying to use TGreater<T> where T doesn't have an appropriate operator< overload. Please add bool operator<(T, T), do not specialize TGreater.");
```

<a id="sym-1231641"></a>

## TGreater::operator ()

Source/Runtime/Core/Public/Templates/Greater.h, строка 37 · function

```
UE_REWRITE bool TGreater::operator ()(T && A,U && B) const
```

AST · строки 37–47

```
39 Если (requires { { Forward<U>(B) < Forward<T>(A) } -> UE::CSameAs<bool>; })
41   Возвращает Forward<U>(B) < Forward<T>(A)
43 Иначе
45   Операция — static_assert(sizeof(T) == 0, "Trying to use TGreater<void> with types without an appropriate operator< overload. Please add bool operator<(T, U), do not specialize TGreater.");
```

<a id="sym-1231642"></a>

## TGuardValueAccessors::TGuardValueAccessors

Source/Runtime/Core/Public/Templates/GuardValueAccessors.h, строка 20 · function

```
TGuardValueAccessors TGuardValueAccessors::TGuardValueAccessors(TFunctionRef<AssignedType ()> Getter,TFunction<void (const AssignedType &)> && InSetter,const AssignedType & NewValue)
```

AST · строки 20–25

```
21 Инициализирует — : Setter(MoveTemp(InSetter)) , OriginalValue(Getter())
24 Вызывает Setter(NewValue)
```

<a id="sym-1231643"></a>

## TGuardValueAccessors::~TGuardValueAccessors

Source/Runtime/Core/Public/Templates/GuardValueAccessors.h, строка 27 · function

```
TGuardValueAccessors::~TGuardValueAccessors()
```

Передаёт управление Setter с аргументами OriginalValue. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Setter(OriginalValue)
```

<a id="sym-1231644"></a>

## TGuardValueAccessors::GetOriginalValue

Source/Runtime/Core/Public/Templates/GuardValueAccessors.h, строка 37 · function

```
UE_FORCEINLINE_HINT const AssignedType & TGuardValueAccessors::GetOriginalValue() const
```

Границы Ctags · строки 37–40

```
39 Возвращает OriginalValue
```

<a id="sym-1231645"></a>

## FIdentityFunctor::operator ()

Source/Runtime/Core/Public/Templates/IdentityFunctor.h, строка 13 · function

```
UE_FORCEINLINE_HINT T && FIdentityFunctor::operator ()(T && Val) const
```

Границы Ctags · строки 13–16

```
15 Возвращает (T&&)Val
```

<a id="sym-1231646"></a>

## UE::Core::Private::DereferenceIfNecessary

Source/Runtime/Core/Public/Templates/Invoke.h, строка 13 · function

```
decltype((TargetType &&)Target) UE::Core::Private::DereferenceIfNecessary(TargetType && Target,const volatile OuterType * TargetPtr)
```

AST · строки 13–18

```
17 Возвращает (TargetType&&)Target
```

<a id="sym-1231647"></a>

## UE::Core::Private::DereferenceIfNecessary

Source/Runtime/Core/Public/Templates/Invoke.h, строка 21 · function

```
decltype(* (TargetType &&)Target) UE::Core::Private::DereferenceIfNecessary(TargetType && Target,...)
```

AST · строки 21–26

```
25 Возвращает *(TargetType&&)Target
```

<a id="sym-1231648"></a>

## Invoke

Source/Runtime/Core/Public/Templates/Invoke.h, строка 43 · function

```
decltype(((FuncType &&)Func)((ArgTypes &&)Args...)) Invoke(FuncType && Func,ArgTypes &&...Args)
```

AST · строки 43–47

```
46 Возвращает ((FuncType&&)Func)((ArgTypes&&)Args...)
```

<a id="sym-1231649"></a>

## Invoke

Source/Runtime/Core/Public/Templates/Invoke.h, строка 50 · function

```
decltype(UE::Core::Private::DereferenceIfNecessary<ObjType> ((TargetType &&)Target,& Target).* pdm) Invoke(ReturnType ObjType::* pdm,TargetType && Target)
```

AST · строки 50–54

```
53 Возвращает UE::Core::Private::DereferenceIfNecessary<ObjType>((TargetType&&)Target, &Target).*pdm
```

<a id="sym-1231650"></a>

## Invoke

Source/Runtime/Core/Public/Templates/Invoke.h, строка 62 · function

```
decltype((UE::Core::Private::DereferenceIfNecessary<ObjType> ((TargetType &&)Target,& Target).* PtrMemFun)((ArgTypes &&)Args...)) Invoke(PtrMemFunType PtrMemFun,TargetType && Target,ArgTypes &&...Args)
```

AST · строки 62–66

```
65 Возвращает (UE::Core::Private::DereferenceIfNecessary<ObjType>((TargetType&&)Target, &Target).*PtrMemFun)((ArgTypes&&)Args...)
```

<a id="sym-1231651"></a>

## TIsClass::Func

Source/Runtime/Core/Public/Templates/IsClass.h, строка 14 · prototype

```
uint16 TIsClass::Func(int U::*)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231652"></a>

## TIsClass::Func

Source/Runtime/Core/Public/Templates/IsClass.h, строка 15 · prototype

```
uint8 TIsClass::Func(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231653"></a>

## UE::Core::Private::IsEnumClass::TIsEnumConvertibleToInt::Resolve

Source/Runtime/Core/Public/Templates/IsEnumClass.h, строка 13 · prototype

```
char (&)[2] UE::Core::Private::IsEnumClass::TIsEnumConvertibleToInt::Resolve(int)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231654"></a>

## UE::Core::Private::IsEnumClass::TIsEnumConvertibleToInt::Resolve

Source/Runtime/Core/Public/Templates/IsEnumClass.h, строка 14 · prototype

```
char UE::Core::Private::IsEnumClass::TIsEnumConvertibleToInt::Resolve(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231655"></a>

## UE::Core::Private::IsInvocable::DeclVal

Source/Runtime/Core/Public/Templates/IsInvocable.h, строка 10 · prototype

```
T && UE::Core::Private::IsInvocable::DeclVal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1231656"></a>

## TLess::operator ()

Source/Runtime/Core/Public/Templates/Less.h, строка 20 · function

```
UE_REWRITE bool TLess::operator ()(const T & A,const T & B) const
```

AST · строки 20–30

```
22 Если (requires { { A < B } -> UE::CSameAs<bool>; })
24   Возвращает A < B
26 Иначе
28   Операция — static_assert(sizeof(T) == 0, "Trying to use TLess<T> where T doesn't have an appropriate operator< overload. Please add bool operator<(T, T), do not specialize TLess.");
```

<a id="sym-1231657"></a>

## TLess::operator ()

Source/Runtime/Core/Public/Templates/Less.h, строка 37 · function

```
UE_REWRITE bool TLess::operator ()(T && A,U && B) const
```

AST · строки 37–47

```
39 Если (requires { { Forward<T>(A) < Forward<U>(B) } -> UE::CSameAs<bool>; })
41   Возвращает Forward<T>(A) < Forward<U>(B)
43 Иначе
45   Операция — static_assert(sizeof(T) == 0, "Trying to use TLess<void> with types without an appropriate operator< overload. Please add bool operator<(T, U), do not specialize TLess.");
```

<a id="sym-1231658"></a>

## DefaultConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 31 · function

```
requires (sizeof (ElementType)>0&&!!TIsZeroConstructType<ElementType>::Value)void DefaultConstructItems(void * Address,SizeType Count)
```

AST · строки 31–34

```
33 Вызывает FMemory::Memset(Address, 0, sizeof(ElementType) * Count)
```

<a id="sym-1231659"></a>

## DefaultConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 37 · function

```
requires (sizeof (ElementType)>0&&!TIsZeroConstructType<ElementType>::Value)FORCENOINLINE void DefaultConstructItems(void * Address,SizeType Count)
```

AST · строки 37–46

```
39 Объявляет — ElementType* Element = (ElementType*)Address;
40 Цикл с условием — while (Count)
42   Операция — ::new ((void*)Element) ElementType
43   Операция — ++Element
44   Операция — --Count
```

<a id="sym-1231660"></a>

## DestructItem

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 56 · function

```
void DestructItem(ElementType * Element)
```

AST с фрагментами · строки 56–69

```
58 Если (sizeof(ElementType) == 0)
62 Иначе
62   Если (!std::is_trivially_destructible_v<ElementType>)
65     Операция — typedef ElementType DestructItemsElementTypeTypedef;
67     Вызывает Element->DestructItemsElementTypeTypedef::~DestructItemsElementTypeTypedef()
```

<a id="sym-1231661"></a>

## DestructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 81 · function

```
requires (sizeof (ElementType)>0&& std::is_trivially_destructible_v<ElementType>)void DestructItems(ElementType * Element,SizeType Count)
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1231662"></a>

## DestructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 86 · function

```
requires (sizeof (ElementType)>0&&!std::is_trivially_destructible_v<ElementType>)FORCENOINLINE void DestructItems(ElementType * Element,SizeType Count)
```

AST с фрагментами · строки 86–97

```
88 Цикл с условием — while (Count)
91   Операция — typedef ElementType DestructItemsElementTypeTypedef;
93   Вызывает Element->DestructItemsElementTypeTypedef::~DestructItemsElementTypeTypedef()
94   Операция — ++Element
95   Операция — --Count
```

<a id="sym-1231663"></a>

## ConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 108 · function

```
requires (sizeof (DestinationElementType)>0&& sizeof (SourceElementType)>0&&!!::TIsBitwiseConstructible<DestinationElementType,SourceElementType>::Value)void ConstructItems(void * Dest,const SourceElementType * Source,SizeType Count)
```

AST · строки 108–114

```
110 Если (Count)
112   Вызывает FMemory::Memcpy(Dest, Source, sizeof(SourceElementType) * Count)
```

<a id="sym-1231664"></a>

## ConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 117 · function

```
requires (sizeof (DestinationElementType)>0&& sizeof (SourceElementType)>0&&!::TIsBitwiseConstructible<DestinationElementType,SourceElementType>::Value)FORCENOINLINE void ConstructItems(void * Dest,const SourceElementType * Source,SizeType Count)
```

AST · строки 117–126

```
119 Цикл с условием — while (Count)
121   Операция — ::new ((void*)Dest) DestinationElementType(*Source)
122   Операция — ++(DestinationElementType*&)Dest
123   Операция — ++Source
124   Операция — --Count
```

<a id="sym-1231665"></a>

## CopyAssignItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 137 · function

```
requires (sizeof (ElementType)>0&& std::is_trivially_copy_assignable_v<ElementType>)void CopyAssignItems(ElementType * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 137–140

```
139 Вызывает FMemory::Memcpy(Dest, Source, sizeof(ElementType) * Count)
```

<a id="sym-1231666"></a>

## CopyAssignItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 143 · function

```
requires (sizeof (ElementType)>0&&!std::is_trivially_copy_assignable_v<ElementType>)FORCENOINLINE void CopyAssignItems(ElementType * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 143–152

```
145 Цикл с условием — while (Count)
147   Записывает в *Dest значение *Source
148   Операция — ++Dest
149   Операция — ++Source
150   Операция — --Count
```

<a id="sym-1231667"></a>

## RelocateConstructItem

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 162 · function

```
void RelocateConstructItem(void * Dest,const SourceElementType * Source)
```

AST с фрагментами · строки 162–189

```
164 Если (sizeof(DestinationElementType) == 0 || sizeof(SourceElementType) == 0)
169 Иначе
169   Если (UE::Core::Private::MemoryOps::TCanBitwiseRelocate_V<DestinationElementType, SourceElementType> && (!std::is_same_v<DestinationElementType, SourceElementType> || TUseBitwiseSwap<SourceElementType>::Value))
179     Вызывает FMemory::Memmove(Dest, Source, sizeof(SourceElementType))
181   Иначе
184     Операция — typedef SourceElementType RelocateConstructItemsElementTypeTypedef;
186     Операция — ::new ((void*)Dest) DestinationElementType(*Source)
187     Вызывает Source->RelocateConstructItemsElementTypeTypedef::~RelocateConstructItemsElementTypeTypedef()
```

<a id="sym-1231668"></a>

## RelocateConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 201 · function

```
requires (sizeof (DestinationElementType)>0&& sizeof (SourceElementType)>0&& UE::Core::Private::MemoryOps::TCanBitwiseRelocate_V<DestinationElementType,SourceElementType>)void RelocateConstructItems(void * Dest,SourceElementType * Source,SizeType Count)
```

AST · строки 201–214

```
203 Операция — static_assert(!std::is_const_v<SourceElementType>, "RelocateConstructItems: Source cannot be const");
213 Вызывает FMemory::Memmove(Dest, Source, sizeof(SourceElementType) * Count)
```

<a id="sym-1231669"></a>

## RelocateConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 217 · function

```
requires (sizeof (DestinationElementType)>0&& sizeof (SourceElementType)>0&&!UE::Core::Private::MemoryOps::TCanBitwiseRelocate_V<DestinationElementType,SourceElementType>)FORCENOINLINE void RelocateConstructItems(void * Dest,SourceElementType * Source,SizeType Count)
```

AST с фрагментами · строки 217–231

```
219 Операция — static_assert(!std::is_const_v<SourceElementType>, "RelocateConstructItems: Source cannot be const");
221 Цикл с условием — while (Count)
224   Операция — typedef SourceElementType RelocateConstructItemsElementTypeTypedef;
226   Операция — ::new ((void*)Dest) DestinationElementType((SourceElementType&&)*Source)
227   Операция — ++(DestinationElementType*&)Dest
228   Вызывает (Source++)->RelocateConstructItemsElementTypeTypedef::~RelocateConstructItemsElementTypeTypedef()
229   Операция — --Count
```

<a id="sym-1231670"></a>

## MoveConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 242 · function

```
requires (sizeof (ElementType)>0&& std::is_trivially_copy_constructible_v<ElementType>)void MoveConstructItems(void * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 242–245

```
244 Вызывает FMemory::Memmove(Dest, Source, sizeof(ElementType) * Count)
```

<a id="sym-1231671"></a>

## MoveConstructItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 248 · function

```
requires (sizeof (ElementType)>0&&!std::is_trivially_copy_constructible_v<ElementType>)FORCENOINLINE void MoveConstructItems(void * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 248–257

```
250 Цикл с условием — while (Count)
252   Операция — ::new ((void*)Dest) ElementType((ElementType&&)*Source)
253   Операция — ++(ElementType*&)Dest
254   Операция — ++Source
255   Операция — --Count
```

<a id="sym-1231672"></a>

## MoveAssignItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 268 · function

```
requires (sizeof (ElementType)>0&& std::is_trivially_copy_assignable_v<ElementType>)void MoveAssignItems(ElementType * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 268–271

```
270 Вызывает FMemory::Memmove(Dest, Source, sizeof(ElementType) * Count)
```

<a id="sym-1231673"></a>

## MoveAssignItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 274 · function

```
requires (sizeof (ElementType)>0&&!std::is_trivially_copy_assignable_v<ElementType>)FORCENOINLINE void MoveAssignItems(ElementType * Dest,const ElementType * Source,SizeType Count)
```

AST · строки 274–283

```
276 Цикл с условием — while (Count)
278   Записывает в *Dest значение (ElementType&&)*Source
279   Операция — ++Dest
280   Операция — ++Source
281   Операция — --Count
```

<a id="sym-1231674"></a>

## CompareItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 287 · function

```
requires (sizeof (ElementType)>0&&!!TTypeTraits<ElementType>::IsBytewiseComparable)bool CompareItems(const ElementType * A,const ElementType * B,SizeType Count)
```

AST · строки 287–290

```
289 Возвращает !Count || !FMemory::Memcmp(A, B, sizeof(ElementType) * Count)
```

<a id="sym-1231675"></a>

## CompareItems

Source/Runtime/Core/Public/Templates/MemoryOps.h, строка 293 · function

```
requires (sizeof (ElementType)>0&&!TTypeTraits<ElementType>::IsBytewiseComparable)FORCENOINLINE bool CompareItems(const ElementType * A,const ElementType * B,SizeType Count)
```

AST · строки 293–308

```
295 Цикл с условием — while (Count)
297   Если (!(*A == *B))
299     Возвращает false
302   Операция — ++A
303   Операция — ++B
304   Операция — --Count
307 Возвращает true
```

<a id="sym-1231676"></a>

## UE::Core::Private::ModelsResolve

Source/Runtime/Core/Public/Templates/Models.h, строка 46 · prototype

```
char (&)[2] UE::Core::Private::ModelsResolve(decltype(& Concept::template Requires<Ts...>) *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231677"></a>

## UE::Core::Private::ModelsResolve

Source/Runtime/Core/Public/Templates/Models.h, строка 49 · prototype

```
char (&)[1] UE::Core::Private::ModelsResolve(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231678"></a>

## Refines

Source/Runtime/Core/Public/Templates/Models.h, строка 76 · prototype

```
int (&)[!!TModels_V<Concept,Args...> * 2-1] Refines()
```

Комментарий исходника

```
Helper function which can be used as an expression in a concept to refine ('inherit') another concept.
It should be used as expression-based variant of the TModels_V trait.  If the arguments model
the given concept, Refines<Concept, Args...> is a valid expression, otherwise it is not.

See the CCopyablePointer example below.
```

<a id="sym-1231679"></a>

## TNoDestroy::TNoDestroy

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 22 · function

```
TNoDestroy::TNoDestroy(ENoDestroyConstEval,ArgTypes &&...InArgs)
```

AST · строки 22–25

```
23 Инициализирует — : Value(Forward<ArgTypes>(InArgs)...)
24 Пустое тело функции.
```

<a id="sym-1231680"></a>

## TNoDestroy::TNoDestroy

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 28 · function

```
TNoDestroy::TNoDestroy(ArgTypes &&...InArgs)
```

AST · строки 28–31

```
29 Инициализирует — : Value(Forward<ArgTypes>(InArgs)...)
30 Пустое тело функции.
```

<a id="sym-1231681"></a>

## TNoDestroy::UE_NONCOPYABLE

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 33 · prototype

```
TNoDestroy::UE_NONCOPYABLE(TNoDestroy)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1231682"></a>

## TNoDestroy::~TNoDestroy

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 35 · function

```
TNoDestroy::~TNoDestroy()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1231683"></a>

## TNoDestroy::operator &

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 39 · function

```
ElementType * TNoDestroy::operator &()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 39–42

```
41 Возвращает &Value
```

<a id="sym-1231684"></a>

## TNoDestroy::operator &

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 44 · function

```
const ElementType * TNoDestroy::operator &() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 44–47

```
46 Возвращает &Value
```

<a id="sym-1231685"></a>

## TNoDestroy::operator *

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 49 · function

```
ElementType & TNoDestroy::operator *()
```

Границы Ctags · строки 49–52

```
51 Возвращает Value
```

<a id="sym-1231686"></a>

## TNoDestroy::operator *

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 54 · function

```
const ElementType & TNoDestroy::operator *() const
```

Границы Ctags · строки 54–57

```
56 Возвращает Value
```

<a id="sym-1231687"></a>

## TNoDestroy::operator ->

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 59 · function

```
ElementType * TNoDestroy::operator ->()
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 59–62

```
61 Возвращает &Value
```

<a id="sym-1231688"></a>

## TNoDestroy::operator ->

Source/Runtime/Core/Public/Templates/NoDestroy.h, строка 64 · function

```
const ElementType * TNoDestroy::operator ->() const
```

Применяет унарный оператор & к Value и возвращает результат.

AST · строки 64–67

```
66 Возвращает &Value
```

<a id="sym-1231689"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 36 · function

```
UE_FORCEINLINE_HINT TNonNullPtr::TNonNullPtr(EDefaultConstructNonNullPtr)
```

Границы Ctags · строки 36–39

```
38 Пустое тело функции.
```

<a id="sym-1231690"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 44 · function

```
UE_FORCEINLINE_HINT TNonNullPtr::TNonNullPtr(TYPE_OF_NULLPTR)
```

AST · строки 44–48

```
47 Операция — static_assert(sizeof(ObjectType) == 0, "Tried to initialize TNonNullPtr with a null pointer!");
```

<a id="sym-1231691"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 53 · function

```
TNonNullPtr::TNonNullPtr(ObjectType * InObject)
```

AST · строки 53–57

```
54 Инициализирует — : Object(InObject)
56 Вызывает ensureMsgf(InObject, TEXT("Tried to initialize TNonNullPtr with a null pointer!"))
```

<a id="sym-1231692"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 67 · function

```
UE_FORCEINLINE_HINT TNonNullPtr::TNonNullPtr(TNotNull<OtherObjectType> InObject)
```

Границы Ctags · строки 67–70

```
69 Пустое тело функции.
```

<a id="sym-1231693"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 80 · function

```
UE_FORCEINLINE_HINT TNonNullPtr::TNonNullPtr(const TNonNullPtr<OtherObjectType> & Other)
```

Границы Ctags · строки 80–83

```
82 Пустое тело функции.
```

<a id="sym-1231694"></a>

## TNonNullPtr::operator =

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 88 · function

```
TNonNullPtr & TNonNullPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 88–93

```
91 Операция — static_assert(sizeof(ObjectType) == 0, "Tried to assign a null pointer to a TNonNullPtr!");
92 Возвращает *this
```

<a id="sym-1231695"></a>

## TNonNullPtr::operator =

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 98 · function

```
TNonNullPtr & TNonNullPtr::operator =(ObjectType * InObject)
```

Границы Ctags · строки 98–103

```
100 Вызывает ensureMsgf(InObject, TEXT("Tried to assign a null pointer to a TNonNullPtr!"))
101 Записывает в Object значение InObject
102 Возвращает *this
```

<a id="sym-1231696"></a>

## TNonNullPtr::operator =

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 113 · function

```
TNonNullPtr & TNonNullPtr::operator =(TNotNull<OtherObjectType> InObject)
```

Границы Ctags · строки 113–117

```
115 Записывает в Object значение InObject
116 Возвращает *this
```

<a id="sym-1231697"></a>

## TNonNullPtr::operator =

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 127 · function

```
TNonNullPtr & TNonNullPtr::operator =(const TNonNullPtr<OtherObjectType> & Other)
```

Границы Ctags · строки 127–131

```
129 Записывает в Object значение Other.Get()
130 Возвращает *this
```

<a id="sym-1231698"></a>

## TNonNullPtr::operator ==

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 136 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::operator ==(const TNonNullPtr & Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.Object.

AST · строки 136–139

```
138 Возвращает Object == Other.Object
```

<a id="sym-1231699"></a>

## TNonNullPtr::operator !=

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 141 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::operator !=(const TNonNullPtr & Other) const
```

Результат определяет оператор != для левого операнда Object и правого операнда Other.Object.

AST · строки 141–144

```
143 Возвращает Object != Other.Object
```

<a id="sym-1231700"></a>

## TNonNullPtr::operator ==

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 154 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::operator ==(OtherObjectType * Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.

AST · строки 154–157

```
156 Возвращает Object == Other
```

<a id="sym-1231701"></a>

## operator ==

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 162 · function

```
UE_FORCEINLINE_HINT bool operator ==(OtherObjectType * Lhs,const TNonNullPtr & Rhs)
```

Результат определяет оператор == для левого операнда Lhs и правого операнда Rhs.Object.

AST · строки 162–165

```
164 Возвращает Lhs == Rhs.Object
```

<a id="sym-1231702"></a>

## TNonNullPtr::operator !=

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 171 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::operator !=(OtherObjectType * Other) const
```

Результат определяет оператор != для левого операнда Object и правого операнда Other.

AST · строки 171–174

```
173 Возвращает Object != Other
```

<a id="sym-1231703"></a>

## operator !=

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 179 · function

```
UE_FORCEINLINE_HINT bool operator !=(OtherObjectType * Lhs,const TNonNullPtr & Rhs)
```

Результат определяет оператор != для левого операнда Lhs и правого операнда Rhs.Object.

AST · строки 179–182

```
181 Возвращает Lhs != Rhs.Object
```

<a id="sym-1231704"></a>

## TNonNullPtr::operator ObjectType*

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 188 · function

```
TNonNullPtr::operator ObjectType*() const
```

Границы Ctags · строки 188–192

```
190 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
191 Возвращает Object
```

<a id="sym-1231705"></a>

## TNonNullPtr::Get

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 197 · function

```
ObjectType * TNonNullPtr::Get() const
```

AST · строки 197–201

```
199 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
200 Возвращает Object
```

<a id="sym-1231706"></a>

## TNonNullPtr::operator *

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 206 · function

```
ObjectType & TNonNullPtr::operator *() const
```

Границы Ctags · строки 206–210

```
208 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
209 Возвращает *Object
```

<a id="sym-1231707"></a>

## TNonNullPtr::operator ->

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 215 · function

```
ObjectType * TNonNullPtr::operator ->() const
```

AST · строки 215–219

```
217 Вызывает ensureMsgf(Object, TEXT("Tried to access null pointer!"))
218 Возвращает Object
```

<a id="sym-1231708"></a>

## TNonNullPtr::IsInitialized

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 225 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::IsInitialized() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 225–228

```
227 Возвращает Object != nullptr
```

<a id="sym-1231709"></a>

## TNonNullPtr::ResetToUninitialized

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 234 · function

```
void TNonNullPtr::ResetToUninitialized()
```

Выполняет присваивание Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в Object значение nullptr
```

<a id="sym-1231710"></a>

## TNonNullPtr::operator bool

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 242 · prototype

```
TNonNullPtr::operator bool() const
```

Явное объявление · строки 242–242

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231711"></a>

## TNonNullPtr::TNonNullPtr

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 249 · function

```
UE_FORCEINLINE_HINT TNonNullPtr::TNonNullPtr(FIntrusiveUnsetOptionalState)
```

Границы Ctags · строки 249–252

```
251 Пустое тело функции.
```

<a id="sym-1231712"></a>

## TNonNullPtr::operator ==

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 253 · function

```
UE_FORCEINLINE_HINT bool TNonNullPtr::operator ==(FIntrusiveUnsetOptionalState) const
```

Результат определяет оператор == для левого операнда Object и правого операнда nullptr.

AST · строки 253–256

```
255 Возвращает Object == nullptr
```

<a id="sym-1231713"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 262 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TNonNullPtr & InPtr)
```

Возвращает результат PointerHash с аргументами InPtr.Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает PointerHash(InPtr.Object)
```

<a id="sym-1231714"></a>

## GetRawPointerOrNull

Source/Runtime/Core/Public/Templates/NonNullPointer.h, строка 273 · function

```
ObjectType * GetRawPointerOrNull(const TOptional<TNonNullPtr<ObjectType>> & Optional)
```

AST · строки 273–276

```
275 Возвращает Optional.IsSet() ? Optional->Get() : nullptr
```

<a id="sym-1231715"></a>

## UE::Core::Private::TOverloadWrapper::operator ()

Source/Runtime/Core/Public/Templates/Overload.h, строка 73 · function

```
UE_REWRITE RetType UE::Core::Private::TOverloadWrapper::operator ()(ArgTypes...Args) const
```

AST · строки 73–76

```
75 Возвращает Callable((ArgTypes&&)Args...)
```

<a id="sym-1231716"></a>

## UE::Core::Private::MakeCallableObject

Source/Runtime/Core/Public/Templates/Overload.h, строка 81 · function

```
UE_REWRITE TOverloadWrapper<RetType,ArgTypes...> UE::Core::Private::MakeCallableObject(RetType (* Callable)(ArgTypes...))
```

AST · строки 81–84

```
83 Возвращает { Callable }
```

<a id="sym-1231717"></a>

## UE::Core::Private::MakeCallableObject

Source/Runtime/Core/Public/Templates/Overload.h, строка 88 · function

```
requires (!std::is_pointer_v<std::decay_t<CallableType>>)UE_REWRITE CallableType && UE::Core::Private::MakeCallableObject(CallableType && Callable)
```

Границы Ctags · строки 88–91

```
90 Возвращает (CallableType&&)Callable
```

<a id="sym-1231718"></a>

## UE::Overload

Source/Runtime/Core/Public/Templates/Overload.h, строка 98 · function

```
UE_REWRITE auto UE::Overload(InvocableTypes &&...Invocables)
```

AST · строки 98–101

```
100 Возвращает UE::Core::Private::TOverload{ UE::Core::Private::MakeCallableObject(Projection((InvocableTypes&&)Invocables))... }
```

<a id="sym-1231719"></a>

## TOverrideVoidReturnInvoker::TOverrideVoidReturnInvoker

Source/Runtime/Core/Public/Templates/OverrideVoidReturnInvoker.h, строка 17 · function

```
TOverrideVoidReturnInvoker::TOverrideVoidReturnInvoker(ReturnType InDefaultValue,FuncType InFunction)
```

AST · строки 17–20

```
18 Инициализирует — : DefaultValue(InDefaultValue) , Function(InFunction)
20 Пустое тело функции.
```

<a id="sym-1231720"></a>

## TOverrideVoidReturnInvoker::operator ()

Source/Runtime/Core/Public/Templates/OverrideVoidReturnInvoker.h, строка 23 · function

```
ReturnType TOverrideVoidReturnInvoker::operator ()(ArgTypes &&...Args)
```

AST · строки 23–37

```
25 Операция — using FuncResultType = std::invoke_result_t<FuncType, ArgTypes...>;
26 Операция — static_assert(std::disjunction_v<std::is_same<FuncResultType, void>, std::is_same<FuncResultType, ReturnType>>, "Passed in function should either return void or ReturnType");
28 Если (std::is_same_v<FuncResultType, void>)
30   Вызывает Invoke(Function, Forward<ArgTypes>(Args)...)
31   Возвращает DefaultValue
33 Иначе
35   Возвращает Invoke(Function, Forward<ArgTypes>(Args)...)
```

<a id="sym-1231721"></a>

## UE::Core::Private::PimplPtr::DeleterFunc

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 62 · function

```
void UE::Core::Private::PimplPtr::DeleterFunc(void * Ptr)
```

AST · строки 62–68

```
66 Вызывает UE_ASSUME(Ptr)
67 Операция — delete (TPimplHeapObjectImpl<T>*)Ptr
```

<a id="sym-1231722"></a>

## UE::Core::Private::PimplPtr::CopyFunc

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 71 · function

```
void * UE::Core::Private::PimplPtr::CopyFunc(void * A)
```

AST · строки 71–78

```
73 Операция — using FHeapType = TPimplHeapObjectImpl<T>;
75 Объявляет — FHeapType* NewHeap = new FHeapType(A);
77 Возвращает &NewHeap->Val
```

<a id="sym-1231723"></a>

## UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 90 · function

```
UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl(ENoCopyType,ArgTypes &&...Args)
```

AST · строки 90–96

```
91 Инициализирует — : Val(Forward<ArgTypes>(Args)...)
94 Операция — static_assert(STRUCT_OFFSET(TPimplHeapObjectImpl, Val) == RequiredAlignment, "Unexpected alignment of T within the pimpl object");
```

<a id="sym-1231724"></a>

## UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 99 · function

```
UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl(EDeepCopyType,ArgTypes &&...Args)
```

AST · строки 99–106

```
100 Инициализирует — : Copier(&CopyFunc<T>) , Val(Forward<ArgTypes>(Args)...)
104 Операция — static_assert(STRUCT_OFFSET(TPimplHeapObjectImpl, Val) == RequiredAlignment, "Unexpected alignment of T within the pimpl object");
```

<a id="sym-1231725"></a>

## UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 108 · function

```
UE::Core::Private::PimplPtr::TPimplHeapObjectImpl::TPimplHeapObjectImpl(void * InVal)
```

AST · строки 108–112

```
109 Инициализирует — : Copier(&CopyFunc<T>) , Val(*(T*)InVal)
111 Пустое тело функции.
```

<a id="sym-1231726"></a>

## UE::Core::Private::PimplPtr::CallDeleter

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 121 · function

```
void UE::Core::Private::PimplPtr::CallDeleter(void * Ptr)
```

AST · строки 121–130

```
123 Объявляет — void* ThunkedPtr = (char*)Ptr - RequiredAlignment;
129 Вызывает (*(void(**)(void*) /*noexcept*/)ThunkedPtr)(ThunkedPtr)
```

<a id="sym-1231727"></a>

## UE::Core::Private::PimplPtr::CallCopier

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 132 · function

```
void * UE::Core::Private::PimplPtr::CallCopier(void * Ptr)
```

AST · строки 132–138

```
134 Объявляет — void* BasePtr = (char*)Ptr - RequiredAlignment;
135 Объявляет — void* ThunkedPtr = (char*)BasePtr + sizeof(FDeleteFunc);
137 Возвращает (*(FCopyFunc*)ThunkedPtr)(Ptr)
```

<a id="sym-1231728"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 151 · function

```
TPimplPtr::TPimplPtr(UE::Core::Private::PimplPtr::TPimplHeapObjectImpl<T> * Impl)
```

AST · строки 151–154

```
152 Инициализирует — : Ptr(&Impl->Val)
153 Пустое тело функции.
```

<a id="sym-1231729"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 157 · prototype

```
TPimplPtr::TPimplPtr()
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231730"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 159 · function

```
TPimplPtr::TPimplPtr(TYPE_OF_NULLPTR)
```

AST · строки 159–161

```
160 Пустое тело функции.
```

<a id="sym-1231731"></a>

## TPimplPtr::~TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 163 · function

```
TPimplPtr::~TPimplPtr()
```

AST · строки 163–169

```
165 Если (Ptr)
167   Вызывает UE::Core::Private::PimplPtr::CallDeleter(this->Ptr)
```

<a id="sym-1231732"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 171 · prototype

```
TPimplPtr::TPimplPtr(const TPimplPtr &)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231747)

<a id="sym-1231733"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 172 · prototype

```
TPimplPtr & TPimplPtr::operator =(const TPimplPtr &)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231748)

<a id="sym-1231734"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 175 · function

```
TPimplPtr::TPimplPtr(TPimplPtr && Other)
```

AST · строки 175–179

```
176 Инициализирует — : Ptr(Other.Ptr)
178 Записывает в Other.Ptr значение nullptr
```

<a id="sym-1231735"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 181 · function

```
TPimplPtr & TPimplPtr::operator =(TPimplPtr && Other)
```

Границы Ctags · строки 181–194

```
183 Если (&Other != this)
185   Объявляет — T* LocalPtr = this->Ptr;
186   Записывает в this->Ptr значение Other.Ptr
187   Записывает в Other.Ptr значение nullptr
188   Если (LocalPtr)
190     Вызывает UE::Core::Private::PimplPtr::CallDeleter(LocalPtr)
193 Возвращает *this
```

<a id="sym-1231736"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 196 · function

```
TPimplPtr & TPimplPtr::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 196–200

```
198 Вызывает Reset()
199 Возвращает *this
```

<a id="sym-1231737"></a>

## TPimplPtr::IsValid

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 202 · function

```
bool TPimplPtr::IsValid() const
```

AST · строки 202–205

```
204 Возвращает !!this->Ptr
```

<a id="sym-1231738"></a>

## TPimplPtr::operator bool

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 207 · function

```
TPimplPtr::operator bool() const
```

Границы Ctags · строки 207–210

```
209 Возвращает !!this->Ptr
```

<a id="sym-1231739"></a>

## TPimplPtr::operator ->

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 212 · function

```
T * TPimplPtr::operator ->() const
```

AST · строки 212–215

```
214 Возвращает this->Ptr
```

<a id="sym-1231740"></a>

## TPimplPtr::Get

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 217 · function

```
T * TPimplPtr::Get() const
```

AST · строки 217–220

```
219 Возвращает this->Ptr
```

<a id="sym-1231741"></a>

## TPimplPtr::operator *

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 222 · function

```
T & TPimplPtr::operator *() const
```

Границы Ctags · строки 222–225

```
224 Возвращает *this->Ptr
```

<a id="sym-1231742"></a>

## TPimplPtr::Reset

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 227 · function

```
void TPimplPtr::Reset()
```

AST · строки 227–234

```
229 Если (T* LocalPtr = this->Ptr)
231   Записывает в this->Ptr значение nullptr
232   Вызывает UE::Core::Private::PimplPtr::CallDeleter(LocalPtr)
```

<a id="sym-1231743"></a>

## TPimplPtr::operator ==

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 236 · function

```
UE_FORCEINLINE_HINT bool TPimplPtr::operator ==(TYPE_OF_NULLPTR)
```

AST · строки 236–236

```
236 Возвращает !IsValid()
```

<a id="sym-1231744"></a>

## TPimplPtr::operator !=

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 237 · function

```
UE_FORCEINLINE_HINT bool TPimplPtr::operator !=(TYPE_OF_NULLPTR)
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–237

```
237 Возвращает IsValid()
```

<a id="sym-1231745"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 256 · prototype

```
TPimplPtr::TPimplPtr()
```

Явное объявление · строки 256–256

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231746"></a>

## TPimplPtr::~TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 257 · prototype

```
TPimplPtr::~TPimplPtr()
```

[Разбор связанной реализации](symbols-1232.md#sym-1231731)

<a id="sym-1231747"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 259 · function

```
TPimplPtr::TPimplPtr(const TPimplPtr & A)
```

AST · строки 259–265

```
261 Если (A.IsValid())
263   Записывает в this->Ptr значение (T*)UE::Core::Private::PimplPtr::CallCopier(A.Ptr)
```

<a id="sym-1231748"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 267 · function

```
TPimplPtr & TPimplPtr::operator =(const TPimplPtr & A)
```

Границы Ctags · строки 267–283

```
269 Если (&A != this)
271   Если (IsValid())
273     Вызывает Reset()
276   Если (A.IsValid())
278     Записывает в this->Ptr значение (T*)UE::Core::Private::PimplPtr::CallCopier(A.Ptr)
282 Возвращает *this
```

<a id="sym-1231749"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 285 · prototype

```
TPimplPtr::TPimplPtr(TPimplPtr &&)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231734)

<a id="sym-1231750"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 286 · prototype

```
TPimplPtr & TPimplPtr::operator =(TPimplPtr &&)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231735)

<a id="sym-1231751"></a>

## TPimplPtr::TPimplPtr

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 288 · function

```
TPimplPtr::TPimplPtr(TYPE_OF_NULLPTR)
```

AST · строки 288–290

```
289 Пустое тело функции.
```

<a id="sym-1231752"></a>

## TPimplPtr::operator =

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 292 · function

```
TPimplPtr & TPimplPtr::operator =(TYPE_OF_NULLPTR A)
```

Границы Ctags · строки 292–296

```
294 Вызывает Super::operator = (A)
295 Возвращает *this
```

<a id="sym-1231753"></a>

## operator ==

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 307 · function

```
UE_FORCEINLINE_HINT bool operator ==(TYPE_OF_NULLPTR,const TPimplPtr<T,Mode> & Ptr)
```

AST · строки 307–307

```
307 Возвращает !Ptr.IsValid()
```

<a id="sym-1231754"></a>

## operator !=

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 308 · function

```
UE_FORCEINLINE_HINT bool operator !=(TYPE_OF_NULLPTR,const TPimplPtr<T,Mode> & Ptr)
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–308

```
308 Возвращает Ptr.IsValid()
```

<a id="sym-1231755"></a>

## MakePimpl

Source/Runtime/Core/Public/Templates/PimplPtr.h, строка 319 · function

```
TPimplPtr<T,Mode> MakePimpl(ArgTypes &&...Args)
```

AST · строки 319–331

```
321 Операция — using FHeapType = UE::Core::Private::PimplPtr::TPimplHeapObjectImpl<T>;
322 Операция — using FHeapConstructType = typename std::conditional<Mode == EPimplPtrMode::NoCopy, typename FHeapType::ENoCopyType, typename FHeapType::EDeepCopyType>::type;
325 Операция — static_assert(Mode != EPimplPtrMode::DeepCopy || std::is_copy_constructible<T>::value, "T must be a copyable type, to use with EPimplPtrMode::DeepCopy");
327 Операция — static_assert(sizeof(T) > 0, "T must be a complete type");
328 Операция — static_assert(alignof(T) <= UE::Core::Private::PimplPtr::RequiredAlignment, "T cannot be aligned more than 16 bytes");
330 Возвращает TPimplPtr<T, Mode>(new FHeapType(FHeapConstructType::ConstructType, Forward<ArgTypes>(Args)...))
```

<a id="sym-1231756"></a>

## UE::Core::Private::PointerIsConvertibleFromTo::TImpl::Test

Source/Runtime/Core/Public/Templates/PointerIsConvertibleFromTo.h, строка 16 · prototype

```
uint8 UE::Core::Private::PointerIsConvertibleFromTo::TImpl::Test(...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231757"></a>

## UE::Core::Private::PointerIsConvertibleFromTo::TImpl::Test

Source/Runtime/Core/Public/Templates/PointerIsConvertibleFromTo.h, строка 17 · prototype

```
uint16 UE::Core::Private::PointerIsConvertibleFromTo::TImpl::Test(To *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1231758"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 37 · prototype

```
bool UE::Core::Private::operator ==(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231774)

<a id="sym-1231759"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 42 · prototype

```
bool UE::Core::Private::operator ==(LhsType * Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231776)

<a id="sym-1231760"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 47 · prototype

```
bool UE::Core::Private::operator ==(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,RhsType * Rhs)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231778)

<a id="sym-1231761"></a>

## UE::Core::Private::TPtrVariantBase::FObjectPtrWrapper::FObjectPtrWrapper

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 61 · function

```
UE::Core::Private::TPtrVariantBase::FObjectPtrWrapper::FObjectPtrWrapper(const UObject * InObjectPtr,BaseType * const InCastedPtr)
```

AST · строки 61–65

```
62 Инициализирует — : ObjectPtr(InObjectPtr) , CastedPtr(InCastedPtr)
64 Пустое тело функции.
```

<a id="sym-1231762"></a>

## UE::Core::Private::TPtrVariantBase::TPtrVariantBase

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 72 · prototype

```
UE::Core::Private::TPtrVariantBase::TPtrVariantBase()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231763"></a>

## UE::Core::Private::TPtrVariantBase::TPtrVariantBase

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 73 · function

```
UE::Core::Private::TPtrVariantBase::TPtrVariantBase(TYPE_OF_NULLPTR)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1231764"></a>

## UE::Core::Private::TPtrVariantBase::TPtrVariantBase

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 80 · function

```
requires (CUObject<DerivedType>||IsDerivedFromSharedFromThis<DerivedType> ()) UE::Core::Private::TPtrVariantBase::TPtrVariantBase(DerivedType * InDerived)
```

AST · строки 80–97

```
82 Если (CUObject<DerivedType>)
84   Вызывает PtrVariant.template Emplace<FObjectPtrWrapper>(Cast<const UObject>(InDerived), Cast<BaseType>(InDerived))
86 Иначе
88   Если (bIsStrong)
90     Вызывает PtrVariant.template Emplace<SharedType>(StaticCastSharedRef<BaseType>(StaticCastSharedRef<DerivedType>(InDerived->AsShared())).ToSharedPtr())
92   Иначе
94     Вызывает PtrVariant.template Emplace<SharedType>(StaticCastSharedRef<BaseType>(StaticCastSharedRef<DerivedType>(InDerived->AsShared())).ToWeakPtr())
```

<a id="sym-1231765"></a>

## UE::Core::Private::TPtrVariantBase::TPtrVariantBase

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 99 · function

```
UE_REWRITE  UE::Core::Private::TPtrVariantBase::TPtrVariantBase(SharedType && InSharedPtr)
```

Границы Ctags · строки 99–102

```
101 Пустое тело функции.
```

<a id="sym-1231766"></a>

## UE::Core::Private::TPtrVariantBase::operator =

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 104 · function

```
TPtrVariantBase & UE::Core::Private::TPtrVariantBase::operator =(TYPE_OF_NULLPTR)
```

Границы Ctags · строки 104–108

```
106 Вызывает Reset()
107 Возвращает *this
```

<a id="sym-1231767"></a>

## UE::Core::Private::TPtrVariantBase::IsValid

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 110 · function

```
bool UE::Core::Private::TPtrVariantBase::IsValid() const
```

AST · строки 110–124

```
112 Возвращает ::Visit([](auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (std::is_same_v<StoredValueType, SharedType>) { return StoredValue.IsValid(); } else { return StoredValue.ObjectPtr.IsValid(); } }, PtrVariant)
```

<a id="sym-1231768"></a>

## UE::Core::Private::TPtrVariantBase::IsValid::__anon5c43441b0102

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 113 · function

```
UE::Core::Private::TPtrVariantBase::IsValid::__anon5c43441b0102(auto& StoredValue)
```

Лямбда AST · строки 113–123

```
112 Захват лямбды — []
114 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
115 Если (std::is_same_v<StoredValueType, SharedType>)
117   Возвращает StoredValue.IsValid()
119 Иначе
121   Возвращает StoredValue.ObjectPtr.IsValid()
```

<a id="sym-1231769"></a>

## UE::Core::Private::TPtrVariantBase::Reset

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 126 · function

```
void UE::Core::Private::TPtrVariantBase::Reset()
```

AST · строки 126–140

```
128 Вызывает ::Visit([](auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (std::is_same_v<StoredValueType, SharedType>) { StoredValue.Reset(); } else { StoredValue.ObjectPtr.Reset(); } }, PtrVariant)
```

<a id="sym-1231770"></a>

## UE::Core::Private::TPtrVariantBase::Reset::__anon5c43441b0202

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 129 · function

```
UE::Core::Private::TPtrVariantBase::Reset::__anon5c43441b0202(auto& StoredValue)
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — []
130 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
131 Если (std::is_same_v<StoredValueType, SharedType>)
133   Вызывает StoredValue.Reset()
135 Иначе
137   Вызывает StoredValue.ObjectPtr.Reset()
```

<a id="sym-1231771"></a>

## UE::Core::Private::TPtrVariantBase::IsUObject

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 143 · function

```
bool UE::Core::Private::TPtrVariantBase::IsUObject() const
```

AST · строки 143–146

```
145 Возвращает PtrVariant.template IsType<FObjectPtrWrapper>()
```

<a id="sym-1231772"></a>

## UE::Core::Private::TPtrVariantBase::GetRawPtrValue_Internal

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 164 · function

```
const BaseType * UE::Core::Private::TPtrVariantBase::GetRawPtrValue_Internal() const
```

AST · строки 164–185

```
166 Возвращает ::Visit([this](auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (std::is_same_v<StoredValueType, SharedType>) { if constexpr (bIsStrong) { return IsValid() ? StoredValue.Get() : (const BaseType*)nullptr; } else { return IsValid() ? StoredValue.Pin().Get() : (const BaseType*)nullptr; } } else { return IsValid() ? StoredValue.CastedPtr : (const BaseType*)nullptr; } }, PtrVariant)
```

<a id="sym-1231773"></a>

## UE::Core::Private::TPtrVariantBase::GetRawPtrValue_Internal::__anon5c43441b0302

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 167 · function

```
UE::Core::Private::TPtrVariantBase::GetRawPtrValue_Internal::__anon5c43441b0302(auto& StoredValue)
```

Лямбда AST · строки 167–184

```
166 Захват лямбды — [this]
168 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
169 Если (std::is_same_v<StoredValueType, SharedType>)
171   Если (bIsStrong)
173     Возвращает IsValid() ? StoredValue.Get() : (const BaseType*)nullptr
175   Иначе
177     Возвращает IsValid() ? StoredValue.Pin().Get() : (const BaseType*)nullptr
180 Иначе
182   Возвращает IsValid() ? StoredValue.CastedPtr : (const BaseType*)nullptr
```

<a id="sym-1231774"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 193 · function

```
bool UE::Core::Private::operator ==(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

AST · строки 193–196

```
195 Возвращает Lhs.GetRawPtrValue_Internal() == Rhs.GetRawPtrValue_Internal()
```

<a id="sym-1231775"></a>

## UE::Core::Private::operator !=

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 199 · function

```
bool UE::Core::Private::operator !=(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

AST · строки 199–202

```
201 Возвращает !(Lhs == Rhs)
```

<a id="sym-1231776"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 207 · function

```
bool UE::Core::Private::operator ==(LhsType * Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

AST · строки 207–210

```
209 Возвращает Lhs == Rhs.GetRawPtrValue_Internal()
```

<a id="sym-1231777"></a>

## UE::Core::Private::operator !=

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 213 · function

```
bool UE::Core::Private::operator !=(LhsType * Lhs,const TPtrVariantBase<RhsType,bRhsStrength> & Rhs)
```

AST · строки 213–216

```
215 Возвращает !(Lhs == Rhs)
```

<a id="sym-1231778"></a>

## UE::Core::Private::operator ==

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 221 · function

```
bool UE::Core::Private::operator ==(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,RhsType * Rhs)
```

AST · строки 221–224

```
223 Возвращает Lhs.GetRawPtrValue_Internal() == Rhs
```

<a id="sym-1231779"></a>

## UE::Core::Private::operator !=

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 227 · function

```
bool UE::Core::Private::operator !=(const TPtrVariantBase<LhsType,bLhsStrength> & Lhs,RhsType * Rhs)
```

AST · строки 227–230

```
229 Возвращает !(Lhs == Rhs)
```

<a id="sym-1231780"></a>

## TStrongPtrVariant::TStrongPtrVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 240 · function

```
UE_REWRITE  TStrongPtrVariant::TStrongPtrVariant(TSharedPtr<DerivedType> && SharedPtr)
```

Границы Ctags · строки 240–243

```
242 Пустое тело функции.
```

<a id="sym-1231781"></a>

## TStrongPtrVariant::TStrongPtrVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 246 · function

```
UE_REWRITE  TStrongPtrVariant::TStrongPtrVariant(const TSharedPtr<DerivedType> & SharedPtr)
```

Границы Ctags · строки 246–249

```
248 Пустое тело функции.
```

<a id="sym-1231782"></a>

## TStrongPtrVariant::TStrongPtrVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 252 · function

```
UE_REWRITE  TStrongPtrVariant::TStrongPtrVariant(const TSharedRef<DerivedType> & SharedPtr)
```

Границы Ctags · строки 252–255

```
254 Пустое тело функции.
```

<a id="sym-1231783"></a>

## TStrongPtrVariant::Get

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 257 · function

```
BaseType * TStrongPtrVariant::Get() const
```

AST · строки 257–271

```
259 Возвращает ::Visit([](const auto& StoredValue) { using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (TIsTSharedPtr_V<StoredValueType>) { return StoredValue.Get(); } else { return StoredValue.CastedPtr; } }, Super::PtrVariant)
```

<a id="sym-1231784"></a>

## TStrongPtrVariant::Get::__anon5c43441b0402

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 260 · function

```
TStrongPtrVariant::Get::__anon5c43441b0402(const auto& StoredValue)
```

Лямбда AST · строки 260–270

```
259 Захват лямбды — []
261 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
262 Если (TIsTSharedPtr_V<StoredValueType>)
264   Возвращает StoredValue.Get()
266 Иначе
268   Возвращает StoredValue.CastedPtr
```

<a id="sym-1231785"></a>

## TStrongPtrVariant::operator *

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 273 · function

```
UE_REWRITE BaseType & TStrongPtrVariant::operator *() const
```

Границы Ctags · строки 273–276

```
275 Возвращает *Get()
```

<a id="sym-1231786"></a>

## TStrongPtrVariant::ToWeakVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 278 · function

```
TWeakPtrVariant<BaseType> TStrongPtrVariant::ToWeakVariant() const
```

AST · строки 278–303

```
280 Если (Super::IsValid())
282   Возвращает ::Visit([](auto& StoredValue) { TWeakPtrVariant<BaseType> WeakPtrVariant; using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (TIsTSharedPtr_V<StoredValueType>) { WeakPtrVariant.PtrVariant.template Emplace<typename TWeakPtrVariant<BaseType>::SharedType>(StoredValue.ToWeakPtr()); } else { WeakPtrVariant.PtrVariant.template Emplace<typename TWeakPtrVariant<BaseType>::FObjectPtrWrapper>(StoredValue.ObjectPtr.Get(), StoredValue.CastedPtr); } return WeakPtrVariant; }, Super::PtrVariant)
299 Иначе
301   Возвращает TWeakPtrVariant<BaseType>()
```

<a id="sym-1231787"></a>

## TStrongPtrVariant::ToWeakVariant::__anon5c43441b0502

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 283 · function

```
TStrongPtrVariant::ToWeakVariant::__anon5c43441b0502(auto& StoredValue)
```

Лямбда AST · строки 283–297

```
282 Захват лямбды — []
284 Объявляет — TWeakPtrVariant<BaseType> WeakPtrVariant;
286 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
287 Если (TIsTSharedPtr_V<StoredValueType>)
289   Вызывает WeakPtrVariant.PtrVariant.template Emplace<typename TWeakPtrVariant<BaseType>::SharedType>(StoredValue.ToWeakPtr())
291 Иначе
293   Вызывает WeakPtrVariant.PtrVariant.template Emplace<typename TWeakPtrVariant<BaseType>::FObjectPtrWrapper>(StoredValue.ObjectPtr.Get(), StoredValue.CastedPtr)
296 Возвращает WeakPtrVariant
```

<a id="sym-1231788"></a>

## TWeakPtrVariant::TWeakPtrVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 313 · function

```
UE_REWRITE  TWeakPtrVariant::TWeakPtrVariant(TWeakPtr<DerivedType> && SharedPtr)
```

Границы Ctags · строки 313–316

```
315 Пустое тело функции.
```

<a id="sym-1231789"></a>

## TWeakPtrVariant::TWeakPtrVariant

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 319 · function

```
UE_REWRITE  TWeakPtrVariant::TWeakPtrVariant(const TWeakPtr<DerivedType> & SharedPtr)
```

Границы Ctags · строки 319–322

```
321 Пустое тело функции.
```

<a id="sym-1231790"></a>

## TWeakPtrVariant::Pin

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 324 · function

```
TStrongPtrVariant<BaseType> TWeakPtrVariant::Pin() const
```

AST · строки 324–349

```
326 Если (Super::IsValid())
328   Возвращает ::Visit([](auto& StoredValue) { TStrongPtrVariant<BaseType> StrongPtrVariant; using StoredValueType = std::decay_t<decltype(StoredValue)>; if constexpr (TIsTWeakPtr_V<StoredValueType>) { StrongPtrVariant.PtrVariant.template Emplace<typename TStrongPtrVariant<BaseType>::SharedType>(StoredValue.Pin()); } else { StrongPtrVariant.PtrVariant.template Emplace<typename TStrongPtrVariant<BaseType>::FObjectPtrWrapper>(StoredValue.ObjectPtr.Get(), StoredValue.CastedPtr); } return StrongPtrVariant; }, Super::PtrVariant)
345 Иначе
347   Возвращает TStrongPtrVariant<BaseType>()
```

<a id="sym-1231791"></a>

## TWeakPtrVariant::Pin::__anon5c43441b0602

Source/Runtime/Core/Public/Templates/PointerVariants.h, строка 329 · function

```
TWeakPtrVariant::Pin::__anon5c43441b0602(auto& StoredValue)
```

Лямбда AST · строки 329–343

```
328 Захват лямбды — []
330 Объявляет — TStrongPtrVariant<BaseType> StrongPtrVariant;
332 Операция — using StoredValueType = std::decay_t<decltype(StoredValue)>;
333 Если (TIsTWeakPtr_V<StoredValueType>)
335   Вызывает StrongPtrVariant.PtrVariant.template Emplace<typename TStrongPtrVariant<BaseType>::SharedType>(StoredValue.Pin())
337 Иначе
339   Вызывает StrongPtrVariant.PtrVariant.template Emplace<typename TStrongPtrVariant<BaseType>::FObjectPtrWrapper>(StoredValue.ObjectPtr.Get(), StoredValue.CastedPtr)
342 Возвращает StrongPtrVariant
```

<a id="sym-1231792"></a>

## UE::Core::Private::TProjectionMemberFunction::operator ()

Source/Runtime/Core/Public/Templates/Projection.h, строка 18 · function

```
decltype(auto) UE::Core::Private::TProjectionMemberFunction::operator ()(Arg0Type && Arg0,ArgTypes &&...Args) const
```

AST · строки 18–29

```
20 Операция — using DecayedArg0Type = std::decay_t<Arg0Type>;
21 Если (std::is_base_of_v<ClassType, DecayedArg0Type>)
23   Возвращает (((Arg0Type&&)Arg0).*this->MemberFunctionPtr)((ArgTypes&&)Args...)
25 Иначе
27   Возвращает ((*(Arg0Type&&)Arg0).*this->MemberFunctionPtr)((ArgTypes&&)Args...)
```

<a id="sym-1231793"></a>

## UE::Core::Private::TProjectionMemberData::operator ()

Source/Runtime/Core/Public/Templates/Projection.h, строка 41 · function

```
decltype(auto) UE::Core::Private::TProjectionMemberData::operator ()(Arg0Type && Arg0) const
```

AST · строки 41–52

```
43 Операция — using DecayedArg0Type = std::decay_t<Arg0Type>;
44 Если (std::is_base_of_v<ClassType, DecayedArg0Type>)
46   Возвращает ((Arg0Type&&)Arg0).*this->DataMemberPtr
48 Иначе
50   Возвращает (*(Arg0Type&&)Arg0).*this->DataMemberPtr
```

<a id="sym-1231794"></a>

## UE::Core::Private::TIsMemberPointerToFunction

Source/Runtime/Core/Public/Templates/Projection.h, строка 56 · function

```
bool UE::Core::Private::TIsMemberPointerToFunction(MemberType Class::*)
```

AST · строки 56–59

```
58 Возвращает std::is_function_v<MemberType>
```

<a id="sym-1231795"></a>

## Projection

Source/Runtime/Core/Public/Templates/Projection.h, строка 107 · function

```
auto Projection(Invocable0Type && Invocable0,InvocableTypes &&...Invocables)
```

AST · строки 107–132

```
109 Если (sizeof...(InvocableTypes) == 0)
111   Операция — using DecayedInvocable0Type = std::decay_t<Invocable0Type>;
112   Если (!std::is_member_pointer_v<DecayedInvocable0Type>)
114     Возвращает (Invocable0Type&&)Invocable0
116   Иначе
116     Если (UE::Core::Private::TIsMemberPointerToFunction(DecayedInvocable0Type{}))
118       Возвращает UE::Core::Private::TProjectionMemberFunction<DecayedInvocable0Type>{ (Invocable0Type&&)Invocable0 }
120     Иначе
122       Возвращает UE::Core::Private::TProjectionMemberData<DecayedInvocable0Type>{ (Invocable0Type&&)Invocable0 }
125 Иначе
127   Возвращает [Callable0 = Projection((Invocable0Type&&)Invocable0), CallableRest = Projection((InvocableTypes&&)Invocables...)](auto&&... Args) -> decltype(auto) { return CallableRest(Callable0((decltype(Args)&&)Args...)); }
```

<a id="sym-1231796"></a>

## FReturnedRefCountValue::FReturnedRefCountValue

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 31 · function

```
FReturnedRefCountValue::FReturnedRefCountValue(uint32 InRefCount)
```

AST · строки 31–34

```
32 Инициализирует — : RefCount(InRefCount)
33 Пустое тело функции.
```

<a id="sym-1231797"></a>

## FReturnedRefCountValue::FReturnedRefCountValue

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 35 · prototype

```
FReturnedRefCountValue::FReturnedRefCountValue(const FReturnedRefCountValue & Other)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231798"></a>

## FReturnedRefCountValue::FReturnedRefCountValue

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 36 · prototype

```
FReturnedRefCountValue::FReturnedRefCountValue(FReturnedRefCountValue && Other)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231799"></a>

## FReturnedRefCountValue::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 37 · prototype

```
FReturnedRefCountValue & FReturnedRefCountValue::operator =(const FReturnedRefCountValue & Other)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1231800"></a>

## FReturnedRefCountValue::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 38 · prototype

```
FReturnedRefCountValue & FReturnedRefCountValue::operator =(FReturnedRefCountValue && Other)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1231801"></a>

## FReturnedRefCountValue::operator uint32

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 41 · function

```
FReturnedRefCountValue::operator uint32() const
```

Границы Ctags · строки 41–44

```
43 Возвращает RefCount
```

<a id="sym-1231802"></a>

## FReturnedRefCountValue::CheckAtLeast

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 46 · function

```
void FReturnedRefCountValue::CheckAtLeast(uint32 N) const
```

Передаёт управление checkSlow с аргументами RefCount >= N. Сам вызов записан как отдельная инструкция.

AST · строки 46–54

```
53 Вызывает checkSlow(RefCount >= N)
```

<a id="sym-1231803"></a>

## UE::Private::FQueryableRefCountedObject::FQueryableRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 72 · prototype

```
UE::Private::FQueryableRefCountedObject::FQueryableRefCountedObject()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231804"></a>

## UE::Private::FQueryableRefCountedObject::~FQueryableRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 73 · prototype

```
UE::Private::FQueryableRefCountedObject::~FQueryableRefCountedObject()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231805"></a>

## UE::Private::FQueryableRefCountedObject::FQueryableRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 75 · prototype

```
UE::Private::FQueryableRefCountedObject::FQueryableRefCountedObject(const FQueryableRefCountedObject & Rhs)
```

Явное объявление · строки 75–75

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231806"></a>

## UE::Private::FQueryableRefCountedObject::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 76 · prototype

```
FQueryableRefCountedObject & UE::Private::FQueryableRefCountedObject::operator =(const FQueryableRefCountedObject & Rhs)
```

Явное объявление · строки 76–76

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231807"></a>

## UE::Private::FQueryableRefCountedObject::AddRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 78 · function

```
uint32 UE::Private::FQueryableRefCountedObject::AddRef() const
```

AST · строки 78–81

```
80 Возвращает Super::AddRef<DeleteThis>()
```

<a id="sym-1231808"></a>

## UE::Private::FQueryableRefCountedObject::Release

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 83 · function

```
uint32 UE::Private::FQueryableRefCountedObject::Release() const
```

AST · строки 83–86

```
85 Возвращает Super::Release<DeleteThis>()
```

<a id="sym-1231809"></a>

## UE::Private::FQueryableRefCountedObject::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 88 · function

```
uint32 UE::Private::FQueryableRefCountedObject::GetRefCount() const
```

Возвращает результат Super::GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает Super::GetRefCount()
```

<a id="sym-1231810"></a>

## UE::Private::FQueryableRefCountedObject::DeleteThis

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 96 · function

```
void UE::Private::FQueryableRefCountedObject::DeleteThis(const Super * This)
```

AST · строки 96–99

```
98 Операция — delete static_cast<const FQueryableRefCountedObject*>(This)
```

<a id="sym-1231811"></a>

## IRefCountedObject::~IRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 107 · prototype

```
IRefCountedObject::~IRefCountedObject()
```

Явное объявление · строки 107–107

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231812"></a>

## IRefCountedObject::AddRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 108 · prototype

```
void IRefCountedObject::AddRef() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231813"></a>

## IRefCountedObject::Release

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 110 · prototype

```
FReturnedRefCountValue IRefCountedObject::Release() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231814"></a>

## IRefCountedObject::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 112 · prototype

```
FReturnedRefCountValue IRefCountedObject::GetRefCount() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1231815"></a>

## FRefCountedObject::FRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 121 · prototype

```
FRefCountedObject::FRefCountedObject()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231816"></a>

## FRefCountedObject::~FRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 122 · prototype

```
FRefCountedObject::~FRefCountedObject()
```

Явное объявление · строки 122–122

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231817"></a>

## FRefCountedObject::FRefCountedObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 124 · prototype

```
FRefCountedObject::FRefCountedObject(const FRefCountedObject & Rhs)
```

Явное объявление · строки 124–124

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231818"></a>

## FRefCountedObject::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 125 · prototype

```
FRefCountedObject & FRefCountedObject::operator =(const FRefCountedObject & Rhs)
```

Явное объявление · строки 125–125

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231819"></a>

## FRefCountedObject::AddRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 127 · function

```
void FRefCountedObject::AddRef() const
```

AST · строки 127–130

```
129 Вызывает Super::AddRef<DeleteThis>()
```

<a id="sym-1231820"></a>

## FRefCountedObject::Release

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 132 · function

```
FReturnedRefCountValue FRefCountedObject::Release() const
```

AST · строки 132–135

```
134 Возвращает FReturnedRefCountValue{ Super::Release<DeleteThis>() }
```

<a id="sym-1231821"></a>

## FRefCountedObject::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 137 · function

```
FReturnedRefCountValue FRefCountedObject::GetRefCount() const
```

AST · строки 137–140

```
139 Возвращает FReturnedRefCountValue{ Super::GetRefCount() }
```

<a id="sym-1231822"></a>

## FRefCountedObject::DeleteThis

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 145 · function

```
void FRefCountedObject::DeleteThis(const Super * This)
```

AST · строки 145–148

```
147 Операция — delete static_cast<const FRefCountedObject*>(This)
```

<a id="sym-1231823"></a>

## TRefCountingMixin::TRefCountingMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 200 · prototype

```
TRefCountingMixin::TRefCountingMixin()
```

Явное объявление · строки 200–200

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231824"></a>

## TRefCountingMixin::TRefCountingMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 202 · prototype

```
TRefCountingMixin::TRefCountingMixin(const TRefCountingMixin &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231825"></a>

## TRefCountingMixin::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 203 · prototype

```
TRefCountingMixin & TRefCountingMixin::operator =(const TRefCountingMixin &)
```

Явное объявление · строки 203–203

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231826"></a>

## TRefCountingMixin::AddRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 205 · function

```
void TRefCountingMixin::AddRef() const
```

AST · строки 205–208

```
207 Вызывает Super::template AddRef<StaticDestroyMixin>()
```

<a id="sym-1231827"></a>

## TRefCountingMixin::Release

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 210 · function

```
FReturnedRefCountValue TRefCountingMixin::Release() const
```

AST · строки 210–213

```
212 Возвращает FReturnedRefCountValue{ Super::template Release<StaticDestroyMixin>() }
```

<a id="sym-1231828"></a>

## TRefCountingMixin::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 215 · function

```
FReturnedRefCountValue TRefCountingMixin::GetRefCount() const
```

AST · строки 215–218

```
217 Возвращает FReturnedRefCountValue{ Super::GetRefCount() }
```

<a id="sym-1231829"></a>

## TRefCountingMixin::StaticDestroyObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 220 · function

```
void TRefCountingMixin::StaticDestroyObject(const T * Obj)
```

AST · строки 220–223

```
222 Операция — delete Obj
```

<a id="sym-1231830"></a>

## TRefCountingMixin::StaticDestroyMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 228 · function

```
void TRefCountingMixin::StaticDestroyMixin(const Super * This)
```

AST · строки 228–233

```
232 Вызывает T::StaticDestroyObject(static_cast<const T*>(This))
```

<a id="sym-1231831"></a>

## TRefCountingMixin::TRefCountingMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 243 · prototype

```
TRefCountingMixin::TRefCountingMixin()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231832"></a>

## TRefCountingMixin::TRefCountingMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 245 · prototype

```
TRefCountingMixin::TRefCountingMixin(const TRefCountingMixin &)
```

Явное объявление · строки 245–245

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231833"></a>

## TRefCountingMixin::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 246 · prototype

```
TRefCountingMixin & TRefCountingMixin::operator =(const TRefCountingMixin &)
```

Явное объявление · строки 246–246

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1231834"></a>

## TRefCountingMixin::AddRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 248 · function

```
void TRefCountingMixin::AddRef() const
```

AST · строки 248–251

```
250 Операция — ++RefCount
```

<a id="sym-1231835"></a>

## TRefCountingMixin::Release

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 253 · function

```
FReturnedRefCountValue TRefCountingMixin::Release() const
```

AST · строки 253–264

```
255 Вызывает checkSlow(RefCount > 0)
257 Если (--RefCount == 0)
259   Вызывает StaticDestroyMixin(this)
263 Возвращает FReturnedRefCountValue{ 0 }
```

<a id="sym-1231836"></a>

## TRefCountingMixin::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 266 · function

```
FReturnedRefCountValue TRefCountingMixin::GetRefCount() const
```

AST · строки 266–269

```
268 Возвращает FReturnedRefCountValue{ RefCount }
```

<a id="sym-1231837"></a>

## TRefCountingMixin::StaticDestroyObject

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 271 · function

```
void TRefCountingMixin::StaticDestroyObject(const T * Obj)
```

AST · строки 271–274

```
273 Операция — delete Obj
```

<a id="sym-1231838"></a>

## TRefCountingMixin::StaticDestroyMixin

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 277 · function

```
void TRefCountingMixin::StaticDestroyMixin(const TRefCountingMixin * This)
```

AST · строки 277–280

```
279 Вызывает T::StaticDestroyObject(static_cast<const T*>(This))
```

<a id="sym-1231839"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 294 · prototype

```
UE_FORCEINLINE_HINT TRefCountPtr::TRefCountPtr()
```

Явное объявление · строки 294–294

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1231840"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 296 · function

```
TRefCountPtr::TRefCountPtr(ReferencedType * InReference,bool bAddRef=true)
```

AST · строки 296–303

```
298 Записывает в Reference значение InReference
299 Если (Reference && bAddRef)
301   Вызывает Reference->AddRef()
```

<a id="sym-1231841"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 305 · function

```
TRefCountPtr::TRefCountPtr(const TRefCountPtr & Copy)
```

AST · строки 305–312

```
307 Записывает в Reference значение Copy.Reference
308 Если (Reference)
310   Вызывает Reference->AddRef()
```

<a id="sym-1231842"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 315 · function

```
TRefCountPtr::TRefCountPtr(const TRefCountPtr<CopyReferencedType> & Copy)
```

AST · строки 315–322

```
317 Записывает в Reference значение static_cast<ReferencedType*>(Copy.GetReference())
318 Если (Reference)
320   Вызывает Reference->AddRef()
```

<a id="sym-1231843"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 324 · function

```
TRefCountPtr::TRefCountPtr(TRefCountPtr && Move)
```

AST · строки 324–328

```
326 Записывает в Reference значение Move.Reference
327 Записывает в Move.Reference значение nullptr
```

<a id="sym-1231844"></a>

## TRefCountPtr::TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 331 · function

```
TRefCountPtr::TRefCountPtr(TRefCountPtr<MoveReferencedType> && Move)
```

AST · строки 331–335

```
333 Записывает в Reference значение static_cast<ReferencedType*>(Move.GetReference())
334 Записывает в Move.Reference значение nullptr
```

<a id="sym-1231845"></a>

## TRefCountPtr::~TRefCountPtr

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 337 · function

```
TRefCountPtr::~TRefCountPtr()
```

AST · строки 337–343

```
339 Если (Reference)
341   Вызывает Reference->Release()
```

<a id="sym-1231846"></a>

## TRefCountPtr::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 345 · function

```
TRefCountPtr & TRefCountPtr::operator =(ReferencedType * InReference)
```

Границы Ctags · строки 345–362

```
347 Если (Reference != InReference)
350   Объявляет — ReferencedType* OldReference = Reference;
351   Записывает в Reference значение InReference
352   Если (Reference)
354     Вызывает Reference->AddRef()
356   Если (OldReference)
358     Вызывает OldReference->Release()
361 Возвращает *this
```

<a id="sym-1231847"></a>

## TRefCountPtr::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 364 · function

```
UE_FORCEINLINE_HINT TRefCountPtr & TRefCountPtr::operator =(const TRefCountPtr & InPtr)
```

Границы Ctags · строки 364–367

```
366 Возвращает *this = InPtr.Reference
```

<a id="sym-1231848"></a>

## TRefCountPtr::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 370 · function

```
UE_FORCEINLINE_HINT TRefCountPtr & TRefCountPtr::operator =(const TRefCountPtr<CopyReferencedType> & InPtr)
```

Границы Ctags · строки 370–373

```
372 Возвращает *this = InPtr.GetReference()
```

<a id="sym-1231849"></a>

## TRefCountPtr::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 375 · function

```
TRefCountPtr & TRefCountPtr::operator =(TRefCountPtr && InPtr)
```

Границы Ctags · строки 375–388

```
377 Если (this != &InPtr)
379   Объявляет — ReferencedType* OldReference = Reference;
380   Записывает в Reference значение InPtr.Reference
381   Записывает в InPtr.Reference значение nullptr
382   Если (OldReference)
384     Вызывает OldReference->Release()
387 Возвращает *this
```

<a id="sym-1231850"></a>

## TRefCountPtr::operator =

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 391 · function

```
TRefCountPtr & TRefCountPtr::operator =(TRefCountPtr<MoveReferencedType> && InPtr)
```

Границы Ctags · строки 391–402

```
394 Объявляет — ReferencedType* OldReference = Reference;
395 Записывает в Reference значение InPtr.Reference
396 Записывает в InPtr.Reference значение nullptr
397 Если (OldReference)
399   Вызывает OldReference->Release()
401 Возвращает *this
```

<a id="sym-1231851"></a>

## TRefCountPtr::operator ->

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 404 · function

```
UE_FORCEINLINE_HINT ReferencedType * TRefCountPtr::operator ->() const
```

AST · строки 404–407

```
406 Возвращает Reference
```

<a id="sym-1231852"></a>

## TRefCountPtr::operator ReferenceType

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 409 · function

```
UE_FORCEINLINE_HINT TRefCountPtr::operator ReferenceType() const
```

Границы Ctags · строки 409–412

```
411 Возвращает Reference
```

<a id="sym-1231853"></a>

## TRefCountPtr::GetInitReference

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 414 · function

```
ReferencedType ** TRefCountPtr::GetInitReference()
```

AST · строки 414–418

```
416 Записывает в *this значение nullptr
417 Возвращает &Reference
```

<a id="sym-1231854"></a>

## TRefCountPtr::GetReference

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 420 · function

```
UE_FORCEINLINE_HINT ReferencedType * TRefCountPtr::GetReference() const
```

AST · строки 420–423

```
422 Возвращает Reference
```

<a id="sym-1231855"></a>

## IsValidRef

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 425 · function

```
UE_FORCEINLINE_HINT bool IsValidRef(const TRefCountPtr & InReference)
```

Результат определяет оператор != для левого операнда InReference.Reference и правого операнда nullptr.

AST · строки 425–428

```
427 Возвращает InReference.Reference != nullptr
```

<a id="sym-1231856"></a>

## TRefCountPtr::IsValid

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 430 · function

```
UE_FORCEINLINE_HINT bool TRefCountPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Reference и правого операнда nullptr.

AST · строки 430–433

```
432 Возвращает Reference != nullptr
```

<a id="sym-1231857"></a>

## TRefCountPtr::SafeRelease

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 435 · function

```
UE_FORCEINLINE_HINT void TRefCountPtr::SafeRelease()
```

AST · строки 435–438

```
437 Записывает в *this значение nullptr
```

<a id="sym-1231858"></a>

## TRefCountPtr::GetRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 440 · function

```
uint32 TRefCountPtr::GetRefCount()
```

AST · строки 440–449

```
442 Объявляет — uint32 Result = 0;
443 Если (Reference)
445   Записывает в Result значение Reference->GetRefCount()
446   Вызывает check(Result > 0)
448 Возвращает Result
```

<a id="sym-1231859"></a>

## TRefCountPtr::Swap

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 451 · function

```
void TRefCountPtr::Swap(TRefCountPtr & InPtr)
```

AST · строки 451–456

```
453 Объявляет — ReferencedType* OldReference = Reference;
454 Записывает в Reference значение InPtr.Reference
455 Записывает в InPtr.Reference значение OldReference
```

<a id="sym-1231860"></a>

## TRefCountPtr::Serialize

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 458 · function

```
void TRefCountPtr::Serialize(FArchive & Ar)
```

AST · строки 458–466

```
460 Объявляет — ReferenceType PtrReference = Reference;
461 Операция — Ar << PtrReference
462 Если (Ar.IsLoading())
464   Записывает в *this значение PtrReference
```

<a id="sym-1231861"></a>

## TRefCountPtr::operator ==

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 475 · function

```
UE_FORCEINLINE_HINT bool TRefCountPtr::operator ==(const TRefCountPtr & B) const
```

AST · строки 475–478

```
477 Возвращает GetReference() == B.GetReference()
```

<a id="sym-1231862"></a>

## TRefCountPtr::operator ==

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 480 · function

```
UE_FORCEINLINE_HINT bool TRefCountPtr::operator ==(ReferencedType * B) const
```

AST · строки 480–483

```
482 Возвращает GetReference() == B
```

<a id="sym-1231863"></a>

## ALIAS_TEMPLATE_TYPE_LAYOUT

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 486 · prototype

```
ALIAS_TEMPLATE_TYPE_LAYOUT(template<typename T>,TRefCountPtr<T>,void *)
```

[Одноимённые определения макроса](macros.md#macro-19)

<a id="sym-1231864"></a>

## operator ==

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 490 · function

```
UE_FORCEINLINE_HINT bool operator ==(ReferencedType * A,const TRefCountPtr<ReferencedType> & B)
```

AST · строки 490–493

```
492 Возвращает A == B.GetReference()
```

<a id="sym-1231865"></a>

## GetTypeHash

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 497 · function

```
UE_FORCEINLINE_HINT uint32 GetTypeHash(const TRefCountPtr<ReferencedType> & InPtr)
```

AST · строки 497–500

```
499 Возвращает GetTypeHash(InPtr.GetReference())
```

<a id="sym-1231866"></a>

## operator <<

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 504 · function

```
FArchive & operator <<(FArchive & Ar,TRefCountPtr<ReferencedType> & Ptr)
```

Границы Ctags · строки 504–508

```
506 Вызывает Ptr.Serialize(Ar)
507 Возвращает Ar
```

<a id="sym-1231867"></a>

## MakeRefCount

Source/Runtime/Core/Public/Templates/RefCounting.h, строка 515 · function

```
TRefCountPtr<T> MakeRefCount(TArgs &&...Args)
```

AST с фрагментами · строки 515–526

```
517 Объявляет — T* NewUnwrappedObject = new T(Forward<TArgs>(Args)...);
520 Объявляет — TRefCountPtr<T> NewObject;
521 Операция — UE_AUTORTFM_OPEN { NewObject = NewUnwrappedObject; }
525 Возвращает NewObject
```

<a id="sym-1231868"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 63 · function

```
TRetainedRef::TRetainedRef(T & InRef)
```

AST · строки 63–66

```
64 Инициализирует — : Ref(InRef)
65 Пустое тело функции.
```

<a id="sym-1231869"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 70 · prototype

```
TRetainedRef::TRetainedRef(const T & InRef)
```

[Разбор связанной реализации](symbols-1232.md#sym-1231875)

Комментарий исходника

```
Can't construct a non-const reference with a const reference
and can't retain a rvalue reference.
```

<a id="sym-1231870"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 71 · prototype

```
TRetainedRef::TRetainedRef(T && InRef)
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231871"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 72 · prototype

```
TRetainedRef::TRetainedRef(const T && InRef)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231872"></a>

## TRetainedRef::operator T&

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 74 · function

```
TRetainedRef::operator T&() const
```

Границы Ctags · строки 74–77

```
76 Возвращает Ref
```

<a id="sym-1231873"></a>

## TRetainedRef::Get

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 79 · function

```
T & TRetainedRef::Get() const
```

Границы Ctags · строки 79–82

```
81 Возвращает Ref
```

<a id="sym-1231874"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 91 · function

```
TRetainedRef::TRetainedRef(T & InRef)
```

AST · строки 91–94

```
92 Инициализирует — : Ref(InRef)
93 Пустое тело функции.
```

<a id="sym-1231875"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 96 · function

```
TRetainedRef::TRetainedRef(const T & InRef)
```

AST · строки 96–99

```
97 Инициализирует — : Ref(InRef)
98 Пустое тело функции.
```

<a id="sym-1231876"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 102 · prototype

```
TRetainedRef::TRetainedRef(T && InRef)
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231877"></a>

## TRetainedRef::TRetainedRef

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 103 · prototype

```
TRetainedRef::TRetainedRef(const T && InRef)
```

Явное объявление · строки 103–103

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1231878"></a>

## TRetainedRef::operator const T&

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 105 · function

```
TRetainedRef::operator const T&() const
```

Границы Ctags · строки 105–108

```
107 Возвращает Ref
```

<a id="sym-1231879"></a>

## TRetainedRef::Get

Source/Runtime/Core/Public/Templates/RetainedRef.h, строка 110 · function

```
const T & TRetainedRef::Get() const
```

Границы Ctags · строки 110–113

```
112 Возвращает Ref
```

<a id="sym-1231880"></a>

## TReversePredicate::TReversePredicate

Source/Runtime/Core/Public/Templates/ReversePredicate.h, строка 18 · function

```
TReversePredicate::TReversePredicate(const PredicateType & InPredicate)
```

AST · строки 18–21

```
19 Инициализирует — : Predicate( InPredicate )
20 Пустое тело функции.
```

<a id="sym-1231881"></a>

## TReversePredicate::operator ()

Source/Runtime/Core/Public/Templates/ReversePredicate.h, строка 24 · function

```
UE_FORCEINLINE_HINT bool TReversePredicate::operator ()(T && A,T && B) const
```

AST · строки 24–27

```
26 Возвращает ::Invoke( Predicate, Forward<T>(B), Forward<T>(A) )
```

<a id="sym-1231882"></a>

## TScopedCallback::TScopedCallback

Source/Runtime/Core/Public/Templates/ScopedCallback.h, строка 17 · function

```
TScopedCallback::TScopedCallback()
```

AST · строки 17–19

```
18 Инициализирует — : Counter(0)
19 Пустое тело функции.
```

<a id="sym-1231883"></a>

## TScopedCallback::~TScopedCallback

Source/Runtime/Core/Public/Templates/ScopedCallback.h, строка 22 · function

```
TScopedCallback::~TScopedCallback()
```

AST · строки 22–28

```
24 Если (HasRequests())
26   Вызывает CallbackType::FireCallback()
```

<a id="sym-1231884"></a>

## TScopedCallback::Request

Source/Runtime/Core/Public/Templates/ScopedCallback.h, строка 31 · function

```
void TScopedCallback::Request()
```

AST · строки 31–34

```
33 Операция — ++Counter
```

<a id="sym-1231885"></a>

## TScopedCallback::Unrequest

Source/Runtime/Core/Public/Templates/ScopedCallback.h, строка 37 · function

```
void TScopedCallback::Unrequest()
```

AST · строки 37–40

```
39 Операция — --Counter
```

<a id="sym-1231886"></a>

## TScopedCallback::HasRequests

Source/Runtime/Core/Public/Templates/ScopedCallback.h, строка 47 · function

```
bool TScopedCallback::HasRequests() const
```

Результат определяет оператор > для левого операнда Counter и правого операнда 0.

AST · строки 47–50

```
49 Возвращает Counter > 0
```

<a id="sym-1231887"></a>

## StaticCastSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 128 · function

```
UE_FORCEINLINE_HINT TSharedRef<CastToType,Mode> StaticCastSharedRef(TSharedRef<CastFromType,Mode> const & InSharedRef)
```

AST · строки 128–131

```
130 Возвращает TSharedRef< CastToType, Mode >( InSharedRef, SharedPointerInternals::FStaticCastTag() )
```

<a id="sym-1231888"></a>

## UE::Core::Private::MakeSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 139 · function

```
UE_FORCEINLINE_HINT TSharedRef<ObjectType,Mode> UE::Core::Private::MakeSharedRef(ObjectType * InObject,SharedPointerInternals::TReferenceControllerBase<Mode> * InSharedReferenceCount)
```

AST · строки 139–142

```
141 Возвращает TSharedRef<ObjectType, Mode>(InObject, InSharedReferenceCount)
```

<a id="sym-1231889"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 173 · function

```
UE_NODEBUG TSharedRef::TSharedRef(OtherType * InObject)
```

Передаёт управление Init с аргументами InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 173–178

```
177 Вызывает Init(InObject)
```

<a id="sym-1231890"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 191 · function

```
UE_NODEBUG TSharedRef::TSharedRef(OtherType * InObject,DeleterType && InDeleter)
```

Передаёт управление Init с аргументами InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 191–196

```
195 Вызывает Init(InObject)
```

<a id="sym-1231891"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 203 · function

```
TSharedRef::TSharedRef()
```

AST · строки 203–209

```
204 Инициализирует — : Object(new ObjectType()) , SharedReferenceCount(SharedPointerInternals::NewDefaultReferenceController<Mode>(Object))
207 Вызывает EnsureRetrievingVTablePtrDuringCtor(TEXT("TSharedRef()"))
208 Вызывает Init(Object)
```

<a id="sym-1231892"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 222 · function

```
UE_NODEBUG TSharedRef::TSharedRef(SharedPointerInternals::TRawPtrProxy<OtherType> const & InRawPtrProxy)
```

Границы Ctags · строки 222–233

```
228 Вызывает check( InRawPtrProxy.Object != nullptr )
232 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InRawPtrProxy.Object)
```

<a id="sym-1231893"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 247 · function

```
UE_NODEBUG TSharedRef::TSharedRef(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> const & InRawPtrProxy)
```

Границы Ctags · строки 247–258

```
253 Вызывает check( InRawPtrProxy.Object != nullptr )
257 Вызывает SharedPointerInternals::EnableSharedFromThis( this, InRawPtrProxy.Object )
```

<a id="sym-1231894"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 272 · function

```
UE_NODEBUG TSharedRef::TSharedRef(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> && InRawPtrProxy)
```

Границы Ctags · строки 272–283

```
278 Вызывает check( InRawPtrProxy.Object != nullptr )
282 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InRawPtrProxy.Object)
```

<a id="sym-1231895"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 295 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef<OtherType,Mode> const & InSharedRef)
```

Границы Ctags · строки 295–299

```
298 Пустое тело функции.
```

<a id="sym-1231896"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 310 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef<OtherType,Mode> const & InSharedRef,SharedPointerInternals::FStaticCastTag)
```

Границы Ctags · строки 310–314

```
313 Пустое тело функции.
```

<a id="sym-1231897"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 325 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef<OtherType,Mode> const & InSharedRef,SharedPointerInternals::FConstCastTag)
```

Границы Ctags · строки 325–329

```
328 Пустое тело функции.
```

<a id="sym-1231898"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 339 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef<OtherType,Mode> const & OtherSharedRef,ObjectType * InObject)
```

Передаёт управление check с аргументами  InObject != nullptr . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 339–346

```
345 Вызывает check( InObject != nullptr )
```

<a id="sym-1231899"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 348 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef const & InSharedRef)
```

Границы Ctags · строки 348–352

```
351 Пустое тело функции.
```

<a id="sym-1231900"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 354 · function

```
UE_NODEBUG TSharedRef::TSharedRef(TSharedRef && InSharedRef)
```

Границы Ctags · строки 354–361

```
357 Пустое тело функции.
```

<a id="sym-1231901"></a>

## TSharedRef::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 370 · function

```
UE_NODEBUG TSharedRef & TSharedRef::operator =(TSharedRef const & InSharedRef)
```

Границы Ctags · строки 370–375

```
372 Объявляет — TSharedRef Temp = InSharedRef;
373 Вызывает ::Swap(Temp, *this)
374 Возвращает *this
```

<a id="sym-1231902"></a>

## TSharedRef::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 377 · function

```
UE_REWRITE TSharedRef & TSharedRef::operator =(TSharedRef && InSharedRef)
```

Границы Ctags · строки 377–381

```
379 Вызывает ::Swap(*this, InSharedRef)
380 Возвращает *this
```

<a id="sym-1231903"></a>

## TSharedRef::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 395 · function

```
UE_NODEBUG TSharedRef & TSharedRef::operator =(SharedPointerInternals::TRawPtrProxy<OtherType> const & InRawPtrProxy)
```

Границы Ctags · строки 395–403

```
399 Вызывает check( InRawPtrProxy.Object != nullptr )
401 Записывает в *this значение TSharedRef< ObjectType, Mode >( InRawPtrProxy )
402 Возвращает *this
```

<a id="sym-1231904"></a>

## TSharedRef::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 418 · function

```
UE_NODEBUG TSharedRef & TSharedRef::operator =(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> const & InRawPtrProxy)
```

Границы Ctags · строки 418–426

```
422 Вызывает check( InRawPtrProxy.Object != nullptr )
424 Записывает в *this значение TSharedRef< ObjectType, Mode >( InRawPtrProxy )
425 Возвращает *this
```

<a id="sym-1231905"></a>

## TSharedRef::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 441 · function

```
UE_NODEBUG TSharedRef & TSharedRef::operator =(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> && InRawPtrProxy)
```

Границы Ctags · строки 441–449

```
445 Вызывает check( InRawPtrProxy.Object != nullptr )
447 Записывает в *this значение TSharedRef< ObjectType, Mode >( MoveTemp( InRawPtrProxy ) )
448 Возвращает *this
```

<a id="sym-1231906"></a>

## TSharedRef::ToSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 459 · function

```
UE_REWRITE TSharedPtr<ObjectType,Mode> TSharedRef::ToSharedPtr() const
```

AST · строки 459–462

```
461 Возвращает TSharedPtr<ObjectType, Mode>(*this)
```

<a id="sym-1231907"></a>

## TSharedRef::ToWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 469 · function

```
UE_REWRITE TWeakPtr<ObjectType,Mode> TSharedRef::ToWeakPtr() const
```

AST · строки 469–472

```
471 Возвращает TWeakPtr<ObjectType, Mode>(*this)
```

<a id="sym-1231908"></a>

## TSharedRef::Get

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 479 · function

```
UE_REWRITE ObjectType & TSharedRef::Get() const
```

Границы Ctags · строки 479–484

```
482 Вызывает checkSlow( IsValid() )
483 Возвращает *Object
```

<a id="sym-1231909"></a>

## TSharedRef::operator *

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 491 · function

```
UE_REWRITE ObjectType & TSharedRef::operator *() const
```

Границы Ctags · строки 491–496

```
494 Вызывает checkSlow( IsValid() )
495 Возвращает *Object
```

<a id="sym-1231910"></a>

## TSharedRef::operator ->

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 503 · function

```
UE_REWRITE ObjectType * TSharedRef::operator ->() const
```

AST · строки 503–508

```
506 Вызывает checkSlow( IsValid() )
507 Возвращает Object
```

<a id="sym-1231911"></a>

## TSharedRef::GetSharedReferenceCount

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 516 · function

```
UE_REWRITE int32 TSharedRef::GetSharedReferenceCount() const
```

Возвращает результат SharedReferenceCount.GetSharedReferenceCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 516–519

```
518 Возвращает SharedReferenceCount.GetSharedReferenceCount()
```

<a id="sym-1231912"></a>

## TSharedRef::IsUnique

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 532 · function

```
UE_REWRITE bool TSharedRef::IsUnique() const
```

Возвращает результат SharedReferenceCount.IsUnique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 532–535

```
534 Возвращает SharedReferenceCount.IsUnique()
```

<a id="sym-1231913"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 543 · function

```
UE_REWRITE TSharedRef::TSharedRef(FIntrusiveUnsetOptionalState)
```

Границы Ctags · строки 543–546

```
545 Пустое тело функции.
```

<a id="sym-1231914"></a>

## TSharedRef::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 547 · function

```
UE_REWRITE bool TSharedRef::UEOpEquals(FIntrusiveUnsetOptionalState) const
```

AST · строки 547–550

```
549 Возвращает !IsValid()
```

<a id="sym-1231915"></a>

## TSharedRef::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 556 · function

```
UE_NODEBUG bool TSharedRef::UEOpEquals(const TSharedRef<OtherType,Mode> & Rhs) const
```

AST · строки 556–559

```
558 Возвращает this->Object == &Rhs.Get()
```

<a id="sym-1231916"></a>

## TSharedRef::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 562 · function

```
UE_NODEBUG bool TSharedRef::UEOpEquals(const TSharedPtr<OtherType,Mode> & Rhs) const
```

AST · строки 562–567

```
565 Объявляет — OtherType* RhsPtr = Rhs.Get();
566 Возвращает RhsPtr && RhsPtr == this->Object
```

<a id="sym-1231917"></a>

## TSharedRef::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 570 · function

```
UE_NODEBUG bool TSharedRef::UEOpEquals(const TWeakPtr<OtherType,Mode> & Rhs) const
```

AST · строки 570–573

```
572 Возвращает this->Object == Rhs.Pin().Get()
```

<a id="sym-1231918"></a>

## TSharedRef::UEOpLessThan

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 576 · function

```
UE_NODEBUG bool TSharedRef::UEOpLessThan(const TSharedRef<OtherType,Mode> & Rhs) const
```

AST · строки 576–579

```
578 Возвращает this->Object < &Rhs.Get()
```

<a id="sym-1231919"></a>

## TSharedRef::Init

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 583 · function

```
void TSharedRef::Init(OtherType * InObject)
```

AST · строки 583–592

```
587 Вызывает check(InObject != nullptr)
591 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InObject)
```

<a id="sym-1231920"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 604 · function

```
TSharedRef::TSharedRef(TSharedPtr<OtherType,Mode> const & InSharedPtr)
```

AST · строки 604–611

```
605 Инициализирует — : Object( InSharedPtr.Object ) , SharedReferenceCount( InSharedPtr.SharedReferenceCount )
610 Вызывает check( IsValid() )
```

<a id="sym-1231921"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 617 · function

```
TSharedRef::TSharedRef(TSharedPtr<OtherType,Mode> && InSharedPtr)
```

AST · строки 617–626

```
618 Инициализирует — : Object( InSharedPtr.Object ) , SharedReferenceCount( MoveTemp(InSharedPtr.SharedReferenceCount) )
621 Записывает в InSharedPtr.Object значение nullptr
625 Вызывает check( IsValid() )
```

<a id="sym-1231922"></a>

## TSharedRef::IsValid

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 634 · function

```
UE_REWRITE bool TSharedRef::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 634–637

```
636 Возвращает Object != nullptr
```

<a id="sym-1231923"></a>

## TSharedRef::TSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 667 · function

```
UE_NODEBUG TSharedRef::TSharedRef(ObjectType * InObject,SharedPointerInternals::TReferenceControllerBase<Mode> * InSharedReferenceCount)
```

Передаёт управление Init с аргументами InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 667–672

```
671 Вызывает Init(InObject)
```

<a id="sym-1231924"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 706 · function

```
UE_REWRITE TSharedPtr::TSharedPtr(SharedPointerInternals::FNullTag * =nullptr)
```

Границы Ctags · строки 706–710

```
709 Пустое тело функции.
```

<a id="sym-1231925"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 722 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(OtherType * InObject)
```

Передаёт управление SharedPointerInternals::EnableSharedFromThis с аргументами SharedReferenceCount, InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 722–729

```
728 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InObject)
```

<a id="sym-1231926"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 743 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(OtherType * InObject,DeleterType && InDeleter)
```

Передаёт управление SharedPointerInternals::EnableSharedFromThis с аргументами SharedReferenceCount, InObject. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 743–750

```
749 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InObject)
```

<a id="sym-1231927"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 762 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(SharedPointerInternals::TRawPtrProxy<OtherType> const & InRawPtrProxy)
```

Передаёт управление SharedPointerInternals::EnableSharedFromThis с аргументами SharedReferenceCount, InRawPtrProxy.Object. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 762–769

```
768 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InRawPtrProxy.Object)
```

<a id="sym-1231928"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 782 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> const & InRawPtrProxy)
```

Передаёт управление SharedPointerInternals::EnableSharedFromThis с аргументами SharedReferenceCount, InRawPtrProxy.Object. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 782–789

```
788 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InRawPtrProxy.Object)
```

<a id="sym-1231929"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 802 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> && InRawPtrProxy)
```

Передаёт управление SharedPointerInternals::EnableSharedFromThis с аргументами SharedReferenceCount, InRawPtrProxy.Object. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 802–809

```
808 Вызывает SharedPointerInternals::EnableSharedFromThis(SharedReferenceCount, InRawPtrProxy.Object)
```

<a id="sym-1231930"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 821 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> const & InSharedPtr)
```

Границы Ctags · строки 821–825

```
824 Пустое тело функции.
```

<a id="sym-1231931"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 827 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr const & InSharedPtr)
```

Границы Ctags · строки 827–831

```
830 Пустое тело функции.
```

<a id="sym-1231932"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 833 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr && InSharedPtr)
```

Выполняет присваивание InSharedPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 833–838

```
837 Записывает в InSharedPtr.Object значение nullptr
```

<a id="sym-1231933"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 851 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedRef<OtherType,Mode> const & InSharedRef)
```

Границы Ctags · строки 851–857

```
854 Пустое тело функции.
```

<a id="sym-1231934"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 868 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> const & InSharedPtr,SharedPointerInternals::FStaticCastTag)
```

Границы Ctags · строки 868–872

```
871 Пустое тело функции.
```

<a id="sym-1231935"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 875 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> && InSharedPtr,SharedPointerInternals::FStaticCastTag)
```

Выполняет присваивание InSharedPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 875–880

```
879 Записывает в InSharedPtr.Object значение nullptr
```

<a id="sym-1231936"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 891 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> const & InSharedPtr,SharedPointerInternals::FConstCastTag)
```

Границы Ctags · строки 891–895

```
894 Пустое тело функции.
```

<a id="sym-1231937"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 898 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> && InSharedPtr,SharedPointerInternals::FConstCastTag)
```

Выполняет присваивание InSharedPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 898–903

```
902 Записывает в InSharedPtr.Object значение nullptr
```

<a id="sym-1231938"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 913 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> const & OtherSharedPtr,ObjectType * InObject)
```

Границы Ctags · строки 913–917

```
916 Пустое тело функции.
```

<a id="sym-1231939"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 927 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedPtr<OtherType,Mode> && OtherSharedPtr,ObjectType * InObject)
```

Выполняет присваивание OtherSharedPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 927–932

```
931 Записывает в OtherSharedPtr.Object значение nullptr
```

<a id="sym-1231940"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 942 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TSharedRef<OtherType,Mode> const & OtherSharedRef,ObjectType * InObject)
```

Границы Ctags · строки 942–946

```
945 Пустое тело функции.
```

<a id="sym-1231941"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 953 · function

```
UE_REWRITE TSharedPtr & TSharedPtr::operator =(SharedPointerInternals::FNullTag *)
```

Границы Ctags · строки 953–957

```
955 Вызывает Reset()
956 Возвращает *this
```

<a id="sym-1231942"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 966 · function

```
UE_NODEBUG TSharedPtr & TSharedPtr::operator =(TSharedPtr const & InSharedPtr)
```

Границы Ctags · строки 966–971

```
968 Объявляет — TSharedPtr Temp = InSharedPtr;
969 Вызывает ::Swap(Temp, *this)
970 Возвращает *this
```

<a id="sym-1231943"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 975 · function

```
PGO_LINK_DISABLE_WARNINGS UE_NODEBUG TSharedPtr & TSharedPtr::operator =(TSharedPtr && InSharedPtr)
```

Границы Ctags · строки 975–984

```
977 Если (this != &InSharedPtr)
979   Записывает в Object значение InSharedPtr.Object
980   Записывает в InSharedPtr.Object значение nullptr
981   Записывает в SharedReferenceCount значение MoveTemp(InSharedPtr.SharedReferenceCount)
983 Возвращает *this
```

<a id="sym-1231944"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 999 · function

```
PGO_LINK_ENABLE_WARNINGS UE_REWRITE TSharedPtr & TSharedPtr::operator =(SharedPointerInternals::TRawPtrProxy<OtherType> const & InRawPtrProxy)
```

Границы Ctags · строки 999–1003

```
1001 Записывает в *this значение TSharedPtr< ObjectType, Mode >( InRawPtrProxy )
1002 Возвращает *this
```

<a id="sym-1231945"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1018 · function

```
UE_REWRITE TSharedPtr & TSharedPtr::operator =(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> const & InRawPtrProxy)
```

Границы Ctags · строки 1018–1022

```
1020 Записывает в *this значение TSharedPtr< ObjectType, Mode >( InRawPtrProxy )
1021 Возвращает *this
```

<a id="sym-1231946"></a>

## TSharedPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1037 · function

```
UE_REWRITE TSharedPtr & TSharedPtr::operator =(SharedPointerInternals::TRawPtrProxyWithDeleter<OtherType,DeleterType> && InRawPtrProxy)
```

Границы Ctags · строки 1037–1041

```
1039 Записывает в *this значение TSharedPtr< ObjectType, Mode >( MoveTemp( InRawPtrProxy ) )
1040 Возвращает *this
```

<a id="sym-1231947"></a>

## TSharedPtr::ToSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1052 · function

```
UE_NODEBUG TSharedRef<ObjectType,Mode> TSharedPtr::ToSharedRef() const
```

AST · строки 1052–1058

```
1056 Вызывает check( IsValid() )
1057 Возвращает TSharedRef< ObjectType, Mode >( *this )
```

<a id="sym-1231948"></a>

## TSharedPtr::ToSharedRef

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1066 · function

```
UE_NODEBUG TSharedRef<ObjectType,Mode> TSharedPtr::ToSharedRef()
```

AST · строки 1066–1072

```
1070 Вызывает check( IsValid() )
1071 Возвращает TSharedRef< ObjectType, Mode >( MoveTemp( *this ) )
```

<a id="sym-1231949"></a>

## TSharedPtr::ToWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1079 · function

```
UE_REWRITE TWeakPtr<ObjectType,Mode> TSharedPtr::ToWeakPtr() const
```

AST · строки 1079–1082

```
1081 Возвращает TWeakPtr<ObjectType, Mode>(*this)
```

<a id="sym-1231950"></a>

## TSharedPtr::Get

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1089 · function

```
UE_REWRITE ObjectType * TSharedPtr::Get() const
```

AST · строки 1089–1092

```
1091 Возвращает Object
```

<a id="sym-1231951"></a>

## TSharedPtr::operator bool

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1099 · function

```
UE_REWRITE TSharedPtr::operator bool() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

Границы Ctags · строки 1099–1102

```
1101 Возвращает Object != nullptr
```

<a id="sym-1231952"></a>

## TSharedPtr::IsValid

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1109 · function

```
UE_REWRITE const bool TSharedPtr::IsValid() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

AST · строки 1109–1112

```
1111 Возвращает Object != nullptr
```

<a id="sym-1231953"></a>

## TSharedPtr::operator *

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1119 · function

```
UE_NODEBUG std::add_lvalue_reference_t<ObjectType> TSharedPtr::operator *() const
```

Границы Ctags · строки 1119–1120

```
1120 Операция — *Ptr
```

<a id="sym-1231954"></a>

## TSharedPtr::check

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1122 · prototype

```
TSharedPtr::check(IsValid ())
```

Вхождение вызова · строки 1122–1122

```
1122 В теле другой функции вызывается check( IsValid() ). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1231955"></a>

## TSharedPtr::operator ->

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1131 · function

```
UE_NODEBUG ObjectType * TSharedPtr::operator ->() const
```

AST · строки 1131–1135

```
1133 Вызывает check( IsValid() )
1134 Возвращает Object
```

<a id="sym-1231956"></a>

## TSharedPtr::Reset

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1141 · function

```
UE_REWRITE void TSharedPtr::Reset()
```

AST · строки 1141–1144

```
1143 Записывает в *this значение TSharedPtr< ObjectType, Mode >()
```

<a id="sym-1231957"></a>

## TSharedPtr::GetSharedReferenceCount

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1152 · function

```
UE_REWRITE int32 TSharedPtr::GetSharedReferenceCount() const
```

Возвращает результат SharedReferenceCount.GetSharedReferenceCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1152–1155

```
1154 Возвращает SharedReferenceCount.GetSharedReferenceCount()
```

<a id="sym-1231958"></a>

## TSharedPtr::IsUnique

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1164 · function

```
UE_REWRITE bool TSharedPtr::IsUnique() const
```

Возвращает результат SharedReferenceCount.IsUnique без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1164–1167

```
1166 Возвращает SharedReferenceCount.IsUnique()
```

<a id="sym-1231959"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1175 · function

```
UE_REWRITE TSharedPtr::TSharedPtr(FIntrusiveUnsetOptionalState)
```

Границы Ctags · строки 1175–1178

```
1177 Пустое тело функции.
```

<a id="sym-1231960"></a>

## TSharedPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1179 · function

```
UE_REWRITE bool TSharedPtr::UEOpEquals(FIntrusiveUnsetOptionalState) const
```

AST · строки 1179–1182

```
1181 Возвращает Object == (ObjectType*)-1
```

<a id="sym-1231961"></a>

## TSharedPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1188 · function

```
UE_REWRITE bool TSharedPtr::UEOpEquals(const TSharedPtr<OtherType,Mode> & Rhs) const
```

AST · строки 1188–1191

```
1190 Возвращает this->Object == Rhs.Get()
```

<a id="sym-1231962"></a>

## TSharedPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1194 · function

```
UE_REWRITE bool TSharedPtr::UEOpEquals(const TWeakPtr<OtherType,Mode> & Rhs) const
```

AST · строки 1194–1197

```
1196 Возвращает this->Object == Rhs.Pin().Get()
```

<a id="sym-1231963"></a>

## TSharedPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1199 · function

```
UE_REWRITE bool TSharedPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

Возвращает результат применения оператора ! к this->Object.

AST · строки 1199–1202

```
1201 Возвращает !this->Object
```

<a id="sym-1231964"></a>

## TSharedPtr::UEOpLessThan

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1205 · function

```
UE_REWRITE bool TSharedPtr::UEOpLessThan(const TSharedPtr<OtherType,Mode> & Rhs) const
```

AST · строки 1205–1208

```
1207 Возвращает this->Object < Rhs.Get()
```

<a id="sym-1231965"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1224 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TWeakPtr<OtherType,Mode> const & InWeakPtr)
```

Границы Ctags · строки 1224–1234

```
1230 Если ( SharedReferenceCount.IsValid() )
1232   Записывает в Object значение InWeakPtr.Object
```

<a id="sym-1231966"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1249 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(TWeakPtr<OtherType,Mode> && InWeakPtr)
```

Границы Ctags · строки 1249–1260

```
1255 Если (SharedReferenceCount.IsValid())
1257   Записывает в Object значение InWeakPtr.Object
1258   Записывает в InWeakPtr.Object значение nullptr
```

<a id="sym-1231967"></a>

## TSharedPtr::TSharedPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1269 · function

```
UE_NODEBUG TSharedPtr::TSharedPtr(SharedPointerInternals::FSharedReferencer<Mode> InSharedReferenceCount,ObjectType * InObject)
```

Границы Ctags · строки 1269–1273

```
1272 Пустое тело функции.
```

<a id="sym-1231968"></a>

## Freeze::IntrinsicWriteMemoryImage

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1305 · function

```
void Freeze::IntrinsicWriteMemoryImage(FMemoryImageWriter & Writer,const TSharedPtr<ObjectType,Mode> & Object,const FTypeLayoutDesc &)
```

AST · строки 1305–1309

```
1308 Вызывает Writer.WriteBytes(TSharedPtr<ObjectType, Mode>())
```

<a id="sym-1231969"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1336 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(SharedPointerInternals::FNullTag * =nullptr)
```

Границы Ctags · строки 1336–1340

```
1339 Пустое тело функции.
```

<a id="sym-1231970"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1352 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TSharedRef<OtherType,Mode> const & InSharedRef)
```

Границы Ctags · строки 1352–1356

```
1355 Пустое тело функции.
```

<a id="sym-1231971"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1367 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TSharedPtr<OtherType,Mode> const & InSharedPtr)
```

Границы Ctags · строки 1367–1371

```
1370 Пустое тело функции.
```

<a id="sym-1231972"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1382 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> const & InWeakPtr,SharedPointerInternals::FStaticCastTag)
```

Границы Ctags · строки 1382–1386

```
1385 Пустое тело функции.
```

<a id="sym-1231973"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1389 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> && InWeakPtr,SharedPointerInternals::FStaticCastTag)
```

Выполняет присваивание InWeakPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1389–1394

```
1393 Записывает в InWeakPtr.Object значение nullptr
```

<a id="sym-1231974"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1405 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> const & InWeakPtr,SharedPointerInternals::FConstCastTag)
```

Границы Ctags · строки 1405–1409

```
1408 Пустое тело функции.
```

<a id="sym-1231975"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1412 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> && InWeakPtr,SharedPointerInternals::FConstCastTag)
```

Выполняет присваивание InWeakPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1412–1417

```
1416 Записывает в InWeakPtr.Object значение nullptr
```

<a id="sym-1231976"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1429 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> const & InWeakPtr)
```

Границы Ctags · строки 1429–1433

```
1432 Пустое тело функции.
```

<a id="sym-1231977"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1439 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr<OtherType,Mode> && InWeakPtr)
```

Выполняет присваивание InWeakPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1439–1444

```
1443 Записывает в InWeakPtr.Object значение nullptr
```

<a id="sym-1231978"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1446 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr const & InWeakPtr)
```

Границы Ctags · строки 1446–1450

```
1449 Пустое тело функции.
```

<a id="sym-1231979"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1452 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(TWeakPtr && InWeakPtr)
```

Выполняет присваивание InWeakPtr.Object из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 1452–1457

```
1456 Записывает в InWeakPtr.Object значение nullptr
```

<a id="sym-1231980"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1463 · function

```
UE_REWRITE TWeakPtr & TWeakPtr::operator =(SharedPointerInternals::FNullTag *)
```

Границы Ctags · строки 1463–1467

```
1465 Вызывает Reset()
1466 Возвращает *this
```

<a id="sym-1231981"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1474 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TWeakPtr const & InWeakPtr)
```

Границы Ctags · строки 1474–1479

```
1476 Объявляет — TWeakPtr Temp = InWeakPtr;
1477 Вызывает ::Swap(Temp, *this)
1478 Возвращает *this
```

<a id="sym-1231982"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1481 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TWeakPtr && InWeakPtr)
```

Границы Ctags · строки 1481–1490

```
1483 Если (this != &InWeakPtr)
1485   Записывает в Object значение InWeakPtr.Object
1486   Записывает в InWeakPtr.Object значение nullptr
1487   Записывает в WeakReferenceCount значение MoveTemp(InWeakPtr.WeakReferenceCount)
1489 Возвращает *this
```

<a id="sym-1231983"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1502 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TWeakPtr<OtherType,Mode> const & InWeakPtr)
```

Границы Ctags · строки 1502–1507

```
1504 Записывает в Object значение InWeakPtr.Pin().Get()
1505 Записывает в WeakReferenceCount значение InWeakPtr.WeakReferenceCount
1506 Возвращает *this
```

<a id="sym-1231984"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1513 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TWeakPtr<OtherType,Mode> && InWeakPtr)
```

Границы Ctags · строки 1513–1519

```
1515 Записывает в Object значение InWeakPtr.Object
1516 Записывает в InWeakPtr.Object значение nullptr
1517 Записывает в WeakReferenceCount значение MoveTemp(InWeakPtr.WeakReferenceCount)
1518 Возвращает *this
```

<a id="sym-1231985"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1531 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TSharedRef<OtherType,Mode> const & InSharedRef)
```

Границы Ctags · строки 1531–1536

```
1533 Записывает в Object значение InSharedRef.Object
1534 Записывает в WeakReferenceCount значение InSharedRef.SharedReferenceCount
1535 Возвращает *this
```

<a id="sym-1231986"></a>

## TWeakPtr::operator =

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1547 · function

```
UE_NODEBUG TWeakPtr & TWeakPtr::operator =(TSharedPtr<OtherType,Mode> const & InSharedPtr)
```

Границы Ctags · строки 1547–1552

```
1549 Записывает в Object значение InSharedPtr.Object
1550 Записывает в WeakReferenceCount значение InSharedPtr.SharedReferenceCount
1551 Возвращает *this
```

<a id="sym-1231987"></a>

## TWeakPtr::Pin

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1565 · function

```
UE_REWRITE TSharedPtr<ObjectType,Mode> TWeakPtr::Pin() const
```

AST · строки 1565–1568

```
1567 Возвращает TSharedPtr< ObjectType, Mode >( *this )
```

<a id="sym-1231988"></a>

## TWeakPtr::Pin

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1578 · function

```
UE_REWRITE TSharedPtr<ObjectType,Mode> TWeakPtr::Pin()
```

AST · строки 1578–1581

```
1580 Возвращает TSharedPtr< ObjectType, Mode >( MoveTemp( *this ) )
```

<a id="sym-1231989"></a>

## TWeakPtr::IsValid

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1588 · function

```
UE_NODEBUG bool TWeakPtr::IsValid() const
```

AST · строки 1588–1591

```
1590 Возвращает Object != nullptr && WeakReferenceCount.IsValid()
```

<a id="sym-1231990"></a>

## TWeakPtr::Reset

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1597 · function

```
UE_REWRITE void TWeakPtr::Reset()
```

AST · строки 1597–1600

```
1599 Записывает в *this значение TWeakPtr< ObjectType, Mode >()
```

<a id="sym-1231991"></a>

## TWeakPtr::HasSameObject

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1605 · function

```
UE_REWRITE bool TWeakPtr::HasSameObject(const void * InOtherPtr) const
```

AST · строки 1605–1608

```
1607 Возвращает Pin().Get() == InOtherPtr
```

<a id="sym-1231992"></a>

## TWeakPtr::GetWeakPtrTypeHash

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1610 · function

```
UE_REWRITE uint32 TWeakPtr::GetWeakPtrTypeHash() const
```

AST · строки 1610–1613

```
1612 Возвращает ::PointerHash( Object )
```

<a id="sym-1231993"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1621 · function

```
UE_REWRITE TWeakPtr::TWeakPtr(FIntrusiveUnsetOptionalState)
```

Границы Ctags · строки 1621–1624

```
1623 Пустое тело функции.
```

<a id="sym-1231994"></a>

## TWeakPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1625 · function

```
UE_REWRITE bool TWeakPtr::UEOpEquals(FIntrusiveUnsetOptionalState) const
```

AST · строки 1625–1628

```
1627 Возвращает Object == (ObjectType*)-1
```

<a id="sym-1231995"></a>

## TWeakPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1634 · function

```
UE_REWRITE bool TWeakPtr::UEOpEquals(const TWeakPtr<OtherType,Mode> & Rhs) const
```

AST · строки 1634–1637

```
1636 Возвращает this->Pin().Get() == Rhs.Pin().Get()
```

<a id="sym-1231996"></a>

## TWeakPtr::UEOpEquals

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1639 · function

```
UE_REWRITE bool TWeakPtr::UEOpEquals(TYPE_OF_NULLPTR) const
```

AST · строки 1639–1642

```
1641 Возвращает !this->IsValid()
```

<a id="sym-1231997"></a>

## TWeakPtr::UEOpLessThan

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1645 · function

```
UE_REWRITE bool TWeakPtr::UEOpLessThan(const TWeakPtr<OtherType,Mode> & Rhs) const
```

AST · строки 1645–1648

```
1647 Возвращает this->Pin().Get() < Rhs.Pin().Get()
```

<a id="sym-1231998"></a>

## TWeakPtr::TWeakPtr

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1658 · function

```
UE_NODEBUG TWeakPtr::TWeakPtr(SharedPointerInternals::FWeakReferencer<Mode> InWeakReferenceCount,ObjectType * InObject)
```

Границы Ctags · строки 1658–1662

```
1661 Пустое тело функции.
```

<a id="sym-1231999"></a>

## TSharedFromThis::AsShared

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1717 · function

```
UE_NODEBUG TSharedRef<ObjectType,Mode> TSharedFromThis::AsShared()
```

AST · строки 1717–1736

```
1728 Вызывает check(DoesSharedInstanceExist())
1730 Вызывает ReferenceController->AddSharedReference()
1731 Объявляет — TSharedPtr<ObjectType, Mode> SharedThis{SharedPointerInternals::FSharedReferencer<Mode>{ReferenceController}, static_cast<ObjectType*>(this)};
1735 Возвращает MoveTemp( SharedThis ).ToSharedRef()
```

<a id="sym-1232000"></a>

## TSharedFromThis::AsShared

Source/Runtime/Core/Public/Templates/SharedPointer.h, строка 1745 · function

```
UE_NODEBUG TSharedRef<ObjectType const,Mode> TSharedFromThis::AsShared() const
```

AST · строки 1745–1764

```
1756 Вызывает check(DoesSharedInstanceExist())
1758 Вызывает ReferenceController->AddSharedReference()
1759 Объявляет — TSharedPtr<ObjectType const, Mode> SharedThis{SharedPointerInternals::FSharedReferencer<Mode>{ReferenceController}, static_cast<ObjectType const*>(this)};
1763 Возвращает MoveTemp( SharedThis ).ToSharedRef()
```

