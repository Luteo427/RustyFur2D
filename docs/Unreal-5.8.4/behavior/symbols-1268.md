# Записи 1267001–1268000

[По модулям](README.md) · [Предыдущий том](symbols-1267.md) · [Следующий том](symbols-1269.md)

<a id="sym-1267001"></a>

## FD3D12GlobalOnlineSamplerHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1050 · function

```
bool FD3D12GlobalOnlineSamplerHeap::RollOver()
```

AST · строки 1050–1056

```
1053 Вызывает check(false)
1054 Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Global Descriptor heaps can't roll over!")
1055 Возвращает false
```

<a id="sym-1267002"></a>

## FD3D12GlobalOnlineSamplerHeap::GetUniqueDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1058 · function

```
TSharedPtr<FD3D12SamplerSet> FD3D12GlobalOnlineSamplerHeap::GetUniqueDescriptorTables()
```

AST · строки 1058–1062

```
1060 Объявляет — FReadScopeLock Lock(Mutex);
1061 Возвращает UniqueDescriptorTables
```

<a id="sym-1267003"></a>

## FD3D12GlobalOnlineSamplerHeap::ConsolidateUniqueSamplerTables

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1064 · function

```
void FD3D12GlobalOnlineSamplerHeap::ConsolidateUniqueSamplerTables(TArrayView<FD3D12UniqueSamplerTable> UniqueTables)
```

AST · строки 1064–1102

```
1066 Если (UniqueTables.Num() == 0)
1067   Завершает вызов без значения
1069 Объявляет — FWriteScopeLock Lock(Mutex);
1071 Объявляет — bool bModified = false;
1072 Перебор — for (auto& Table : UniqueTables)
1074   Если (UniqueDescriptorTables->Contains(Table) == false)
1076     Если (CanReserveSlots(Table.Key.Count))
1078       Если (!bModified)
1081         Записывает в UniqueDescriptorTables значение MakeShared<FD3D12SamplerSet>(*UniqueDescriptorTables.Get())
1082         Записывает в bModified значение true
1085       Объявляет — uint32 HeapSlot = ReserveSlots(Table.Key.Count);
1087       Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor = GetCPUSlotHandle(HeapSlot);
1089       Вызывает GetParentDevice()->CopyDescriptors(DestDescriptor, Table.CPUTable, Table.Key.Count, FD3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
1091       Записывает в Table.GPUHandle значение GetGPUSlotHandle(HeapSlot)
1092       Вызывает UniqueDescriptorTables->Add(Table)
1097 Если (bModified)
1099   Вызывает SET_DWORD_STAT(STAT_NumReuseableSamplerOnlineDescriptorTables, UniqueDescriptorTables->Num())
1100   Вызывает SET_DWORD_STAT(STAT_NumReuseableSamplerOnlineDescriptors, GetNextSlotIndex())
```

<a id="sym-1267004"></a>

## FD3D12SubAllocatedOnlineHeap::FD3D12SubAllocatedOnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1107 · function

```
FD3D12SubAllocatedOnlineHeap::FD3D12SubAllocatedOnlineHeap(FD3D12DescriptorCache & DescriptorCache,FD3D12CommandContext & Context)
```

AST · строки 1107–1112

```
1108 Инициализирует — : FD3D12OnlineHeap(Context.Device, false) , DescriptorCache(DescriptorCache) , Context(Context)
1111 Пустое тело функции.
```

<a id="sym-1267005"></a>

## FD3D12SubAllocatedOnlineHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1115 · function

```
bool FD3D12SubAllocatedOnlineHeap::RollOver()
```

AST · строки 1115–1122

```
1118 Вызывает AllocateBlock()
1121 Возвращает CurrentBlock == nullptr
```

<a id="sym-1267006"></a>

## FD3D12SubAllocatedOnlineHeap::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1125 · function

```
void FD3D12SubAllocatedOnlineHeap::OpenCommandList()
```

AST · строки 1125–1132

```
1128 Если (CurrentBlock == nullptr)
1130   Вызывает AllocateBlock()
```

<a id="sym-1267007"></a>

## FD3D12SubAllocatedOnlineHeap::AllocateBlock

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1135 · function

```
bool FD3D12SubAllocatedOnlineHeap::AllocateBlock()
```

AST · строки 1135–1173

```
1137 Объявляет — FD3D12OnlineDescriptorManager& OnlineManager = GetParentDevice()->GetOnlineDescriptorManager();
1140 Если (CurrentBlock)
1143   Вызывает check(FirstUsedSlot == 0)
1144   Записывает в CurrentBlock->SizeUsed значение NextSlotIndex
1146   Вызывает OnlineManager.FreeHeapBlock(CurrentBlock)
1147   Записывает в CurrentBlock значение nullptr
1151 Записывает в CurrentBlock значение OnlineManager.AllocateHeapBlock()
1154 Записывает в NextSlotIndex значение 0
1155 Записывает в FirstUsedSlot значение 0
1156 Вызывает Heap.SafeRelease()
1159 Если (CurrentBlock)
1161   Записывает в Heap значение new FD3D12DescriptorHeap(OnlineManager.GetDescriptorHeap(Context.GetPipeline()), CurrentBlock->BaseSlot, CurrentBlock->Size)
1163 Иначе
1167   Вызывает UE_LOGF(LogD3D12RHI, Warning, "Descriptor cache ran out of sub allocated descriptor blocks! Moving to Context local View heap strategy")
1168   Вызывает DescriptorCache.SwitchToContextLocalViewHeap()
1172 Возвращает (CurrentBlock != nullptr)
```

<a id="sym-1267008"></a>

## FD3D12LocalOnlineHeap::FD3D12LocalOnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1179 · function

```
FD3D12LocalOnlineHeap::FD3D12LocalOnlineHeap(FD3D12DescriptorCache & DescriptorCache,FD3D12CommandContext & Context)
```

AST · строки 1179–1184

```
1180 Инициализирует — : FD3D12OnlineHeap(Context.Device, true) , DescriptorCache(DescriptorCache) , Context(Context)
1183 Пустое тело функции.
```

<a id="sym-1267009"></a>

## FD3D12LocalOnlineHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1189 · function

```
void FD3D12LocalOnlineHeap::Init(uint32 InNumDescriptors,ERHIDescriptorHeapType InHeapType)
```

AST · строки 1189–1220

```
1191 Если (InNumDescriptors > 0)
1193   Объявляет — const TCHAR* DebugName = InHeapType == ERHIDescriptorHeapType::Standard ? L"Thread Local - Online View Heap" : L"Thread Local - Online Sampler Heap";
1194   Записывает в Heap значение GetParentDevice()->GetDescriptorHeapManager().AllocateHeap( DebugName, InHeapType, InNumDescriptors, ED3D12DescriptorHeapFlags::GpuVisible )
1201   Записывает в Entry.Heap значение Heap
1203   Если (InHeapType == ERHIDescriptorHeapType::Standard)
1205     Вызывает INC_DWORD_STAT(STAT_NumViewOnlineDescriptorHeaps)
1206     Вызывает INC_MEMORY_STAT_BY(STAT_ViewOnlineDescriptorHeapMemory, Heap->GetMemorySize())
1208   Иначе
1210     Вызывает INC_DWORD_STAT(STAT_NumSamplerOnlineDescriptorHeaps)
1211     Вызывает INC_MEMORY_STAT_BY(STAT_SamplerOnlineDescriptorHeapMemory, Heap->GetMemorySize())
1213   Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, Heap->GetMemorySize())
1215 Иначе
1217   Записывает в Heap значение nullptr
1218   Записывает в Entry.Heap значение nullptr
```

<a id="sym-1267010"></a>

## FD3D12LocalOnlineHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1226 · function

```
bool FD3D12LocalOnlineHeap::RollOver()
```

AST · строки 1226–1274

```
1229 Записывает в Entry.SyncPoint значение Context.GetContextSyncPoint()
1230 Вызывает ReclaimPool.Enqueue(Entry)
1232 Если (ReclaimPool.Peek(Entry) && Entry.SyncPoint->IsComplete())
1234   Вызывает ReclaimPool.Dequeue(Entry)
1236   Записывает в Heap значение Entry.Heap
1238 Иначе
1240   Вызывает UE_LOGF(LogD3D12RHI, Log, "OnlineHeap RollOver Detected. Increase the heap size to prevent creation of additional heaps")
1244   Объявляет — const ERHIDescriptorHeapType HeapType = Heap->GetType();
1245   Объявляет — const uint32 NumDescriptors = Heap->GetNumDescriptors();
1247   Объявляет — const TCHAR* DebugName = HeapType == ERHIDescriptorHeapType::Standard ? L"Thread Local - Online View Heap" : L"Thread Local - Online Sampler Heap";
1248   Записывает в Heap значение GetParentDevice()->GetDescriptorHeapManager().AllocateHeap( DebugName, HeapType, NumDescriptors, ED3D12DescriptorHeapFlags::GpuVisible )
1255   Если (HeapType == ERHIDescriptorHeapType::Standard)
1257     Вызывает INC_DWORD_STAT(STAT_NumViewOnlineDescriptorHeaps)
1258     Вызывает INC_MEMORY_STAT_BY(STAT_ViewOnlineDescriptorHeapMemory, Heap->GetMemorySize())
1260   Иначе
1262     Вызывает INC_DWORD_STAT(STAT_NumSamplerOnlineDescriptorHeaps)
1263     Вызывает INC_MEMORY_STAT_BY(STAT_SamplerOnlineDescriptorHeapMemory, Heap->GetMemorySize())
1265   Вызывает INC_MEMORY_STAT_BY(STAT_D3D12MemoryCurrentTotal, Heap->GetMemorySize())
1267   Записывает в Entry.Heap значение Heap
1270 Записывает в NextSlotIndex значение 0
1271 Записывает в FirstUsedSlot значение 0
1273 Возвращает DescriptorCache.HeapRolledOver(Heap->GetType())
```

<a id="sym-1267011"></a>

## FD3D12LocalOnlineHeap::HeapLoopedAround

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1280 · function

```
void FD3D12LocalOnlineHeap::HeapLoopedAround()
```

AST · строки 1280–1283

```
1282 Вызывает DescriptorCache.HeapLoopedAround(Heap->GetType())
```

<a id="sym-1267012"></a>

## FD3D12LocalOnlineHeap::RecycleSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1285 · function

```
void FD3D12LocalOnlineHeap::RecycleSlots()
```

AST · строки 1285–1294

```
1288 Объявляет — FSyncPointEntry SyncPoint;
1289 Цикл с условием — while (SyncPoints.Peek(SyncPoint) && SyncPoint.SyncPoint->IsComplete())
1291   Вызывает SyncPoints.Dequeue(SyncPoint)
1292   Записывает в FirstUsedSlot значение SyncPoint.LastSlotInUse + 1
```

<a id="sym-1267013"></a>

## FD3D12LocalOnlineHeap::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1296 · function

```
void FD3D12LocalOnlineHeap::OpenCommandList()
```

Передаёт управление RecycleSlots без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1296–1299

```
1298 Вызывает RecycleSlots()
```

<a id="sym-1267014"></a>

## FD3D12LocalOnlineHeap::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1301 · function

```
void FD3D12LocalOnlineHeap::CloseCommandList()
```

AST · строки 1301–1315

```
1303 Если (NextSlotIndex > 0)
1306   Объявляет — FSyncPointEntry SyncPoint;
1307   Записывает в SyncPoint.SyncPoint значение Context.GetContextSyncPoint()
1308   Записывает в SyncPoint.LastSlotInUse значение NextSlotIndex - 1
1309   Вызывает SyncPoints.Enqueue(SyncPoint)
1311   Записывает в Entry.SyncPoint значение Context.GetContextSyncPoint()
1313   Вызывает RecycleSlots()
```

<a id="sym-1267015"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1322 · function

```
uint32 GetTypeHash(const FD3D12SamplerArrayDesc & Key)
```

AST · строки 1322–1325

```
1324 Возвращает FD3D12PipelineStateCache::HashData((void*)Key.SamplerID, Key.Count * sizeof(Key.SamplerID[0]))
```

<a id="sym-1267016"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.cpp, строка 1327 · function

```
uint32 GetTypeHash(const FD3D12UniqueSamplerTable & Table)
```

AST · строки 1327–1330

```
1329 Возвращает FD3D12PipelineStateCache::HashData((void*)Table.Key.SamplerID, Table.Key.Count * sizeof(Table.Key.SamplerID[0]))
```

<a id="sym-1267017"></a>

## FD3D12ConservativeMap::FD3D12ConservativeMap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 40 · function

```
FD3D12ConservativeMap::FD3D12ConservativeMap(uint32 Size)
```

AST · строки 40–45

```
42 Вызывает Table.AddUninitialized(Size)
44 Вызывает Reset()
```

<a id="sym-1267018"></a>

## FD3D12ConservativeMap::Add

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 47 · function

```
void FD3D12ConservativeMap::Add(const KeyType & Key,const ValueType & Value)
```

AST · строки 47–56

```
49 Объявляет — uint32 Index = GetIndex(Key);
51 Объявляет — Entry& Pair = Table[Index];
53 Записывает в Pair.Valid значение true
54 Записывает в Pair.Key значение Key
55 Записывает в Pair.Value значение Value
```

<a id="sym-1267019"></a>

## FD3D12ConservativeMap::Find

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 58 · function

```
ValueType * FD3D12ConservativeMap::Find(const KeyType & Key)
```

AST · строки 58–73

```
60 Объявляет — uint32 Index = GetIndex(Key);
62 Объявляет — Entry& Pair = Table[Index];
64 Если (Pair.Valid && (Pair.Key == Key))
67   Возвращает &Pair.Value
69 Иначе
71   Возвращает nullptr
```

<a id="sym-1267020"></a>

## FD3D12ConservativeMap::Reset

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 75 · function

```
void FD3D12ConservativeMap::Reset()
```

AST · строки 75–81

```
77 Цикл — for (int32 i = 0; i < Table.Num(); i++)
79   Записывает в Table[i].Valid значение false
```

<a id="sym-1267021"></a>

## FD3D12ConservativeMap::GetIndex

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 84 · function

```
uint32 FD3D12ConservativeMap::GetIndex(const KeyType & Key)
```

AST · строки 84–89

```
86 Объявляет — uint32 Hash = GetTypeHash(Key);
88 Возвращает Hash % static_cast<uint32>(Table.Num())
```

<a id="sym-1267022"></a>

## FD3D12SamplerArrayDesc::operator ==

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 106 · function

```
bool FD3D12SamplerArrayDesc::operator ==(const FD3D12SamplerArrayDesc & rhs) const
```

AST · строки 106–120

```
108 Вызывает check(Count <= UE_ARRAY_COUNT(SamplerID))
109 Вызывает check(rhs.Count <= UE_ARRAY_COUNT(rhs.SamplerID))
111 Если (Count != rhs.Count)
113   Возвращает false
115 Иначе
118   Возвращает 0 == FMemory::Memcmp(SamplerID, rhs.SamplerID, sizeof(SamplerID[0]) * Count)
```

<a id="sym-1267023"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 123 · prototype

```
uint32 GetTypeHash(const D3D12_SAMPLER_DESC & Desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267024"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 124 · prototype

```
uint32 GetTypeHash(const FD3D12SamplerArrayDesc & Key)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267015)

<a id="sym-1267025"></a>

## FD3D12UniqueSamplerTable::FD3D12UniqueSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 130 · prototype

```
FD3D12UniqueSamplerTable::FD3D12UniqueSamplerTable()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267026"></a>

## FD3D12UniqueSamplerTable::FD3D12UniqueSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 131 · function

```
FD3D12UniqueSamplerTable::FD3D12UniqueSamplerTable(FD3D12SamplerArrayDesc KeyIn,D3D12_CPU_DESCRIPTOR_HANDLE * Table)
```

AST · строки 131–135

```
133 Вызывает FMemory::Memcpy(&Key, &KeyIn, sizeof(Key))
134 Вызывает FMemory::Memcpy(CPUTable, Table, Key.Count * sizeof(D3D12_CPU_DESCRIPTOR_HANDLE))
```

<a id="sym-1267027"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 143 · prototype

```
uint32 GetTypeHash(const FD3D12UniqueSamplerTable & Table)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267016)

<a id="sym-1267028"></a>

## FD3D12UniqueSamplerTableKeyFuncs::GetSetKey

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 154 · function

```
KeyInitType FD3D12UniqueSamplerTableKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 154–157

```
156 Возвращает Element
```

<a id="sym-1267029"></a>

## FD3D12UniqueSamplerTableKeyFuncs::Matches

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 162 · function

```
bool FD3D12UniqueSamplerTableKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

Результат определяет оператор == для левого операнда A.Key и правого операнда B.Key.

AST · строки 162–165

```
164 Возвращает A.Key == B.Key
```

<a id="sym-1267030"></a>

## FD3D12UniqueSamplerTableKeyFuncs::GetKeyHash

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 168 · function

```
uint32 FD3D12UniqueSamplerTableKeyFuncs::GetKeyHash(KeyInitType Key)
```

Возвращает результат GetTypeHash с аргументами Key.Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает GetTypeHash(Key.Key)
```

<a id="sym-1267031"></a>

## FD3D12OnlineHeap::FD3D12OnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 180 · prototype

```
FD3D12OnlineHeap::FD3D12OnlineHeap(FD3D12Device * Device,bool CanLoopAround)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266993)

<a id="sym-1267032"></a>

## FD3D12OnlineHeap::~FD3D12OnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 181 · prototype

```
FD3D12OnlineHeap::~FD3D12OnlineHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266994)

<a id="sym-1267033"></a>

## FD3D12OnlineHeap::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 183 · prototype

```
void FD3D12OnlineHeap::CleanupResources()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266995)

<a id="sym-1267034"></a>

## FD3D12OnlineHeap::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 185 · function

```
ID3D12DescriptorHeap * FD3D12OnlineHeap::GetHeap()
```

Возвращает результат Heap->GetHeap без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает Heap->GetHeap()
```

<a id="sym-1267035"></a>

## FD3D12OnlineHeap::GetCPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 187 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12OnlineHeap::GetCPUSlotHandle(uint32 Slot) const
```

Возвращает результат Heap->GetCPUSlotHandle с аргументами Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает Heap->GetCPUSlotHandle(Slot)
```

<a id="sym-1267036"></a>

## FD3D12OnlineHeap::GetGPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 188 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12OnlineHeap::GetGPUSlotHandle(uint32 Slot) const
```

Возвращает результат Heap->GetGPUSlotHandle с аргументами Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает Heap->GetGPUSlotHandle(Slot)
```

<a id="sym-1267037"></a>

## FD3D12OnlineHeap::CanReserveSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 194 · prototype

```
bool FD3D12OnlineHeap::CanReserveSlots(uint32 NumSlots)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266996)

Комментарий исходника

```
Call this to reserve descriptor heap slots for use by the command list you are currently recording. This will wait if
necessary until slots are free (if they are currently in use by another command list.) If the reservation can be
fulfilled, the index of the first reserved slot is returned (all reserved slots are consecutive.) If not, it will
throw an exception.
```

<a id="sym-1267038"></a>

## FD3D12OnlineHeap::ReserveSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 195 · prototype

```
uint32 FD3D12OnlineHeap::ReserveSlots(uint32 NumSlotsRequested)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266997)

<a id="sym-1267039"></a>

## FD3D12OnlineHeap::SetNextSlot

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 197 · prototype

```
void FD3D12OnlineHeap::SetNextSlot(uint32 NextSlot)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266998)

<a id="sym-1267040"></a>

## FD3D12OnlineHeap::GetNextSlotIndex

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 198 · function

```
uint32 FD3D12OnlineHeap::GetNextSlotIndex() const
```

AST · строки 198–198

```
198 Возвращает NextSlotIndex
```

<a id="sym-1267041"></a>

## FD3D12OnlineHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 201 · prototype

```
bool FD3D12OnlineHeap::RollOver()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1267042"></a>

## FD3D12OnlineHeap::HeapLoopedAround

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 202 · function

```
void FD3D12OnlineHeap::HeapLoopedAround()
```

AST · строки 202–202

```
202 Пустое тело функции.
```

<a id="sym-1267043"></a>

## FD3D12OnlineHeap::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 203 · function

```
void FD3D12OnlineHeap::OpenCommandList()
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-1267044"></a>

## FD3D12OnlineHeap::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 204 · function

```
void FD3D12OnlineHeap::CloseCommandList()
```

AST · строки 204–204

```
204 Пустое тело функции.
```

<a id="sym-1267045"></a>

## FD3D12OnlineHeap::GetTotalSize

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 205 · function

```
uint32 FD3D12OnlineHeap::GetTotalSize()
```

Возвращает результат Heap->GetNumDescriptors без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–205

```
205 Возвращает Heap->GetNumDescriptors()
```

<a id="sym-1267046"></a>

## FD3D12GlobalOnlineSamplerHeap::FD3D12GlobalOnlineSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 225 · prototype

```
FD3D12GlobalOnlineSamplerHeap::FD3D12GlobalOnlineSamplerHeap(FD3D12Device * Device)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266999)

<a id="sym-1267047"></a>

## FD3D12GlobalOnlineSamplerHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 227 · prototype

```
void FD3D12GlobalOnlineSamplerHeap::Init(uint32 TotalSize)
```

[Разбор связанной реализации](symbols-1267.md#sym-1267000)

<a id="sym-1267048"></a>

## FD3D12GlobalOnlineSamplerHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 230 · prototype

```
bool FD3D12GlobalOnlineSamplerHeap::RollOver()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267001)

Комментарий исходника

```
Override FD3D12OnlineHeap functions
```

<a id="sym-1267049"></a>

## FD3D12GlobalOnlineSamplerHeap::ConsolidateUniqueSamplerTables

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 232 · prototype

```
void FD3D12GlobalOnlineSamplerHeap::ConsolidateUniqueSamplerTables(TArrayView<FD3D12UniqueSamplerTable> UniqueTables)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267003)

<a id="sym-1267050"></a>

## FD3D12GlobalOnlineSamplerHeap::GetUniqueDescriptorTables

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 234 · prototype

```
TSharedPtr<FD3D12SamplerSet> FD3D12GlobalOnlineSamplerHeap::GetUniqueDescriptorTables()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267002)

<a id="sym-1267051"></a>

## FD3D12SubAllocatedOnlineHeap::FD3D12SubAllocatedOnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 245 · prototype

```
FD3D12SubAllocatedOnlineHeap::FD3D12SubAllocatedOnlineHeap(FD3D12DescriptorCache & DescriptorCache,FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267004)

<a id="sym-1267052"></a>

## FD3D12SubAllocatedOnlineHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 248 · prototype

```
bool FD3D12SubAllocatedOnlineHeap::RollOver()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267005)

Комментарий исходника

```
Override FD3D12OnlineHeap functions
```

<a id="sym-1267053"></a>

## FD3D12SubAllocatedOnlineHeap::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 249 · prototype

```
void FD3D12SubAllocatedOnlineHeap::OpenCommandList()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267006)

<a id="sym-1267054"></a>

## FD3D12SubAllocatedOnlineHeap::GetTotalSize

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 250 · function

```
uint32 FD3D12SubAllocatedOnlineHeap::GetTotalSize()
```

Выбирает возвращаемое выражение по условию CurrentBlock. При истинном условии вычисляется CurrentBlock->Size, при ложном — 0.

AST · строки 250–253

```
252 Возвращает CurrentBlock ? CurrentBlock->Size : 0
```

<a id="sym-1267055"></a>

## FD3D12SubAllocatedOnlineHeap::AllocateBlock

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 257 · prototype

```
bool FD3D12SubAllocatedOnlineHeap::AllocateBlock()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267007)

Комментарий исходника

```
Allocate a new block from the global heap - return true if allocation succeeds
```

<a id="sym-1267056"></a>

## FD3D12LocalOnlineHeap::FD3D12LocalOnlineHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 272 · prototype

```
FD3D12LocalOnlineHeap::FD3D12LocalOnlineHeap(FD3D12DescriptorCache & DescriptorCache,FD3D12CommandContext & Context)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267008)

<a id="sym-1267057"></a>

## FD3D12LocalOnlineHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 275 · prototype

```
void FD3D12LocalOnlineHeap::Init(uint32 InNumDescriptors,ERHIDescriptorHeapType InHeapType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267009)

Комментарий исходника

```
Allocate the actual overflow heap
```

<a id="sym-1267058"></a>

## FD3D12LocalOnlineHeap::RollOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 278 · prototype

```
bool FD3D12LocalOnlineHeap::RollOver()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267010)

Комментарий исходника

```
Override FD3D12OnlineHeap functions
```

<a id="sym-1267059"></a>

## FD3D12LocalOnlineHeap::HeapLoopedAround

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 279 · prototype

```
void FD3D12LocalOnlineHeap::HeapLoopedAround()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267011)

<a id="sym-1267060"></a>

## FD3D12LocalOnlineHeap::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 280 · prototype

```
void FD3D12LocalOnlineHeap::OpenCommandList()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267013)

<a id="sym-1267061"></a>

## FD3D12LocalOnlineHeap::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 281 · prototype

```
void FD3D12LocalOnlineHeap::CloseCommandList()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267014)

<a id="sym-1267062"></a>

## FD3D12LocalOnlineHeap::RecycleSlots

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 302 · prototype

```
void FD3D12LocalOnlineHeap::RecycleSlots()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267012)

<a id="sym-1267063"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 311 · prototype

```
ENUM_CLASS_FLAGS(ED3D12SetDescriptorHeapsFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1267064"></a>

## FD3D12DescriptorCache::FD3D12DescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 316 · prototype

```
FD3D12DescriptorCache::FD3D12DescriptorCache()
```

Явное объявление · строки 316–316

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267065"></a>

## FD3D12DescriptorCache::FD3D12DescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 317 · prototype

```
FD3D12DescriptorCache::FD3D12DescriptorCache(FD3D12CommandContext & Context,FRHIGPUMask Node)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266969)

<a id="sym-1267066"></a>

## FD3D12DescriptorCache::~FD3D12DescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 319 · prototype

```
FD3D12DescriptorCache::~FD3D12DescriptorCache()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266970)

<a id="sym-1267067"></a>

## FD3D12DescriptorCache::GetCurrentViewHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 321 · function

```
FD3D12OnlineHeap * FD3D12DescriptorCache::GetCurrentViewHeap() const
```

AST · строки 321–321

```
321 Возвращает CurrentViewHeap
```

<a id="sym-1267068"></a>

## FD3D12DescriptorCache::GetCurrentSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 322 · function

```
FD3D12OnlineHeap * FD3D12DescriptorCache::GetCurrentSamplerHeap() const
```

AST · строки 322–322

```
322 Возвращает CurrentSamplerHeap
```

<a id="sym-1267069"></a>

## FD3D12DescriptorCache::GetLastSetViewHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 324 · function

```
ID3D12DescriptorHeap * FD3D12DescriptorCache::GetLastSetViewHeap() const
```

AST · строки 324–324

```
324 Возвращает LastSetViewHeap
```

<a id="sym-1267070"></a>

## FD3D12DescriptorCache::IsHeapSet

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 327 · function

```
bool FD3D12DescriptorCache::IsHeapSet(ID3D12DescriptorHeap * const pHeap) const
```

AST · строки 327–330

```
329 Возвращает (pHeap == LastSetViewHeap) || (pHeap == LastSetSamplerHeap)
```

<a id="sym-1267071"></a>

## FD3D12DescriptorCache::OpenCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 335 · prototype

```
void FD3D12DescriptorCache::OpenCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266973)

Комментарий исходника

```
Notify the descriptor cache every time you start recording a command list.
This sets descriptor heaps on the command list and indicates the current fence value which allows
us to avoid querying DX12 for that value thousands of times per frame, which can be costly.
```

<a id="sym-1267072"></a>

## FD3D12DescriptorCache::CloseCommandList

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 336 · prototype

```
void FD3D12DescriptorCache::CloseCommandList()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266974)

<a id="sym-1267073"></a>

## FD3D12DescriptorCache::SetVertexBuffers

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 341 · prototype

```
void FD3D12DescriptorCache::SetVertexBuffers(FD3D12VertexBufferCache & Cache)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266975)

<a id="sym-1267074"></a>

## FD3D12DescriptorCache::SetRenderTargets

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 342 · prototype

```
void FD3D12DescriptorCache::SetRenderTargets(FD3D12RenderTargetView ** RenderTargetViewArray,uint32 Count,FD3D12DepthStencilView * DepthStencilTarget)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266978)

<a id="sym-1267075"></a>

## FD3D12DescriptorCache::BuildUAVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 344 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildUAVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12UnorderedAccessViewCache & Cache,const UAVSlotMask & SlotsNeededMask,uint32 Count,uint32 & HeapSlot)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266976)

<a id="sym-1267076"></a>

## FD3D12DescriptorCache::BuildSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 345 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildSamplerTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12SamplerStateCache & Cache,const SamplerSlotMask & SlotsNeededMask,uint32 Count,uint32 & HeapSlot)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266979)

<a id="sym-1267077"></a>

## FD3D12DescriptorCache::BuildSRVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 346 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorCache::BuildSRVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ShaderResourceViewCache & Cache,const SRVSlotMask & SlotsNeededMask,uint32 Count,uint32 & HeapSlot)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266981)

<a id="sym-1267078"></a>

## FD3D12DescriptorCache::SetUAVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 348 · prototype

```
void FD3D12DescriptorCache::SetUAVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12UnorderedAccessViewCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266977)

<a id="sym-1267079"></a>

## FD3D12DescriptorCache::SetSamplerTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 349 · prototype

```
void FD3D12DescriptorCache::SetSamplerTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12SamplerStateCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266980)

<a id="sym-1267080"></a>

## FD3D12DescriptorCache::SetSRVTable

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 350 · prototype

```
void FD3D12DescriptorCache::SetSRVTable(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ShaderResourceViewCache & Cache,uint32 SlotsNeeded,const D3D12_GPU_DESCRIPTOR_HANDLE & BindDescriptor)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266982)

<a id="sym-1267081"></a>

## FD3D12DescriptorCache::SetConstantBufferViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 352 · prototype

```
void FD3D12DescriptorCache::SetConstantBufferViews(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ConstantBufferCache & Cache,CBVSlotMask SlotsNeededMask,uint32 Count,uint32 & HeapSlot)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266984)

<a id="sym-1267082"></a>

## FD3D12DescriptorCache::SetRootConstantBuffers

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 353 · prototype

```
void FD3D12DescriptorCache::SetRootConstantBuffers(EShaderFrequency ShaderStage,const FD3D12RootSignature * RootSignature,FD3D12ConstantBufferCache & Cache,CBVSlotMask SlotsNeededMask,FD3D12StateCache * StateCache)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266987)

<a id="sym-1267083"></a>

## FD3D12DescriptorCache::PrepareBindlessViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 355 · prototype

```
void FD3D12DescriptorCache::PrepareBindlessViews(EShaderFrequency ShaderStage,TConstArrayView<FD3D12ShaderResourceView * > SRVs,TConstArrayView<FD3D12UnorderedAccessView * > UAVs)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266983)

<a id="sym-1267084"></a>

## FD3D12DescriptorCache::HeapRolledOver

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 357 · prototype

```
bool FD3D12DescriptorCache::HeapRolledOver(ERHIDescriptorHeapType InHeapType)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266967)

<a id="sym-1267085"></a>

## FD3D12DescriptorCache::HeapLoopedAround

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 358 · prototype

```
void FD3D12DescriptorCache::HeapLoopedAround(ERHIDescriptorHeapType InHeapType)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266968)

<a id="sym-1267086"></a>

## FD3D12DescriptorCache::Init

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 359 · prototype

```
void FD3D12DescriptorCache::Init(uint32 InNumLocalViewDescriptors,uint32 InNumSamplerDescriptors)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266971)

<a id="sym-1267087"></a>

## FD3D12DescriptorCache::SwitchToContextLocalViewHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 361 · prototype

```
bool FD3D12DescriptorCache::SwitchToContextLocalViewHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266988)

<a id="sym-1267088"></a>

## FD3D12DescriptorCache::SwitchToContextLocalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 362 · prototype

```
bool FD3D12DescriptorCache::SwitchToContextLocalSamplerHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266989)

<a id="sym-1267089"></a>

## FD3D12DescriptorCache::SwitchToGlobalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 363 · prototype

```
void FD3D12DescriptorCache::SwitchToGlobalSamplerHeap()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266990)

<a id="sym-1267090"></a>

## FD3D12DescriptorCache::SetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 365 · prototype

```
void FD3D12DescriptorCache::SetExplicitDescriptorCache(FD3D12ExplicitDescriptorCache & ExplicitDescriptorCache)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266991)

<a id="sym-1267091"></a>

## FD3D12DescriptorCache::UnsetExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 366 · prototype

```
void FD3D12DescriptorCache::UnsetExplicitDescriptorCache()
```

[Разбор связанной реализации](symbols-1267.md#sym-1266992)

<a id="sym-1267092"></a>

## FD3D12DescriptorCache::UsingGlobalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 368 · function

```
bool FD3D12DescriptorCache::UsingGlobalSamplerHeap() const
```

AST · строки 368–371

```
370 Возвращает CurrentSamplerHeap != &LocalSamplerHeap
```

<a id="sym-1267093"></a>

## FD3D12DescriptorCache::GetLocalSamplerSet

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 373 · function

```
FD3D12SamplerSet & FD3D12DescriptorCache::GetLocalSamplerSet()
```

Границы Ctags · строки 373–376

```
375 Возвращает *LocalSamplerSet.Get()
```

<a id="sym-1267094"></a>

## FD3D12DescriptorCache::SetDescriptorHeaps

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 380 · prototype

```
bool FD3D12DescriptorCache::SetDescriptorHeaps(ED3D12SetDescriptorHeapsFlags Flags)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266972)

Комментарий исходника

```
Sets the current descriptor tables on the command list and marks any descriptor tables as dirty if necessary.
Returns true if one of the heaps actually changed, false otherwise.
```

<a id="sym-1267095"></a>

## FD3D12DescriptorCache::CouldUseBindless

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 384 · function

```
bool FD3D12DescriptorCache::CouldUseBindless() const
```

AST · строки 384–384

```
384 Возвращает bCouldUseBindless
```

<a id="sym-1267096"></a>

## FD3D12DescriptorCache::IsFullyBindless

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 385 · function

```
bool FD3D12DescriptorCache::IsFullyBindless() const
```

AST · строки 385–385

```
385 Возвращает bFullyBindless
```

<a id="sym-1267097"></a>

## FD3D12DescriptorCache::CouldUseBindless

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 387 · function

```
bool FD3D12DescriptorCache::CouldUseBindless() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 387–387

```
387 Возвращает false
```

<a id="sym-1267098"></a>

## FD3D12DescriptorCache::IsFullyBindless

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 388 · function

```
bool FD3D12DescriptorCache::IsFullyBindless() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 388–388

```
388 Возвращает false
```

<a id="sym-1267099"></a>

## FD3D12DescriptorCache::SetBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 392 · function

```
void FD3D12DescriptorCache::SetBindlessResourcesHeap(FD3D12DescriptorHeap * InHeap)
```

Выполняет присваивание BindlessResourcesHeap из InHeap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–395

```
394 Записывает в BindlessResourcesHeap значение InHeap
```

<a id="sym-1267100"></a>

## FD3D12DescriptorCache::SetBindlessSamplersHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 397 · function

```
void FD3D12DescriptorCache::SetBindlessSamplersHeap(FD3D12DescriptorHeap * InHeap)
```

Выполняет присваивание BindlessSamplersHeap из InHeap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 397–400

```
399 Записывает в BindlessSamplersHeap значение InHeap
```

<a id="sym-1267101"></a>

## FD3D12DescriptorCache::GetBindlessResourcesHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 402 · function

```
FD3D12DescriptorHeap * FD3D12DescriptorCache::GetBindlessResourcesHeap() const
```

AST · строки 402–405

```
404 Возвращает BindlessResourcesHeap
```

<a id="sym-1267102"></a>

## FD3D12DescriptorCache::IsUsingBindlessHeap

Source/Runtime/D3D12RHI/Private/D3D12DescriptorCache.h, строка 407 · function

```
bool FD3D12DescriptorCache::IsUsingBindlessHeap() const
```

AST · строки 407–410

```
409 Возвращает bLastSetHeapsBindless || bFullyBindless
```

<a id="sym-1267103"></a>

## GetViewFromDescriptorResource

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 10 · function

```
FD3D12View * GetViewFromDescriptorResource(const FRHIDescriptorResource & Resource,uint32 GpuIndex)
```

AST · строки 10–34

```
12 Выбор ветви — switch (Resource.Type)
14   Ветка FRHIDescriptorResource::EType::Texture
16     Объявляет — FD3D12Texture* D3D12Texture = FD3D12CommandContext::RetrieveTexture(static_cast<FRHITexture*>(Resource.Resource), GpuIndex);
17     Возвращает D3D12Texture->GetShaderResourceView()
19   Ветка FRHIDescriptorResource::EType::ResourceView
21     Объявляет — FRHIShaderResourceView* SRV = static_cast<FRHIShaderResourceView*>(Resource.Resource);
22     Объявляет — FD3D12ShaderResourceView_RHI* D3D12ShaderResourceView = FD3D12CommandContext::RetrieveObject<FD3D12ShaderResourceView_RHI>(SRV, GpuIndex);
23     Возвращает D3D12ShaderResourceView
25   Ветка FRHIDescriptorResource::EType::UnorderedAccessView
27     Объявляет — FRHIUnorderedAccessView* UAV = static_cast<FRHIUnorderedAccessView*>(Resource.Resource);
28     Объявляет — FD3D12UnorderedAccessView_RHI* D3D12UnorderedAccessView = FD3D12CommandContext::RetrieveObject<FD3D12UnorderedAccessView_RHI>(UAV, GpuIndex);
29     Возвращает D3D12UnorderedAccessView
33 Возвращает nullptr
```

<a id="sym-1267104"></a>

## FD3D12DescriptorRange::FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 36 · function

```
FD3D12DescriptorRange::FD3D12DescriptorRange(FD3D12Device * InParent)
```

AST · строки 36–41

```
37 Инициализирует — : FRHIDescriptorRange(FRHIDescriptorRangeDesc(), {}) , FD3D12DeviceChild(InParent) , Allocation(0, 0)
40 Пустое тело функции.
```

<a id="sym-1267105"></a>

## FD3D12DescriptorRange::FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 43 · function

```
FD3D12DescriptorRange::FD3D12DescriptorRange(FD3D12Device * InParent,const FRHIDescriptorRangeDesc & InDesc,TConstArrayView<FRHIDescriptorResource> InResources,FRHIDescriptorAllocation InAllocation)
```

AST · строки 43–48

```
44 Инициализирует — : FRHIDescriptorRange(InDesc, InResources) , FD3D12DeviceChild(InParent) , Allocation(InAllocation)
47 Пустое тело функции.
```

<a id="sym-1267106"></a>

## FD3D12DescriptorRange::~FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 50 · function

```
FD3D12DescriptorRange::~FD3D12DescriptorRange()
```

AST · строки 50–57

```
52 Если (Allocation.Count > 0)
55   Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(Allocation, GetDesc().TypeMask, GetParentDevice())
```

<a id="sym-1267107"></a>

## FD3D12DescriptorRange::GetShaderData

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 59 · function

```
FRHIDescriptorRangeShaderData FD3D12DescriptorRange::GetShaderData() const
```

AST · строки 59–65

```
61 Объявляет — FRHIDescriptorRangeShaderData ShaderData{};
62 Записывает в ShaderData.StartIndex значение Allocation.StartIndex
63 Записывает в ShaderData.Count значение Allocation.Count
64 Возвращает ShaderData
```

<a id="sym-1267108"></a>

## FD3D12DescriptorRange::InitializeResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 67 · function

```
void FD3D12DescriptorRange::InitializeResources(TConstArrayView<FRHIDescriptorResource> InResources)
```

AST · строки 67–96

```
69 Объявляет — const ERHIDescriptorTypeMask DescriptorTypeMask = GetDesc().TypeMask;
71 Объявляет — FD3D12Device* Device = GetParentDevice();
72 Объявляет — const uint32 GpuIndex = Device->GetGPUIndex();
74 Объявляет — FD3D12BindlessDescriptorManager& Manager = Device->GetBindlessDescriptorManager();
76 Объявляет — const int32 NumResources = FMath::Min(InResources.Num(), (int32)GetDesc().Count);
78 Цикл — for (int32 Index = 0; Index < NumResources; Index++)
80   Объявляет — const FRHIDescriptorResource& Resource = InResources[Index];
82   Если (const FD3D12View* View = GetViewFromDescriptorResource(Resource, GpuIndex))
84     Вызывает checkf(EnumHasAllFlags(DescriptorTypeMask, View->GetBindlessHandle().GetTypeMask()), TEXT("View descriptor type %s is not compatible with descriptor range type mask %s."), GetDescriptorTypeString(View->GetBindlessHandle().GetType()), *GetDescriptorMaskString(DescriptorTypeMask))
89     Объявляет — const FRHIDescriptorHandle UpdateHandle(View->GetBindlessHandle().GetType(), Allocation.StartIndex + Index);
90     Вызывает Manager.InitializeDescriptor(UpdateHandle, View)
95 Вызывает PopulateResidencyViews()
```

<a id="sym-1267109"></a>

## FD3D12DescriptorRange::UpdateResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 98 · function

```
void FD3D12DescriptorRange::UpdateResources(const FRHIContextArray & Contexts,uint32 FirstResourceIndex,TConstArrayView<FRHIDescriptorResource> NewResources)
```

AST · строки 98–130

```
100 Объявляет — const ERHIDescriptorTypeMask DescriptorTypeMask = GetDesc().TypeMask;
102 Объявляет — FD3D12Device* Device = GetParentDevice();
103 Объявляет — const uint32 GpuIndex = Device->GetGPUIndex();
105 Объявляет — FD3D12BindlessDescriptorManager& Manager = Device->GetBindlessDescriptorManager();
107 Цикл — for (int32 Index = 0; Index < NewResources.Num(); Index++)
109   Объявляет — const int32 InternalIndex = FirstResourceIndex + Index;
110   Если (InternalIndex < (int32)GetDesc().Count)
112     Объявляет — const FRHIDescriptorResource& Resource = NewResources[Index];
113     Вызывает UpdateResource(FirstResourceIndex + Index, Resource)
115     Если (const FD3D12View* View = GetViewFromDescriptorResource(Resource, GpuIndex))
117       Вызывает checkf(EnumHasAllFlags(DescriptorTypeMask, View->GetBindlessHandle().GetTypeMask()), TEXT("View descriptor type %s is not compatible with descriptor range type mask %s."), GetDescriptorTypeString(View->GetBindlessHandle().GetType()), *GetDescriptorMaskString(DescriptorTypeMask))
122       Объявляет — const FRHIDescriptorHandle UpdateHandle(View->GetBindlessHandle().GetType(), Allocation.StartIndex + InternalIndex);
123       Вызывает Manager.UpdateDescriptor(Contexts, UpdateHandle, View)
129 Вызывает PopulateResidencyViews()
```

<a id="sym-1267110"></a>

## FD3D12DescriptorRange::PopulateResidencyViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 132 · function

```
void FD3D12DescriptorRange::PopulateResidencyViews()
```

AST · строки 132–161

```
134 Вызывает AllSrvs.Reset()
135 Вызывает AllUavs.Reset()
137 Объявляет — const uint32 GpuIndex = GetParentDevice()->GetGPUIndex();
139 Цикл — for (int32 Index = 0; Index < Resources.Num(); Index++)
141   Объявляет — FRHIResource* Resource = Resources[Index].GetReference();
142   Если (!Resource)
144     Переходит к следующей итерации — continue;
147   Объявляет — const FRHIDescriptorResource DescriptorResource(ResourceTypes[Index], Resource);
149   Если (FD3D12View* View = GetViewFromDescriptorResource(DescriptorResource, GpuIndex))
151     Если (ResourceTypes[Index] == FRHIDescriptorResource::EType::UnorderedAccessView)
153       Вызывает AllUavs.AddUnique(static_cast<FD3D12UnorderedAccessView*>(View))
155     Иначе
157       Вызывает AllSrvs.AddUnique(static_cast<FD3D12ShaderResourceView*>(View))
```

<a id="sym-1267111"></a>

## FD3D12DynamicRHI::RHICreateDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 163 · function

```
FDescriptorRangeRHIRef FD3D12DynamicRHI::RHICreateDescriptorRange(FRHICommandListBase & RHICmdList,const FRHIDescriptorRangeDesc & Desc,TConstArrayView<FRHIDescriptorResource> InitialResources)
```

AST · строки 163–189

```
165 Объявляет — FD3D12DescriptorRange* DescriptorRange = GetAdapter().CreateLinkedObject<FD3D12DescriptorRange>(FRHIGPUMask::All(), [&Desc, &InitialResources](FD3D12Device* Device, FRHIDescriptorRange* FirstLinkedObject) { if (TOptional<FRHIDescriptorAllocation> Allocation = Device->GetBindlessDescriptorAllocator().AllocateDescriptors(Desc.TypeMask, Desc.Count)) { return new FD3D12DescriptorRange(Device, Desc, InitialResources, *Allocation); } return new FD3D12DescriptorRange(Device); });
177 Объявляет — TConstArrayView<FRHIDescriptorResource> InitialResourcesCmd = RHICmdList.IsTopOfPipe() ? RHICmdList.AllocArray(InitialResources) : InitialResources;
179 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("RHICreateDescriptorRange"), [DescriptorRange, InitialResources = MoveTemp(InitialResourcesCmd)](const FRHIContextArray& Contexts) { for (FD3D12DescriptorRange::FLinkedObjectIterator RangeIt(DescriptorRange); RangeIt; ++RangeIt) { RangeIt->InitializeResources(InitialResources); } })
188 Возвращает DescriptorRange
```

<a id="sym-1267112"></a>

## FD3D12DynamicRHI::RHICreateDescriptorRange::__anonc143498d0102

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 167 · function

```
FD3D12DynamicRHI::RHICreateDescriptorRange::__anonc143498d0102(FD3D12Device* Device, FRHIDescriptorRange* FirstLinkedObject)
```

Лямбда AST · строки 167–174

```
166 Захват лямбды — [&Desc, &InitialResources]
168 Если (TOptional<FRHIDescriptorAllocation> Allocation = Device->GetBindlessDescriptorAllocator().AllocateDescriptors(Desc.TypeMask, Desc.Count))
170   Возвращает new FD3D12DescriptorRange(Device, Desc, InitialResources, *Allocation)
173 Возвращает new FD3D12DescriptorRange(Device)
```

<a id="sym-1267113"></a>

## FD3D12DynamicRHI::RHICreateDescriptorRange::__anonc143498d0202

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 181 · function

```
FD3D12DynamicRHI::RHICreateDescriptorRange::__anonc143498d0202(const FRHIContextArray& Contexts)
```

Лямбда AST · строки 181–186

```
180 Захват лямбды — [DescriptorRange, InitialResources = MoveTemp(InitialResourcesCmd)]
182 Цикл — for (FD3D12DescriptorRange::FLinkedObjectIterator RangeIt(DescriptorRange); RangeIt; ++RangeIt)
184   Вызывает RangeIt->InitializeResources(InitialResources)
```

<a id="sym-1267114"></a>

## FD3D12DynamicRHI::RHIUpdateDescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 191 · function

```
void FD3D12DynamicRHI::RHIUpdateDescriptorRange(FRHICommandListBase & RHICmdList,FRHIDescriptorRange * InDescriptorRange,uint32 FirstResourceIndex,TConstArrayView<FRHIDescriptorResource> InNewResources)
```

AST · строки 191–210

```
193 Объявляет — FD3D12DescriptorRange* DescriptorRange = ResourceCast(InDescriptorRange);
195 Если (FirstResourceIndex < DescriptorRange->GetDesc().Count)
198   Объявляет — TConstArrayView<FRHIDescriptorResource> NewResources = InNewResources.Left(DescriptorRange->GetDesc().Count - FirstResourceIndex);
199   Объявляет — TConstArrayView<FRHIDescriptorResource> NewResourcesCmd = RHICmdList.IsTopOfPipe() ? RHICmdList.AllocArray(NewResources) : NewResources;
201   Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("RHIUpdateDescriptorRange"), [DescriptorRange, FirstResourceIndex, NewResources = MoveTemp(NewResourcesCmd)](const FRHIContextArray& Contexts) { for (FD3D12DescriptorRange::FLinkedObjectIterator RangeIt(DescriptorRange); RangeIt; ++RangeIt) { RangeIt->UpdateResources(Contexts, FirstResourceIndex, NewResources); } })
```

<a id="sym-1267115"></a>

## FD3D12DynamicRHI::RHIUpdateDescriptorRange::__anonc143498d0302

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.cpp, строка 203 · function

```
FD3D12DynamicRHI::RHIUpdateDescriptorRange::__anonc143498d0302(const FRHIContextArray& Contexts)
```

Лямбда AST · строки 203–208

```
202 Захват лямбды — [DescriptorRange, FirstResourceIndex, NewResources = MoveTemp(NewResourcesCmd)]
204 Цикл — for (FD3D12DescriptorRange::FLinkedObjectIterator RangeIt(DescriptorRange); RangeIt; ++RangeIt)
206   Вызывает RangeIt->UpdateResources(Contexts, FirstResourceIndex, NewResources)
```

<a id="sym-1267116"></a>

## FD3D12DescriptorRange::FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 16 · prototype

```
FD3D12DescriptorRange::FD3D12DescriptorRange(FD3D12Device * InParent)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267104)

Комментарий исходника

```
Constructs an invalid/empty descriptor range. Used as a fallback when allocation fails.
```

<a id="sym-1267117"></a>

## FD3D12DescriptorRange::FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 17 · prototype

```
FD3D12DescriptorRange::FD3D12DescriptorRange(FD3D12Device * InParent,const FRHIDescriptorRangeDesc & InDesc,TConstArrayView<FRHIDescriptorResource> InResources,FRHIDescriptorAllocation Allocation)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267105)

<a id="sym-1267118"></a>

## FD3D12DescriptorRange::~FD3D12DescriptorRange

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 18 · prototype

```
FD3D12DescriptorRange::~FD3D12DescriptorRange()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267106)

<a id="sym-1267119"></a>

## FD3D12DescriptorRange::GetShaderData

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 20 · prototype

```
FRHIDescriptorRangeShaderData FD3D12DescriptorRange::GetShaderData() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267107)

<a id="sym-1267120"></a>

## FD3D12DescriptorRange::InitializeResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 22 · prototype

```
void FD3D12DescriptorRange::InitializeResources(TConstArrayView<FRHIDescriptorResource> InResources)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267108)

<a id="sym-1267121"></a>

## FD3D12DescriptorRange::UpdateResources

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 23 · prototype

```
void FD3D12DescriptorRange::UpdateResources(const FRHIContextArray & Contexts,uint32 FirstResourceIndex,TConstArrayView<FRHIDescriptorResource> NewResources)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267109)

<a id="sym-1267122"></a>

## FD3D12DescriptorRange::PopulateResidencyViews

Source/Runtime/D3D12RHI/Private/D3D12DescriptorRange.h, строка 26 · prototype

```
void FD3D12DescriptorRange::PopulateResidencyViews()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267110)

Комментарий исходника

```
Rebuilds the cached AllSrvs/AllUavs arrays from the current resource list.
```

<a id="sym-1267123"></a>

## UE::D3D12Descriptors::CopyDescriptor

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 8 · function

```
void UE::D3D12Descriptors::CopyDescriptor(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorIndex DstIndex,D3D12_CPU_DESCRIPTOR_HANDLE SrcCpuHandle)
```

Границы Ctags · строки 8–14

```
10 Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE DestCpuHandle = TargetHeap->GetCPUSlotHandle(DstIndex);
11 Объявляет — const D3D12_DESCRIPTOR_HEAP_TYPE D3DHeapType = Translate(TargetHeap->GetType());
13 Вызывает Device->GetDevice()->CopyDescriptorsSimple(1, DestCpuHandle, SrcCpuHandle, D3DHeapType)
```

<a id="sym-1267124"></a>

## UE::D3D12Descriptors::CopyDescriptor

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 16 · function

```
void UE::D3D12Descriptors::CopyDescriptor(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FRHIDescriptorHandle DstHandle,D3D12_CPU_DESCRIPTOR_HANDLE SrcCpuHandle)
```

Границы Ctags · строки 16–23

```
18 Если (DstHandle.IsValid())
20   Вызывает checkSlow(Translate(TargetHeap->GetType()) == Translate(DstHandle.GetType()))
21   Вызывает CopyDescriptor(Device, TargetHeap, DstHandle.GetIndex(), SrcCpuHandle)
```

<a id="sym-1267125"></a>

## UE::D3D12Descriptors::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 25 · function

```
void UE::D3D12Descriptors::CopyDescriptors(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorHeap * SourceHeap,uint32 FirstDescriptor,uint32 NumDescriptors)
```

Границы Ctags · строки 25–41

```
28 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CopyDescriptors HeapToHeap")
31 Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE TargetStart = TargetHeap->GetCPUSlotHandle(FirstDescriptor);
32 Объявляет — const D3D12_CPU_DESCRIPTOR_HANDLE SourceStart = SourceHeap->GetCPUSlotHandle(FirstDescriptor);
33 Объявляет — const D3D12_DESCRIPTOR_HEAP_TYPE D3DHeapType = Translate(TargetHeap->GetType());
35 Вызывает Device->GetDevice()->CopyDescriptorsSimple( NumDescriptors, TargetStart, SourceStart, D3DHeapType )
```

<a id="sym-1267126"></a>

## UE::D3D12Descriptors::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 43 · function

```
void UE::D3D12Descriptors::CopyDescriptors(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorHeap * SourceHeap,TConstArrayView<FD3D12DescriptorIndex> Indices)
```

Границы Ctags · строки 43–72

```
46 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("CopyDescriptors HeapToHeap Scattered")
49 Объявляет — const int32 NumDescriptors = Indices.Num();
50 Объявляет — const D3D12_DESCRIPTOR_HEAP_TYPE D3DHeapType = Translate(TargetHeap->GetType());
52 Объявляет — TArray<D3D12_CPU_DESCRIPTOR_HANDLE> DstDescriptors;
53 Объявляет — TArray<D3D12_CPU_DESCRIPTOR_HANDLE> SrcDescriptors;
54 Объявляет — TArray<UINT> CopyCounts;
56 Вызывает DstDescriptors.SetNumUninitialized(NumDescriptors)
57 Вызывает SrcDescriptors.SetNumUninitialized(NumDescriptors)
58 Вызывает CopyCounts.SetNumUninitialized(NumDescriptors)
60 Цикл — for (int32 Index = 0; Index < NumDescriptors; Index++)
62   Записывает в DstDescriptors[Index] значение TargetHeap->GetCPUSlotHandle(Indices[Index])
63   Записывает в SrcDescriptors[Index] значение SourceHeap->GetCPUSlotHandle(Indices[Index])
64   Записывает в CopyCounts[Index] значение 1
67 Вызывает Device->GetDevice()->CopyDescriptors( NumDescriptors, DstDescriptors.GetData(), CopyCounts.GetData(), NumDescriptors, SrcDescriptors.GetData(), CopyCounts.GetData(), D3DHeapType )
```

<a id="sym-1267127"></a>

## UE::D3D12Descriptors::CreateOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 74 · function

```
FD3D12OfflineDescriptor UE::D3D12Descriptors::CreateOfflineCopy(FD3D12Device * Device,D3D12_CPU_DESCRIPTOR_HANDLE InDescriptor,ERHIDescriptorHeapType InType)
```

Границы Ctags · строки 74–83

```
76 Объявляет — FD3D12OfflineDescriptor NewDescriptor = Device->GetOfflineDescriptorManager(InType).AllocateHeapSlot();
78 Вызывает Device->GetDevice()->CopyDescriptorsSimple(1, NewDescriptor, InDescriptor, Translate(InType))
80 Вызывает NewDescriptor.IncrementVersion()
82 Возвращает NewDescriptor
```

<a id="sym-1267128"></a>

## UE::D3D12Descriptors::CreateOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 85 · function

```
FD3D12OfflineDescriptor UE::D3D12Descriptors::CreateOfflineCopy(FD3D12Device * Device,FD3D12DescriptorHeap * InHeap,FRHIDescriptorHandle InHandle)
```

Границы Ctags · строки 85–89

```
87 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE SourceDescriptor = InHeap->GetCPUSlotHandle(InHandle.GetIndex());
88 Возвращает UE::D3D12Descriptors::CreateOfflineCopy(Device, SourceDescriptor, InHeap->GetType())
```

<a id="sym-1267129"></a>

## UE::D3D12Descriptors::FreeOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 91 · function

```
void UE::D3D12Descriptors::FreeOfflineCopy(FD3D12Device * Device,FD3D12OfflineDescriptor & InDescriptor,ERHIDescriptorHeapType InType)
```

Границы Ctags · строки 91–94

```
93 Вызывает Device->GetOfflineDescriptorManager(InType).FreeHeapSlot(InDescriptor)
```

<a id="sym-1267130"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 99 · function

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12Device * InDevice,TRefCountPtr<ID3D12DescriptorHeap> && InHeap,uint32 InNumDescriptors,ERHIDescriptorHeapType InType,ED3D12DescriptorHeapFlags InFlags,bool bInIsGlobal)
```

AST · строки 99–123

```
100 Инициализирует — : FD3D12DeviceChild(InDevice) , Heap(Forward<TRefCountPtr<ID3D12DescriptorHeap>>(InHeap)) , CpuBase(Heap->GetCPUDescriptorHandleForHeapStart()) , GpuBase(EnumHasAnyFlags(InFlags, ED3D12DescriptorHeapFlags::GpuVisible) ? Heap->GetGPUDescriptorHandleForHeapStart() : D3D12_GPU_DESCRIPTOR_HANDLE{}) , Offset(0) , NumDescriptors(InNumDescriptors) , DescriptorSize(InDevice->GetDevice()->GetDescriptorHandleIncrementSize(Translate(InType))) , Type(InType) , Flags(InFlags) , bIsGlobal(bInIsGlobal) , bIsSuballocation(false)
112 Ветка препроцессора — #if STATS
113   Объявляет — const size_t MemorySize = DescriptorSize * NumDescriptors;
114   Если (Type == ERHIDescriptorHeapType::Standard)
116     Вызывает INC_MEMORY_STAT_BY(STAT_BindlessResourceHeapMemory, MemorySize)
118   Иначе
118     Если (Type == ERHIDescriptorHeapType::Sampler)
120       Вызывает INC_MEMORY_STAT_BY(STAT_BindlessSamplerHeapMemory, MemorySize)
```

<a id="sym-1267131"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 125 · function

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12DescriptorHeap * SubAllocateSourceHeap,uint32 InOffset,uint32 InNumDescriptors)
```

AST · строки 125–138

```
126 Инициализирует — : FD3D12DeviceChild(SubAllocateSourceHeap->GetParentDevice()) , Heap(SubAllocateSourceHeap->Heap) , CpuBase(SubAllocateSourceHeap->CpuBase, InOffset, SubAllocateSourceHeap->DescriptorSize) , GpuBase(SubAllocateSourceHeap->GpuBase, InOffset, SubAllocateSourceHeap->DescriptorSize) , Offset(InOffset) , NumDescriptors(InNumDescriptors) , DescriptorSize(SubAllocateSourceHeap->DescriptorSize) , Type(SubAllocateSourceHeap->GetType()) , Flags(SubAllocateSourceHeap->GetFlags()) , bIsGlobal(SubAllocateSourceHeap->IsGlobal()) , bIsSuballocation(true)
137 Пустое тело функции.
```

<a id="sym-1267132"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 140 · function

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12DescriptorManager * InManager,uint32 InOffset,uint32 InNumDescriptors)
```

AST · строки 140–144

```
141 Инициализирует — : FD3D12DescriptorHeap(InManager->GetHeap(), InOffset, InNumDescriptors)
143 Записывает в Manager значение InManager
```

<a id="sym-1267133"></a>

## FD3D12DescriptorHeap::~FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 146 · function

```
FD3D12DescriptorHeap::~FD3D12DescriptorHeap()
```

AST · строки 146–172

```
148 Если (Manager)
150   Вызывает Manager->FreeSubheap(this)
153 Если (CanBePooled())
155   Вызывает GetParentDevice()->GetDescriptorHeapManager().AddHeapToPool(MoveTemp(Heap), GetType(), GetNumDescriptors(), GetFlags())
158 Ветка препроцессора — #if STATS
159   Если (!bIsSuballocation)
161     Объявляет — const size_t MemorySize = DescriptorSize * NumDescriptors;
162     Если (Type == ERHIDescriptorHeapType::Standard)
164       Вызывает DEC_MEMORY_STAT_BY(STAT_BindlessResourceHeapMemory, MemorySize)
166     Иначе
166       Если (Type == ERHIDescriptorHeapType::Sampler)
168         Вызывает DEC_MEMORY_STAT_BY(STAT_BindlessSamplerHeapMemory, MemorySize)
```

<a id="sym-1267134"></a>

## FD3D12DescriptorManager::FD3D12DescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 177 · function

```
FD3D12DescriptorManager::FD3D12DescriptorManager(FD3D12Device * Device,FD3D12DescriptorHeap * InHeap,TConstArrayView<TStatId> InStats)
```

AST · строки 177–182

```
178 Инициализирует — : FD3D12DeviceChild(Device) , FRHIHeapDescriptorAllocator(InHeap->GetDescriptorTypeMask(), InHeap->GetNumDescriptors(), InStats) , Heap(InHeap)
181 Пустое тело функции.
```

<a id="sym-1267135"></a>

## FD3D12DescriptorManager::~FD3D12DescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 184 · prototype

```
FD3D12DescriptorManager::~FD3D12DescriptorManager()
```

Явное объявление · строки 184–184

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267136"></a>

## FD3D12DescriptorManager::AllocateSubheap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 186 · function

```
FD3D12DescriptorHeap * FD3D12DescriptorManager::AllocateSubheap(uint32 InNumDescriptors)
```

AST · строки 186–194

```
188 Если (TOptional<FRHIDescriptorAllocation> Allocation = Allocate(InNumDescriptors))
190   Возвращает new FD3D12DescriptorHeap(this, Allocation->StartIndex, Allocation->Count)
193 Возвращает nullptr
```

<a id="sym-1267137"></a>

## FD3D12DescriptorManager::FreeSubheap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 196 · function

```
void FD3D12DescriptorManager::FreeSubheap(FD3D12DescriptorHeap * InHeap)
```

AST · строки 196–199

```
198 Вызывает Free(FRHIDescriptorAllocation(InHeap->GetOffset(), InHeap->GetNumDescriptors()))
```

<a id="sym-1267138"></a>

## FD3D12OnlineDescriptorManager::FD3D12OnlineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 204 · function

```
FD3D12OnlineDescriptorManager::FD3D12OnlineDescriptorManager(FD3D12Device * Device)
```

AST · строки 204–207

```
205 Инициализирует — : FD3D12DeviceChild(Device)
206 Пустое тело функции.
```

<a id="sym-1267139"></a>

## FD3D12OnlineDescriptorManager::~FD3D12OnlineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 209 · function

```
FD3D12OnlineDescriptorManager::~FD3D12OnlineDescriptorManager()
```

AST · строки 209–215

```
211 Перебор — for (const FD3D12DescriptorHeapPtr& Heap : Heaps)
213   Вызывает checkf(!Heap, TEXT("FD3D12OnlineDescriptorManager destroyed without CleanupResources being called."))
```

<a id="sym-1267140"></a>

## FD3D12OnlineDescriptorManager::Init

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 218 · function

```
void FD3D12OnlineDescriptorManager::Init(uint32 InTotalSize,uint32 InBlockSize,bool bBindlessResources)
```

AST с фрагментами · строки 218–271

```
220 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
221   Если (bBindlessResources)
223     Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
224       Записывает в Heaps значение GetParentDevice()->GetBindlessDescriptorManager().AllocateResourceHeapsForAllPipelines(InTotalSize)
225       Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
227         Если (Heaps[Pipeline])
229           Вызывает INC_DWORD_STAT(STAT_NumViewOnlineDescriptorHeaps)
230           Вызывает INC_MEMORY_STAT_BY(STAT_ViewOnlineDescriptorHeapMemory, Heaps[Pipeline]->GetMemorySize())
233       Ветка препроцессора — #else
235         Завершает вызов без значения
238   Фрагмент с неоднозначным синтаксисом — else
241 Объявляет — FD3D12DescriptorHeapPtr Heap = GetParentDevice()->GetDescriptorHeapManager().AllocateHeap( TEXT("Device Global - Online View Heap"), ERHIDescriptorHeapType::Standard, InTotalSize, ED3D12DescriptorHeapFlags::GpuVisible);
247 Вызывает INC_DWORD_STAT(STAT_NumViewOnlineDescriptorHeaps)
248 Вызывает INC_MEMORY_STAT_BY(STAT_ViewOnlineDescriptorHeapMemory, Heap->GetMemorySize())
250 Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
252   Записывает в Heaps[Pipeline] значение Heap
257 Вызывает INC_DWORD_STAT_BY(STAT_GlobalViewHeapFreeDescriptors, InTotalSize)
260 Объявляет — uint32 BlockCount = InTotalSize / InBlockSize;
263 Объявляет — uint32 CurrentBaseSlot = 0;
264 Цикл — for (uint32 BlockIndex = 0; BlockIndex < BlockCount; ++BlockIndex)
267   Объявляет — uint32 ActualBlockSize = (BlockIndex == (BlockCount - 1)) ? InTotalSize - CurrentBaseSlot : InBlockSize;
268   Вызывает FreeBlocks.Enqueue(new FD3D12OnlineDescriptorBlock(CurrentBaseSlot, ActualBlockSize))
269   Обновляет CurrentBaseSlot операцией += с ActualBlockSize
```

<a id="sym-1267141"></a>

## FD3D12OnlineDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 273 · function

```
void FD3D12OnlineDescriptorManager::CleanupResources()
```

AST · строки 273–279

```
275 Перебор — for (FD3D12DescriptorHeapPtr& Heap : Heaps)
277   Вызывает Heap.SafeRelease()
```

<a id="sym-1267142"></a>

## FD3D12OnlineDescriptorManager::AllocateHeapBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 282 · function

```
FD3D12OnlineDescriptorBlock * FD3D12OnlineDescriptorManager::AllocateHeapBlock()
```

AST · строки 282–301

```
284 Вызывает SCOPED_NAMED_EVENT(FD3D12OnlineViewHeap_AllocateHeapBlock, FColor::Silver)
286 Объявляет — FScopeLock Lock(&CriticalSection);
289 Объявляет — FD3D12OnlineDescriptorBlock* Result = nullptr;
290 Вызывает FreeBlocks.Dequeue(Result)
292 Если (Result)
295   Вызывает INC_DWORD_STAT(STAT_GlobalViewHeapBlockAllocations)
296   Вызывает DEC_DWORD_STAT_BY(STAT_GlobalViewHeapFreeDescriptors, Result->Size)
297   Вызывает INC_DWORD_STAT_BY(STAT_GlobalViewHeapReservedDescriptors, Result->Size)
300 Возвращает Result
```

<a id="sym-1267143"></a>

## FD3D12OnlineDescriptorManager::FreeHeapBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 304 · function

```
void FD3D12OnlineDescriptorManager::FreeHeapBlock(FD3D12OnlineDescriptorBlock * InHeapBlock)
```

AST · строки 304–312

```
307 Вызывает DEC_DWORD_STAT_BY(STAT_GlobalViewHeapReservedDescriptors, InHeapBlock->Size)
308 Вызывает INC_DWORD_STAT_BY(STAT_GlobalViewHeapUsedDescriptors, InHeapBlock->SizeUsed)
309 Вызывает INC_DWORD_STAT_BY(STAT_GlobalViewHeapWastedDescriptors, InHeapBlock->Size - InHeapBlock->SizeUsed)
311 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(InHeapBlock, this)
```

<a id="sym-1267144"></a>

## FD3D12OnlineDescriptorManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 315 · function

```
void FD3D12OnlineDescriptorManager::Recycle(FD3D12OnlineDescriptorBlock * Block)
```

AST · строки 315–326

```
317 Объявляет — FScopeLock Lock(&CriticalSection);
320 Вызывает DEC_DWORD_STAT_BY(STAT_GlobalViewHeapUsedDescriptors, Block->SizeUsed)
321 Вызывает DEC_DWORD_STAT_BY(STAT_GlobalViewHeapWastedDescriptors, Block->Size - Block->SizeUsed)
322 Вызывает INC_DWORD_STAT_BY(STAT_GlobalViewHeapFreeDescriptors, Block->Size)
324 Записывает в Block->SizeUsed значение 0
325 Вызывает FreeBlocks.Enqueue(Block)
```

<a id="sym-1267145"></a>

## GetOfflineDescriptorHeapDefaultSize

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 331 · function

```
uint32 GetOfflineDescriptorHeapDefaultSize(ERHIDescriptorHeapType InHeapType)
```

AST · строки 331–345

```
333 Выбор ветви — switch (InHeapType)
335   Ветка default
335     Вызывает checkNoEntry()
336   Ветка препроцессора — #if D3D12RHI_USE_CONSTANT_BUFFER_VIEWS
337     Ветка ERHIDescriptorHeapType::Standard
337       Возвращает 4096
338     Ветка препроцессора — #else
339       Ветка ERHIDescriptorHeapType::Standard
339         Возвращает 2048
341   Ветка ERHIDescriptorHeapType::RenderTarget
341     Возвращает 256
342   Ветка ERHIDescriptorHeapType::DepthStencil
342     Возвращает 256
343   Ветка ERHIDescriptorHeapType::Sampler
343     Возвращает 128
```

<a id="sym-1267146"></a>

## FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 347 · function

```
FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager(FD3D12Device * InDevice,ERHIDescriptorHeapType InHeapType)
```

AST · строки 347–353

```
348 Инициализирует — : FD3D12DeviceChild(InDevice) , HeapType(InHeapType)
351 Записывает в DescriptorSize значение GetParentDevice()->GetDevice()->GetDescriptorHandleIncrementSize(Translate(InHeapType))
352 Записывает в NumDescriptorsPerHeap значение GetOfflineDescriptorHeapDefaultSize(InHeapType)
```

<a id="sym-1267147"></a>

## FD3D12OfflineDescriptorManager::~FD3D12OfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 355 · prototype

```
FD3D12OfflineDescriptorManager::~FD3D12OfflineDescriptorManager()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267148"></a>

## FD3D12OfflineDescriptorManager::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 357 · function

```
void FD3D12OfflineDescriptorManager::AllocateHeap()
```

AST · строки 357–375

```
359 Вызывает checkf(NumDescriptorsPerHeap != 0, TEXT("Init() needs to be called before allocating heaps."))
360 Объявляет — TRefCountPtr<FD3D12DescriptorHeap> Heap = GetParentDevice()->GetDescriptorHeapManager().AllocateHeap( TEXT("FD3D12OfflineDescriptorManager"), HeapType, NumDescriptorsPerHeap, ED3D12DescriptorHeapFlags::None );
367 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE HeapBase = Heap->GetCPUSlotHandle(0);
368 Вызывает check(HeapBase.ptr != 0)
371 Объявляет — const uint32 NewHeapIndex = Heaps.Num();
373 Вызывает Heaps.Emplace(Heap, HeapBase, NumDescriptorsPerHeap * DescriptorSize)
374 Вызывает FreeHeaps.AddTail(NewHeapIndex)
```

<a id="sym-1267149"></a>

## FD3D12OfflineDescriptorManager::AllocateHeapSlot

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 377 · function

```
FD3D12OfflineDescriptor FD3D12OfflineDescriptorManager::AllocateHeapSlot()
```

AST · строки 377–409

```
379 Объявляет — FScopeLock Lock(&CriticalSection);
380 Объявляет — FD3D12OfflineDescriptor Result;
382 Если (FreeHeaps.Num() == 0)
384   Вызывает AllocateHeap()
387 Вызывает check(FreeHeaps.Num() != 0)
389 Объявляет — auto Head = FreeHeaps.GetHead();
390 Записывает в Result.HeapIndex значение Head->GetValue()
392 Объявляет — FD3D12OfflineHeapEntry& HeapEntry = Heaps[Result.HeapIndex];
393 Вызывает check(0 != HeapEntry.FreeList.Num())
394 Объявляет — FD3D12OfflineHeapFreeRange& Range = HeapEntry.FreeList.GetHead()->GetValue();
396 Записывает в Result.ptr значение Range.Start
397 Обновляет Range.Start операцией += с DescriptorSize
399 Если (Range.Start == Range.End)
401   Вызывает HeapEntry.FreeList.RemoveNode(HeapEntry.FreeList.GetHead())
402   Если (HeapEntry.FreeList.Num() == 0)
404     Вызывает FreeHeaps.RemoveNode(Head)
408 Возвращает Result
```

<a id="sym-1267150"></a>

## FD3D12OfflineDescriptorManager::FreeHeapSlot

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 411 · function

```
void FD3D12OfflineDescriptorManager::FreeHeapSlot(FD3D12OfflineDescriptor & Descriptor)
```

AST · строки 411–456

```
413 Объявляет — FScopeLock Lock(&CriticalSection);
414 Объявляет — FD3D12OfflineHeapEntry& HeapEntry = Heaps[Descriptor.HeapIndex];
416 Объявляет — const FD3D12OfflineHeapFreeRange NewRange{ Descriptor.ptr, Descriptor.ptr + DescriptorSize };
418 Объявляет — bool bFound = false;
419 Цикл — for (auto Node = HeapEntry.FreeList.GetHead(); Node != nullptr && !bFound; Node = Node->GetNextNode())
423   Объявляет — FD3D12OfflineHeapFreeRange& Range = Node->GetValue();
424   Вызывает check(Range.Start < Range.End)
425   Если (Range.Start == Descriptor.ptr + DescriptorSize)
427     Записывает в Range.Start значение Descriptor.ptr
428     Записывает в bFound значение true
430   Иначе
430     Если (Range.End == Descriptor.ptr)
432       Обновляет Range.End операцией += с DescriptorSize
433       Записывает в bFound значение true
435     Иначе
437       Вызывает check(Range.End < Descriptor.ptr || Range.Start > Descriptor.ptr)
438       Если (Range.Start > Descriptor.ptr)
440         Вызывает HeapEntry.FreeList.InsertNode(NewRange, Node)
441         Записывает в bFound значение true
446 Если (!bFound)
448   Если (HeapEntry.FreeList.Num() == 0)
450     Вызывает FreeHeaps.AddTail(Descriptor.HeapIndex)
452   Вызывает HeapEntry.FreeList.AddTail(NewRange)
455 Записывает в Descriptor значение {}
```

<a id="sym-1267151"></a>

## FD3D12OfflineDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 458 · function

```
void FD3D12OfflineDescriptorManager::CleanupResources()
```

AST · строки 458–464

```
460 Перебор — for (FD3D12OfflineHeapEntry& HeapEntry : Heaps)
462   Вызывает HeapEntry.Heap.SafeRelease()
```

<a id="sym-1267152"></a>

## FD3D12DescriptorHeapManager::FD3D12DescriptorHeapManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 469 · function

```
FD3D12DescriptorHeapManager::FD3D12DescriptorHeapManager(FD3D12Device * InDevice)
```

AST · строки 469–472

```
470 Инициализирует — : FD3D12DeviceChild(InDevice)
471 Пустое тело функции.
```

<a id="sym-1267153"></a>

## FD3D12DescriptorHeapManager::~FD3D12DescriptorHeapManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 474 · function

```
FD3D12DescriptorHeapManager::~FD3D12DescriptorHeapManager()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 474–477

```
476 Вызывает Destroy()
```

<a id="sym-1267154"></a>

## CreateDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 479 · function

```
FD3D12DescriptorHeap * CreateDescriptorHeap(FD3D12Device * Device,const TCHAR * DebugName,ERHIDescriptorHeapType HeapType,uint32 NumDescriptors,ED3D12DescriptorHeapFlags Flags,bool bIsGlobal)
```

AST · строки 479–495

```
481 Вызывает SCOPED_NAMED_EVENT_F(TEXT("D3D12Device::CreateDescriptorHeap(%s, %d)"), FColor::Turquoise, DebugName, NumDescriptors)
483 Объявляет — D3D12_DESCRIPTOR_HEAP_DESC Desc{};
484 Записывает в Desc.Type значение Translate(HeapType)
485 Записывает в Desc.NumDescriptors значение NumDescriptors
486 Записывает в Desc.Flags значение Translate(Flags)
487 Записывает в Desc.NodeMask значение Device->GetGPUMask().GetNative()
489 Объявляет — TRefCountPtr<ID3D12DescriptorHeap> Heap;
490 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateDescriptorHeap(&Desc, IID_PPV_ARGS(Heap.GetInitReference())))
492 Вызывает SetD3D12ObjectName(Heap, DebugName)
494 Возвращает new FD3D12DescriptorHeap(Device, MoveTemp(Heap), NumDescriptors, HeapType, Flags, bIsGlobal)
```

<a id="sym-1267155"></a>

## FD3D12DescriptorHeapManager::Init

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 497 · function

```
void FD3D12DescriptorHeapManager::Init(uint32 InNumGlobalResourceDescriptors,uint32 InNumGlobalSamplerDescriptors)
```

AST · строки 497–528

```
499 Если (InNumGlobalResourceDescriptors > 0)
501   Объявляет — FD3D12DescriptorHeap* Heap = CreateDescriptorHeap( GetParentDevice(), TEXT("GlobalResourceHeap"), ERHIDescriptorHeapType::Standard, InNumGlobalResourceDescriptors, ED3D12DescriptorHeapFlags::GpuVisible, true /* bIsGlobal */ );
510   Объявляет — const TStatId Stats[] = {GET_STATID(STAT_ResourceDescriptorsAllocated)};
511   Вызывает GlobalHeaps.Emplace(GetParentDevice(), Heap, Stats)
514 Если (InNumGlobalSamplerDescriptors > 0)
516   Объявляет — FD3D12DescriptorHeap* Heap = CreateDescriptorHeap( GetParentDevice(), TEXT("GlobalSamplerHeap"), ERHIDescriptorHeapType::Sampler, InNumGlobalSamplerDescriptors, ED3D12DescriptorHeapFlags::GpuVisible, true /* bIsGlobal */ );
525   Объявляет — const TStatId Stats[] = { GET_STATID(STAT_SamplerDescriptorsAllocated) };
526   Вызывает GlobalHeaps.Emplace(GetParentDevice(), Heap, Stats)
```

<a id="sym-1267156"></a>

## FD3D12DescriptorHeapManager::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 530 · function

```
void FD3D12DescriptorHeapManager::Destroy()
```

AST · строки 530–532

```
531 Пустое тело функции.
```

<a id="sym-1267157"></a>

## FD3D12DescriptorHeapManager::AcquirePooledHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 534 · function

```
TRefCountPtr<ID3D12DescriptorHeap> FD3D12DescriptorHeapManager::AcquirePooledHeap(ERHIDescriptorHeapType InType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InFlags)
```

AST · строки 534–553

```
536 Объявляет — FScopeLock Lock(&PooledHeapsCS);
537 Объявляет — const int32 Index = PooledHeaps.IndexOfByPredicate([InType, InNumDescriptors, InFlags](const FPooledHeap& PooledHeap) -> bool { return PooledHeap.Type == InType && PooledHeap.NumDescriptors == InNumDescriptors && PooledHeap.Flags == InFlags; });
544 Если (Index != INDEX_NONE)
546   Объявляет — TRefCountPtr<ID3D12DescriptorHeap> Result;
547   Вызывает PooledHeaps[Index].Heap.Swap(Result)
548   Вызывает PooledHeaps.RemoveAt(Index)
549   Возвращает Result
552 Возвращает nullptr
```

<a id="sym-1267158"></a>

## FD3D12DescriptorHeapManager::AcquirePooledHeap::__anon21bfb1d30102

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 538 · function

```
bool FD3D12DescriptorHeapManager::AcquirePooledHeap::__anon21bfb1d30102(const FPooledHeap& PooledHeap)
```

Лямбда AST · строки 538–542

```
537 Захват лямбды — [InType, InNumDescriptors, InFlags]
539 Возвращает PooledHeap.Type == InType && PooledHeap.NumDescriptors == InNumDescriptors && PooledHeap.Flags == InFlags
```

<a id="sym-1267159"></a>

## FD3D12DescriptorHeapManager::AllocateIndependentHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 555 · function

```
FD3D12DescriptorHeap * FD3D12DescriptorHeapManager::AllocateIndependentHeap(const TCHAR * InDebugName,ERHIDescriptorHeapType InHeapType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InHeapFlags)
```

AST · строки 555–567

```
557 Если (EnumHasAnyFlags(InHeapFlags, ED3D12DescriptorHeapFlags::Poolable))
559   Объявляет — TRefCountPtr<ID3D12DescriptorHeap> PooledHeap = AcquirePooledHeap(InHeapType, InNumDescriptors, InHeapFlags);
560   Если (PooledHeap.GetReference())
562     Возвращает new FD3D12DescriptorHeap(GetParentDevice(), MoveTemp(PooledHeap), InNumDescriptors, InHeapType, InHeapFlags, false)
566 Возвращает CreateDescriptorHeap(GetParentDevice(), InDebugName, InHeapType, InNumDescriptors, InHeapFlags, false)
```

<a id="sym-1267160"></a>

## FD3D12DescriptorHeapManager::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 569 · function

```
FD3D12DescriptorHeap * FD3D12DescriptorHeapManager::AllocateHeap(const TCHAR * InDebugName,ERHIDescriptorHeapType InHeapType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InHeapFlags)
```

AST · строки 569–586

```
571 Перебор — for (FD3D12DescriptorManager& GlobalHeap : GlobalHeaps)
573   Если (GlobalHeap.HandlesHeapAllocationsWithFlags(InHeapType, InHeapFlags))
575     Если (FD3D12DescriptorHeap* NewHeap = GlobalHeap.AllocateSubheap(InNumDescriptors))
577       Возвращает NewHeap
585 Возвращает AllocateIndependentHeap(InDebugName, InHeapType, InNumDescriptors, InHeapFlags)
```

<a id="sym-1267161"></a>

## FD3D12DescriptorHeapManager::DeferredFreeHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 588 · function

```
void FD3D12DescriptorHeapManager::DeferredFreeHeap(FD3D12DescriptorHeap * InHeap)
```

AST · строки 588–592

```
590 Вызывает InHeap->AddRef()
591 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(InHeap, FD3D12DeferredDeleteObject::EType::DescriptorHeap)
```

<a id="sym-1267162"></a>

## FD3D12DescriptorHeapManager::AddHeapToPool

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.cpp, строка 594 · function

```
void FD3D12DescriptorHeapManager::AddHeapToPool(TRefCountPtr<ID3D12DescriptorHeap> && InHeap,ERHIDescriptorHeapType InType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InFlags)
```

AST · строки 594–598

```
596 Объявляет — FScopeLock Lock(&PooledHeapsCS);
597 Вызывает PooledHeaps.Emplace(Forward<TRefCountPtr<ID3D12DescriptorHeap>>(InHeap), InType, InNumDescriptors, InFlags)
```

<a id="sym-1267163"></a>

## Translate

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 20 · function

```
D3D12_DESCRIPTOR_HEAP_TYPE Translate(ERHIDescriptorHeapType InHeapType)
```

AST · строки 20–30

```
22 Выбор ветви — switch (InHeapType)
24   Ветка default
24     Вызывает checkNoEntry()
25   Ветка ERHIDescriptorHeapType::Standard
25     Возвращает D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV
26   Ветка ERHIDescriptorHeapType::RenderTarget
26     Возвращает D3D12_DESCRIPTOR_HEAP_TYPE_RTV
27   Ветка ERHIDescriptorHeapType::DepthStencil
27     Возвращает D3D12_DESCRIPTOR_HEAP_TYPE_DSV
28   Ветка ERHIDescriptorHeapType::Sampler
28     Возвращает FD3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER
```

<a id="sym-1267164"></a>

## Translate

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 32 · function

```
D3D12_DESCRIPTOR_HEAP_TYPE Translate(ERHIDescriptorType InDescriptorType)
```

AST · строки 32–47

```
34 Объявляет — const ERHIDescriptorTypeMask TypeMask = RHIDescriptorTypeMaskFromType(InDescriptorType);
35 Если (EnumHasAnyFlags(TypeMask, ERHIDescriptorTypeMask::CBV | ERHIDescriptorTypeMask::SRV | ERHIDescriptorTypeMask::UAV))
37   Возвращает D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV
40 Если (EnumHasAnyFlags(TypeMask, ERHIDescriptorTypeMask::Sampler))
42   Возвращает FD3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER
45 Вызывает checkNoEntry()
46 Возвращает D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV
```

<a id="sym-1267165"></a>

## D3D12DescriptorTypeMaskFromHeapType

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 49 · function

```
ERHIDescriptorTypeMask D3D12DescriptorTypeMaskFromHeapType(ERHIDescriptorHeapType InHeapType)
```

AST · строки 49–62

```
51 Если (InHeapType == ERHIDescriptorHeapType::Standard)
53   Возвращает ERHIDescriptorTypeMask::CBV | ERHIDescriptorTypeMask::SRV | ERHIDescriptorTypeMask::UAV
56 Если (InHeapType == ERHIDescriptorHeapType::Sampler)
58   Возвращает ERHIDescriptorTypeMask::Sampler
61 Возвращает ERHIDescriptorTypeMask::None
```

<a id="sym-1267166"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 70 · function

```
ENUM_CLASS_FLAGS(ED3D12DescriptorHeapFlags)
```

Границы Ctags · строки 70–80

```
74 Если (EnumHasAnyFlags(InHeapFlags, ED3D12DescriptorHeapFlags::GpuVisible))
76   Возвращает D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
79 Возвращает D3D12_DESCRIPTOR_HEAP_FLAG_NONE
```

<a id="sym-1267167"></a>

## UE::D3D12Descriptors::CreateDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 86 · prototype

```
FD3D12DescriptorHeap * UE::D3D12Descriptors::CreateDescriptorHeap(FD3D12Device * Device,const TCHAR * DebugName,ERHIDescriptorHeapType HeapType,uint32 NumDescriptors,ED3D12DescriptorHeapFlags Flags,bool bGlobal=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267168"></a>

## UE::D3D12Descriptors::CopyDescriptor

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 88 · prototype

```
void UE::D3D12Descriptors::CopyDescriptor(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorIndex DstIndex,D3D12_CPU_DESCRIPTOR_HANDLE SrcCpuHandle)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267123)

<a id="sym-1267169"></a>

## UE::D3D12Descriptors::CopyDescriptor

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 89 · prototype

```
void UE::D3D12Descriptors::CopyDescriptor(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FRHIDescriptorHandle DstHandle,D3D12_CPU_DESCRIPTOR_HANDLE SrcCpuHandle)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267124)

<a id="sym-1267170"></a>

## UE::D3D12Descriptors::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 91 · prototype

```
void UE::D3D12Descriptors::CopyDescriptors(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorHeap * SourceHeap,uint32 FirstDescriptor,uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267125)

<a id="sym-1267171"></a>

## UE::D3D12Descriptors::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 92 · prototype

```
void UE::D3D12Descriptors::CopyDescriptors(FD3D12Device * Device,FD3D12DescriptorHeap * TargetHeap,FD3D12DescriptorHeap * SourceHeap,TConstArrayView<FD3D12DescriptorIndex> Indices)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267126)

<a id="sym-1267172"></a>

## UE::D3D12Descriptors::CreateOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 94 · prototype

```
FD3D12OfflineDescriptor UE::D3D12Descriptors::CreateOfflineCopy(FD3D12Device * Device,D3D12_CPU_DESCRIPTOR_HANDLE InDescriptor,ERHIDescriptorHeapType InType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267127)

<a id="sym-1267173"></a>

## UE::D3D12Descriptors::CreateOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 95 · prototype

```
FD3D12OfflineDescriptor UE::D3D12Descriptors::CreateOfflineCopy(FD3D12Device * Device,FD3D12DescriptorHeap * InHeap,FRHIDescriptorHandle InHandle)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267128)

<a id="sym-1267174"></a>

## UE::D3D12Descriptors::FreeOfflineCopy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 96 · prototype

```
void UE::D3D12Descriptors::FreeOfflineCopy(FD3D12Device * Device,FD3D12OfflineDescriptor & InDescriptor,ERHIDescriptorHeapType InType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267129)

<a id="sym-1267175"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 102 · prototype

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap()
```

Явное объявление · строки 102–102

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267176"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 105 · prototype

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12Device * InDevice,TRefCountPtr<ID3D12DescriptorHeap> && InHeap,uint32 InNumDescriptors,ERHIDescriptorHeapType InType,ED3D12DescriptorHeapFlags InFlags,bool bInIsGlobal)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267130)

Комментарий исходника

```
Heap created with its own D3D heap object.
```

<a id="sym-1267177"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 108 · prototype

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12DescriptorHeap * SubAllocateSourceHeap,uint32 InOffset,uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267131)

Комментарий исходника

```
Heap created as a suballocation of another heap.
```

<a id="sym-1267178"></a>

## FD3D12DescriptorHeap::FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 111 · prototype

```
FD3D12DescriptorHeap::FD3D12DescriptorHeap(FD3D12DescriptorManager * Manager,uint32 InOffset,uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267132)

Комментарий исходника

```
Heap created as an allocation from a descriptor manager.
```

<a id="sym-1267179"></a>

## FD3D12DescriptorHeap::~FD3D12DescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 113 · prototype

```
FD3D12DescriptorHeap::~FD3D12DescriptorHeap()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267133)

<a id="sym-1267180"></a>

## FD3D12DescriptorHeap::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 115 · function

```
ID3D12DescriptorHeap * FD3D12DescriptorHeap::GetHeap() const
```

AST · строки 115–115

```
115 Возвращает Heap
```

<a id="sym-1267181"></a>

## FD3D12DescriptorHeap::GetType

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 116 · function

```
ERHIDescriptorHeapType FD3D12DescriptorHeap::GetType() const
```

AST · строки 116–116

```
116 Возвращает Type
```

<a id="sym-1267182"></a>

## FD3D12DescriptorHeap::GetFlags

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 117 · function

```
ED3D12DescriptorHeapFlags FD3D12DescriptorHeap::GetFlags() const
```

AST · строки 117–117

```
117 Возвращает Flags
```

<a id="sym-1267183"></a>

## FD3D12DescriptorHeap::GetDescriptorTypeMask

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 119 · function

```
ERHIDescriptorTypeMask FD3D12DescriptorHeap::GetDescriptorTypeMask() const
```

AST · строки 119–122

```
121 Возвращает D3D12DescriptorTypeMaskFromHeapType(GetType())
```

<a id="sym-1267184"></a>

## FD3D12DescriptorHeap::GetOffset

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 124 · function

```
uint32 FD3D12DescriptorHeap::GetOffset() const
```

AST · строки 124–124

```
124 Возвращает Offset
```

<a id="sym-1267185"></a>

## FD3D12DescriptorHeap::GetNumDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 125 · function

```
uint32 FD3D12DescriptorHeap::GetNumDescriptors() const
```

AST · строки 125–125

```
125 Возвращает NumDescriptors
```

<a id="sym-1267186"></a>

## FD3D12DescriptorHeap::GetDescriptorSize

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 126 · function

```
uint32 FD3D12DescriptorHeap::GetDescriptorSize() const
```

AST · строки 126–126

```
126 Возвращает DescriptorSize
```

<a id="sym-1267187"></a>

## FD3D12DescriptorHeap::IsGlobal

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 127 · function

```
bool FD3D12DescriptorHeap::IsGlobal() const
```

AST · строки 127–127

```
127 Возвращает bIsGlobal
```

<a id="sym-1267188"></a>

## FD3D12DescriptorHeap::IsSuballocation

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 128 · function

```
bool FD3D12DescriptorHeap::IsSuballocation() const
```

AST · строки 128–128

```
128 Возвращает bIsSuballocation
```

<a id="sym-1267189"></a>

## FD3D12DescriptorHeap::GetMemorySize

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 130 · function

```
uint32 FD3D12DescriptorHeap::GetMemorySize() const
```

AST · строки 130–130

```
130 Возвращает DescriptorSize * NumDescriptors
```

<a id="sym-1267190"></a>

## FD3D12DescriptorHeap::GetCPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 132 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12DescriptorHeap::GetCPUSlotHandle(uint32 Slot) const
```

Возвращает результат CD3DX12_CPU_DESCRIPTOR_HANDLE с аргументами CpuBase, Slot, DescriptorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–132

```
132 Возвращает CD3DX12_CPU_DESCRIPTOR_HANDLE(CpuBase, Slot, DescriptorSize)
```

<a id="sym-1267191"></a>

## FD3D12DescriptorHeap::GetGPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 133 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12DescriptorHeap::GetGPUSlotHandle(uint32 Slot) const
```

Возвращает результат CD3DX12_GPU_DESCRIPTOR_HANDLE с аргументами GpuBase, Slot, DescriptorSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает CD3DX12_GPU_DESCRIPTOR_HANDLE(GpuBase, Slot, DescriptorSize)
```

<a id="sym-1267192"></a>

## FD3D12DescriptorHeap::CanBePooled

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 135 · function

```
bool FD3D12DescriptorHeap::CanBePooled() const
```

AST · строки 135–135

```
135 Возвращает EnumHasAnyFlags(GetFlags(), ED3D12DescriptorHeapFlags::Poolable)
```

<a id="sym-1267193"></a>

## FD3D12DescriptorManager::FD3D12DescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 170 · prototype

```
FD3D12DescriptorManager::FD3D12DescriptorManager()
```

Явное объявление · строки 170–170

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267194"></a>

## FD3D12DescriptorManager::FD3D12DescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 171 · prototype

```
FD3D12DescriptorManager::FD3D12DescriptorManager(FD3D12Device * Device,FD3D12DescriptorHeap * InHeap,TConstArrayView<TStatId> InStats)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267134)

<a id="sym-1267195"></a>

## FD3D12DescriptorManager::~FD3D12DescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 172 · prototype

```
FD3D12DescriptorManager::~FD3D12DescriptorManager()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267135)

<a id="sym-1267196"></a>

## FD3D12DescriptorManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 174 · function

```
FD3D12DescriptorHeap * FD3D12DescriptorManager::GetHeap()
```

Возвращает результат Heap.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает Heap.GetReference()
```

<a id="sym-1267197"></a>

## FD3D12DescriptorManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 175 · function

```
const FD3D12DescriptorHeap * FD3D12DescriptorManager::GetHeap() const
```

Возвращает результат Heap.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–175

```
175 Возвращает Heap.GetReference()
```

<a id="sym-1267198"></a>

## FD3D12DescriptorManager::AllocateSubheap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 177 · prototype

```
FD3D12DescriptorHeap * FD3D12DescriptorManager::AllocateSubheap(uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267136)

<a id="sym-1267199"></a>

## FD3D12DescriptorManager::FreeSubheap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 178 · prototype

```
void FD3D12DescriptorManager::FreeSubheap(FD3D12DescriptorHeap * InHeap)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267137)

<a id="sym-1267200"></a>

## FD3D12DescriptorManager::HandlesHeapAllocationsWithFlags

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 180 · function

```
bool FD3D12DescriptorManager::HandlesHeapAllocationsWithFlags(ERHIDescriptorHeapType InHeapType,ED3D12DescriptorHeapFlags InHeapFlags) const
```

AST · строки 180–183

```
182 Возвращает HandlesAllocations(D3D12DescriptorTypeMaskFromHeapType(InHeapType)) && Heap->GetFlags() == InHeapFlags
```

<a id="sym-1267201"></a>

## FD3D12DescriptorManager::HandlesAllocationWithFlags

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 185 · function

```
bool FD3D12DescriptorManager::HandlesAllocationWithFlags(ERHIDescriptorType InDescriptorType,ED3D12DescriptorHeapFlags InHeapFlags) const
```

AST · строки 185–188

```
187 Возвращает HandlesAllocation(InDescriptorType) && Heap->GetFlags() == InHeapFlags
```

<a id="sym-1267202"></a>

## FD3D12DescriptorManager::IsHeapAChild

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 190 · function

```
bool FD3D12DescriptorManager::IsHeapAChild(const FD3D12DescriptorHeap * InHeap)
```

AST · строки 190–193

```
192 Возвращает InHeap->GetHeap() == Heap->GetHeap()
```

<a id="sym-1267203"></a>

## FD3D12OnlineDescriptorBlock::FD3D12OnlineDescriptorBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 202 · prototype

```
FD3D12OnlineDescriptorBlock::FD3D12OnlineDescriptorBlock()
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267204"></a>

## FD3D12OnlineDescriptorBlock::FD3D12OnlineDescriptorBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 203 · function

```
FD3D12OnlineDescriptorBlock::FD3D12OnlineDescriptorBlock(uint32 InBaseSlot,uint32 InSize)
```

AST · строки 203–207

```
204 Инициализирует — : BaseSlot(InBaseSlot) , Size(InSize)
206 Пустое тело функции.
```

<a id="sym-1267205"></a>

## FD3D12OnlineDescriptorManager::FD3D12OnlineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 218 · prototype

```
FD3D12OnlineDescriptorManager::FD3D12OnlineDescriptorManager(FD3D12Device * Device)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267138)

<a id="sym-1267206"></a>

## FD3D12OnlineDescriptorManager::~FD3D12OnlineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 219 · prototype

```
FD3D12OnlineDescriptorManager::~FD3D12OnlineDescriptorManager()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267139)

<a id="sym-1267207"></a>

## FD3D12OnlineDescriptorManager::Init

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 222 · prototype

```
void FD3D12OnlineDescriptorManager::Init(uint32 InTotalSize,uint32 InBlockSize,bool bBindlessResources)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267140)

Комментарий исходника

```
Setup the actual heap
```

<a id="sym-1267208"></a>

## FD3D12OnlineDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 223 · prototype

```
void FD3D12OnlineDescriptorManager::CleanupResources()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267141)

<a id="sym-1267209"></a>

## FD3D12OnlineDescriptorManager::AllocateHeapBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 226 · prototype

```
FD3D12OnlineDescriptorBlock * FD3D12OnlineDescriptorManager::AllocateHeapBlock()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267142)

Комментарий исходника

```
Allocate an available sub heap block from the global heap
```

<a id="sym-1267210"></a>

## FD3D12OnlineDescriptorManager::FreeHeapBlock

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 227 · prototype

```
void FD3D12OnlineDescriptorManager::FreeHeapBlock(FD3D12OnlineDescriptorBlock * InHeapBlock)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267143)

<a id="sym-1267211"></a>

## FD3D12OnlineDescriptorManager::GetHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 229 · function

```
ID3D12DescriptorHeap * FD3D12OnlineDescriptorManager::GetHeap(ERHIPipeline Pipeline)
```

AST · строки 229–229

```
229 Возвращает Heaps[Pipeline]->GetHeap()
```

<a id="sym-1267212"></a>

## FD3D12OnlineDescriptorManager::GetDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 230 · function

```
FD3D12DescriptorHeap * FD3D12OnlineDescriptorManager::GetDescriptorHeap(ERHIPipeline Pipeline)
```

AST · строки 230–230

```
230 Возвращает Heaps[Pipeline].GetReference()
```

<a id="sym-1267213"></a>

## FD3D12OnlineDescriptorManager::GetCPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 232 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12OnlineDescriptorManager::GetCPUSlotHandle(ERHIPipeline Pipeline,FD3D12OnlineDescriptorBlock * InBlock) const
```

AST · строки 232–232

```
232 Возвращает Heaps[Pipeline]->GetCPUSlotHandle(InBlock->BaseSlot)
```

<a id="sym-1267214"></a>

## FD3D12OnlineDescriptorManager::GetGPUSlotHandle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 233 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12OnlineDescriptorManager::GetGPUSlotHandle(ERHIPipeline Pipeline,FD3D12OnlineDescriptorBlock * InBlock) const
```

AST · строки 233–233

```
233 Возвращает Heaps[Pipeline]->GetGPUSlotHandle(InBlock->BaseSlot)
```

<a id="sym-1267215"></a>

## FD3D12OnlineDescriptorManager::Recycle

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 236 · prototype

```
void FD3D12OnlineDescriptorManager::Recycle(FD3D12OnlineDescriptorBlock * Block)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267144)

Комментарий исходника

```
Called by the EOP task to recycle blocks
```

<a id="sym-1267216"></a>

## FD3D12OfflineHeapEntry::FD3D12OfflineHeapEntry

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 254 · function

```
FD3D12OfflineHeapEntry::FD3D12OfflineHeapEntry(FD3D12DescriptorHeap * InHeap,const D3D12_CPU_DESCRIPTOR_HANDLE & InHeapBase,size_t InSize)
```

AST · строки 254–258

```
255 Инициализирует — : Heap(InHeap)
257 Вызывает FreeList.AddTail({ InHeapBase.ptr, InHeapBase.ptr + InSize })
```

<a id="sym-1267217"></a>

## FD3D12OfflineDescriptor::operator bool

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 267 · function

```
FD3D12OfflineDescriptor::operator bool() const
```

Результат определяет оператор != для левого операнда ptr и правого операнда 0.

Границы Ctags · строки 267–267

```
267 Возвращает ptr != 0
```

<a id="sym-1267218"></a>

## FD3D12OfflineDescriptor::FD3D12OfflineDescriptor

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 268 · function

```
FD3D12OfflineDescriptor::FD3D12OfflineDescriptor()
```

Выполняет присваивание ptr из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–268

```
268 Записывает в ptr значение 0
```

<a id="sym-1267219"></a>

## FD3D12OfflineDescriptor::IncrementVersion

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 272 · function

```
void FD3D12OfflineDescriptor::IncrementVersion()
```

AST · строки 272–272

```
272 Операция — ++Version
```

<a id="sym-1267220"></a>

## FD3D12OfflineDescriptor::GetVersion

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 273 · function

```
uint32 FD3D12OfflineDescriptor::GetVersion() const
```

AST · строки 273–273

```
273 Возвращает Version
```

<a id="sym-1267221"></a>

## FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 285 · prototype

```
FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager()
```

Явное объявление · строки 285–285

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267222"></a>

## FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 286 · prototype

```
FD3D12OfflineDescriptorManager::FD3D12OfflineDescriptorManager(FD3D12Device * InDevice,ERHIDescriptorHeapType InHeapType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267146)

<a id="sym-1267223"></a>

## FD3D12OfflineDescriptorManager::~FD3D12OfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 287 · prototype

```
FD3D12OfflineDescriptorManager::~FD3D12OfflineDescriptorManager()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267147)

<a id="sym-1267224"></a>

## FD3D12OfflineDescriptorManager::GetHeapType

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 289 · function

```
ERHIDescriptorHeapType FD3D12OfflineDescriptorManager::GetHeapType() const
```

AST · строки 289–289

```
289 Возвращает HeapType
```

<a id="sym-1267225"></a>

## FD3D12OfflineDescriptorManager::AllocateHeapSlot

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 291 · prototype

```
FD3D12OfflineDescriptor FD3D12OfflineDescriptorManager::AllocateHeapSlot()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267149)

<a id="sym-1267226"></a>

## FD3D12OfflineDescriptorManager::FreeHeapSlot

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 292 · prototype

```
void FD3D12OfflineDescriptorManager::FreeHeapSlot(FD3D12OfflineDescriptor & Descriptor)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267150)

<a id="sym-1267227"></a>

## FD3D12OfflineDescriptorManager::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 294 · prototype

```
void FD3D12OfflineDescriptorManager::CleanupResources()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267151)

<a id="sym-1267228"></a>

## FD3D12OfflineDescriptorManager::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 297 · prototype

```
void FD3D12OfflineDescriptorManager::AllocateHeap()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267148)

<a id="sym-1267229"></a>

## FD3D12DescriptorHeapManager::FD3D12DescriptorHeapManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 314 · prototype

```
FD3D12DescriptorHeapManager::FD3D12DescriptorHeapManager(FD3D12Device * InDevice)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267152)

<a id="sym-1267230"></a>

## FD3D12DescriptorHeapManager::~FD3D12DescriptorHeapManager

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 315 · prototype

```
FD3D12DescriptorHeapManager::~FD3D12DescriptorHeapManager()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267153)

<a id="sym-1267231"></a>

## FD3D12DescriptorHeapManager::Init

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 317 · prototype

```
void FD3D12DescriptorHeapManager::Init(uint32 InNumGlobalResourceDescriptors,uint32 InNumGlobalSamplerDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267155)

<a id="sym-1267232"></a>

## FD3D12DescriptorHeapManager::Destroy

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 318 · prototype

```
void FD3D12DescriptorHeapManager::Destroy()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267156)

<a id="sym-1267233"></a>

## FD3D12DescriptorHeapManager::AllocateIndependentHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 320 · prototype

```
FD3D12DescriptorHeap * FD3D12DescriptorHeapManager::AllocateIndependentHeap(const TCHAR * InDebugName,ERHIDescriptorHeapType InHeapType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InHeapFlags)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267159)

<a id="sym-1267234"></a>

## FD3D12DescriptorHeapManager::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 321 · prototype

```
FD3D12DescriptorHeap * FD3D12DescriptorHeapManager::AllocateHeap(const TCHAR * InDebugName,ERHIDescriptorHeapType InHeapType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InHeapFlags)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267160)

<a id="sym-1267235"></a>

## FD3D12DescriptorHeapManager::DeferredFreeHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 322 · prototype

```
void FD3D12DescriptorHeapManager::DeferredFreeHeap(FD3D12DescriptorHeap * InHeap)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267161)

<a id="sym-1267236"></a>

## FD3D12DescriptorHeapManager::AddHeapToPool

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 324 · prototype

```
void FD3D12DescriptorHeapManager::AddHeapToPool(TRefCountPtr<ID3D12DescriptorHeap> && InHeap,ERHIDescriptorHeapType InType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InFlags)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267162)

<a id="sym-1267237"></a>

## FD3D12DescriptorHeapManager::AcquirePooledHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 327 · prototype

```
TRefCountPtr<ID3D12DescriptorHeap> FD3D12DescriptorHeapManager::AcquirePooledHeap(ERHIDescriptorHeapType InType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InFlags)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267157)

<a id="sym-1267238"></a>

## FD3D12DescriptorHeapManager::FPooledHeap::FPooledHeap

Source/Runtime/D3D12RHI/Private/D3D12Descriptors.h, строка 333 · function

```
FD3D12DescriptorHeapManager::FPooledHeap::FPooledHeap(TRefCountPtr<ID3D12DescriptorHeap> && InHeap,ERHIDescriptorHeapType InType,uint32 InNumDescriptors,ED3D12DescriptorHeapFlags InFlags)
```

AST · строки 333–339

```
334 Инициализирует — : Heap(Forward<TRefCountPtr<ID3D12DescriptorHeap>>(InHeap)) , NumDescriptors(InNumDescriptors) , Type(InType) , Flags(InFlags)
338 Пустое тело функции.
```

<a id="sym-1267239"></a>

## GetQueryHeapPoolIndex

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 26 · function

```
uint32 GetQueryHeapPoolIndex(D3D12_QUERY_HEAP_TYPE HeapType)
```

AST · строки 26–36

```
28 Выбор ветви — switch (HeapType)
30   Ветка default
30     Вызывает checkNoEntry()
30     Операция — [[fallthrough]];
31   Ветка D3D12_QUERY_HEAP_TYPE_OCCLUSION
31     Возвращает 0
32   Ветка D3D12_QUERY_HEAP_TYPE_TIMESTAMP
32     Возвращает 1
33   Ветка D3D12_QUERY_HEAP_TYPE_COPY_QUEUE_TIMESTAMP
33     Возвращает 2
34   Ветка D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS
34     Возвращает 3
```

<a id="sym-1267240"></a>

## FD3D12Timing::FD3D12Timing

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 38 · function

```
FD3D12Timing::FD3D12Timing(FD3D12Queue & Queue)
```

AST · строки 38–41

```
39 Инициализирует — : Queue(Queue) , EventStream(Queue.GetProfilerQueue())
41 Пустое тело функции.
```

<a id="sym-1267241"></a>

## FD3D12Queue::FD3D12Queue

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 43 · function

```
FD3D12Queue::FD3D12Queue(FD3D12Device * Device,ED3D12QueueType QueueType,int32 QueueIndex)
```

AST · строки 43–79

```
44 Инициализирует — : Device(Device) , QueueType(QueueType) , QueueIndex(QueueIndex) , Fence(this) , BarrierTimestamps(Device, QueueType, D3D12_QUERY_TYPE_TIMESTAMP) , bSupportsTileMapping(FD3D12DynamicRHI::GetD3DRHI()->QueueSupportsTileMapping(QueueType)) , ExecuteCommandListsFence(this)
52 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
54 Объявляет — D3D12_COMMAND_QUEUE_DESC CommandQueueDesc = {};
55 Записывает в CommandQueueDesc.Type значение GetD3DCommandListType((ED3D12QueueType)QueueType)
56 Записывает в CommandQueueDesc.Priority значение 0
57 Записывает в CommandQueueDesc.NodeMask значение Device->GetGPUMask().GetNative()
58 Записывает в CommandQueueDesc.Flags значение (CVarD3D12GPUTimeout.GetValueOnAnyThread() == 0) ? D3D12_COMMAND_QUEUE_FLAG_DISABLE_GPU_TIMEOUT : D3D12_COMMAND_QUEUE_FLAG_NONE
62 Вызывает FD3D12DynamicRHI::GetD3DRHI()->CreateCommandQueue(Device, CommandQueueDesc, D3DCommandQueue)
63 Вызывает D3DCommandQueue->SetName(*FString::Printf(TEXT("%s Queue (GPU %d)"), GetD3DCommandQueueTypeName(QueueType), Device->GetGPUIndex()))
65 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateFence( 0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(Fence.D3DFence.GetInitReference()) ))
70 Вызывает Fence.D3DFence->SetName(*FString::Printf(TEXT("%s Queue Fence (GPU %d)"), GetD3DCommandQueueTypeName(QueueType), Device->GetGPUIndex()))
73 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateFence( 0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(ExecuteCommandListsFence.D3DFence.GetInitReference()) ))
78 Вызывает ExecuteCommandListsFence.D3DFence->SetName(*FString::Printf(TEXT("%s ExecuteCommandListsFence (GPU %d)"), GetD3DCommandQueueTypeName(QueueType), Device->GetGPUIndex()))
```

<a id="sym-1267242"></a>

## FD3D12Queue::~FD3D12Queue

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 81 · function

```
FD3D12Queue::~FD3D12Queue()
```

AST · строки 81–85

```
83 Вызывает check(PendingSubmission.IsEmpty())
84 Вызывает check(PendingInterrupt.IsEmpty())
```

<a id="sym-1267243"></a>

## FD3D12Queue::GetProfilerQueue

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 87 · function

```
UE::RHI::GPUProfiler::FQueue FD3D12Queue::GetProfilerQueue() const
```

AST · строки 87–102

```
89 Объявляет — UE::RHI::GPUProfiler::FQueue Queue;
90 Записывает в Queue.GPU значение Device->GetGPUIndex()
91 Записывает в Queue.Index значение 0
93 Выбор ветви — switch (QueueType)
95   Ветка default
95     Вызывает checkNoEntry()
95     Операция — [[fallthrough]];
96   Ветка ED3D12QueueType::Direct
96     Записывает в Queue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Graphics
96     Выходит из ближайшего цикла или switch — break;
97   Ветка ED3D12QueueType::Async
97     Записывает в Queue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Compute
97     Выходит из ближайшего цикла или switch — break;
98   Ветка ED3D12QueueType::Copy
98     Записывает в Queue.Type значение UE::RHI::GPUProfiler::FQueue::EType::Copy
98     Выходит из ближайшего цикла или switch — break;
101 Возвращает Queue
```

<a id="sym-1267244"></a>

## FD3D12Device::FD3D12Device

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 104 · function

```
FD3D12Device::FD3D12Device(FRHIGPUMask InGPUMask,FD3D12Adapter * InAdapter)
```

AST · строки 104–144

```
105 Инициализирует — : FD3D12SingleNodeGPUObject(InGPUMask) , FD3D12AdapterChild (InAdapter) , TileMappingFence (nullptr) , ResidencyManager (*this) , DescriptorHeapManager (this) #if PLATFORM_SUPPORTS_BINDLESS_RENDERING , BindlessDescriptorAllocator(InAdapter->GetBindlessDescriptorAllocator()) , BindlessDescriptorManager(this, InAdapter->GetBindlessDescriptorAllocator()) #endif , GlobalSamplerHeap (this) , OnlineDescriptorManager (this) , SamplerCache (D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE) , DefaultBufferAllocator (this, FRHIGPUMask::All()) //Note: Cross node buffers are possible , DefaultFastAllocator (this, FRHIGPUMask::All(), D3D12_HEAP_TYPE_UPLOAD, 1024 * 1024 * 4) , TextureAllocator (this, FRHIGPUMask::All())
121 Вызывает check(IsInGameThread())
123 Цикл — for (uint32 HeapType = 0; HeapType < (uint32)ERHIDescriptorHeapType::Count; ++HeapType)
125   Вызывает OfflineDescriptorManagers.Emplace(this, (ERHIDescriptorHeapType)HeapType)
128 Цикл — for (uint32 QueueIndex = 0; QueueIndex < (uint32)ED3D12QueueType::Count; ++QueueIndex)
130   Вызывает Queues.Emplace(this, (ED3D12QueueType)QueueIndex, QueueIndex)
135 Записывает в TileMappingQueue значение Queues[size_t(ED3D12QueueType::Direct)].D3DCommandQueue
136 Вызывает VERIFYD3D12RESULT(GetDevice()->CreateFence( 0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(TileMappingFence.D3DFence.GetInitReference()) ))
141 Ветка препроцессора — #if NAME_OBJECTS
142   Вызывает TileMappingFence.D3DFence->SetName(TEXT("TileMappingFence"))
```

<a id="sym-1267245"></a>

## FD3D12Device::~FD3D12Device

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 146 · function

```
FD3D12Device::~FD3D12Device()
```

AST · строки 146–164

```
148 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
149   Операция — delete RayTracingCompactionRequestHandler
150   Записывает в RayTracingCompactionRequestHandler значение nullptr
153 Вызывает DestroyExplicitDescriptorCache()
156 Вызывает DefaultBufferAllocator.FreeDefaultBufferPools()
158 Вызывает DefaultFastAllocator.Destroy()
160 Вызывает TextureAllocator.CleanUpAllocations()
161 Вызывает TextureAllocator.Destroy()
163 Вызывает SamplerCache.Empty()
```

<a id="sym-1267246"></a>

## FD3D12Device::FResidencyManager::FResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 166 · function

```
FD3D12Device::FResidencyManager::FResidencyManager(FD3D12Device & Parent)
```

Границы Ctags · строки 166–174

```
168 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
169   Объявляет — IDXGIAdapter3* DxgiAdapter3 = nullptr;
170   Вызывает VERIFYD3D12RESULT(Parent.GetParentAdapter()->GetAdapter()->QueryInterface(IID_PPV_ARGS(&DxgiAdapter3)))
171   Объявляет — const uint32 ResidencyMangerGPUIndex = GVirtualMGPU ? 0 : Parent.GetGPUIndex();
172   Вызывает D3DX12Residency::InitializeResidencyManager(*this, Parent.GetDevice(), ResidencyMangerGPUIndex, DxgiAdapter3, RESIDENCY_PIPELINE_DEPTH)
```

<a id="sym-1267247"></a>

## FD3D12Device::FResidencyManager::~FResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 176 · function

```
FD3D12Device::FResidencyManager::~FResidencyManager()
```

Границы Ctags · строки 176–181

```
178 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
179   Вызывает D3DX12Residency::DestroyResidencyManager(*this)
```

<a id="sym-1267248"></a>

## FD3D12Device::GetDevice

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 183 · function

```
ID3D12Device * FD3D12Device::GetDevice()
```

AST · строки 183–186

```
185 Возвращает GetParentAdapter()->GetD3DDevice()
```

<a id="sym-1267249"></a>

## GetFormatSupport

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 192 · function

```
D3D12_FEATURE_DATA_FORMAT_SUPPORT GetFormatSupport(ID3D12Device * InDevice,DXGI_FORMAT InFormat)
```

AST · строки 192–200

```
194 Объявляет — D3D12_FEATURE_DATA_FORMAT_SUPPORT FormatSupport{};
195 Записывает в FormatSupport.Format значение InFormat
197 Вызывает InDevice->CheckFeatureSupport(D3D12_FEATURE_FORMAT_SUPPORT, &FormatSupport, sizeof(FormatSupport))
199 Возвращает FormatSupport
```

<a id="sym-1267250"></a>

## FD3D12Device::SetupAfterDeviceCreation

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 202 · function

```
void FD3D12Device::SetupAfterDeviceCreation()
```

AST · строки 202–420

```
204 Объявляет — ID3D12Device* Direct3DDevice = GetParentAdapter()->GetD3DDevice();
206 Цикл — for (uint32 FormatIndex = PF_Unknown; FormatIndex < PF_MAX; FormatIndex++)
208   Объявляет — FPixelFormatInfo& PixelFormatInfo = GPixelFormats[FormatIndex];
209   Объявляет — const DXGI_FORMAT PlatformFormat = static_cast<DXGI_FORMAT>(PixelFormatInfo.PlatformFormat);
211   Объявляет — EPixelFormatCapabilities Capabilities = EPixelFormatCapabilities::None;
213   Если (PlatformFormat != DXGI_FORMAT_UNKNOWN)
215     Объявляет — const D3D12_FEATURE_DATA_FORMAT_SUPPORT FormatSupport = GetFormatSupport(Direct3DDevice, PlatformFormat);
216     Объявляет — const D3D12_FEATURE_DATA_FORMAT_SUPPORT SRVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, false));
217     Объявляет — const D3D12_FEATURE_DATA_FORMAT_SUPPORT UAVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindUnorderedAccessFormat(PlatformFormat));
218     Объявляет — const D3D12_FEATURE_DATA_FORMAT_SUPPORT RTVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, false));
219     Объявляет — const D3D12_FEATURE_DATA_FORMAT_SUPPORT DSVFormatSupport = GetFormatSupport(Direct3DDevice, UE::DXGIUtilities::FindDepthStencilFormat(PlatformFormat));
221     Объявляет — auto ConvertCap1 = [&Capabilities](const D3D12_FEATURE_DATA_FORMAT_SUPPORT& InSupport, EPixelFormatCapabilities UnrealCap, D3D12_FORMAT_SUPPORT1 InFlags) { if (EnumHasAnyFlags(InSupport.Support1, InFlags)) { EnumAddFlags(Capabilities, UnrealCap); } };
228     Объявляет — auto ConvertCap2 = [&Capabilities](const D3D12_FEATURE_DATA_FORMAT_SUPPORT& InSupport, EPixelFormatCapabilities UnrealCap, D3D12_FORMAT_SUPPORT2 InFlags) { if (EnumHasAnyFlags(InSupport.Support2, InFlags)) { EnumAddFlags(Capabilities, UnrealCap); } };
236     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture1D, D3D12_FORMAT_SUPPORT1_TEXTURE1D)
237     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture2D, D3D12_FORMAT_SUPPORT1_TEXTURE2D)
238     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Texture3D, D3D12_FORMAT_SUPPORT1_TEXTURE3D)
239     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::TextureCube, D3D12_FORMAT_SUPPORT1_TEXTURECUBE)
240     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::Buffer, D3D12_FORMAT_SUPPORT1_BUFFER)
241     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::VertexBuffer, D3D12_FORMAT_SUPPORT1_IA_VERTEX_BUFFER)
242     Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::IndexBuffer, D3D12_FORMAT_SUPPORT1_IA_INDEX_BUFFER)
244     Если (EnumHasAnyFlags(Capabilities, EPixelFormatCapabilities::AnyTexture))
246       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::RenderTarget, D3D12_FORMAT_SUPPORT1_RENDER_TARGET)
247       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::DepthStencil, D3D12_FORMAT_SUPPORT1_DEPTH_STENCIL)
248       Вызывает ConvertCap1(FormatSupport, EPixelFormatCapabilities::TextureMipmaps, D3D12_FORMAT_SUPPORT1_MIP)
249       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureLoad, D3D12_FORMAT_SUPPORT1_SHADER_LOAD)
250       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureSample | EPixelFormatCapabilities::TextureFilterable, D3D12_FORMAT_SUPPORT1_SHADER_SAMPLE)
251       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureGather, D3D12_FORMAT_SUPPORT1_SHADER_GATHER)
252       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TextureAtomics, D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE)
253       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::TextureBlendable, D3D12_FORMAT_SUPPORT1_BLENDABLE)
254       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TextureStore, D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE)
257     Если (EnumHasAnyFlags(Capabilities, EPixelFormatCapabilities::Buffer))
259       Вызывает ConvertCap1(SRVFormatSupport, EPixelFormatCapabilities::BufferLoad, D3D12_FORMAT_SUPPORT1_BUFFER)
260       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::BufferStore, D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE)
261       Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::BufferAtomics, D3D12_FORMAT_SUPPORT2_UAV_ATOMIC_EXCHANGE)
264     Вызывает ConvertCap1(UAVFormatSupport, EPixelFormatCapabilities::UAV, D3D12_FORMAT_SUPPORT1_TYPED_UNORDERED_ACCESS_VIEW)
265     Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TypedUAVLoad, D3D12_FORMAT_SUPPORT2_UAV_TYPED_LOAD)
266     Вызывает ConvertCap2(UAVFormatSupport, EPixelFormatCapabilities::TypedUAVStore, D3D12_FORMAT_SUPPORT2_UAV_TYPED_STORE)
269   Записывает в PixelFormatInfo.Capabilities значение Capabilities
272 Записывает в GRHISupportsArrayIndexFromAnyShader значение true
273 Записывает в GRHISupportsStencilRefFromPixelShader значение false
275 Ветка препроцессора — #if PLATFORM_WINDOWS
277   Объявляет — bool bUnderGPUCapture = false;
280   Если (D3D12RHI_IsRenderDocPresent(Direct3DDevice))
283     Записывает в bUnderGPUCapture значение true
288   Объявляет — TRefCountPtr<IUnknown> IntelGPA;
289   Объявляет — static const IID IntelGPAID = { 0xCCFFEF16, 0x7B69, 0x468F, {0xBC, 0xE3, 0xCD, 0x95, 0x33, 0x69, 0xA3, 0x9A} };
291   Если (SUCCEEDED(Direct3DDevice->QueryInterface(IntelGPAID, (void**)(IntelGPA.GetInitReference()))))
294     Записывает в bUnderGPUCapture значение true
299   Если (GEmitRgpFrameMarkers && FD3D12DynamicRHI::GetD3DRHI()->GetAmdAgsContext())
302     Записывает в bUnderGPUCapture значение true
305   Ветка препроцессора — #if USE_PIX
307     Если (FPlatformMisc::VerifyWindowsVersion(6, 3))
309       Объявляет — FDXGIGetDebugInterface1 DXGIGetDebugInterface1FnPtr = nullptr;
312       Объявляет — HMODULE DxgiDLL = LoadLibraryA("dxgi.dll");
313       Если (DxgiDLL)
315         Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS DXGIGetDebugInterface1FnPtr = (FDXGIGetDebugInterface1)(GetProcAddress(DxgiDLL, "DXGIGetDebugInterface1"));
317         Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS FreeLibrary(DxgiDLL);
321       Если (DXGIGetDebugInterface1FnPtr)
323         Объявляет — IID GraphicsAnalysisID;
324         Если (SUCCEEDED(IIDFromString(L"{9F251514-9D4D-4902-9D60-18988AB7D4B5}", &GraphicsAnalysisID)))
326           Объявляет — TRefCountPtr<IUnknown> GraphicsAnalysis;
327           Если (SUCCEEDED(DXGIGetDebugInterface1FnPtr(0, GraphicsAnalysisID, (void**)GraphicsAnalysis.GetInitReference())))
330             Записывает в bUnderGPUCapture значение true
337   Если (bUnderGPUCapture)
339     Вызывает FDynamicRHI::EnableIdealGPUCaptureOptions(true)
344 Объявляет — const int32 MaximumResourceHeapSize = GetParentAdapter()->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Standard);
345 Объявляет — const int32 MaximumSamplerHeapSize = GetParentAdapter()->GetMaxDescriptorsForHeapType(ERHIDescriptorHeapType::Sampler);
349 Вызывает check(GGlobalResourceDescriptorHeapSize <= MaximumResourceHeapSize || MaximumResourceHeapSize < 0)
350 Вызывает check(GGlobalSamplerDescriptorHeapSize <= MaximumSamplerHeapSize)
352 Вызывает check(GGlobalSamplerHeapSize <= MaximumSamplerHeapSize)
354 Вызывает check(GOnlineDescriptorHeapSize <= GGlobalResourceDescriptorHeapSize)
356 Объявляет — bool bFullyBindless = false;
358 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
359   Вызывает BindlessDescriptorManager.Init()
361   Записывает в bFullyBindless значение IsBindlessFullyEnabled(BindlessDescriptorManager.GetConfiguration())
364 Вызывает DescriptorHeapManager.Init(bFullyBindless ? 0 : GGlobalResourceDescriptorHeapSize, bFullyBindless ? 0 : GGlobalSamplerDescriptorHeapSize)
366 Если (!bFullyBindless)
368   Вызывает GlobalSamplerHeap.Init(GGlobalSamplerHeapSize)
372 Объявляет — const uint32 HeapSize = bFullyBindless ? GBindlessOnlineDescriptorHeapSize : GOnlineDescriptorHeapSize;
373 Объявляет — const uint32 BlockSize = bFullyBindless ? GBindlessOnlineDescriptorHeapBlockSize : GOnlineDescriptorHeapBlockSize;
375 Вызывает OnlineDescriptorManager.Init(HeapSize, BlockSize, bFullyBindless)
379 Вызывает CreateDefaultViews()
382 Вызывает UpdateConstantBufferPageProperties()
384 Вызывает UpdateMSAASettings()
386 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
387   Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM6)
389     Вызывает check(RayTracingCompactionRequestHandler == nullptr)
390     Записывает в RayTracingCompactionRequestHandler значение new FD3D12RayTracingCompactionRequestHandler(this)
391     Перебор — for (FD3D12Queue& Queue : Queues)
393       Объявляет — const size_t DispatchRaysSize = sizeof(D3D12_DISPATCH_RAYS_DESC);
395       Объявляет — const D3D12_RESOURCE_DESC DispatchRaysBufferDesc = CD3DX12_RESOURCE_DESC::Buffer(DispatchRaysSize, D3D12RHI_RESOURCE_FLAG_ALLOW_INDIRECT_BUFFER | D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS);
396       Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("DispatchRaysDescBuffer"), DispatchRaysSize, 0, EBufferUsageFlags::DrawIndirect) .SetGPUMask(GetGPUMask()) .SetInitialState(ERHIAccess::IndirectArgs);
401       Записывает в Queue.RayTracingDispatchRaysDescBuffer значение GetParentAdapter()->CreateRHIBuffer( DispatchRaysBufferDesc, 256, CreateDesc, ED3D12ResourceStateMode::MultiState, ED3D12Access::IndirectArgs)
411 Вызывает check(!ImmediateCommandContext)
412 Записывает в ImmediateCommandContext значение FD3D12DynamicRHI::GetD3DRHI()->CreateCommandContext(this, ED3D12QueueType::Direct, true)
416 Перебор — for (FD3D12Queue& Queue : Queues)
418   Записывает в Queue.DiagnosticBuffer значение MakeUnique<FD3D12DiagnosticBuffer>(Queue)
```

<a id="sym-1267251"></a>

## FD3D12Device::SetupAfterDeviceCreation::__anon8efe6f910102

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 222 · function

```
FD3D12Device::SetupAfterDeviceCreation::__anon8efe6f910102(const D3D12_FEATURE_DATA_FORMAT_SUPPORT& InSupport, EPixelFormatCapabilities UnrealCap, D3D12_FORMAT_SUPPORT1 InFlags)
```

Лямбда AST · строки 222–227

```
221 Захват лямбды — [&Capabilities]
223 Если (EnumHasAnyFlags(InSupport.Support1, InFlags))
225   Вызывает EnumAddFlags(Capabilities, UnrealCap)
```

<a id="sym-1267252"></a>

## FD3D12Device::SetupAfterDeviceCreation::__anon8efe6f910202

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 229 · function

```
FD3D12Device::SetupAfterDeviceCreation::__anon8efe6f910202(const D3D12_FEATURE_DATA_FORMAT_SUPPORT& InSupport, EPixelFormatCapabilities UnrealCap, D3D12_FORMAT_SUPPORT2 InFlags)
```

Лямбда AST · строки 229–234

```
228 Захват лямбды — [&Capabilities]
230 Если (EnumHasAnyFlags(InSupport.Support2, InFlags))
232   Вызывает EnumAddFlags(Capabilities, UnrealCap)
```

<a id="sym-1267253"></a>

## FD3D12Queue::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 422 · function

```
void FD3D12Queue::CleanupResources()
```

AST · строки 422–427

```
424 Вызывает ObjectPool.Contexts.CleanupResources()
425 Вызывает ObjectPool.Allocators.CleanupResources()
426 Вызывает ObjectPool.Lists.CleanupResources()
```

<a id="sym-1267254"></a>

## FD3D12Device::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 429 · function

```
void FD3D12Device::CleanupResources()
```

AST · строки 429–450

```
431 Перебор — for (FD3D12Queue& Queue : Queues)
433   Вызывает Queue.CleanupResources()
436 Перебор — for (FD3D12OfflineDescriptorManager& Manager : OfflineDescriptorManagers)
438   Вызывает Manager.CleanupResources()
440 Вызывает OnlineDescriptorManager.CleanupResources()
441 Вызывает GlobalSamplerHeap.CleanupResources()
443 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
444   Вызывает BindlessDescriptorManager.CleanupResources()
447 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
448   Вызывает CleanupRayTracing()
```

<a id="sym-1267255"></a>

## FD3D12Device::CreateDefaultViews

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 452 · function

```
void FD3D12Device::CreateDefaultViews()
```

AST · строки 452–512

```
455 Объявляет — D3D12_SHADER_RESOURCE_VIEW_DESC SRVDesc{};
456 Записывает в SRVDesc.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
457 Записывает в SRVDesc.ViewDimension значение D3D12_SRV_DIMENSION_TEXTURE2D
458 Записывает в SRVDesc.Shader4ComponentMapping значение D3D12_DEFAULT_SHADER_4_COMPONENT_MAPPING
459 Записывает в SRVDesc.Texture2D.MipLevels значение 1
460 Записывает в SRVDesc.Texture2D.MostDetailedMip значение 0
461 Записывает в SRVDesc.Texture2D.ResourceMinLODClamp значение 0.0f
463 Записывает в DefaultViews.NullSRV значение GetOfflineDescriptorManager(ERHIDescriptorHeapType::Standard).AllocateHeapSlot()
464 Вызывает GetDevice()->CreateShaderResourceView(nullptr, &SRVDesc, DefaultViews.NullSRV)
468 Объявляет — D3D12_RENDER_TARGET_VIEW_DESC RTVDesc{};
469 Записывает в RTVDesc.Format значение DXGI_FORMAT_B8G8R8A8_UNORM
470 Записывает в RTVDesc.ViewDimension значение D3D12_RTV_DIMENSION_TEXTURE2D
471 Записывает в RTVDesc.Texture2D.MipSlice значение 0
473 Записывает в DefaultViews.NullRTV значение GetOfflineDescriptorManager(ERHIDescriptorHeapType::RenderTarget).AllocateHeapSlot()
474 Вызывает GetDevice()->CreateRenderTargetView(nullptr, &RTVDesc, DefaultViews.NullRTV)
478 Объявляет — D3D12_UNORDERED_ACCESS_VIEW_DESC UAVDesc{};
479 Записывает в UAVDesc.Format значение DXGI_FORMAT_R8G8B8A8_UNORM
480 Записывает в UAVDesc.ViewDimension значение D3D12_UAV_DIMENSION_TEXTURE2D
481 Записывает в UAVDesc.Texture2D.MipSlice значение 0
483 Записывает в DefaultViews.NullUAV значение GetOfflineDescriptorManager(ERHIDescriptorHeapType::Standard).AllocateHeapSlot()
484 Вызывает GetDevice()->CreateUnorderedAccessView(nullptr, nullptr, &UAVDesc, DefaultViews.NullUAV)
488 Объявляет — D3D12_DEPTH_STENCIL_VIEW_DESC DSVDesc{};
489 Записывает в DSVDesc.Format значение DXGI_FORMAT_D32_FLOAT
490 Записывает в DSVDesc.ViewDimension значение D3D12_DSV_DIMENSION_TEXTURE2D
491 Записывает в DSVDesc.Texture2D.MipSlice значение 0
493 Записывает в DefaultViews.NullDSV значение GetOfflineDescriptorManager(ERHIDescriptorHeapType::DepthStencil).AllocateHeapSlot()
494 Вызывает GetDevice()->CreateDepthStencilView(nullptr, &DSVDesc, DefaultViews.NullDSV)
498 Объявляет — D3D12_CONSTANT_BUFFER_VIEW_DESC CBVDesc{};
500 Записывает в DefaultViews.NullCBV значение GetOfflineDescriptorManager(ERHIDescriptorHeapType::Standard).AllocateHeapSlot()
501 Вызывает GetDevice()->CreateConstantBufferView(&CBVDesc, DefaultViews.NullCBV)
505 Объявляет — const FSamplerStateInitializerRHI SamplerDesc(SF_Trilinear, AM_Clamp, AM_Clamp, AM_Clamp);
506 Записывает в DefaultViews.DefaultSampler значение CreateSampler(SamplerDesc, GetGPUIndex() > 0 ? GetParentAdapter()->GetDevice(0)->DefaultViews.DefaultSampler : nullptr)
510 Вызывает check(DefaultViews.DefaultSampler->ID == 0)
```

<a id="sym-1267256"></a>

## FD3D12Device::UpdateConstantBufferPageProperties

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 514 · function

```
void FD3D12Device::UpdateConstantBufferPageProperties()
```

AST · строки 514–528

```
517 Объявляет — bool bForceWriteBackConstantBuffers = false;
519 Если (bForceWriteBackConstantBuffers)
521   Записывает в ConstantBufferPageProperties значение GetDevice()->GetCustomHeapProperties(0, D3D12_HEAP_TYPE_UPLOAD)
522   Записывает в ConstantBufferPageProperties.CPUPageProperty значение D3D12_CPU_PAGE_PROPERTY_WRITE_BACK
524 Иначе
526   Записывает в ConstantBufferPageProperties значение CD3DX12_HEAP_PROPERTIES(D3D12_HEAP_TYPE_UPLOAD)
```

<a id="sym-1267257"></a>

## FD3D12Device::UpdateMSAASettings

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 530 · function

```
void FD3D12Device::UpdateMSAASettings()
```

AST · строки 530–546

```
532 Вызывает check(DX_MAX_MSAA_COUNT == 8)
537 Записывает в AvailableMSAAQualities[0] значение 0xffffffff
538 Записывает в AvailableMSAAQualities[1] значение 0xffffffff
539 Записывает в AvailableMSAAQualities[2] значение 0
540 Записывает в AvailableMSAAQualities[3] значение 0xffffffff
541 Записывает в AvailableMSAAQualities[4] значение 0
542 Записывает в AvailableMSAAQualities[5] значение 0xffffffff
543 Записывает в AvailableMSAAQualities[6] значение 0xffffffff
544 Записывает в AvailableMSAAQualities[7] значение 0xffffffff
545 Записывает в AvailableMSAAQualities[8] значение 0
```

<a id="sym-1267258"></a>

## FD3D12Device::BlockUntilIdle

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 548 · function

```
void FD3D12Device::BlockUntilIdle()
```

AST · строки 548–577

```
551 Объявляет — TArray<FD3D12Payload*> Payloads;
552 Вызывает Payloads.Reserve(int32(ED3D12QueueType::Count))
554 Объявляет — TArray<FD3D12SyncPointRef, TInlineAllocator<(uint32)ED3D12QueueType::Count>> SyncPoints;
556 Цикл — for (uint32 QueueTypeIndex = 0; QueueTypeIndex < (uint32)ED3D12QueueType::Count; ++QueueTypeIndex)
558   Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, UE_D3D12_STATIC_FNAME("BlockUntilGPUIdle"));
560   Объявляет — FD3D12Payload* Payload = new FD3D12Payload(GetQueue((ED3D12QueueType)QueueTypeIndex));
561   Вызывает Payload->SyncPointsToSignal.Add(SyncPoint)
562   Записывает в Payload->bAlwaysSignal значение true
564   Вызывает Payloads.Add(Payload)
565   Вызывает SyncPoints.Add(SyncPoint)
567   Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SignalSyncPoint(Payload, SyncPoint))
570 Вызывает FD3D12DynamicRHI::GetD3DRHI()->SubmitPayloads(MoveTemp(Payloads))
573 Перебор — for (FD3D12SyncPointRef& SyncPoint : SyncPoints)
575   Вызывает SyncPoint->Wait()
```

<a id="sym-1267259"></a>

## FD3D12Device::GetResourceAllocationInfoUncached

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 579 · function

```
D3D12_RESOURCE_ALLOCATION_INFO FD3D12Device::GetResourceAllocationInfoUncached(const FD3D12ResourceDesc & InDesc)
```

AST с фрагментами · строки 579–623

```
581 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Result;
583 Ветка препроцессора — #if INTEL_EXTENSIONS
584   Если (InDesc.bRequires64BitAtomicSupport && IsRHIDeviceIntel() && GDX12INTCAtomicUInt64Emulation)
586     Объявляет — FD3D12ResourceDesc LocalDesc = InDesc;
588     Объявляет — INTC_D3D12_RESOURCE_DESC_0001 IntelLocalDesc{};
589     Записывает в IntelLocalDesc.pD3D12Desc значение &LocalDesc
590     Записывает в IntelLocalDesc.EmulatedTyped64bitAtomics значение true
592     Записывает в Result значение INTC_D3D12_GetResourceAllocationInfo(FD3D12DynamicRHI::GetD3DRHI()->GetIntelExtensionContext(), 0, 1, &IntelLocalDesc)
594   Фрагмент с неоднозначным синтаксисом — else
596 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
597   Если (InDesc.SupportsUncompressedUAV())
600     Объявляет — const CD3DX12_RESOURCE_DESC1 LocalDesc(InDesc);
602     Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
604     Объявляет — const UINT32 NumCastableFormats = CastableFormats.Num();
605     Объявляет — D3D12_RESOURCE_ALLOCATION_INFO1* NoExtraAllocationInfo = nullptr;
607     Объявляет — const DXGI_FORMAT* const Formats[] = { CastableFormats.GetData() };
609     Записывает в Result значение GetParentAdapter()->GetD3DDevice12()->GetResourceAllocationInfo3(0, 1, &LocalDesc, &NumCastableFormats, Formats, NoExtraAllocationInfo)
611   Фрагмент с неоднозначным синтаксисом — else
614 Записывает в Result значение GetDevice()->GetResourceAllocationInfo(0, 1, &InDesc)
615 Если (Result.SizeInBytes == UINT64_MAX)
618   Вызывает UE_LOGF(LogD3D12RHI, Error, "D3D12 GetResourceAllocationInfo failed - likely a resource was requested that has invalid allocation info (e.g. is an invalid texture size)")
619   Вызывает UE_LOGF(LogD3D12RHI, Error, "     W %llu H %d depth %d mips %d pf %d", InDesc.Width, InDesc.Height, InDesc.DepthOrArraySize, InDesc.MipLevels, InDesc.PixelFormat)
622 Возвращает Result
```

<a id="sym-1267260"></a>

## FD3D12Device::GetResourceAllocationInfo

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 625 · function

```
D3D12_RESOURCE_ALLOCATION_INFO FD3D12Device::GetResourceAllocationInfo(const FD3D12ResourceDesc & InDesc)
```

AST · строки 625–657

```
627 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO Result;
629 Объявляет — const uint64 Hash = CityHash64((const char*)&InDesc, sizeof(FD3D12ResourceDesc));
632 Вызывает ResourceAllocationInfoMapMutex.ReadLock()
633 Объявляет — D3D12_RESOURCE_ALLOCATION_INFO* CachedInfo = ResourceAllocationInfoMap.Find(Hash);
634 Если (CachedInfo)
638   Записывает в Result значение *CachedInfo
639   Вызывает ResourceAllocationInfoMapMutex.ReadUnlock()
640   Возвращает Result
643 Вызывает ResourceAllocationInfoMapMutex.ReadUnlock()
645 Записывает в Result значение GetResourceAllocationInfoUncached(InDesc)
647 Вызывает ResourceAllocationInfoMapMutex.WriteLock()
649 Записывает в CachedInfo значение ResourceAllocationInfoMap.Find(Hash)
650 Если (CachedInfo == nullptr)
652   Вызывает ResourceAllocationInfoMap.Add(Hash, Result)
654 Вызывает ResourceAllocationInfoMapMutex.WriteUnlock()
656 Возвращает Result
```

<a id="sym-1267261"></a>

## FD3D12Device::ObtainContext

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 659 · function

```
FD3D12ContextCommon * FD3D12Device::ObtainContext(ED3D12QueueType QueueType)
```

AST · строки 659–675

```
661 Объявляет — FD3D12ContextCommon* Context = Queues[(uint32)QueueType].ObjectPool.Contexts.Pop();
662 Если (!Context)
664   Выбор ветви — switch (QueueType)
666     Ветка default
666       Вызывает checkNoEntry()
667     Ветка ED3D12QueueType::Direct
667       Записывает в Context значение FD3D12DynamicRHI::GetD3DRHI()->CreateCommandContext(this, QueueType, false)
667       Выходит из ближайшего цикла или switch — break;
668     Ветка ED3D12QueueType::Async
668       Записывает в Context значение FD3D12DynamicRHI::GetD3DRHI()->CreateCommandContext(this, QueueType, false)
668       Выходит из ближайшего цикла или switch — break;
669     Ветка ED3D12QueueType::Copy
669       Записывает в Context значение new FD3D12ContextCopy(this)
669       Выходит из ближайшего цикла или switch — break;
673 Вызывает check(Context)
674 Возвращает Context
```

<a id="sym-1267262"></a>

## FD3D12Device::ReleaseContext

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 677 · function

```
void FD3D12Device::ReleaseContext(FD3D12ContextCommon * Context)
```

AST · строки 677–682

```
679 Вызывает check(Context && !Context->IsOpen())
681 Вызывает Queues[(uint32)Context->QueueType].ObjectPool.Contexts.Push(Context)
```

<a id="sym-1267263"></a>

## FD3D12Device::ObtainCommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 684 · function

```
FD3D12CommandAllocator * FD3D12Device::ObtainCommandAllocator(ED3D12QueueType QueueType)
```

AST · строки 684–694

```
686 Объявляет — FD3D12CommandAllocator* Allocator = Queues[(uint32)QueueType].ObjectPool.Allocators.Pop();
687 Если (!Allocator)
689   Записывает в Allocator значение new FD3D12CommandAllocator(this, QueueType)
692 Вызывает check(Allocator)
693 Возвращает Allocator
```

<a id="sym-1267264"></a>

## FD3D12Device::ReleaseCommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 696 · function

```
void FD3D12Device::ReleaseCommandAllocator(FD3D12CommandAllocator * Allocator)
```

AST · строки 696–701

```
698 Вызывает check(Allocator)
699 Вызывает Allocator->Reset()
700 Вызывает Queues[(uint32)Allocator->QueueType].ObjectPool.Allocators.Push(Allocator)
```

<a id="sym-1267265"></a>

## FD3D12Device::ObtainCommandList

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 703 · function

```
FD3D12CommandList * FD3D12Device::ObtainCommandList(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

AST · строки 703–719

```
705 Вызывает check(CommandAllocator->Device == this)
707 Объявляет — FD3D12CommandList* List = Queues[(uint32)CommandAllocator->QueueType].ObjectPool.Lists.Pop();
708 Если (!List)
710   Записывает в List значение new FD3D12CommandList(CommandAllocator, TimestampAllocator, PipelineStatsAllocator)
712 Иначе
714   Вызывает List->Reset(CommandAllocator, TimestampAllocator, PipelineStatsAllocator)
717 Вызывает check(List)
718 Возвращает List
```

<a id="sym-1267266"></a>

## FD3D12Device::ReleaseCommandList

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 721 · function

```
void FD3D12Device::ReleaseCommandList(FD3D12CommandList * CommandList)
```

AST · строки 721–725

```
723 Вызывает check(CommandList)
724 Вызывает Queues[(uint32)CommandList->QueueType].ObjectPool.Lists.Push(CommandList)
```

<a id="sym-1267267"></a>

## FD3D12Device::ObtainQueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 727 · function

```
TRefCountPtr<FD3D12QueryHeap> FD3D12Device::ObtainQueryHeap(ED3D12QueueType QueueType,D3D12_QUERY_TYPE QueryType)
```

AST · строки 727–779

```
729 Объявляет — D3D12_QUERY_HEAP_TYPE HeapType;
730 Выбор ветви — switch (QueryType)
732   Ветка default
733     Вызывает checkNoEntry()
734     Возвращает nullptr
736   Ветка D3D12_QUERY_TYPE_OCCLUSION
737     Записывает в HeapType значение D3D12_QUERY_HEAP_TYPE_OCCLUSION
738     Выходит из ближайшего цикла или switch — break;
740   Ветка D3D12_QUERY_TYPE_TIMESTAMP
741     Если (QueueType == ED3D12QueueType::Copy)
744       Если (!GetParentAdapter()->AreCopyQueueTimestampQueriesSupported())
745         Возвращает nullptr
747       Записывает в HeapType значение D3D12_QUERY_HEAP_TYPE_COPY_QUEUE_TIMESTAMP
749     Иначе
751       Записывает в HeapType значение D3D12_QUERY_HEAP_TYPE_TIMESTAMP
753     Выходит из ближайшего цикла или switch — break;
755   Ветка D3D12_QUERY_TYPE_PIPELINE_STATISTICS
756   Ветка препроцессора — #if D3D12RHI_ENABLE_PIPELINE_STATISTICS
757     Если (QueueType != ED3D12QueueType::Direct)
760       Возвращает nullptr
762     Записывает в HeapType значение D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS
763     Выходит из ближайшего цикла или switch — break;
764     Ветка препроцессора — #else
765       Возвращает nullptr
769 Объявляет — FD3D12QueryHeap* QueryHeap = QueryHeapPool[GetQueryHeapPoolIndex(HeapType)].Pop();
770 Если (!QueryHeap)
772   Записывает в QueryHeap значение new FD3D12QueryHeap(this, QueryType, HeapType)
775 Вызывает check(QueryHeap->QueryType == QueryType)
776 Вызывает check(QueryHeap->HeapType == HeapType)
778 Возвращает QueryHeap
```

<a id="sym-1267268"></a>

## FD3D12Device::ReleaseQueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 781 · function

```
void FD3D12Device::ReleaseQueryHeap(FD3D12QueryHeap * QueryHeap)
```

AST · строки 781–785

```
783 Вызывает check(QueryHeap)
784 Вызывает QueryHeapPool[GetQueryHeapPoolIndex(QueryHeap->HeapType)].Push(QueryHeap)
```

<a id="sym-1267269"></a>

## FD3D12Device::GetTimestampFrequency

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 787 · function

```
uint64 FD3D12Device::GetTimestampFrequency(ED3D12QueueType QueueType)
```

AST · строки 787–794

```
789 Вызывает check(QueueType != ED3D12QueueType::Copy || GetParentAdapter()->AreCopyQueueTimestampQueriesSupported())
791 Объявляет — uint64 Frequency;
792 Вызывает VERIFYD3D12RESULT(Queues[(uint32)QueueType].D3DCommandQueue->GetTimestampFrequency(&Frequency))
793 Возвращает Frequency
```

<a id="sym-1267270"></a>

## FD3D12Device::InitExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 796 · function

```
void FD3D12Device::InitExplicitDescriptorHeap()
```

AST · строки 796–802

```
798 Вызывает check(ExplicitDescriptorHeapCache == nullptr)
799 Записывает в ExplicitDescriptorHeapCache значение new FD3D12ExplicitDescriptorHeapCache(this)
```

<a id="sym-1267271"></a>

## FD3D12Device::DestroyExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12Device.cpp, строка 804 · function

```
void FD3D12Device::DestroyExplicitDescriptorCache()
```

AST · строки 804–808

```
806 Операция — delete ExplicitDescriptorHeapCache
807 Записывает в ExplicitDescriptorHeapCache значение nullptr
```

<a id="sym-1267272"></a>

## FD3D12DiagnosticBuffer::ToGPUAddress

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 45 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12DiagnosticBuffer::ToGPUAddress(void * Ptr) const
```

AST · строки 45–48

```
47 Возвращает GpuAddress + (uintptr_t(Ptr) - uintptr_t(Data))
```

<a id="sym-1267273"></a>

## FD3D12DiagnosticBuffer::FD3D12DiagnosticBuffer

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 51 · prototype

```
FD3D12DiagnosticBuffer::FD3D12DiagnosticBuffer(FD3D12Queue & Queue)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269996)

<a id="sym-1267274"></a>

## FD3D12DiagnosticBuffer::~FD3D12DiagnosticBuffer

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 52 · prototype

```
FD3D12DiagnosticBuffer::~FD3D12DiagnosticBuffer()
```

[Разбор связанной реализации](symbols-1270.md#sym-1269997)

<a id="sym-1267275"></a>

## FD3D12DiagnosticBuffer::GetGPUQueueData

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 54 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12DiagnosticBuffer::GetGPUQueueData() const
```

Возвращает результат ToGPUAddress с аргументами Data. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает ToGPUAddress(Data)
```

<a id="sym-1267276"></a>

## FD3D12DiagnosticBuffer::GetGPUQueueMarkerIn

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 57 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12DiagnosticBuffer::GetGPUQueueMarkerIn() const
```

Возвращает результат ToGPUAddress с аргументами &Data->MarkerIn . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает ToGPUAddress(&Data->MarkerIn )
```

<a id="sym-1267277"></a>

## FD3D12DiagnosticBuffer::GetGPUQueueMarkerOut

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 58 · function

```
D3D12_GPU_VIRTUAL_ADDRESS FD3D12DiagnosticBuffer::GetGPUQueueMarkerOut() const
```

Возвращает результат ToGPUAddress с аргументами &Data->MarkerOut. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает ToGPUAddress(&Data->MarkerOut)
```

<a id="sym-1267278"></a>

## FD3D12DiagnosticBuffer::ReadMarkerIn

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 60 · function

```
uint32 FD3D12DiagnosticBuffer::ReadMarkerIn() const
```

AST · строки 60–60

```
60 Возвращает Data->MarkerIn
```

<a id="sym-1267279"></a>

## FD3D12DiagnosticBuffer::ReadMarkerOut

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 61 · function

```
uint32 FD3D12DiagnosticBuffer::ReadMarkerOut() const
```

AST · строки 61–61

```
61 Возвращает Data->MarkerOut
```

<a id="sym-1267280"></a>

## FD3D12DiagnosticBuffer::IsValid

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 64 · function

```
bool FD3D12DiagnosticBuffer::IsValid() const
```

Возвращает результат Resource.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает Resource.IsValid()
```

<a id="sym-1267281"></a>

## FD3D12Timing::FD3D12Timing

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 80 · prototype

```
FD3D12Timing::FD3D12Timing(FD3D12Queue & Queue)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267240)

<a id="sym-1267282"></a>

## FD3D12Queue::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 88 · prototype

```
void FD3D12Queue::CleanupResources()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267253)

<a id="sym-1267283"></a>

## FD3D12Queue::FinalizePayload

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 133 · prototype

```
uint64 FD3D12Queue::FinalizePayload(bool bRequiresSignal,FPayloadArray & PayloadsToHandDown)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269139)

Комментарий исходника

```
Batches the current payload's command lists, returning the latest fence value signaled for this queue.
```

<a id="sym-1267284"></a>

## FD3D12Queue::ExecuteCommandLists

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 136 · prototype

```
void FD3D12Queue::ExecuteCommandLists(TArrayView<ID3D12CommandList * > D3DCommandLists,TArrayView<FD3D12ResidencySet * > ResidencySets)
```

[Разбор связанной реализации](symbols-1270.md#sym-1270000)

Комментарий исходника

```
Call the underlying ID3D12Queue::ExecuteCommandLists function
```

<a id="sym-1267285"></a>

## FD3D12Queue::FD3D12Queue

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 142 · prototype

```
FD3D12Queue::FD3D12Queue(FD3D12Device * Device,ED3D12QueueType QueueType,int32 QueueIndex)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267241)

<a id="sym-1267286"></a>

## FD3D12Queue::~FD3D12Queue

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 143 · prototype

```
FD3D12Queue::~FD3D12Queue()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267242)

<a id="sym-1267287"></a>

## FD3D12Queue::GetProfilerQueue

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 145 · prototype

```
UE::RHI::GPUProfiler::FQueue FD3D12Queue::GetProfilerQueue() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267243)

<a id="sym-1267288"></a>

## FD3D12Device::FD3D12Device

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 156 · prototype

```
FD3D12Device::FD3D12Device(FRHIGPUMask InGPUMask,FD3D12Adapter * InAdapter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267244)

<a id="sym-1267289"></a>

## FD3D12Device::~FD3D12Device

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 157 · prototype

```
FD3D12Device::~FD3D12Device()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267245)

<a id="sym-1267290"></a>

## FD3D12Device::GetDevice

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 159 · prototype

```
ID3D12Device * FD3D12Device::GetDevice()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267248)

<a id="sym-1267291"></a>

## FD3D12Device::GetTimestampFrequency

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 161 · prototype

```
uint64 FD3D12Device::GetTimestampFrequency(ED3D12QueueType QueueType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267269)

<a id="sym-1267292"></a>

## FD3D12Device::BlockUntilIdle

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 164 · prototype

```
void FD3D12Device::BlockUntilIdle()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267258)

Комментарий исходника

```
Misc
```

<a id="sym-1267293"></a>

## FD3D12Device::GetResourceAllocationInfoUncached

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 165 · prototype

```
D3D12_RESOURCE_ALLOCATION_INFO FD3D12Device::GetResourceAllocationInfoUncached(const FD3D12ResourceDesc & InDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267259)

<a id="sym-1267294"></a>

## FD3D12Device::GetResourceAllocationInfo

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 166 · prototype

```
D3D12_RESOURCE_ALLOCATION_INFO FD3D12Device::GetResourceAllocationInfo(const FD3D12ResourceDesc & InDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267260)

<a id="sym-1267295"></a>

## FD3D12Device::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 169 · prototype

```
void FD3D12Device::CopyDescriptors(ID3D12Device * D3DDevice,D3D12_CPU_DESCRIPTOR_HANDLE Destination,const D3D12_CPU_DESCRIPTOR_HANDLE * Source,uint32 NumSourceDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269988)

Комментарий исходника

```
Specialized wrapper of ID3D12Device::CopyDescriptors for a common case of a single descriptor range. Similar to CopyDescriptorsSimple(), except source is provided as an array.
```

<a id="sym-1267296"></a>

## FD3D12Device::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 170 · function

```
void FD3D12Device::CopyDescriptors(D3D12_CPU_DESCRIPTOR_HANDLE Destination,const D3D12_CPU_DESCRIPTOR_HANDLE * Source,uint32 NumSourceDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type)
```

AST · строки 170–173

```
172 Вызывает CopyDescriptors(GetDevice(), Destination, Source, NumSourceDescriptors, Type)
```

<a id="sym-1267297"></a>

## FD3D12Device::InitExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 175 · prototype

```
void FD3D12Device::InitExplicitDescriptorHeap()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267270)

<a id="sym-1267298"></a>

## FD3D12Device::GetExplicitDescriptorHeapCache

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 176 · function

```
FD3D12ExplicitDescriptorHeapCache * FD3D12Device::GetExplicitDescriptorHeapCache()
```

AST · строки 176–176

```
176 Возвращает ExplicitDescriptorHeapCache
```

<a id="sym-1267299"></a>

## FD3D12Device::InitRayTracing

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 180 · prototype

```
void FD3D12Device::InitRayTracing()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268386)

<a id="sym-1267300"></a>

## FD3D12Device::CleanupRayTracing

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 181 · prototype

```
void FD3D12Device::CleanupRayTracing()
```

[Разбор связанной реализации](symbols-1269.md#sym-1268387)

<a id="sym-1267301"></a>

## FD3D12Device::GetRayTracingPipelineCache

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 183 · function

```
FD3D12RayTracingPipelineCache * FD3D12Device::GetRayTracingPipelineCache()
```

AST · строки 183–183

```
183 Возвращает RayTracingPipelineCache
```

<a id="sym-1267302"></a>

## FD3D12Device::GetRayTracingDispatchRaysDescBuffer

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 184 · function

```
FD3D12Buffer * FD3D12Device::GetRayTracingDispatchRaysDescBuffer(ED3D12QueueType QueueType)
```

AST · строки 184–184

```
184 Возвращает Queues[(uint32)QueueType].RayTracingDispatchRaysDescBuffer
```

<a id="sym-1267303"></a>

## FD3D12Device::GetRayTracingCompactionRequestHandler

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 185 · function

```
FD3D12RayTracingCompactionRequestHandler * FD3D12Device::GetRayTracingCompactionRequestHandler()
```

AST · строки 185–185

```
185 Возвращает RayTracingCompactionRequestHandler
```

<a id="sym-1267304"></a>

## FD3D12Device::DeserializeRayTracingStateObject

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 187 · prototype

```
TRefCountPtr<ID3D12StateObject> FD3D12Device::DeserializeRayTracingStateObject(D3D12_SHADER_BYTECODE Bytecode,ID3D12RootSignature * RootSignature)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269990)

<a id="sym-1267305"></a>

## FD3D12Device::GetRaytracingAccelerationStructurePrebuildInfo

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 189 · prototype

```
void FD3D12Device::GetRaytracingAccelerationStructurePrebuildInfo(const D3D12_BUILD_RAYTRACING_ACCELERATION_STRUCTURE_INPUTS * pDesc,D3D12_RAYTRACING_ACCELERATION_STRUCTURE_PREBUILD_INFO * pInfo)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269989)

<a id="sym-1267306"></a>

## FD3D12Device::GetRayTracingPipelineInfo

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 194 · prototype

```
bool FD3D12Device::GetRayTracingPipelineInfo(ID3D12StateObject * Pipeline,FD3D12RayTracingPipelineInfo * OutInfo)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269991)

Комментарий исходника

```
Queries ray tracing pipeline state object metrics such as VGPR usage (if available/supported). Returns true if query succeeded.
```

<a id="sym-1267307"></a>

## FD3D12Device::GetGlobalSamplerHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 198 · function

```
FD3D12GlobalOnlineSamplerHeap & FD3D12Device::GetGlobalSamplerHeap()
```

Границы Ctags · строки 198–198

```
198 Возвращает GlobalSamplerHeap
```

<a id="sym-1267308"></a>

## FD3D12Device::GetConstantBufferPageProperties

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 200 · function

```
const D3D12_HEAP_PROPERTIES & FD3D12Device::GetConstantBufferPageProperties()
```

Границы Ctags · строки 200–200

```
200 Возвращает ConstantBufferPageProperties
```

<a id="sym-1267309"></a>

## FD3D12Device::GetDescriptorHeapManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 203 · function

```
FD3D12DescriptorHeapManager & FD3D12Device::GetDescriptorHeapManager()
```

Границы Ctags · строки 203–203

```
203 Возвращает DescriptorHeapManager
```

<a id="sym-1267310"></a>

## FD3D12Device::GetBindlessDescriptorAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 205 · function

```
FD3D12BindlessDescriptorAllocator & FD3D12Device::GetBindlessDescriptorAllocator()
```

Границы Ctags · строки 205–205

```
205 Возвращает BindlessDescriptorAllocator
```

<a id="sym-1267311"></a>

## FD3D12Device::GetBindlessDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 206 · function

```
FD3D12BindlessDescriptorManager & FD3D12Device::GetBindlessDescriptorManager()
```

Границы Ctags · строки 206–206

```
206 Возвращает BindlessDescriptorManager
```

<a id="sym-1267312"></a>

## FD3D12Device::GetOnlineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 208 · function

```
FD3D12OnlineDescriptorManager & FD3D12Device::GetOnlineDescriptorManager()
```

Границы Ctags · строки 208–208

```
208 Возвращает OnlineDescriptorManager
```

<a id="sym-1267313"></a>

## FD3D12Device::GetOfflineDescriptorManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 209 · function

```
FD3D12OfflineDescriptorManager & FD3D12Device::GetOfflineDescriptorManager(ERHIDescriptorHeapType InType)
```

Границы Ctags · строки 209–213

```
211 Вызывает check(InType < ERHIDescriptorHeapType::Count)
212 Возвращает OfflineDescriptorManagers[static_cast<int>(InType)]
```

<a id="sym-1267314"></a>

## FD3D12Device::GetDefaultViews

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 215 · function

```
const FD3D12DefaultViews & FD3D12Device::GetDefaultViews() const
```

Границы Ctags · строки 215–215

```
215 Возвращает DefaultViews
```

<a id="sym-1267315"></a>

## FD3D12Device::GetDefaultBufferAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 218 · function

```
FD3D12DefaultBufferAllocator & FD3D12Device::GetDefaultBufferAllocator()
```

Границы Ctags · строки 218–218

```
218 Возвращает DefaultBufferAllocator
```

<a id="sym-1267316"></a>

## FD3D12Device::GetDefaultFastAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 219 · function

```
FD3D12FastAllocator & FD3D12Device::GetDefaultFastAllocator()
```

Границы Ctags · строки 219–219

```
219 Возвращает DefaultFastAllocator
```

<a id="sym-1267317"></a>

## FD3D12Device::GetTextureAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 220 · function

```
FD3D12TextureAllocatorPool & FD3D12Device::GetTextureAllocator()
```

Границы Ctags · строки 220–220

```
220 Возвращает TextureAllocator
```

<a id="sym-1267318"></a>

## FD3D12Device::GetResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 223 · function

```
FD3D12ResidencyManager & FD3D12Device::GetResidencyManager()
```

Границы Ctags · строки 223–223

```
223 Возвращает ResidencyManager
```

<a id="sym-1267319"></a>

## FD3D12Device::CreateSampler

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 226 · prototype

```
FD3D12SamplerState * FD3D12Device::CreateSampler(const FSamplerStateInitializerRHI & Initializer,FD3D12SamplerState * FirstLinkedObject)
```

[Разбор связанной реализации](symbols-1269.md#sym-1268960)

Комментарий исходника

```
Samplers
```

<a id="sym-1267320"></a>

## FD3D12Device::CreateSamplerInternal

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 227 · prototype

```
void FD3D12Device::CreateSamplerInternal(const D3D12_SAMPLER_DESC & Desc,D3D12_CPU_DESCRIPTOR_HANDLE Descriptor)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269987)

<a id="sym-1267321"></a>

## FD3D12Device::ObtainCommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 230 · prototype

```
FD3D12CommandAllocator * FD3D12Device::ObtainCommandAllocator(ED3D12QueueType QueueType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267263)

Комментарий исходника

```
Command Allocators
```

<a id="sym-1267322"></a>

## FD3D12Device::ReleaseCommandAllocator

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 231 · prototype

```
void FD3D12Device::ReleaseCommandAllocator(FD3D12CommandAllocator * Allocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267264)

<a id="sym-1267323"></a>

## FD3D12Device::GetDefaultCommandContext

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 234 · function

```
FD3D12CommandContext & FD3D12Device::GetDefaultCommandContext()
```

Границы Ctags · строки 234–234

```
234 Возвращает *ImmediateCommandContext
```

<a id="sym-1267324"></a>

## FD3D12Device::ObtainContext

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 235 · prototype

```
FD3D12ContextCommon * FD3D12Device::ObtainContext(ED3D12QueueType QueueType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267261)

<a id="sym-1267325"></a>

## FD3D12Device::ObtainContextCopy

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 236 · function

```
FD3D12ContextCopy * FD3D12Device::ObtainContextCopy()
```

AST · строки 236–236

```
236 Возвращает static_cast<FD3D12ContextCopy* >(ObtainContext(ED3D12QueueType::Copy ))
```

<a id="sym-1267326"></a>

## FD3D12Device::ObtainContextCompute

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 237 · function

```
FD3D12CommandContext * FD3D12Device::ObtainContextCompute()
```

AST · строки 237–237

```
237 Возвращает static_cast<FD3D12CommandContext*>(ObtainContext(ED3D12QueueType::Async ))
```

<a id="sym-1267327"></a>

## FD3D12Device::ObtainContextGraphics

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 238 · function

```
FD3D12CommandContext * FD3D12Device::ObtainContextGraphics()
```

AST · строки 238–238

```
238 Возвращает static_cast<FD3D12CommandContext*>(ObtainContext(ED3D12QueueType::Direct))
```

<a id="sym-1267328"></a>

## FD3D12Device::ReleaseContext

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 239 · prototype

```
void FD3D12Device::ReleaseContext(FD3D12ContextCommon * Context)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267262)

<a id="sym-1267329"></a>

## FD3D12Device::ObtainQueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 242 · prototype

```
TRefCountPtr<FD3D12QueryHeap> FD3D12Device::ObtainQueryHeap(ED3D12QueueType QueueType,D3D12_QUERY_TYPE QueryType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267267)

Комментарий исходника

```
Queries
```

<a id="sym-1267330"></a>

## FD3D12Device::ReleaseQueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 243 · prototype

```
void FD3D12Device::ReleaseQueryHeap(FD3D12QueryHeap * QueryHeap)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267268)

<a id="sym-1267331"></a>

## FD3D12Device::ObtainCommandList

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 246 · prototype

```
FD3D12CommandList * FD3D12Device::ObtainCommandList(FD3D12CommandAllocator * CommandAllocator,FD3D12QueryAllocator * TimestampAllocator,FD3D12QueryAllocator * PipelineStatsAllocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267265)

Комментарий исходника

```
Command Lists
```

<a id="sym-1267332"></a>

## FD3D12Device::ReleaseCommandList

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 247 · prototype

```
void FD3D12Device::ReleaseCommandList(FD3D12CommandList * CommandList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267266)

<a id="sym-1267333"></a>

## FD3D12Device::GetQueue

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 250 · function

```
FD3D12Queue & FD3D12Device::GetQueue(ED3D12QueueType QueueType)
```

Границы Ctags · строки 250–250

```
250 Возвращает Queues[(uint32)QueueType]
```

<a id="sym-1267334"></a>

## FD3D12Device::GetQueues

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 251 · function

```
TArrayView<FD3D12Queue> FD3D12Device::GetQueues()
```

AST · строки 251–251

```
251 Возвращает Queues
```

<a id="sym-1267335"></a>

## FD3D12Device::SetupAfterDeviceCreation

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 255 · prototype

```
void FD3D12Device::SetupAfterDeviceCreation()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267250)

Комментарий исходника

```
shared code for different D3D12  devices (e.g. PC DirectX12 and XboxOne) called
after device creation and GRHISupportsAsyncTextureCreation was set and before resource init
```

<a id="sym-1267336"></a>

## FD3D12Device::CleanupResources

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 256 · prototype

```
void FD3D12Device::CleanupResources()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267254)

<a id="sym-1267337"></a>

## FD3D12Device::CreateCommandList

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 259 · prototype

```
HRESULT FD3D12Device::CreateCommandList(UINT nodeMask,D3D12_COMMAND_LIST_TYPE type,ID3D12CommandAllocator * pCommandAllocator,ID3D12PipelineState * pInitialState,REFIID riid,void ** ppCommandList)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269999)

Комментарий исходника

```
Wrapper of ID3D12Device::CreateCommandList
```

<a id="sym-1267338"></a>

## FD3D12Device::CreateUnorderedAccessViewAlias

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 269 · prototype

```
void FD3D12Device::CreateUnorderedAccessViewAlias(ID3D12Resource * InResource,ID3D12Resource * InCounterResource,const D3D12_RESOURCE_DESC & InAliasResourceDesc,const D3D12_UNORDERED_ACCESS_VIEW_DESC & InAliasViewDesc,D3D12_CPU_DESCRIPTOR_HANDLE InOfflineCpuHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267339"></a>

## FD3D12Device::CreateDefaultViews

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 282 · prototype

```
void FD3D12Device::CreateDefaultViews()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267255)

Комментарий исходника

```
called by SetupAfterDeviceCreation() when the device gets initialized
```

<a id="sym-1267340"></a>

## FD3D12Device::UpdateMSAASettings

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 283 · prototype

```
void FD3D12Device::UpdateMSAASettings()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267257)

<a id="sym-1267341"></a>

## FD3D12Device::UpdateConstantBufferPageProperties

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 284 · prototype

```
void FD3D12Device::UpdateConstantBufferPageProperties()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267256)

<a id="sym-1267342"></a>

## FD3D12Device::FResidencyManager::FResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 288 · prototype

```
FD3D12Device::FResidencyManager::FResidencyManager(FD3D12Device & Parent)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267246)

<a id="sym-1267343"></a>

## FD3D12Device::FResidencyManager::~FResidencyManager

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 289 · prototype

```
FD3D12Device::FResidencyManager::~FResidencyManager()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267247)

<a id="sym-1267344"></a>

## FD3D12Device::DestroyExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12Device.h, строка 335 · prototype

```
void FD3D12Device::DestroyExplicitDescriptorCache()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267271)

<a id="sym-1267345"></a>

## FD3D12GPUFence::FD3D12GPUFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 9 · function

```
FD3D12GPUFence::FD3D12GPUFence(FName InName)
```

AST · строки 9–13

```
10 Инициализирует — : FRHIGPUFence(InName)
12 Вызывает Clear()
```

<a id="sym-1267346"></a>

## FD3D12GPUFence::Clear

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 15 · function

```
void FD3D12GPUFence::Clear()
```

AST · строки 15–19

```
17 Вызывает SyncPoints.Reset()
18 Вызывает SyncPoints.AddDefaulted(FRHIGPUMask::All().GetNumActive())
```

<a id="sym-1267347"></a>

## FD3D12GPUFence::Poll

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 21 · function

```
bool FD3D12GPUFence::Poll() const
```

AST · строки 21–24

```
23 Возвращает Poll(FRHIGPUMask::All())
```

<a id="sym-1267348"></a>

## FD3D12GPUFence::Poll

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 26 · function

```
bool FD3D12GPUFence::Poll(FRHIGPUMask GPUMask) const
```

AST · строки 26–43

```
28 Объявляет — bool bHasAnySyncPoint = false;
29 Перебор — for (uint32 Index : GPUMask)
31   Если (SyncPoints[Index])
33     Если (!SyncPoints[Index]->IsComplete())
35       Возвращает false
37     Записывает в bHasAnySyncPoint значение true
42 Возвращает bHasAnySyncPoint
```

<a id="sym-1267349"></a>

## FD3D12GPUFence::Wait

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 45 · function

```
void FD3D12GPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 45–54

```
47 Перебор — for (uint32 Index : GPUMask)
49   Если (SyncPoints[Index] && !SyncPoints[Index]->IsComplete())
51     Вызывает SyncPoints[Index]->Wait()
```

<a id="sym-1267350"></a>

## FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 56 · function

```
void FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

AST · строки 56–79

```
58 Объявляет — FD3D12GPUFence* Fence = FD3D12DynamicRHI::ResourceCast(FenceRHI);
59 Вызывает check(Fence)
61 Перебор — for (uint32 GPUIndex : RHICmdList.GetGPUMask())
63   Вызывает checkf(Fence->SyncPoints[GPUIndex] == nullptr, TEXT("The fence for the current GPU node has already been issued."))
65   Записывает в Fence->SyncPoints[GPUIndex] значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, FenceRHI->GetFName())
68 Вызывает Fence->NumPendingWriteCommands.Increment()
69 Вызывает RHICmdList.EnqueueLambda([Fence, SyncPoints = Fence->SyncPoints](FRHICommandListBase& ExecutingCmdList) { for (uint32 GPUIndex : ExecutingCmdList.GetGPUMask()) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); Context.SignalSyncPoint(SyncPoints[GPUIndex]); } Fence->NumPendingWriteCommands.Decrement(); })
```

<a id="sym-1267351"></a>

## FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon8f6578d20102

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 70 · function

```
FD3D12DynamicRHI::RHIWriteGPUFence_TopOfPipe::__anon8f6578d20102(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 70–78

```
69 Захват лямбды — [Fence, SyncPoints = Fence->SyncPoints]
71 Перебор — for (uint32 GPUIndex : ExecutingCmdList.GetGPUMask())
73   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
74   Вызывает Context.SignalSyncPoint(SyncPoints[GPUIndex])
77 Вызывает Fence->NumPendingWriteCommands.Decrement()
```

<a id="sym-1267352"></a>

## FD3D12DynamicRHI::RHICreateGPUFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 81 · function

```
FGPUFenceRHIRef FD3D12DynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 81–85

```
83 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateGPUFence"))
84 Возвращает new FD3D12GPUFence(Name)
```

<a id="sym-1267353"></a>

## FD3D12DynamicRHI::RHICreateStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 87 · function

```
FStagingBufferRHIRef FD3D12DynamicRHI::RHICreateStagingBuffer()
```

AST · строки 87–92

```
90 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/CreateStagingBuffer"))
91 Возвращает new FD3D12StagingBuffer(nullptr)
```

<a id="sym-1267354"></a>

## FD3D12DynamicRHI::RHILockStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 94 · function

```
void * FD3D12DynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 94–100

```
96 Объявляет — FD3D12StagingBuffer* StagingBuffer = FD3D12DynamicRHI::ResourceCast(StagingBufferRHI);
97 Вызывает check(StagingBuffer)
99 Возвращает StagingBuffer->Lock(Offset, SizeRHI)
```

<a id="sym-1267355"></a>

## FD3D12DynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 102 · function

```
void FD3D12DynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBufferRHI)
```

AST · строки 102–107

```
104 Объявляет — FD3D12StagingBuffer* StagingBuffer = FD3D12DynamicRHI::ResourceCast(StagingBufferRHI);
105 Вызывает check(StagingBuffer)
106 Вызывает StagingBuffer->Unlock()
```

<a id="sym-1267356"></a>

## FD3D12StagingBuffer::~FD3D12StagingBuffer

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 109 · function

```
FD3D12StagingBuffer::~FD3D12StagingBuffer()
```

Передаёт управление ResourceLocation.Clear без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает ResourceLocation.Clear()
```

<a id="sym-1267357"></a>

## FD3D12StagingBuffer::Lock

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 114 · function

```
void * FD3D12StagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

AST · строки 114–127

```
116 Вызывает check(!bIsLocked)
117 Записывает в bIsLocked значение true
118 Если (ResourceLocation.IsValid())
121   Возвращает reinterpret_cast<uint8*>(ResourceLocation.GetMappedBaseAddress()) + Offset
123 Иначе
125   Возвращает nullptr
```

<a id="sym-1267358"></a>

## FD3D12StagingBuffer::Unlock

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 129 · function

```
void FD3D12StagingBuffer::Unlock()
```

AST · строки 129–133

```
131 Вызывает check(bIsLocked)
132 Записывает в bIsLocked значение false
```

<a id="sym-1267359"></a>

## FD3D12ManualFence::FD3D12ManualFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 137 · function

```
FD3D12ManualFence::FD3D12ManualFence(FD3D12Adapter * InParent)
```

AST · строки 137–151

```
138 Инициализирует — : Parent(InParent)
140 Перебор — for (FD3D12Device* Device : Parent->GetDevices())
142   Перебор — for (FD3D12Queue& Queue : Device->GetQueues())
144     Объявляет — TRefCountPtr<ID3D12Fence> Fence;
145     Вызывает VERIFYD3D12RESULT(Parent->GetD3DDevice()->CreateFence(0, D3D12_FENCE_FLAG_NONE, IID_PPV_ARGS(Fence.GetInitReference())))
146     Вызывает Fence->SetName(TEXT("Manual Fence"))
148     Вызывает Fences.Add(&Queue, MoveTemp(Fence))
```

<a id="sym-1267360"></a>

## FD3D12ManualFence::GetCompletedFenceValue

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 153 · function

```
uint64 FD3D12ManualFence::GetCompletedFenceValue(bool bUpdateCachedFenceValue)
```

AST · строки 153–171

```
155 Если (bUpdateCachedFenceValue)
157   Объявляет — uint64 MinFenceValue = TNumericLimits<uint64>::Max();
159   Перебор — for (auto& [Queue, Fence] : Fences)
161     Записывает в MinFenceValue значение FMath::Min( Fence->GetCompletedValue(), MinFenceValue )
167   Записывает в CompletedFenceValue значение MinFenceValue
170 Возвращает CompletedFenceValue
```

<a id="sym-1267361"></a>

## FD3D12ManualFence::AdvanceTOP

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 173 · function

```
void FD3D12ManualFence::AdvanceTOP()
```

AST · строки 173–177

```
175 Вызывает check(IsInRenderingThread())
176 Вызывает NextFenceValueTOP.Increment()
```

<a id="sym-1267362"></a>

## FD3D12ManualFence::AdvanceBOP

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.cpp, строка 179 · function

```
void FD3D12ManualFence::AdvanceBOP()
```

AST · строки 179–195

```
181 Объявляет — const uint64 NextValue = ++NextFenceValueBOP;
183 Объявляет — TArray<FD3D12Payload*> Payloads;
184 Вызывает Payloads.Reserve(Fences.Num())
186 Перебор — for (auto& [Queue, Fence] : Fences)
188   Объявляет — FD3D12Payload* Payload = new FD3D12Payload(*Queue);
189   Вызывает Payload->ManualFencesToSignal.Emplace(Fence.GetReference(), NextValue, nullptr)
191   Вызывает Payloads.Add(Payload)
194 Вызывает FD3D12DynamicRHI::GetD3DRHI()->SubmitPayloads(MoveTemp(Payloads))
```

<a id="sym-1267363"></a>

## FD3D12ManualFence::FD3D12ManualFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 26 · prototype

```
FD3D12ManualFence::FD3D12ManualFence(FD3D12ManualFence const &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267364"></a>

## FD3D12ManualFence::FD3D12ManualFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 27 · prototype

```
FD3D12ManualFence::FD3D12ManualFence(FD3D12ManualFence &&)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267365"></a>

## FD3D12ManualFence::FD3D12ManualFence

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 30 · prototype

```
FD3D12ManualFence::FD3D12ManualFence(FD3D12Adapter * InParent)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267359)

<a id="sym-1267366"></a>

## FD3D12ManualFence::GetCompletedFenceValue

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 35 · prototype

```
uint64 FD3D12ManualFence::GetCompletedFenceValue(bool bUpdateCachedFenceValue)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267360)

Комментарий исходника

```
Returned the fence value which has been signaled by the GPU.
If bUpdateCachedFenceValue is false, only the cached value is returned.
Otherwise, the latest fence value is queried from the driver, and the cached value is updated.
```

<a id="sym-1267367"></a>

## FD3D12ManualFence::IsFenceComplete

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 38 · function

```
bool FD3D12ManualFence::IsFenceComplete(uint64 FenceValue,bool bUpdateCachedFenceValue)
```

AST · строки 38–41

```
40 Возвращает GetCompletedFenceValue(bUpdateCachedFenceValue) >= FenceValue
```

<a id="sym-1267368"></a>

## FD3D12ManualFence::GetNextFenceToSignal

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 44 · function

```
uint64 FD3D12ManualFence::GetNextFenceToSignal() const
```

AST · строки 44–47

```
46 Возвращает NextFenceValueTOP.GetValue() + 1
```

<a id="sym-1267369"></a>

## FD3D12ManualFence::AdvanceTOP

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 49 · prototype

```
void FD3D12ManualFence::AdvanceTOP()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267361)

<a id="sym-1267370"></a>

## FD3D12ManualFence::AdvanceBOP

Source/Runtime/D3D12RHI/Private/D3D12DirectCommandListManager.h, строка 50 · prototype

```
void FD3D12ManualFence::AdvanceBOP()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267362)

<a id="sym-1267371"></a>

## GetSkipFastClearEliminateLayoutFlags

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 44 · prototype

```
D3D12_BARRIER_LAYOUT GetSkipFastClearEliminateLayoutFlags()
```

Комментарий исходника

```
Each platform must provide its own implementation of this
```

<a id="sym-1267372"></a>

## FD3D12BarrierValues::operator ==

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 61 · function

```
bool FD3D12BarrierValues::operator ==(const FD3D12BarrierValues & other) const
```

AST · строки 61–66

```
63 Возвращает Sync == other.Sync && Access == other.Access && Layout == other.Layout
```

<a id="sym-1267373"></a>

## operator ==

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 69 · function

```
bool operator ==(const D3D12_GLOBAL_BARRIER & BarrierA,const D3D12_GLOBAL_BARRIER & BarrierB)
```

AST · строки 69–77

```
73 Возвращает BarrierA.SyncBefore == BarrierB.SyncBefore && BarrierA.SyncAfter == BarrierB.SyncAfter && BarrierA.AccessBefore == BarrierB.AccessBefore && BarrierA.AccessAfter == BarrierB.AccessAfter
```

<a id="sym-1267374"></a>

## operator ==

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 79 · function

```
bool operator ==(const D3D12_TEXTURE_BARRIER & BarrierA,const D3D12_TEXTURE_BARRIER & BarrierB)
```

AST · строки 79–97

```
83 Возвращает BarrierA.SyncBefore == BarrierB.SyncBefore && BarrierA.SyncAfter == BarrierB.SyncAfter && BarrierA.AccessBefore == BarrierB.AccessBefore && BarrierA.AccessAfter == BarrierB.AccessAfter && BarrierA.LayoutBefore == BarrierB.LayoutBefore && BarrierA.LayoutAfter == BarrierB.LayoutAfter && BarrierA.pResource == BarrierB.pResource && BarrierA.Subresources.IndexOrFirstMipLevel == BarrierB.Subresources.IndexOrFirstMipLevel && BarrierA.Subresources.NumMipLevels == BarrierB.Subresources.NumMipLevels && BarrierA.Subresources.FirstArraySlice == BarrierB.Subresources.FirstArraySlice && BarrierA.Subresources.NumArraySlices == BarrierB.Subresources.NumArraySlices && BarrierA.Subresources.FirstPlane == BarrierB.Subresources.FirstPlane && BarrierA.Subresources.NumPlanes == BarrierB.Subresources.NumPlanes && BarrierA.Flags == BarrierB.Flags
```

<a id="sym-1267375"></a>

## operator ==

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 99 · function

```
bool operator ==(const D3D12_BUFFER_BARRIER & BarrierA,const D3D12_BUFFER_BARRIER & BarrierB)
```

AST · строки 99–110

```
103 Возвращает BarrierA.SyncBefore == BarrierB.SyncBefore && BarrierA.SyncAfter == BarrierB.SyncAfter && BarrierA.AccessBefore == BarrierB.AccessBefore && BarrierA.AccessAfter == BarrierB.AccessAfter && BarrierA.pResource == BarrierB.pResource && BarrierA.Offset == BarrierB.Offset && BarrierA.Size == BarrierB.Size
```

<a id="sym-1267376"></a>

## ConvertFlagsToStringImpl

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 113 · function

```
void ConvertFlagsToStringImpl(T InValue,FString & InFlagString,TPair<T,TString> InFirstFlag,TRest...InRestFlags)
```

AST · строки 113–132

```
119 Если (InValue & get<0>(InFirstFlag))
121   Если (!InFlagString.IsEmpty())
123     Обновляет InFlagString операцией += с TEXT("|")
125   Обновляет InFlagString операцией += с get<1>(InFirstFlag)
128 Если (sizeof...(InRestFlags))
130   Вызывает ConvertFlagsToStringImpl(InValue, InFlagString, InRestFlags...)
```

<a id="sym-1267377"></a>

## ConvertFlagsToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 135 · function

```
FString ConvertFlagsToString(T InValue,TPair<T,TString> InFirstFlag,TRest...InRestFlags)
```

AST · строки 135–149

```
140 Объявляет — FString FlagString;
141 Вызывает ConvertFlagsToStringImpl(InValue, FlagString, InFirstFlag, InRestFlags...)
142 Если (FlagString.IsEmpty())
145   Вызывает check(static_cast<std::underlying_type_t<T>>(get<0>(InFirstFlag)) == 0)
146   Возвращает get<1>(InFirstFlag)
148 Возвращает FlagString
```

<a id="sym-1267378"></a>

## ConvertEnumToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 152 · function

```
FString ConvertEnumToString(T InValue,TPair<T,TString> FirstArg,TArgs...Args)
```

AST · строки 152–171

```
157 Если (InValue == get<0>(FirstArg))
159   Возвращает get<1>(FirstArg)
162 Если (sizeof...(Args))
164   Возвращает ConvertEnumToString<T>(InValue, Args...)
166 Иначе
168   Вызывает checkNoEntry()
169   Возвращает FString()
```

<a id="sym-1267379"></a>

## ConvertToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 175 · function

```
FString ConvertToString(D3D12_BARRIER_SYNC InSync)
```

AST · строки 175–202

```
177 Возвращает ConvertFlagsToString(InSync, ENUMVAL(D3D12_BARRIER_SYNC_NONE), ENUMVAL(D3D12_BARRIER_SYNC_ALL), ENUMVAL(D3D12_BARRIER_SYNC_DRAW), ENUMVAL(D3D12_BARRIER_SYNC_INDEX_INPUT), ENUMVAL(D3D12_BARRIER_SYNC_VERTEX_SHADING), ENUMVAL(D3D12_BARRIER_SYNC_PIXEL_SHADING), ENUMVAL(D3D12_BARRIER_SYNC_DEPTH_STENCIL), ENUMVAL(D3D12_BARRIER_SYNC_RENDER_TARGET), ENUMVAL(D3D12_BARRIER_SYNC_COMPUTE_SHADING), ENUMVAL(D3D12_BARRIER_SYNC_RAYTRACING), ENUMVAL(D3D12_BARRIER_SYNC_COPY), ENUMVAL(D3D12_BARRIER_SYNC_RESOLVE), ENUMVAL(D3D12_BARRIER_SYNC_EXECUTE_INDIRECT), ENUMVAL(D3D12_BARRIER_SYNC_PREDICATION), ENUMVAL(D3D12_BARRIER_SYNC_ALL_SHADING), ENUMVAL(D3D12_BARRIER_SYNC_NON_PIXEL_SHADING), ENUMVAL(D3D12_BARRIER_SYNC_EMIT_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO), ENUMVAL(D3D12_BARRIER_SYNC_CLEAR_UNORDERED_ACCESS_VIEW), ENUMVAL(D3D12_BARRIER_SYNC_VIDEO_DECODE), ENUMVAL(D3D12_BARRIER_SYNC_VIDEO_PROCESS), ENUMVAL(D3D12_BARRIER_SYNC_VIDEO_ENCODE), ENUMVAL(D3D12_BARRIER_SYNC_BUILD_RAYTRACING_ACCELERATION_STRUCTURE), ENUMVAL(D3D12_BARRIER_SYNC_COPY_RAYTRACING_ACCELERATION_STRUCTURE), ENUMVAL(D3D12_BARRIER_SYNC_SPLIT))
```

<a id="sym-1267380"></a>

## ConvertToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 204 · function

```
FString ConvertToString(D3D12_BARRIER_ACCESS InAccess)
```

AST · строки 204–233

```
206 Возвращает ConvertFlagsToString(InAccess, ENUMVAL(D3D12_BARRIER_ACCESS_COMMON), ENUMVAL(D3D12_BARRIER_ACCESS_VERTEX_BUFFER), ENUMVAL(D3D12_BARRIER_ACCESS_CONSTANT_BUFFER), ENUMVAL(D3D12_BARRIER_ACCESS_INDEX_BUFFER), ENUMVAL(D3D12_BARRIER_ACCESS_RENDER_TARGET), ENUMVAL(D3D12_BARRIER_ACCESS_UNORDERED_ACCESS), ENUMVAL(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE), ENUMVAL(D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ), ENUMVAL(D3D12_BARRIER_ACCESS_SHADER_RESOURCE), ENUMVAL(D3D12_BARRIER_ACCESS_STREAM_OUTPUT), ENUMVAL(D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT), ENUMVAL(D3D12_BARRIER_ACCESS_PREDICATION), ENUMVAL(D3D12_BARRIER_ACCESS_COPY_DEST), ENUMVAL(D3D12_BARRIER_ACCESS_COPY_SOURCE), ENUMVAL(D3D12_BARRIER_ACCESS_RESOLVE_DEST), ENUMVAL(D3D12_BARRIER_ACCESS_RESOLVE_SOURCE), ENUMVAL(D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_READ), ENUMVAL(D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_WRITE), ENUMVAL(D3D12_BARRIER_ACCESS_SHADING_RATE_SOURCE), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_DECODE_READ), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_DECODE_WRITE), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_PROCESS_READ), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_PROCESS_WRITE), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_ENCODE_READ), ENUMVAL(D3D12_BARRIER_ACCESS_VIDEO_ENCODE_WRITE), ENUMVAL(D3D12_BARRIER_ACCESS_NO_ACCESS))
```

<a id="sym-1267381"></a>

## ConvertToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 235 · function

```
FString ConvertToString(D3D12_BARRIER_LAYOUT InLayout)
```

AST с фрагментами · строки 235–278

```
237 Возвращает ConvertEnumToString(InLayout, ENUMVAL(D3D12_BARRIER_LAYOUT_COMMON), ENUMVAL(D3D12_BARRIER_LAYOUT_GENERIC_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_RENDER_TARGET), ENUMVAL(D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS), ENUMVAL(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE), ENUMVAL(D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_SHADER_RESOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_COPY_SOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_COPY_DEST), ENUMVAL(D3D12_BARRIER_LAYOUT_RESOLVE_SOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_RESOLVE_DEST), ENUMVAL(D3D12_BARRIER_LAYOUT_SHADING_RATE_SOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_DECODE_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_DECODE_WRITE), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_PROCESS_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_PROCESS_WRITE), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_ENCODE_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_ENCODE_WRITE), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_UNORDERED_ACCESS), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_SOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_DEST), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COMMON), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_GENERIC_READ), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_UNORDERED_ACCESS), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_SHADER_RESOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_SOURCE), ENUMVAL(D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_DEST), #if D3D12RHI_HAS_LAYOUT_VIDEO_QUEUE_COMMON ENUMVAL(D3D12_BARRIER_LAYOUT_VIDEO_QUEUE_COMMON), #endif #if D3D12RHI_HAS_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE ENUMVAL(D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE), #endif #if D3D12RHI_COMMON_AND_PRESENT_ARE_DISTINCT ENUMVAL(D3D12_BARRIER_LAYOUT_PRESENT), #endif ENUMVAL(D3D12_BARRIER_LAYOUT_UNDEFINED))
```

<a id="sym-1267382"></a>

## ResourceIsSimultaneousAccess

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 280 · function

```
bool ResourceIsSimultaneousAccess(const FD3D12ResourceDesc & InDesc)
```

Возвращает результат EnumHasAnyFlags с аргументами InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 280–284

```
283 Возвращает EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS)
```

<a id="sym-1267383"></a>

## ResourceIsSimultaneousAccess

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 286 · function

```
bool ResourceIsSimultaneousAccess(const FD3D12Resource * InResource)
```

AST · строки 286–294

```
289 Если (InResource)
291   Возвращает ResourceIsSimultaneousAccess(InResource->GetDesc())
293 Возвращает false
```

<a id="sym-1267384"></a>

## ResizeArray

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 308 · function

```
auto ResizeArray()
```

AST · строки 308–322

```
310 Операция — using OldArrayType = decltype(InNumAndArray)::ArrayType;
311 Операция — using ElementType = OldArrayType::ElementType;
313 Операция — using ArrayType = TStaticArray<ElementType, InNumAndArray.Num>;
315 Объявляет — ArrayType NewArray = {};
316 Объявляет — int32 ArrayIdx = 0;
317 Цикл — for (int32 i = 0; i < InNumAndArray.Num; ++i)
319   Записывает в NewArray[i] значение InNumAndArray.Array[i]
321 Возвращает NewArray
```

<a id="sym-1267385"></a>

## FilterArray

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 325 · function

```
auto FilterArray(const TStaticArray<TElement,InArrayNum> & InArray,const FilterFunc & InFilterFunc)
```

AST · строки 325–342

```
329 Операция — using OutArrayType = TStaticArray<TElement, InArrayNum>;
331 Объявляет — int32 NumElems = 0;
332 Объявляет — OutArrayType FilteredArray = {};
333 Цикл — for (uint32 i = 0; i < InArrayNum; ++i)
335   Объявляет — const TElement& Value = InArray[i];
336   Если (InFilterFunc(Value))
338     Записывает в FilteredArray[NumElems++] значение Value
341 Возвращает TNumAndArray<OutArrayType> { NumElems, FilteredArray }
```

<a id="sym-1267386"></a>

## GetElementsExclusiveToA

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 345 · function

```
auto GetElementsExclusiveToA()
```

AST · строки 345–357

```
347 Операция — using ElementType = decltype(InArrayA)::ElementType;
349 Объявляет — constexpr TNumAndArray NumAndArray = FilterArray( InArrayA, [](const ElementType& Value) { return !Algo::Contains(InArrayB, Value); });
356 Возвращает ResizeArray<NumAndArray>()
```

<a id="sym-1267387"></a>

## GetElementsExclusiveToA::__anonba24be510102

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 352 · function

```
GetElementsExclusiveToA::__anonba24be510102(const ElementType& Value)
```

Лямбда AST · строки 352–354

```
351 Захват лямбды — []
353 Возвращает !Algo::Contains(InArrayB, Value)
```

<a id="sym-1267388"></a>

## GetIntersectionOf

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 360 · function

```
auto GetIntersectionOf()
```

AST · строки 360–372

```
362 Операция — using ElementType = decltype(InArrayA)::ElementType;
364 Объявляет — constexpr TNumAndArray NumAndArray = FilterArray( InArrayA, [](const ElementType& Value) { return Algo::Contains(InArrayB, Value); });
371 Возвращает ResizeArray<NumAndArray>()
```

<a id="sym-1267389"></a>

## GetIntersectionOf::__anonba24be510202

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 367 · function

```
GetIntersectionOf::__anonba24be510202(const ElementType& Value)
```

Лямбда AST · строки 367–369

```
366 Захват лямбды — []
368 Возвращает Algo::Contains(InArrayB, Value)
```

<a id="sym-1267390"></a>

## MakeStaticArray

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 379 · function

```
TStaticArray<T,Size> MakeStaticArray(const T (& InValues)[Size])
```

AST · строки 379–388

```
382 Возвращает [] <uint32... Indices> (const T(&InValues)[Size], TIntegerSequence<uint32, Indices...>) { return TStaticArray<T, Size>(InValues[Indices]...); }(InValues, TMakeIntegerSequence<uint32, Size>{})
```

<a id="sym-1267391"></a>

## LayoutIsCompatibleWithQueue

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 865 · function

```
bool LayoutIsCompatibleWithQueue(D3D12_BARRIER_LAYOUT InLayout,ERHIPipeline InPipe)
```

AST · строки 865–881

```
869 Выбор ветви — switch (InPipe)
871   Ветка ERHIPipeline::Graphics
872     Возвращает Algo::Contains(DirectQueueCompatibleLayouts, InLayout)
873   Ветка ERHIPipeline::AsyncCompute
874     Возвращает Algo::Contains(ComputeQueueCompatibleLayouts, InLayout)
875   Ветка ERHIPipeline::All
876     Возвращает Algo::Contains(AllQueueCompatibleLayouts, InLayout)
877   Ветка default
878     Вызывает checkNoEntry()
879     Возвращает false
```

<a id="sym-1267392"></a>

## LayoutIsQueueSpecific

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 883 · function

```
bool LayoutIsQueueSpecific(D3D12_BARRIER_LAYOUT InLayout,ERHIPipeline InPipe)
```

AST · строки 883–901

```
887 Вызывает check(LayoutIsCompatibleWithQueue(InLayout, InPipe))
889 Выбор ветви — switch (InPipe)
891   Ветка ERHIPipeline::Graphics
892     Возвращает Algo::Contains(DirectQueueSpecificLayouts, InLayout)
893   Ветка ERHIPipeline::AsyncCompute
894     Возвращает Algo::Contains(ComputeQueueSpecificLayouts, InLayout)
895   Ветка ERHIPipeline::All
896     Возвращает false
897   Ветка default
898     Вызывает checkNoEntry()
899     Возвращает false
```

<a id="sym-1267393"></a>

## SyncIsCompatibleWithQueue

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 903 · function

```
bool SyncIsCompatibleWithQueue(D3D12_BARRIER_SYNC InSync,ERHIPipeline InPipe)
```

AST · строки 903–924

```
907 Если (InSync == D3D12_BARRIER_SYNC_NONE)
909   Возвращает true
912 Выбор ветви — switch (InPipe)
914   Ветка ERHIPipeline::Graphics
915     Возвращает EnumOnlyContainsFlags(InSync, DirectQueueCompatibleSync)
916   Ветка ERHIPipeline::AsyncCompute
917     Возвращает EnumOnlyContainsFlags(InSync, ComputeQueueCompatibleSync)
918   Ветка ERHIPipeline::All
919     Возвращает EnumOnlyContainsFlags(InSync, AllQueueCompatibleSync)
920   Ветка default
921     Вызывает checkNoEntry()
922     Возвращает false
```

<a id="sym-1267394"></a>

## FilterToQueueCompatibleSync

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 926 · function

```
D3D12_BARRIER_SYNC FilterToQueueCompatibleSync(D3D12_BARRIER_SYNC InSync,ERHIPipeline InPipe)
```

AST · строки 926–942

```
930 Выбор ветви — switch (InPipe)
932   Ветка ERHIPipeline::Graphics
933     Возвращает InSync & DirectQueueCompatibleSync
934   Ветка ERHIPipeline::AsyncCompute
935     Возвращает InSync & ComputeQueueCompatibleSync
936   Ветка ERHIPipeline::All
937     Возвращает InSync & AllQueueCompatibleSync
938   Ветка default
939     Вызывает checkNoEntry()
940     Возвращает {}
```

<a id="sym-1267395"></a>

## AccessIsCompatibleWithQueue

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 944 · function

```
bool AccessIsCompatibleWithQueue(D3D12_BARRIER_ACCESS InAccess,ERHIPipeline InPipe)
```

AST · строки 944–965

```
948 Если (InAccess == D3D12_BARRIER_ACCESS_NO_ACCESS)
950   Возвращает true
953 Выбор ветви — switch (InPipe)
955   Ветка ERHIPipeline::Graphics
956     Возвращает EnumOnlyContainsFlags(InAccess, DirectQueueCompatibleAccess)
957   Ветка ERHIPipeline::AsyncCompute
958     Возвращает EnumOnlyContainsFlags(InAccess, ComputeQueueCompatibleAccess)
959   Ветка ERHIPipeline::All
960     Возвращает EnumOnlyContainsFlags(InAccess, AllQueueCompatibleAccess)
961   Ветка default
962     Вызывает checkNoEntry()
963     Возвращает false
```

<a id="sym-1267396"></a>

## AccessIsCompatibleWithLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 967 · function

```
bool AccessIsCompatibleWithLayout(D3D12_BARRIER_ACCESS InAccess,D3D12_BARRIER_LAYOUT InLayout,const FD3D12Resource * InResource)
```

AST · строки 967–987

```
972 Если (InAccess == D3D12_BARRIER_ACCESS_NO_ACCESS)
974   Возвращает true
977 Если (ResourceIsSimultaneousAccess(InResource))
979   Возвращает !EnumHasAnyFlags(InAccess, SimultaneousAccessIncompatibleAccess)
982 Если (static_cast<int32>(InLayout) >= LayoutCompatibleAccess.Num())
984   Возвращает false
986 Возвращает EnumOnlyContainsFlags(InAccess, LayoutCompatibleAccess[InLayout])
```

<a id="sym-1267397"></a>

## FilterToQueueCompatibleAccess

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 989 · function

```
D3D12_BARRIER_ACCESS FilterToQueueCompatibleAccess(D3D12_BARRIER_ACCESS InAccess,ERHIPipeline InPipe)
```

AST · строки 989–1005

```
993 Выбор ветви — switch (InPipe)
995   Ветка ERHIPipeline::Graphics
996     Возвращает InAccess & DirectQueueCompatibleAccess
997   Ветка ERHIPipeline::AsyncCompute
998     Возвращает InAccess & ComputeQueueCompatibleAccess
999   Ветка ERHIPipeline::All
1000     Возвращает InAccess & AllQueueCompatibleAccess
1001   Ветка default
1002     Вызывает checkNoEntry()
1003     Возвращает {}
```

<a id="sym-1267398"></a>

## GetQueueAgnosticVersionOfLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1007 · function

```
D3D12_BARRIER_LAYOUT GetQueueAgnosticVersionOfLayout(D3D12_BARRIER_LAYOUT InLayout)
```

AST · строки 1007–1036

```
1010 Выбор ветви — switch (InLayout)
1012   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON
1013   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COMMON
1014     Возвращает D3D12_BARRIER_LAYOUT_COMMON
1015   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ
1016   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_GENERIC_READ
1017   Ветка препроцессора — #if D3D12RHI_HAS_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE
1018     Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE
1020   Возвращает D3D12_BARRIER_LAYOUT_GENERIC_READ
1021   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_UNORDERED_ACCESS
1022   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_UNORDERED_ACCESS
1023     Возвращает D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS
1024   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_SHADER_RESOURCE
1025   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_SHADER_RESOURCE
1026     Возвращает D3D12_BARRIER_LAYOUT_SHADER_RESOURCE
1027   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_SOURCE
1028   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_SOURCE
1029     Возвращает D3D12_BARRIER_LAYOUT_COPY_SOURCE
1030   Ветка D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_DEST
1031   Ветка D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_DEST
1032     Возвращает D3D12_BARRIER_LAYOUT_COPY_DEST
1033   Ветка default
1034     Возвращает InLayout
```

<a id="sym-1267399"></a>

## BarrierValuesAreCompatibleWithQueue

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1038 · function

```
bool BarrierValuesAreCompatibleWithQueue(D3D12_BARRIER_SYNC InSync,D3D12_BARRIER_ACCESS InAccess,D3D12_BARRIER_LAYOUT InLayout,ERHIPipeline InPipe)
```

AST · строки 1038–1047

```
1044 Возвращает SyncIsCompatibleWithQueue(InSync, InPipe) && AccessIsCompatibleWithQueue(InAccess, InPipe) && LayoutIsCompatibleWithQueue(InLayout, InPipe)
```

<a id="sym-1267400"></a>

## BarrierValuesAreCompatibleWithQueue

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1049 · function

```
bool BarrierValuesAreCompatibleWithQueue(FD3D12BarrierValues InBarrierValues,ERHIPipeline InPipe)
```

Возвращает результат BarrierValuesAreCompatibleWithQueue с аргументами  InBarrierValues.Sync, InBarrierValues.Access, InBarrierValues.Layout, InPipe. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1049–1058

```
1053 Возвращает BarrierValuesAreCompatibleWithQueue( InBarrierValues.Sync, InBarrierValues.Access, InBarrierValues.Layout, InPipe)
```

<a id="sym-1267401"></a>

## GetAccessCompatibleSync

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1061 · function

```
D3D12_BARRIER_SYNC GetAccessCompatibleSync(D3D12_BARRIER_ACCESS InAccess)
```

AST · строки 1061–1092

```
1064 Операция — using AccessUnsignedUnderlyingType = std::make_unsigned_t< std::underlying_type_t<D3D12_BARRIER_ACCESS>>;
1068 Операция — using SyncUnsignedUnderlyingType = std::make_unsigned_t< std::underlying_type_t<D3D12_BARRIER_SYNC>>;
1072 Если (InAccess == D3D12_BARRIER_ACCESS_COMMON || InAccess == D3D12_BARRIER_ACCESS_NO_ACCESS)
1075   Возвращает BitCast<D3D12_BARRIER_SYNC>(~AccessUnsignedUnderlyingType(0))
1078 Объявляет — const uint32 Bits = sizeof(AccessUnsignedUnderlyingType) * 8;
1079 Объявляет — const auto UnsignedAccessValue = static_cast<AccessUnsignedUnderlyingType>(InAccess);
1081 Объявляет — SyncUnsignedUnderlyingType CompatibleSync = 0;
1082 Объявляет — uint32 LeadingZeros = std::countl_zero(UnsignedAccessValue);
1083 Цикл с условием — while (LeadingZeros < Bits)
1085   Объявляет — const uint32 FirstSetBitIdx = Bits - LeadingZeros - 1;
1086   Объявляет — const auto Mask = ((AccessUnsignedUnderlyingType(1)) << FirstSetBitIdx) - 1;
1087   Обновляет CompatibleSync операцией |= с AccessCompatibleSync[FirstSetBitIdx]
1088   Записывает в LeadingZeros значение std::countl_zero(UnsignedAccessValue & Mask)
1091 Возвращает static_cast<D3D12_BARRIER_SYNC>(CompatibleSync)
```

<a id="sym-1267402"></a>

## AccessIsCompatibleWithSync

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1094 · function

```
bool AccessIsCompatibleWithSync(D3D12_BARRIER_ACCESS InAccess,D3D12_BARRIER_SYNC InSync)
```

AST · строки 1094–1101

```
1100 Возвращает EnumHasAllFlags(GetAccessCompatibleSync(InAccess), InSync)
```

<a id="sym-1267403"></a>

## SyncAndAccessAreComputeWrite

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1103 · function

```
bool SyncAndAccessAreComputeWrite(D3D12_BARRIER_SYNC InSync,D3D12_BARRIER_ACCESS InAccess)
```

AST · строки 1103–1122

```
1108 Объявляет — static constexpr D3D12_BARRIER_ACCESS ComputeWriteAccessFlags = D3D12_BARRIER_ACCESS_UNORDERED_ACCESS | D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_WRITE;
1112 Объявляет — static constexpr D3D12_BARRIER_SYNC ComputeSyncFlags = GetAccessCompatibleSync(ComputeWriteAccessFlags);
1116 Возвращает EnumHasAnyFlags(InSync, ComputeSyncFlags) // ACCESS_COMMON is used to describe all access bits compatible with the sync scope // so if it's used with one of the compute work sync'ing bits then it implies compute write && ((InAccess == D3D12_BARRIER_ACCESS_COMMON) // Otherwise, we can explicitly look for the compute write access bits || EnumHasAnyFlags(InAccess, ComputeWriteAccessFlags))
```

<a id="sym-1267404"></a>

## CheckBarrierValuesAreCompatible

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1125 · function

```
bool CheckBarrierValuesAreCompatible(const TArrayView<T> & InBarriers,ERHIPipeline InPipeline)
```

AST · строки 1125–1150

```
1129 Перебор — for (const T& Barrier : InBarriers)
1131   Вызывает check(SyncIsCompatibleWithQueue(Barrier.SyncBefore, InPipeline))
1132   Вызывает check(SyncIsCompatibleWithQueue(Barrier.SyncAfter, InPipeline))
1133   Вызывает check(AccessIsCompatibleWithQueue(Barrier.AccessBefore, InPipeline))
1134   Вызывает check(AccessIsCompatibleWithQueue(Barrier.AccessAfter, InPipeline))
1136   Вызывает check(AccessIsCompatibleWithSync(Barrier.AccessBefore, Barrier.SyncBefore))
1137   Вызывает check(AccessIsCompatibleWithSync(Barrier.AccessAfter, Barrier.SyncAfter))
1139   Если (std::is_same_v<D3D12_TEXTURE_BARRIER, T>)
1141     Вызывает check(LayoutIsCompatibleWithQueue(Barrier.LayoutBefore, InPipeline))
1142     Вызывает check(LayoutIsCompatibleWithQueue(Barrier.LayoutAfter, InPipeline))
1144     Вызывает check(AccessIsCompatibleWithLayout(Barrier.AccessBefore, Barrier.LayoutBefore, Barrier.pResource))
1145     Вызывает check(AccessIsCompatibleWithLayout(Barrier.AccessAfter, Barrier.LayoutAfter, Barrier.pResource))
1149 Возвращает true
```

<a id="sym-1267405"></a>

## BarrierCanBeDiscarded

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1152 · function

```
bool BarrierCanBeDiscarded(D3D12_BARRIER_SYNC InBeforeSync,D3D12_BARRIER_SYNC InAfterSync,D3D12_BARRIER_ACCESS InBeforeAccess,D3D12_BARRIER_ACCESS InAfterAccess,D3D12_BARRIER_LAYOUT InBeforeLayout,D3D12_BARRIER_LAYOUT InAfterLayout)
```

AST · строки 1152–1166

```
1160 Возвращает (InBeforeSync == InAfterSync) && (InBeforeAccess == InAfterAccess) && (InBeforeLayout == InAfterLayout) // ComputeWrite->ComputeWrite can't be skipped because // each compute unit may have its own caches && !SyncAndAccessAreComputeWrite(InBeforeSync, InBeforeAccess)
```

<a id="sym-1267406"></a>

## BarrierCanBeDiscarded

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1168 · function

```
bool BarrierCanBeDiscarded(const FD3D12BarrierValues & InBeforeValues,const FD3D12BarrierValues & InAfterValues)
```

Возвращает результат BarrierCanBeDiscarded с аргументами  InBeforeValues.Sync, InAfterValues.Sync, InBeforeValues.Access, InAfterValues.Access, InBeforeValues.Layout, InAfterValues.Layout. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1168–1179

```
1172 Возвращает BarrierCanBeDiscarded( InBeforeValues.Sync, InAfterValues.Sync, InBeforeValues.Access, InAfterValues.Access, InBeforeValues.Layout, InAfterValues.Layout)
```

<a id="sym-1267407"></a>

## GetEBSync

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1190 · function

```
D3D12_BARRIER_SYNC GetEBSync(ED3D12Access InD3D12Access,ERHIPipeline InPipe,ED3D12BarrierHalf InBarrierHalf)
```

AST с фрагментами · строки 1190–1347

```
1195 Если (InPipe == ERHIPipeline::None)
1197   Вызывает checkNoEntry()
1198   Возвращает D3D12_BARRIER_SYNC_NONE
1201 Если (InD3D12Access == ED3D12Access::Unknown)
1203   Возвращает D3D12_BARRIER_SYNC_ALL
1206 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Common))
1208   Возвращает D3D12_BARRIER_SYNC_ALL
1211 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::GenericRead))
1213   Возвращает D3D12_BARRIER_SYNC_ALL
1216 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Discard))
1218   Вызывает check(InD3D12Access == ED3D12Access::Discard)
1228   Возвращает (InBarrierHalf == ED3D12BarrierHalf::Before) ? D3D12_BARRIER_SYNC_ALL : D3D12_BARRIER_SYNC_COPY
1233 Объявляет — D3D12_BARRIER_SYNC EBSync = {};
1234 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CPURead))
1236   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_NONE
1238 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Present))
1240   Ветка препроцессора — #if PLATFORM_WINDOWS
1241     Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_ALL
1242     Ветка препроцессора — #else
1243       Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_NONE
1246 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::IndirectArgs))
1248   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_EXECUTE_INDIRECT
1250 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::VertexOrIndexBuffer))
1253   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_VERTEX_SHADING | D3D12_BARRIER_SYNC_INDEX_INPUT // Needed to cover constant buffers | D3D12_BARRIER_SYNC_ALL_SHADING
1258 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::SRVCompute))
1260   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_COMPUTE_SHADING
1262 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::SRVGraphicsPixel))
1264   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_PIXEL_SHADING
1266 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::SRVGraphicsNonPixel))
1268   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_NON_PIXEL_SHADING
1270 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CopySrc))
1272   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_COPY
1274 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ResolveSrc))
1276   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_RESOLVE
1278 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::DSVRead))
1280   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_DEPTH_STENCIL
1282 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::UAVCompute))
1284   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_COMPUTE_SHADING
1284   Операция — ;
1286 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::UAVGraphics))
1288   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_VERTEX_SHADING | D3D12_BARRIER_SYNC_PIXEL_SHADING
1291 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::RTV))
1293   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_RENDER_TARGET
1295 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CopyDest))
1297   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_COPY
1299 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ResolveDst))
1301   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_RESOLVE
1303 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::DSVWrite))
1305   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_DEPTH_STENCIL
1307 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::BVHRead))
1309   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_RAYTRACING | D3D12_BARRIER_SYNC_BUILD_RAYTRACING_ACCELERATION_STRUCTURE | D3D12_BARRIER_SYNC_COPY_RAYTRACING_ACCELERATION_STRUCTURE | D3D12_BARRIER_SYNC_EMIT_RAYTRACING_ACCELERATION_STRUCTURE_POSTBUILD_INFO
1314 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::BVHWrite))
1316   Фрагмент с неоднозначным синтаксисом — EBSync |=
1317   Ветка препроцессора — #if !PLATFORM_REQUIRES_SYNC_RAYTRACING_NOT_COMPATIBLE_WITH_ACCESS_AS_WRITE
1318     Фрагмент с неоднозначным синтаксисом — D3D12_BARRIER_SYNC_RAYTRACING |
1320   Операция — D3D12_BARRIER_SYNC_BUILD_RAYTRACING_ACCELERATION_STRUCTURE | D3D12_BARRIER_SYNC_COPY_RAYTRACING_ACCELERATION_STRUCTURE
1323 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ShadingRateSource))
1325   Обновляет EBSync операцией |= с D3D12_BARRIER_SYNC_PIXEL_SHADING
1330 Операция — static_assert(D3D12_BARRIER_SYNC_NONE == 0);
1331 Объявляет — static constexpr ED3D12Access AccessBitsThatCanBeNone = ED3D12Access::Present | ED3D12Access::CPURead;
1335 Вызывает check((EBSync != D3D12_BARRIER_SYNC_NONE) || EnumHasAnyOneFlag(InD3D12Access, AccessBitsThatCanBeNone))
1338 Если (InPipe != ERHIPipeline::All)
1340   Вызывает check(EnumHasOneFlag(InPipe))
1341   Возвращает FilterToQueueCompatibleSync(EBSync, InPipe)
1343 Иначе
1345   Возвращает EBSync
```

<a id="sym-1267408"></a>

## GetEBSync

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1349 · function

```
D3D12_BARRIER_SYNC GetEBSync(ERHIAccess InRHIAccess,ERHIPipeline InPipe,ED3D12BarrierHalf InBarrierHalf)
```

AST · строки 1349–1355

```
1354 Возвращает GetEBSync(ConvertToD3D12Access(InRHIAccess), InPipe, InBarrierHalf)
```

<a id="sym-1267409"></a>

## GetEBAccess

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1357 · function

```
D3D12_BARRIER_ACCESS GetEBAccess(ED3D12Access InD3D12Access,ERHIPipeline InPipe)
```

AST · строки 1357–1471

```
1361 Если (InPipe == ERHIPipeline::None)
1363   Вызывает checkNoEntry()
1364   Возвращает D3D12_BARRIER_ACCESS_NO_ACCESS
1367 Если (InD3D12Access == ED3D12Access::Unknown)
1369   Возвращает D3D12_BARRIER_ACCESS_COMMON
1372 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Common))
1374   Возвращает D3D12_BARRIER_ACCESS_COMMON
1377 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::GenericRead))
1379   Возвращает D3D12_BARRIER_ACCESS_COMMON
1382 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Discard))
1384   Вызывает check(InD3D12Access == ED3D12Access::Discard)
1385   Возвращает D3D12_BARRIER_ACCESS_NO_ACCESS
1388 Объявляет — D3D12_BARRIER_ACCESS EBAccess = {};
1389 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CPURead))
1391   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_COMMON
1393 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::Present))
1395   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_COMMON
1397 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::IndirectArgs))
1399   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_INDIRECT_ARGUMENT
1401 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::VertexOrIndexBuffer))
1404   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_VERTEX_BUFFER | D3D12_BARRIER_ACCESS_INDEX_BUFFER | D3D12_BARRIER_ACCESS_CONSTANT_BUFFER
1408 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::SRVMask))
1410   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_SHADER_RESOURCE
1412 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CopySrc))
1414   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_COPY_SOURCE
1416 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ResolveSrc))
1418   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_RESOLVE_SOURCE
1420 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::DSVRead))
1422   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ
1424 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::UAVMask))
1426   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_UNORDERED_ACCESS
1428 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::RTV))
1430   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_RENDER_TARGET
1432 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CopyDest))
1434   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_COPY_DEST
1436 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ResolveDst))
1438   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_RESOLVE_DEST
1440 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::DSVWrite))
1442   Ветка препроцессора — #if PLATFORM_REQUIRES_LAYOUT_DEPTH_STENCIL_WRITE_NOT_COMPATIBLE_WITH_ACCESS_DEPTH_STENCIL_READ
1445     Обновляет EBAccess операцией &= с ~D3D12_BARRIER_ACCESS_DEPTH_STENCIL_READ
1447   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_DEPTH_STENCIL_WRITE
1449 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::BVHRead))
1451   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_READ
1453 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::BVHWrite))
1455   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_RAYTRACING_ACCELERATION_STRUCTURE_WRITE
1457 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::ShadingRateSource))
1459   Обновляет EBAccess операцией |= с D3D12_BARRIER_ACCESS_SHADING_RATE_SOURCE
1462 Если (InPipe != ERHIPipeline::All)
1464   Вызывает check(EnumHasOneFlag(InPipe))
1465   Возвращает FilterToQueueCompatibleAccess(EBAccess, InPipe)
1467 Иначе
1469   Возвращает EBAccess
```

<a id="sym-1267410"></a>

## GetEBAccess

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1473 · function

```
D3D12_BARRIER_ACCESS GetEBAccess(ERHIAccess InRHIAccess,ERHIPipeline InPipe)
```

AST · строки 1473–1478

```
1477 Возвращает GetEBAccess(ConvertToD3D12Access(InRHIAccess), InPipe)
```

<a id="sym-1267411"></a>

## GetEBLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1480 · function

```
D3D12_BARRIER_LAYOUT GetEBLayout(ED3D12Access InD3D12Access,ERHIPipeline InRHIPipe,const FD3D12Texture * InTexture)
```

AST · строки 1480–1628

```
1485 Если (InD3D12Access == ED3D12Access::Unknown)
1487   Вызывает checkNoEntry()
1488   Возвращает D3D12_BARRIER_LAYOUT_UNDEFINED
1491 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::IndirectArgs | ED3D12Access::VertexOrIndexBuffer | ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
1497   Вызывает checkNoEntry()
1498   Возвращает D3D12_BARRIER_LAYOUT_UNDEFINED
1501 Если (InTexture && ResourceIsSimultaneousAccess(InTexture->GetResource()))
1504   Возвращает D3D12_BARRIER_LAYOUT_UNDEFINED
1508 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::CPURead | ED3D12Access::Common))
1510   Возвращает D3D12_BARRIER_LAYOUT_COMMON
1519 Если (EnumHasAnyFlags(InD3D12Access, ED3D12Access::GenericRead))
1521   Возвращает D3D12_BARRIER_LAYOUT_GENERIC_READ
1524 Если (EnumHasOneFlag(InD3D12Access))
1527   Выбор ветви — switch (InD3D12Access)
1529     Ветка ED3D12Access::Present
1530       Возвращает D3D12_BARRIER_LAYOUT_PRESENT
1531     Ветка ED3D12Access::CopySrc
1532       Выбор ветви — switch (InRHIPipe)
1534         Ветка ERHIPipeline::Graphics
1535           Возвращает D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_SOURCE
1536         Ветка ERHIPipeline::AsyncCompute
1537           Возвращает D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_SOURCE
1538         Ветка default
1539           Возвращает D3D12_BARRIER_LAYOUT_COPY_SOURCE
1541     Ветка ED3D12Access::ResolveSrc
1542       Возвращает D3D12_BARRIER_LAYOUT_RESOLVE_SOURCE
1543     Ветка ED3D12Access::DSVRead
1544       Возвращает D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_READ
1545     Ветка ED3D12Access::RTV
1546       Возвращает D3D12_BARRIER_LAYOUT_RENDER_TARGET
1547     Ветка ED3D12Access::CopyDest
1548       Выбор ветви — switch (InRHIPipe)
1550         Ветка ERHIPipeline::Graphics
1551           Возвращает D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COPY_DEST
1552         Ветка ERHIPipeline::AsyncCompute
1553           Возвращает D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COPY_DEST
1554         Ветка default
1555           Возвращает D3D12_BARRIER_LAYOUT_COPY_DEST
1557     Ветка ED3D12Access::ResolveDst
1558       Возвращает D3D12_BARRIER_LAYOUT_RESOLVE_DEST
1559     Ветка ED3D12Access::DSVWrite
1560       Возвращает D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE
1561     Ветка ED3D12Access::Discard
1562       Возвращает D3D12_BARRIER_LAYOUT_UNDEFINED
1567 Если (InD3D12Access == (ED3D12Access::DSVRead | ED3D12Access::DSVWrite))
1569   Возвращает D3D12_BARRIER_LAYOUT_DEPTH_STENCIL_WRITE
1573 Если (EnumOnlyContainsFlags(InD3D12Access, ED3D12Access::SRVMask))
1575   Объявляет — D3D12_BARRIER_LAYOUT ExtraLayoutBits = {};
1576   Если (InTexture && InTexture->SkipsFastClearFinalize())
1578     Записывает в ExtraLayoutBits значение GetSkipFastClearEliminateLayoutFlags()
1581   Возвращает static_cast<D3D12_BARRIER_LAYOUT>(D3D12_BARRIER_LAYOUT_SHADER_RESOURCE | ExtraLayoutBits)
1583 Если (EnumOnlyContainsFlags(InD3D12Access, ED3D12Access::UAVMask))
1585   Возвращает D3D12_BARRIER_LAYOUT_UNORDERED_ACCESS
1589 Если (EnumOnlyContainsFlags(InD3D12Access, ED3D12Access::ReadOnlyMask))
1591   Объявляет — static constexpr ED3D12Access GfxOnlyGenericReadBits = // Other gfx-only bits excluded by the compute compatible versions are // for buffer resources which have no defined layout so won't get here. ED3D12Access::DSVRead | ED3D12Access::ShadingRateSource | ED3D12Access::ResolveSrc;
1599   Если (EnumHasAnyFlags(InD3D12Access, GfxOnlyGenericReadBits))
1601     Ветка препроцессора — #if PLATFORM_REQUIRES_ENHANCED_BARRIERS_GFX_ONLY_READ_BITS_HACK
1604       Возвращает D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ
1605       Ветка препроцессора — #elif D3D12RHI_HAS_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE
1608         Возвращает D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_GENERIC_READ_COMPUTE_QUEUE_ACCESSIBLE
1611   Возвращает D3D12_BARRIER_LAYOUT_GENERIC_READ
1615 Вызывает check(EnumHasAnyFlags(InD3D12Access, ED3D12Access::ReadableMask) && EnumHasAnyFlags(InD3D12Access, ED3D12Access::WritableMask))
1618 Выбор ветви — switch (InRHIPipe)
1620   Ветка ERHIPipeline::Graphics
1621     Возвращает D3D12_BARRIER_LAYOUT_DIRECT_QUEUE_COMMON
1622   Ветка ERHIPipeline::AsyncCompute
1623     Возвращает D3D12_BARRIER_LAYOUT_COMPUTE_QUEUE_COMMON
1624   Ветка default
1625     Вызывает check(!EnumHasAnyFlags(InD3D12Access, ED3D12Access::UAVMask))
1626     Возвращает D3D12_BARRIER_LAYOUT_COMMON
```

<a id="sym-1267412"></a>

## GetEBLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1630 · function

```
D3D12_BARRIER_LAYOUT GetEBLayout(ERHIAccess InRHIAccess,ERHIPipeline InRHIPipe,const FD3D12Texture * InTexture)
```

AST · строки 1630–1636

```
1635 Возвращает GetEBLayout(ConvertToD3D12Access(InRHIAccess), InRHIPipe, InTexture)
```

<a id="sym-1267413"></a>

## LogGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1640 · function

```
void LogGlobalBarrier(D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

AST · строки 1640–1663

```
1646 Операция — #define ENUM_STRING_AND_VALUE(EnumVal) \ *ConvertToString(EnumVal), static_cast<uint32>(EnumVal)
1649 Вызывает UE_LOG(LogD3D12RHI, Log, TEXT(R"(
D3D12 Global Barrier
  |      SyncBefore: %s (0x%08x)
  |       SyncAfter: %s (0x%08x)
  |    AccessBefore: %s (0x%08x)
  |     AccessAfter: %s (0x%08x)
)"), ENUM_STRING_AND_VALUE(SyncBefore), ENUM_STRING_AND_VALUE(SyncAfter), ENUM_STRING_AND_VALUE(AccessBefore), ENUM_STRING_AND_VALUE(AccessAfter))
1662 Операция — #undef ENUM_STRING_AND_VALUE
```

<a id="sym-1267414"></a>

## GetID3D12ResourcePtr

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1665 · function

```
const ID3D12Resource * GetID3D12ResourcePtr(const FD3D12Resource * ResourcePtr)
```

Возвращает результат ResourcePtr->GetResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1665–1669

```
1668 Возвращает ResourcePtr->GetResource()
```

<a id="sym-1267415"></a>

## GetID3D12ResourcePtr

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1671 · function

```
const ID3D12Resource * GetID3D12ResourcePtr(const ID3D12Resource * ResourcePtr)
```

AST · строки 1671–1675

```
1674 Возвращает ResourcePtr
```

<a id="sym-1267416"></a>

## GetResourceName

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1677 · function

```
FString GetResourceName(const FD3D12Resource * ResourcePtr)
```

AST · строки 1677–1681

```
1680 Возвращает ResourcePtr->GetName().ToString()
```

<a id="sym-1267417"></a>

## GetResourceName

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1683 · function

```
FString GetResourceName(const ID3D12Resource * ResourcePtr)
```

AST · строки 1683–1687

```
1686 Возвращает GetD312ObjectName(const_cast<ID3D12Resource*>(ResourcePtr))
```

<a id="sym-1267418"></a>

## ConvertSubresourceToString

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1689 · function

```
FString ConvertSubresourceToString(uint32 Subresource)
```

AST · строки 1689–1695

```
1692 Возвращает (Subresource == D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES) ? TEXT("All") : FString::FromInt(Subresource)
```

<a id="sym-1267419"></a>

## ShouldLogBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1697 · function

```
bool ShouldLogBarrier(const FString & ResourceName)
```

AST · строки 1697–1702

```
1700 Объявляет — const FString& Filter = GD3D12LogBarriersResourceFilter;
1701 Возвращает Filter.IsEmpty() || ResourceName.Contains(Filter)
```

<a id="sym-1267420"></a>

## LogTextureBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1705 · function

```
void LogTextureBarrier(const TResourcePtr pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter,D3D12_BARRIER_LAYOUT LayoutBefore,D3D12_BARRIER_LAYOUT LayoutAfter,uint32 Subresource,bool bDiscard)
```

AST · строки 1705–1749

```
1716 Объявляет — const FString ResourceName = GetResourceName(pResource);
1717 Если (!ShouldLogBarrier(ResourceName))
1719   Завершает вызов без значения
1722 Операция — #define ENUM_STRING_AND_VALUE(EnumVal) \ *ConvertToString(EnumVal), static_cast<uint32>(EnumVal)
1725 Вызывает UE_LOG(LogD3D12RHI, Log, TEXT(R"(
D3D12 Texture Barrier
  |        Resource: %s (0x%p)
  |      SyncBefore: %s (0x%08x)
  |       SyncAfter: %s (0x%08x)
  |    AccessBefore: %s (0x%08x)
  |     AccessAfter: %s (0x%08x)
  |    LayoutBefore: %s (0x%08x)
  |     LayoutAfter: %s (0x%08x)
  |     Subresource: %s
  |         Discard: %u
)"), *ResourceName, GetID3D12ResourcePtr(pResource), ENUM_STRING_AND_VALUE(SyncBefore), ENUM_STRING_AND_VALUE(SyncAfter), ENUM_STRING_AND_VALUE(AccessBefore), ENUM_STRING_AND_VALUE(AccessAfter), ENUM_STRING_AND_VALUE(LayoutBefore), ENUM_STRING_AND_VALUE(LayoutAfter), *ConvertSubresourceToString(Subresource), static_cast<uint32>(bDiscard))
1748 Операция — #undef ENUM_STRING_AND_VALUE
```

<a id="sym-1267421"></a>

## LogBufferBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1752 · function

```
void LogBufferBarrier(const TResourcePtr pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

AST · строки 1752–1784

```
1759 Объявляет — const FString ResourceName = GetResourceName(pResource);
1760 Если (!ShouldLogBarrier(ResourceName))
1762   Завершает вызов без значения
1765 Операция — #define ENUM_STRING_AND_VALUE(EnumVal) \ *ConvertToString(EnumVal), static_cast<uint32>(EnumVal)
1768 Вызывает UE_LOG(LogD3D12RHI, Log, TEXT(R"(
D3D12 Buffer Barrier
  |        Resource: %s (0x%p)
  |      SyncBefore: %s (0x%08x)
  |       SyncAfter: %s (0x%08x)
  |    AccessBefore: %s (0x%08x)
  |     AccessAfter: %s (0x%08x)
)"), *ResourceName, GetID3D12ResourcePtr(pResource), ENUM_STRING_AND_VALUE(SyncBefore), ENUM_STRING_AND_VALUE(SyncAfter), ENUM_STRING_AND_VALUE(AccessBefore), ENUM_STRING_AND_VALUE(AccessAfter))
1783 Операция — #undef ENUM_STRING_AND_VALUE
```

<a id="sym-1267422"></a>

## LogBarriers

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1787 · function

```
void LogBarriers(TArrayView<const TBarrierType> Barriers)
```

AST · строки 1787–1853

```
1790 Операция — using NonCVBarrierType = std::remove_cv_t<TBarrierType>;
1792 Цикл — for (int32 BarrierIdx = 0; BarrierIdx < Barriers.Num(); ++BarrierIdx)
1794   Объявляет — const TBarrierType& Barrier = Barriers[BarrierIdx];
1796   Если (std::is_same_v<D3D12_BARRIER_GROUP, NonCVBarrierType>)
1798     Выбор ветви — switch (Barrier.Type)
1800       Ветка D3D12_BARRIER_TYPE_GLOBAL
1801         Вызывает LogBarriers(MakeArrayView(Barrier.pGlobalBarriers, Barrier.NumBarriers))
1802         Выходит из ближайшего цикла или switch — break;
1803       Ветка D3D12_BARRIER_TYPE_BUFFER
1804         Вызывает LogBarriers(MakeArrayView(Barrier.pBufferBarriers, Barrier.NumBarriers))
1805         Выходит из ближайшего цикла или switch — break;
1806       Ветка D3D12_BARRIER_TYPE_TEXTURE
1807         Вызывает LogBarriers(MakeArrayView(Barrier.pTextureBarriers, Barrier.NumBarriers))
1808         Выходит из ближайшего цикла или switch — break;
1809       Ветка default
1810         Вызывает checkNoEntry()
1811         Выходит из ближайшего цикла или switch — break;
1814   Иначе
1814     Если (std::is_same_v<D3D12_GLOBAL_BARRIER, NonCVBarrierType>)
1816       Вызывает LogGlobalBarrier( Barrier.SyncBefore, Barrier.SyncAfter, Barrier.AccessBefore, Barrier.AccessAfter)
1822     Иначе
1822       Если (std::is_same_v<D3D12_BUFFER_BARRIER, NonCVBarrierType>)
1824         Вызывает LogBufferBarrier( Barrier.pResource, Barrier.SyncBefore, Barrier.SyncAfter, Barrier.AccessBefore, Barrier.AccessAfter)
1831       Иначе
1831         Если (std::is_same_v<D3D12_TEXTURE_BARRIER, NonCVBarrierType>)
1835           Вызывает check(Barrier.Subresources.NumMipLevels == 0)
1837           Вызывает LogTextureBarrier( Barrier.pResource, Barrier.SyncBefore, Barrier.SyncAfter, Barrier.AccessBefore, Barrier.AccessAfter, Barrier.LayoutBefore, Barrier.LayoutAfter, Barrier.Subresources.IndexOrFirstMipLevel, !!(Barrier.Flags & D3D12_TEXTURE_BARRIER_FLAG_DISCARD))
1848         Иначе
1850           Операция — static_assert(std::is_same_v<D3D12_TEXTURE_BARRIER, NonCVBarrierType>);
```

<a id="sym-1267423"></a>

## FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::FD3D12BarrierGroup

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1867 · prototype

```
FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::FD3D12BarrierGroup()
```

Явное объявление · строки 1867–1867

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267424"></a>

## FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::FD3D12BarrierGroup

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1868 · function

```
FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::FD3D12BarrierGroup(D3D12_BARRIER_GROUP && BarrierGroup)
```

AST · строки 1868–1868

```
1868 Инициализирует — : D3D12_BARRIER_GROUP(MoveTemp(BarrierGroup))
1868 Пустое тело функции.
```

<a id="sym-1267425"></a>

## FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::HasIdleFlag

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1870 · function

```
bool FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::HasIdleFlag() const
```

AST · строки 1870–1870

```
1870 Возвращает !!(Type & BarrierType_CountAsIdleTime)
```

<a id="sym-1267426"></a>

## FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::ClearIdleFlag

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1871 · function

```
void FD3D12EnhancedBarriersBatcher::FD3D12BarrierGroup::ClearIdleFlag()
```

AST · строки 1871–1871

```
1871 Записывает в Type значение static_cast<D3D12_BARRIER_TYPE>(Type & ~BarrierType_CountAsIdleTime)
```

<a id="sym-1267427"></a>

## FD3D12EnhancedBarriersBatcher::AddBarriers

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1877 · prototype

```
void FD3D12EnhancedBarriersBatcher::AddBarriers(FD3D12ContextCommon & Context,TArrayView<T> && Barriers,bool IdleTime)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267436)

<a id="sym-1267428"></a>

## FD3D12EnhancedBarriersBatcher::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1882 · prototype

```
void FD3D12EnhancedBarriersBatcher::AddGlobalBarrier(FD3D12ContextCommon & Context,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267437)

<a id="sym-1267429"></a>

## FD3D12EnhancedBarriersBatcher::AddTextureBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1889 · prototype

```
void FD3D12EnhancedBarriersBatcher::AddTextureBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter,D3D12_BARRIER_LAYOUT LayoutBefore,D3D12_BARRIER_LAYOUT LayoutAfter,uint32 Subresource,bool bDiscard)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267439)

<a id="sym-1267430"></a>

## FD3D12EnhancedBarriersBatcher::AddBufferBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1901 · prototype

```
void FD3D12EnhancedBarriersBatcher::AddBufferBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267440)

<a id="sym-1267431"></a>

## FD3D12EnhancedBarriersBatcher::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1909 · prototype

```
void FD3D12EnhancedBarriersBatcher::FlushIntoCommandList(class FD3D12CommandList & CommandList,class FD3D12QueryAllocator & TimestampAllocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267441)

<a id="sym-1267432"></a>

## FD3D12EnhancedBarriersBatcher::Num

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1913 · function

```
int32 FD3D12EnhancedBarriersBatcher::Num() const
```

Возвращает результат BarrierGroups.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1913–1916

```
1915 Возвращает BarrierGroups.Num()
```

<a id="sym-1267433"></a>

## FD3D12EnhancedBarriersBatcher::GetMemberArrayForBarrierType

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1920 · prototype

```
auto FD3D12EnhancedBarriersBatcher::GetMemberArrayForBarrierType()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267435)

<a id="sym-1267434"></a>

## GetBarrierType

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1932 · function

```
D3D12_BARRIER_TYPE GetBarrierType()
```

AST · строки 1932–1951

```
1934 Операция — using TNonQualifiedType = std::remove_cv_t<T>;
1935 Если (std::is_same_v<D3D12_GLOBAL_BARRIER, TNonQualifiedType>)
1937   Возвращает D3D12_BARRIER_TYPE_GLOBAL
1939 Иначе
1939   Если (std::is_same_v<D3D12_TEXTURE_BARRIER, TNonQualifiedType>)
1941     Возвращает D3D12_BARRIER_TYPE_TEXTURE
1943   Иначе
1943     Если (std::is_same_v<D3D12_BUFFER_BARRIER, TNonQualifiedType>)
1945       Возвращает D3D12_BARRIER_TYPE_BUFFER
1947     Иначе
1949       Операция — static_assert(std::is_same_v<D3D12_BUFFER_BARRIER, T>, "Unknown barrier type");
```

<a id="sym-1267435"></a>

## FD3D12EnhancedBarriersBatcher::GetMemberArrayForBarrierType

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1954 · function

```
auto FD3D12EnhancedBarriersBatcher::GetMemberArrayForBarrierType()
```

AST · строки 1954–1968

```
1956 Если (TBarrierType == D3D12_BARRIER_TYPE_GLOBAL)
1958   Возвращает &FD3D12EnhancedBarriersBatcher::GlobalBarriers
1960 Иначе
1960   Если (TBarrierType == D3D12_BARRIER_TYPE_TEXTURE)
1962     Возвращает &FD3D12EnhancedBarriersBatcher::TextureBarriers
1964   Иначе
1964     Если (TBarrierType == D3D12_BARRIER_TYPE_BUFFER)
1966       Возвращает &FD3D12EnhancedBarriersBatcher::BufferBarriers
```

<a id="sym-1267436"></a>

## FD3D12EnhancedBarriersBatcher::AddBarriers

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 1971 · function

```
void FD3D12EnhancedBarriersBatcher::AddBarriers(FD3D12ContextCommon & Context,TArrayView<T> && Barriers,bool IdleTime)
```

AST с фрагментами · строки 1971–2042

```
1976 Операция — using TNonQualifiedType = std::remove_cv_t<T>;
1978 Вызывает check(!Barriers.IsEmpty())
1980 Вызывает checkSlow(CheckBarrierValuesAreCompatible(Barriers, Context.GetRHIPipeline()))
1982 Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
1983   Если (GD3D12LogBarriers & D3D12LogBarriersWhenBatched)
1985     Вызывает LogBarriers(Barriers)
1989 Объявляет — static constexpr D3D12_BARRIER_TYPE BaseBarrierType = GetBarrierType<TNonQualifiedType>();
1990 Объявляет — TArray<TNonQualifiedType>& BarrierArray = this->*GetMemberArrayForBarrierType<BaseBarrierType>();
1992 Объявляет — const D3D12_BARRIER_TYPE AdditionalTypeFlags = static_cast<D3D12_BARRIER_TYPE>(IdleTime ? BarrierType_CountAsIdleTime : 0);
1993 Объявляет — const D3D12_BARRIER_TYPE BarrierType = static_cast<D3D12_BARRIER_TYPE>(BaseBarrierType | AdditionalTypeFlags);
1995 Объявляет — const uint32 NumBarriers = Barriers.Num();
1996 Объявляет — const bool BarrierArrayIsEmpty = BarrierArray.IsEmpty();
1998 Вызывает BarrierArray.Append(MoveTemp(Barriers))
2000 Если (!BarrierArrayIsEmpty && (BarrierGroups.Last().Type == BarrierType))
2002   Обновляет BarrierGroups.Last().NumBarriers операцией += с NumBarriers
2004 Иначе
2007   Объявляет — const T* FirstBarrierInGroupIdx = reinterpret_cast<T*>(static_cast<uintptr_t>(BarrierArray.Num()) - NumBarriers);
2008   Если (std::is_same_v<D3D12_GLOBAL_BARRIER, TNonQualifiedType>)
2010     Вызывает BarrierGroups.Add(FD3D12BarrierGroup({ .Type = BarrierType, .NumBarriers = NumBarriers, .pGlobalBarriers = FirstBarrierInGroupIdx, }))
2016   Иначе
2016     Если (std::is_same_v<D3D12_TEXTURE_BARRIER, TNonQualifiedType>)
2018       Вызывает BarrierGroups.Add(FD3D12BarrierGroup({ .Type = BarrierType, .NumBarriers = NumBarriers, .pTextureBarriers = FirstBarrierInGroupIdx, }))
2024     Иначе
2024       Если (std::is_same_v<D3D12_BUFFER_BARRIER, TNonQualifiedType>)
2026         Вызывает BarrierGroups.Add(FD3D12BarrierGroup({ .Type = BarrierType, .NumBarriers = NumBarriers, .pBufferBarriers = FirstBarrierInGroupIdx, }))
2032       Иначе
2034         Операция — static_assert(std::is_same_v<D3D12_BUFFER_BARRIER, TNonQualifiedType>, "Unknown barrier type");
2038 Если (!GD3D12BatchResourceBarriers)
2040   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
```

<a id="sym-1267437"></a>

## FD3D12EnhancedBarriersBatcher::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2044 · function

```
void FD3D12EnhancedBarriersBatcher::AddGlobalBarrier(FD3D12ContextCommon & Context,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

AST · строки 2044–2069

```
2051 Если (!BarrierCanBeDiscarded( SyncBefore, SyncAfter, AccessBefore, AccessAfter, D3D12_BARRIER_LAYOUT_UNDEFINED, D3D12_BARRIER_LAYOUT_UNDEFINED))
2059   Вызывает AddBarriers( Context, MakeArrayView<D3D12_GLOBAL_BARRIER>({{ .SyncBefore = SyncBefore, .SyncAfter = SyncAfter, .AccessBefore = AccessBefore, .AccessAfter = AccessAfter, }}), false)
```

<a id="sym-1267438"></a>

## IsBackBufferWriteTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2071 · function

```
bool IsBackBufferWriteTransition(const FD3D12Resource * InResource,D3D12_BARRIER_ACCESS AccessAfter,D3D12_BARRIER_LAYOUT LayoutBefore)
```

AST · строки 2071–2099

```
2076 Объявляет — static constexpr D3D12_BARRIER_ACCESS BackBufferBarrierWriteAccess = D3D12_BARRIER_ACCESS_RENDER_TARGET | D3D12_BARRIER_ACCESS_UNORDERED_ACCESS | D3D12_BARRIER_ACCESS_STREAM_OUTPUT | D3D12_BARRIER_ACCESS_COPY_DEST | D3D12_BARRIER_ACCESS_RESOLVE_DEST;
2083 Объявляет — static constexpr bool bCommonIsDistinctFromPresent = D3D12_BARRIER_LAYOUT_COMMON != D3D12_BARRIER_LAYOUT_PRESENT;
2086 Объявляет — const bool bIsBackBufferWriteTransition = InResource->IsBackBuffer() && EnumHasAnyFlags(AccessAfter, BackBufferBarrierWriteAccess);
2090 Если (bCommonIsDistinctFromPresent)
2092   Возвращает bIsBackBufferWriteTransition && (LayoutBefore == D3D12_BARRIER_LAYOUT_PRESENT)
2095 Иначе
2097   Возвращает bIsBackBufferWriteTransition
```

<a id="sym-1267439"></a>

## FD3D12EnhancedBarriersBatcher::AddTextureBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2101 · function

```
void FD3D12EnhancedBarriersBatcher::AddTextureBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter,D3D12_BARRIER_LAYOUT LayoutBefore,D3D12_BARRIER_LAYOUT LayoutAfter,uint32 Subresource,bool bDiscard)
```

AST · строки 2101–2162

```
2114 Вызывает check(pResource->GetDesc().Dimension != D3D12_RESOURCE_DIMENSION_BUFFER)
2116 Вызывает check(pResource->GetResource())
2119 Вызывает check(!bDiscard || (LayoutBefore == D3D12_BARRIER_LAYOUT_UNDEFINED))
2121 Если (!BarrierCanBeDiscarded( SyncBefore, SyncAfter, AccessBefore, AccessAfter, LayoutBefore, LayoutAfter))
2129   Объявляет — const D3D12_TEXTURE_BARRIER_FLAGS Flags = bDiscard ? D3D12_TEXTURE_BARRIER_FLAG_DISCARD : D3D12_TEXTURE_BARRIER_FLAG_NONE;
2134   Объявляет — const bool bIsBackBufferWriteTransition = IsBackBufferWriteTransition( pResource, AccessAfter, LayoutBefore);
2140   Вызывает AddBarriers( Context, MakeArrayView<D3D12_TEXTURE_BARRIER>({{ .SyncBefore = SyncBefore, .SyncAfter = SyncAfter, .AccessBefore = AccessBefore, .AccessAfter = AccessAfter, .LayoutBefore = LayoutBefore, .LayoutAfter = LayoutAfter, .pResource = pResource->GetResource(), .Subresources = { .IndexOrFirstMipLevel = Subresource, .NumMipLevels = 0, // 0 indicates a subresource index .FirstArraySlice = {}, .NumArraySlices = {}, .FirstPlane = {}, .NumPlanes = {}, }, .Flags = Flags, }}), bIsBackBufferWriteTransition)
```

<a id="sym-1267440"></a>

## FD3D12EnhancedBarriersBatcher::AddBufferBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2164 · function

```
void FD3D12EnhancedBarriersBatcher::AddBufferBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_BARRIER_SYNC SyncBefore,D3D12_BARRIER_SYNC SyncAfter,D3D12_BARRIER_ACCESS AccessBefore,D3D12_BARRIER_ACCESS AccessAfter)
```

AST · строки 2164–2196

```
2172 Вызывает check(pResource->GetDesc().Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
2174 Если (!BarrierCanBeDiscarded( SyncBefore, SyncAfter, AccessBefore, AccessAfter, D3D12_BARRIER_LAYOUT_UNDEFINED, D3D12_BARRIER_LAYOUT_UNDEFINED))
2183   Вызывает AddBarriers( Context, MakeArrayView<D3D12_BUFFER_BARRIER>({{ .SyncBefore = SyncBefore, .SyncAfter = SyncAfter, .AccessBefore = AccessBefore, .AccessAfter = AccessAfter, .pResource = pResource->GetResource(), .Offset = 0, .Size = UINT64_MAX, }}), false)
```

<a id="sym-1267441"></a>

## FD3D12EnhancedBarriersBatcher::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2198 · function

```
void FD3D12EnhancedBarriersBatcher::FlushIntoCommandList(FD3D12CommandList & CommandList,FD3D12QueryAllocator & TimestampAllocator)
```

AST · строки 2198–2282

```
2202 Объявляет — auto InsertTimestamp = [&](bool bBegin) { if (bBegin) { auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>(); CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampBOP, &Event.GPUTimestampBOP)); } else { // CPUTimestamp is filled in at submission time in FlushProfilerEvents auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0); CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampTOP, &Event.GPUTimestampTOP)); } };
2217 Цикл — for (int32 BatchStart = 0, BatchEnd = 0; BatchStart < BarrierGroups.Num(); BatchStart = BatchEnd)
2220   Объявляет — bool const bIdle = BarrierGroups[BatchEnd].HasIdleFlag();
2222   Цикл с условием — while (BatchEnd < BarrierGroups.Num() && bIdle == BarrierGroups[BatchEnd].HasIdleFlag())
2226     Вызывает BarrierGroups[BatchEnd++].ClearIdleFlag()
2230   Если (bIdle)
2232     Вызывает InsertTimestamp(true)
2239   Цикл — for (int32 GroupIdx = BatchStart; GroupIdx < BatchEnd; ++GroupIdx)
2241     Объявляет — D3D12_BARRIER_GROUP& BarrierGroup = BarrierGroups[GroupIdx];
2242     Объявляет — uintptr_t FirstBarrierIdx = {};
2243     Выбор ветви — switch (BarrierGroup.Type)
2245       Ветка D3D12_BARRIER_TYPE_GLOBAL
2246         Записывает в FirstBarrierIdx значение reinterpret_cast<uintptr_t>(BarrierGroup.pGlobalBarriers)
2247         Записывает в BarrierGroup.pGlobalBarriers значение &GlobalBarriers[FirstBarrierIdx]
2248         Выходит из ближайшего цикла или switch — break;
2249       Ветка D3D12_BARRIER_TYPE_TEXTURE
2250         Записывает в FirstBarrierIdx значение reinterpret_cast<uintptr_t>(BarrierGroup.pTextureBarriers)
2251         Записывает в BarrierGroup.pTextureBarriers значение &TextureBarriers[FirstBarrierIdx]
2252         Выходит из ближайшего цикла или switch — break;
2253       Ветка D3D12_BARRIER_TYPE_BUFFER
2254         Записывает в FirstBarrierIdx значение reinterpret_cast<uintptr_t>(BarrierGroup.pBufferBarriers)
2255         Записывает в BarrierGroup.pBufferBarriers значение &BufferBarriers[FirstBarrierIdx]
2256         Выходит из ближайшего цикла или switch — break;
2257       Ветка default
2258         Вызывает checkNoEntry()
2259         Выходит из ближайшего цикла или switch — break;
2263   Объявляет — const int32 BatchNumGroups = BatchEnd - BatchStart;
2264   Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
2265     Если (GD3D12LogBarriers & D3D12LogBarriersWhenFlushed)
2267       Вызывает LogBarriers(MakeArrayView<const D3D12_BARRIER_GROUP>(&BarrierGroups[BatchStart], BatchNumGroups))
2270   Вызывает CommandList.GraphicsCommandList8()->Barrier(BatchNumGroups, &BarrierGroups[BatchStart])
2272   Если (bIdle)
2274     Вызывает InsertTimestamp(false)
2278 Вызывает BarrierGroups.Reset()
2279 Вызывает GlobalBarriers.Reset()
2280 Вызывает TextureBarriers.Reset()
2281 Вызывает BufferBarriers.Reset()
```

<a id="sym-1267442"></a>

## FD3D12EnhancedBarriersBatcher::FlushIntoCommandList::__anonba24be510302

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2203 · function

```
FD3D12EnhancedBarriersBatcher::FlushIntoCommandList::__anonba24be510302(bool bBegin)
```

Лямбда AST · строки 2203–2215

```
2202 Захват лямбды — [&]
2204 Если (bBegin)
2206   Объявляет — auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
2207   Вызывает CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampBOP, &Event.GPUTimestampBOP))
2209 Иначе
2212   Объявляет — auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0);
2213   Вызывает CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampTOP, &Event.GPUTimestampTOP))
```

<a id="sym-1267443"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetInitialLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2284 · function

```
D3D12_BARRIER_LAYOUT FD3D12EnhancedBarriersForAdapterImpl::GetInitialLayout(ED3D12Access InD3D12Access,const FD3D12ResourceDesc & InDesc)
```

AST · строки 2284–2300

```
2288 Объявляет — const bool bIsBuffer = InDesc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER;
2289 Если (bIsBuffer)
2292   Возвращает D3D12_BARRIER_LAYOUT_UNDEFINED
2295 Возвращает ResourceIsSimultaneousAccess(InDesc) ? // Simultaneous access textures must be created in the COMMON layout D3D12_BARRIER_LAYOUT_COMMON : // This makes the assumption that all resources begin life on the gfx pipe GetEBLayout(InD3D12Access, ERHIPipeline::Graphics, nullptr)
```

<a id="sym-1267444"></a>

## FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2302 · function

```
void FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug)
```

AST · строки 2302–2309

```
2306 Вызывает FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout(false)
2307 Записывает в GRHIGlobals.NeedsTransientDiscardStateTracking значение false
2308 Записывает в GRHIGlobals.NeedsTransientDiscardOnGraphicsWorkaround значение false
```

<a id="sym-1267445"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2311 · function

```
uint64 FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

Возвращает результат sizeof с аргументами FD3D12EnhancedBarriersTransitionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2311–2314

```
2313 Возвращает sizeof(FD3D12EnhancedBarriersTransitionData)
```

<a id="sym-1267446"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2316 · function

```
uint64 FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

Возвращает результат alignof с аргументами FD3D12EnhancedBarriersTransitionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2316–2319

```
2318 Возвращает alignof(FD3D12EnhancedBarriersTransitionData)
```

<a id="sym-1267447"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2321 · function

```
void FD3D12EnhancedBarriersForAdapterImpl::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 2321–2352

```
2326 Объявляет — FD3D12EnhancedBarriersTransitionData* Data = new (Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>()) FD3D12EnhancedBarriersTransitionData;
2330 Записывает в Data->SrcPipelines значение CreateInfo.SrcPipelines
2331 Записывает в Data->DstPipelines значение CreateInfo.DstPipelines
2332 Записывает в Data->CreateFlags значение CreateInfo.Flags
2334 Объявляет — const bool bCreateFence = (CreateInfo.SrcPipelines != CreateInfo.DstPipelines) && (!EnumHasAnyFlags(Data->CreateFlags, ERHITransitionCreateFlags::NoFence));
2338 Если (bCreateFence)
2341   Перебор — for (uint32 Index : FRHIGPUMask::All())
2343     Объявляет — TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints.Emplace_GetRef();
2344     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(CreateInfo.SrcPipelines))
2346       Записывает в DeviceSyncPoints[Pipeline] значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("Transition"))
2351 Записывает в Data->TransitionInfos значение CreateInfo.TransitionInfos
```

<a id="sym-1267448"></a>

## FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2354 · function

```
void FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition(FRHITransition * Transition)
```

AST · строки 2354–2359

```
2358 Вызывает Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>()->~FD3D12EnhancedBarriersTransitionData()
```

<a id="sym-1267449"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2361 · function

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST · строки 2361–2397

```
2374 Объявляет — const CD3DX12_RESOURCE_DESC1 LocalDesc1(InDesc);
2375 Объявляет — DXGI_FORMAT* CastableFormatsPtr = nullptr;
2376 Объявляет — UINT32 NumCastableFormats = 0;
2377 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
2378   Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
2379   Записывает в CastableFormatsPtr значение CastableFormats.IsEmpty() ? nullptr : const_cast<DXGI_FORMAT*>(CastableFormats.GetData())
2381   Записывает в NumCastableFormats значение CastableFormats.Num()
2384 Объявляет — ID3D12ProtectedResourceSession* ProtectedSession = nullptr;
2385 Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = GetInitialLayout(InInitialD3D12Access, InDesc);
2387 Возвращает Adapter.GetD3DDevice10()->CreateCommittedResource3( &InHeapProps, InHeapFlags, &LocalDesc1, InitialLayout, InClearValue, ProtectedSession, NumCastableFormats, CastableFormatsPtr, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267450"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2399 · function

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST · строки 2399–2426

```
2406 Объявляет — DXGI_FORMAT* CastableFormatsPtr = nullptr;
2407 Объявляет — UINT32 NumCastableFormats = 0;
2408 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
2409   Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
2410   Записывает в CastableFormatsPtr значение CastableFormats.IsEmpty() ? nullptr : const_cast<DXGI_FORMAT*>(CastableFormats.GetData())
2412   Записывает в NumCastableFormats значение CastableFormats.Num()
2415 Объявляет — ID3D12ProtectedResourceSession* ProtectedSession = nullptr;
2416 Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = GetInitialLayout(InInitialD3D12Access, InDesc);
2418 Возвращает Adapter.GetD3DDevice10()->CreateReservedResource2( &InDesc, InitialLayout, InClearValue, ProtectedSession, NumCastableFormats, CastableFormatsPtr, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267451"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2428 · function

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST · строки 2428–2462

```
2441 Объявляет — CD3DX12_RESOURCE_DESC1 LocalDesc(InDesc);
2442 Объявляет — DXGI_FORMAT* CastableFormatsPtr = nullptr;
2443 Объявляет — UINT32 NumCastableFormats = 0;
2444 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
2445   Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
2446   Записывает в CastableFormatsPtr значение CastableFormats.IsEmpty() ? nullptr : const_cast<DXGI_FORMAT*>(CastableFormats.GetData())
2448   Записывает в NumCastableFormats значение CastableFormats.Num()
2451 Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = GetInitialLayout(InInitialD3D12Access, InDesc);
2453 Возвращает Adapter.GetD3DDevice10()->CreatePlacedResource2( Heap, InHeapOffset, &LocalDesc, InitialLayout, InClearValue, NumCastableFormats, CastableFormatsPtr, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267452"></a>

## FD3D12EnhancedBarriersForAdapter::~FD3D12EnhancedBarriersForAdapter

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2464 · function

```
FD3D12EnhancedBarriersForAdapter::~FD3D12EnhancedBarriersForAdapter()
```

AST · строки 2464–2465

```
2465 Пустое тело функции.
```

<a id="sym-1267453"></a>

## FD3D12EnhancedBarriersForAdapter::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2467 · function

```
void FD3D12EnhancedBarriersForAdapter::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice с аргументами  Device, InWithD3DDebug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2467–2476

```
2472 Возвращает FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice( Device, InWithD3DDebug)
```

<a id="sym-1267454"></a>

## FD3D12EnhancedBarriersForAdapter::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2478 · function

```
uint64 FD3D12EnhancedBarriersForAdapter::GetTransitionDataSizeBytes() const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2478–2481

```
2480 Возвращает FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

<a id="sym-1267455"></a>

## FD3D12EnhancedBarriersForAdapter::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2483 · function

```
uint64 FD3D12EnhancedBarriersForAdapter::GetTransitionDataAlignmentBytes() const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2483–2486

```
2485 Возвращает FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

<a id="sym-1267456"></a>

## FD3D12EnhancedBarriersForAdapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2488 · function

```
void FD3D12EnhancedBarriersForAdapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::CreateTransition с аргументами  Transition, CreateInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2488–2496

```
2492 Возвращает FD3D12EnhancedBarriersForAdapterImpl::CreateTransition( Transition, CreateInfo)
```

<a id="sym-1267457"></a>

## FD3D12EnhancedBarriersForAdapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2498 · function

```
void FD3D12EnhancedBarriersForAdapter::ReleaseTransition(FRHITransition * Transition) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition с аргументами  Transition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2498–2504

```
2501 Возвращает FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition( Transition)
```

<a id="sym-1267458"></a>

## FD3D12EnhancedBarriersForAdapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2506 · function

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource с аргументами  Adapter, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2506–2524

```
2515 Возвращает FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource( Adapter, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267459"></a>

## FD3D12EnhancedBarriersForAdapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2526 · function

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource с аргументами  Adapter, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2526–2540

```
2533 Возвращает FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource( Adapter, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267460"></a>

## FD3D12EnhancedBarriersForAdapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2542 · function

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource с аргументами  Adapter, Heap, InHeapOffset, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2542–2560

```
2551 Возвращает FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource( Adapter, Heap, InHeapOffset, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267461"></a>

## FD3D12EnhancedBarriersForAdapter::GetImplementationName

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2562 · function

```
const TCHAR * FD3D12EnhancedBarriersForAdapter::GetImplementationName() const
```

Возвращает результат TEXT с аргументами "D3D12EnhancedBarriers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2562–2565

```
2564 Возвращает TEXT("D3D12EnhancedBarriers")
```

<a id="sym-1267462"></a>

## GetResourceBufferAndTexture

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2569 · function

```
TTuple<const FD3D12Resource *,const FD3D12Buffer *,const FD3D12Texture * > GetResourceBufferAndTexture(FD3D12CommandContext & Context,const FRHITransitionInfo & Info)
```

AST · строки 2569–2601

```
2571 Выбор ветви — switch (Info.Type)
2573   Ветка FRHITransitionInfo::EType::UAV
2575     Объявляет — const FD3D12UnorderedAccessView* UAV = Context.RetrieveObject<FD3D12UnorderedAccessView_RHI>(Info.UAV);
2576     Вызывает check(UAV)
2577     Возвращает { UAV ? UAV->GetResource() : nullptr, Info.UAV->IsBuffer() ? Context.RetrieveObject<FD3D12Buffer>(Info.UAV->GetBuffer()) : nullptr, Info.UAV->IsTexture() ? Context.RetrieveTexture(Info.UAV->GetTexture()) : nullptr }
2582   Ветка FRHITransitionInfo::EType::Buffer
2585     Объявляет — const FD3D12Buffer* Buffer = Context.RetrieveObject<FD3D12Buffer>(Info.Buffer);
2586     Возвращает { Buffer ? Buffer->GetResource() : nullptr, Buffer, nullptr }
2588   Ветка FRHITransitionInfo::EType::Texture
2591     Объявляет — const FD3D12Texture* Texture = Context.RetrieveTexture(Info.Texture);
2592     Возвращает { Texture ? Texture->GetResource() : nullptr, nullptr, Texture }
2594   Ветка FRHITransitionInfo::EType::BVH
2596     Возвращает { nullptr, nullptr, nullptr }
2597   Ветка default
2598     Вызывает checkNoEntry()
2599     Возвращает { nullptr, nullptr, nullptr }
```

<a id="sym-1267463"></a>

## VARangeCollection::AddRange

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2608 · function

```
void VARangeCollection::AddRange(const VARangeCollection::VARange & InVARange)
```

AST · строки 2608–2613

```
2611 Вызывает check(InVARange.IsValid())
2612 Вызывает VARanges.Add(InVARange)
```

<a id="sym-1267464"></a>

## VARangeCollection::OverlapsAny

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2615 · function

```
bool VARangeCollection::OverlapsAny(const VARangeCollection::VARange & InVARange) const
```

AST · строки 2615–2623

```
2618 Вызывает check(InVARange.IsValid())
2619 Возвращает VARanges.ContainsByPredicate( [this, &InVARange] (const VARange& InExistingVARange) { return Overlaps(InVARange, InExistingVARange); })
```

<a id="sym-1267465"></a>

## VARangeCollection::OverlapsAny::__anonba24be510402

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2620 · function

```
VARangeCollection::OverlapsAny::__anonba24be510402(const VARange& InExistingVARange)
```

Лямбда AST · строки 2620–2622

```
2620 Захват лямбды — [this, &InVARange]
2621 Возвращает Overlaps(InVARange, InExistingVARange)
```

<a id="sym-1267466"></a>

## VARangeCollection::Overlaps

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2626 · function

```
bool VARangeCollection::Overlaps(const VARangeCollection::VARange & A,const VARangeCollection::VARange & B)
```

AST · строки 2626–2631

```
2630 Возвращает (A.Min <= B.Max) && (B.Min <= A.Max)
```

<a id="sym-1267467"></a>

## BuildVARangeTable

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2636 · function

```
VARangeCollection BuildVARangeTable(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > InTransitions)
```

AST · строки 2636–2661

```
2640 Объявляет — VARangeCollection VARanges;
2641 Перебор — for (const FRHITransition* Transition : InTransitions)
2643   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
2645   Перебор — for (const FRHITransitionInfo& Info : Data->TransitionInfos)
2647     Если ((Info.AccessBefore == ERHIAccess::Discard) && (Info.AccessAfter != ERHIAccess::Discard))
2650       Объявляет — const auto [Resource, Buffer, Texture] = GetResourceBufferAndTexture(Context, Info);
2651       Если (Texture)
2653         Вызывает VARanges.AddRange({ Texture->ResourceLocation.GetGPUVirtualAddress(), Texture->ResourceLocation.GetGPUVirtualAddress() + Texture->ResourceLocation.GetSize() })
2660 Возвращает VARanges
```

<a id="sym-1267468"></a>

## FD3D12EnhancedBarriersForContext::FD3D12EnhancedBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2663 · function

```
FD3D12EnhancedBarriersForContext::FD3D12EnhancedBarriersForContext()
```

AST · строки 2663–2666

```
2664 Инициализирует — : ID3D12BarriersForContext() , Batcher(MakeUnique<FD3D12EnhancedBarriersBatcher>())
2666 Пустое тело функции.
```

<a id="sym-1267469"></a>

## FD3D12EnhancedBarriersForContext::~FD3D12EnhancedBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2668 · function

```
FD3D12EnhancedBarriersForContext::~FD3D12EnhancedBarriersForContext()
```

AST · строки 2668–2669

```
2669 Пустое тело функции.
```

<a id="sym-1267470"></a>

## ChooseIntermediateBarrierValues

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2678 · function

```
FD3D12BarrierValues ChooseIntermediateBarrierValues(D3D12_BARRIER_SYNC InSyncBefore,D3D12_BARRIER_SYNC InSyncAfter,D3D12_BARRIER_ACCESS InAccessBefore,D3D12_BARRIER_ACCESS InAccessAfter,D3D12_BARRIER_LAYOUT InLayoutBefore,D3D12_BARRIER_LAYOUT InLayoutAfter,ERHIPipeline InPipeBefore,ERHIPipeline InPipeAfter)
```

AST · строки 2678–2752

```
2691 Вызывает check(EnumHasOneFlag(InPipeBefore))
2692 Вызывает check(!AccessIsCompatibleWithQueue(InAccessAfter, InPipeBefore) || !LayoutIsCompatibleWithQueue(InLayoutAfter, InPipeBefore))
2695 Если (LayoutIsCompatibleWithQueue(InLayoutBefore, InPipeAfter))
2697   Вызывает check(!AccessIsCompatibleWithQueue(InAccessBefore, InPipeAfter) || !LayoutIsCompatibleWithQueue(InLayoutAfter, InPipeBefore))
2703   Возвращает { .Sync = FilterToQueueCompatibleSync(InSyncBefore, InPipeAfter), .Access = FilterToQueueCompatibleAccess(InAccessBefore, InPipeAfter), .Layout = InLayoutBefore, }
2711 Вызывает check(!LayoutIsCompatibleWithQueue(InLayoutAfter, InPipeBefore) || !LayoutIsCompatibleWithQueue(InLayoutBefore, InPipeAfter))
2714 Объявляет — const D3D12_BARRIER_LAYOUT QueueAgnosticLayoutAfter = GetQueueAgnosticVersionOfLayout(InLayoutAfter);
2716 Если (LayoutIsCompatibleWithQueue(QueueAgnosticLayoutAfter, InPipeBefore))
2718   Вызывает check(QueueAgnosticLayoutAfter != InLayoutAfter)
2719   Возвращает { .Sync = FilterToQueueCompatibleSync(InSyncAfter, ERHIPipeline::All), .Access = FilterToQueueCompatibleAccess(InAccessAfter, ERHIPipeline::All), .Layout = QueueAgnosticLayoutAfter, }
2726 Объявляет — const D3D12_BARRIER_LAYOUT QueueAgnosticLayoutBefore = GetQueueAgnosticVersionOfLayout(InLayoutBefore);
2729 Если (LayoutIsCompatibleWithQueue(QueueAgnosticLayoutBefore, InPipeAfter))
2731   Вызывает check (QueueAgnosticLayoutBefore != InLayoutBefore)
2734   Вызывает check(LayoutIsCompatibleWithQueue(QueueAgnosticLayoutBefore, InPipeBefore))
2738   Возвращает { .Sync = FilterToQueueCompatibleSync(InSyncBefore, ERHIPipeline::All), .Access = FilterToQueueCompatibleAccess(InAccessBefore, ERHIPipeline::All), .Layout = QueueAgnosticLayoutBefore, }
2746 Вызывает checkSlow(false)
2747 Возвращает { .Sync = D3D12_BARRIER_SYNC_ALL, .Access = D3D12_BARRIER_ACCESS_COMMON, .Layout = D3D12_BARRIER_LAYOUT_COMMON, }
```

<a id="sym-1267471"></a>

## ProcessTransitionDuringBegin

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2754 · function

```
bool ProcessTransitionDuringBegin(const FD3D12EnhancedBarriersTransitionData * Data)
```

AST · строки 2754–2758

```
2757 Возвращает !EnumOnlyContainsFlags(Data->DstPipelines, Data->SrcPipelines)
```

<a id="sym-1267472"></a>

## ProcessTransitionInfoDuringBegin

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2760 · function

```
bool ProcessTransitionInfoDuringBegin(const UE::RHICore::FResourceState & InResourceState,const FD3D12Texture * InTexture)
```

AST · строки 2760–2829

```
2764 Если (!EnumOnlyContainsFlags(InResourceState.DstPipelines, InResourceState.SrcPipelines))
2766   Если (InResourceState.SrcPipelines != ERHIPipeline::All)
2772     Если (!EnumHasOneFlag(InResourceState.DstPipelines) && InResourceState.AccessBefore != InResourceState.AccessAfter)
2775       Возвращает true
2781     Объявляет — const D3D12_BARRIER_SYNC CurrentSync = GetEBSync(InResourceState.AccessBefore, InResourceState.SrcPipelines, ED3D12BarrierHalf::Before);
2782     Если (!SyncIsCompatibleWithQueue(CurrentSync, InResourceState.DstPipelines))
2784       Возвращает true
2790     Объявляет — const D3D12_BARRIER_ACCESS CurrentAccess = GetEBAccess(InResourceState.AccessBefore, InResourceState.SrcPipelines);
2791     Если (!AccessIsCompatibleWithQueue(CurrentAccess, InResourceState.DstPipelines))
2793       Возвращает true
2798     Если (InTexture)
2800       Объявляет — const D3D12_BARRIER_LAYOUT CurrentLayout = GetEBLayout( InResourceState.AccessBefore, InResourceState.SrcPipelines, InTexture);
2806       Возвращает !LayoutIsCompatibleWithQueue(CurrentLayout, InResourceState.DstPipelines)
2809   Иначе
2813     Вызывает check(SyncIsCompatibleWithQueue(GetEBSync(InResourceState.AccessBefore, InResourceState.DstPipelines, ED3D12BarrierHalf::Before), InResourceState.DstPipelines))
2814     Вызывает check(AccessIsCompatibleWithQueue(GetEBAccess(InResourceState.AccessBefore, InResourceState.DstPipelines), InResourceState.DstPipelines))
2815     Если (InTexture)
2817       Вызывает check( LayoutIsCompatibleWithQueue( GetEBLayout( InResourceState.AccessBefore, InResourceState.SrcPipelines, InTexture), InResourceState.DstPipelines))
2828 Возвращает false
```

<a id="sym-1267473"></a>

## FD3D12EnhancedBarriersForContext::BeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2831 · function

```
void FD3D12EnhancedBarriersForContext::BeginTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

AST · строки 2831–2853

```
2836 Вызывает AddBarriersForTransitions(Context, Transitions, EBarrierPhase::Begin)
2839 Объявляет — const ERHIPipeline CurrentPipeline = Context.GetPipeline();
2840 Перебор — for (const FRHITransition* Transition : Transitions)
2842   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
2844   Если (!Data->SyncPoints.IsEmpty())
2846     Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
2847     Если (DeviceSyncPoints[CurrentPipeline])
2849       Вызывает Context.SignalSyncPoint(DeviceSyncPoints[CurrentPipeline])
```

<a id="sym-1267474"></a>

## FD3D12EnhancedBarriersForContext::EndTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2855 · function

```
void FD3D12EnhancedBarriersForContext::EndTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

AST · строки 2855–2890

```
2859 Объявляет — const ERHIPipeline CurrentPipeline = Context.GetPipeline();
2862 Перебор — for (const FRHITransition* Transition : Transitions)
2864   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
2866   Если (!Data->SyncPoints.IsEmpty())
2868     Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
2869     Перебор — for (ERHIPipeline SrcPipeline : MakeFlagsRange(Data->SrcPipelines))
2871       Если (SrcPipeline != CurrentPipeline && DeviceSyncPoints[SrcPipeline])
2873         Вызывает Context.WaitSyncPoint(DeviceSyncPoints[SrcPipeline])
2880 Перебор — for (const FRHITransition* Transition : Transitions)
2882   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
2885   Вызывает HandleReservedResourceCommits(Context, Data)
2889 Вызывает AddBarriersForTransitions(Context, Transitions, EBarrierPhase::End)
```

<a id="sym-1267475"></a>

## FD3D12EnhancedBarriersForContext::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2892 · function

```
void FD3D12EnhancedBarriersForContext::AddGlobalBarrier(FD3D12ContextCommon & Context,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter)
```

AST · строки 2892–2905

```
2897 Объявляет — const ERHIPipeline Pipe = Context.GetRHIPipeline();
2899 Вызывает Batcher->AddGlobalBarrier( Context, GetEBSync(D3D12AccessBefore, Pipe, ED3D12BarrierHalf::Before), GetEBSync(D3D12AccessAfter, Pipe, ED3D12BarrierHalf::After), GetEBAccess(D3D12AccessBefore, Pipe), GetEBAccess(D3D12AccessAfter, Pipe))
```

<a id="sym-1267476"></a>

## FD3D12EnhancedBarriersForContext::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2907 · function

```
void FD3D12EnhancedBarriersForContext::AddBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter,uint32 Subresource)
```

AST · строки 2907–2965

```
2914 Вызывает check(pResource)
2916 Объявляет — const ERHIPipeline Pipe = Context.GetRHIPipeline();
2918 Объявляет — const D3D12_BARRIER_SYNC SyncBefore = GetEBSync(D3D12AccessBefore, Pipe, ED3D12BarrierHalf::Before);
2919 Объявляет — const D3D12_BARRIER_SYNC SyncAfter = GetEBSync(D3D12AccessAfter, Pipe, ED3D12BarrierHalf::After);
2920 Объявляет — const D3D12_BARRIER_ACCESS AccessBefore = GetEBAccess(D3D12AccessBefore, Pipe);
2921 Объявляет — const D3D12_BARRIER_ACCESS AccessAfter = GetEBAccess(D3D12AccessAfter, Pipe);
2923 Если (pResource->GetDesc().Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
2925   Вызывает Batcher->AddBufferBarrier( Context, pResource, SyncBefore, SyncAfter, AccessBefore, AccessAfter)
2933 Иначе
2935   Объявляет — D3D12_BARRIER_LAYOUT LayoutBefore = {};
2936   Объявляет — D3D12_BARRIER_LAYOUT LayoutAfter = {};
2938   Если (!pResource->RequiresResourceStateTracking() && (pResource->GetInitialAccess() == ED3D12Access::Common))
2944     Записывает в LayoutBefore значение D3D12_BARRIER_LAYOUT_COMMON
2945     Записывает в LayoutAfter значение D3D12_BARRIER_LAYOUT_COMMON
2947   Иначе
2949     Записывает в LayoutBefore значение GetEBLayout(D3D12AccessBefore, Pipe, nullptr)
2950     Записывает в LayoutAfter значение GetEBLayout(D3D12AccessAfter, Pipe, nullptr)
2953   Вызывает Batcher->AddTextureBarrier( Context, pResource, SyncBefore, SyncAfter, AccessBefore, AccessAfter, LayoutBefore, LayoutAfter, Subresource, false)
```

<a id="sym-1267477"></a>

## FD3D12EnhancedBarriersForContext::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2967 · function

```
void FD3D12EnhancedBarriersForContext::FlushIntoCommandList(FD3D12CommandList & CommandList,FD3D12QueryAllocator & TimestampAllocator)
```

Передаёт управление Batcher->FlushIntoCommandList с аргументами CommandList, TimestampAllocator. Сам вызов записан как отдельная инструкция.

AST · строки 2967–2972

```
2971 Вызывает Batcher->FlushIntoCommandList(CommandList, TimestampAllocator)
```

<a id="sym-1267478"></a>

## FD3D12EnhancedBarriersForContext::GetNumPendingBarriers

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2974 · function

```
int32 FD3D12EnhancedBarriersForContext::GetNumPendingBarriers() const
```

Возвращает результат Batcher->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2974–2977

```
2976 Возвращает Batcher->Num()
```

<a id="sym-1267479"></a>

## NeedToProcessTransitionEarlyToAvoidVAConflicts

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 2979 · function

```
bool NeedToProcessTransitionEarlyToAvoidVAConflicts(ERHIAccess InRHIAccessBefore,ERHIAccess InRHIAccessAfter,const FD3D12Resource * InResource,const FD3D12Buffer * InBuffer,const FD3D12Texture * InTexture,const VARangeCollection & InVARangesToBeInitialized)
```

AST · строки 2979–3016

```
2994 Если ((InRHIAccessBefore != ERHIAccess::Discard) && (InRHIAccessAfter == ERHIAccess::Discard))
2997   Вызывает check(InBuffer || InTexture)
2999   Объявляет — const D3D12_GPU_VIRTUAL_ADDRESS ResourceVARangeStart = InTexture ? InTexture->ResourceLocation.GetGPUVirtualAddress() : InBuffer->ResourceLocation.GetGPUVirtualAddress();
3004   Объявляет — const D3D12_GPU_VIRTUAL_ADDRESS ResourceVARangeEnd = ResourceVARangeStart + (InTexture ? InTexture->ResourceLocation.GetSize() : InBuffer->ResourceLocation.GetSize());
3010   Объявляет — const TInterval<D3D12_GPU_VIRTUAL_ADDRESS> ResourceVARange = { ResourceVARangeStart, ResourceVARangeEnd };
3013   Возвращает InVARangesToBeInitialized.OverlapsAny(ResourceVARange)
3015 Возвращает false
```

<a id="sym-1267480"></a>

## FD3D12EnhancedBarriersForContext::AddBarriersForTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 3018 · function

```
void FD3D12EnhancedBarriersForContext::AddBarriersForTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > InTransitions,EBarrierPhase InBarrierPhase)
```

AST · строки 3018–3063

```
3026 Объявляет — const bool bIsBegin = (InBarrierPhase == EBarrierPhase::Begin);
3029 Объявляет — const VARangeCollection VARanges = BuildVARangeTable(Context, InTransitions);
3032 Объявляет — bool bHadEarlyDiscards = false;
3033 Перебор — for (const FRHITransition* Transition : InTransitions)
3035   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
3037   Если (!bIsBegin || ProcessTransitionDuringBegin(Data))
3039     Обновляет bHadEarlyDiscards операцией |= с AddBarriersForTransitionData( Context, Data, VARanges, EProcessEarlyTransitions::Yes, InBarrierPhase)
3049 Если (bHadEarlyDiscards)
3051   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
3055 Перебор — for (const FRHITransition* Transition : InTransitions)
3057   Объявляет — const FD3D12EnhancedBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12EnhancedBarriersTransitionData>();
3058   Если (!bIsBegin || ProcessTransitionDuringBegin(Data))
3060     Вызывает AddBarriersForTransitionData(Context, Data, VARanges, EProcessEarlyTransitions::No, InBarrierPhase)
```

<a id="sym-1267481"></a>

## FD3D12EnhancedBarriersForContext::AddBarriersForTransitionData

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 3065 · function

```
bool FD3D12EnhancedBarriersForContext::AddBarriersForTransitionData(FD3D12CommandContext & Context,const FD3D12EnhancedBarriersTransitionData * InTransitionData,const VARangeCollection & InVARangesToBeInitialized,EProcessEarlyTransitions InProcessEarlyTransitions,EBarrierPhase InBarrierPhase)
```

AST · строки 3065–3296

```
3072 Объявляет — bool bAddedBarriers = false;
3073 Объявляет — const bool bIsBegin = (InBarrierPhase == EBarrierPhase::Begin);
3074 Объявляет — const bool bProcessEarlyTransitions = (InProcessEarlyTransitions == EProcessEarlyTransitions::Yes);
3076 Перебор — for (const FRHITransitionInfo& Info : InTransitionData->TransitionInfos)
3078   Если (Info.Resource)
3080     Объявляет — const auto [Resource, Buffer, Texture] = GetResourceBufferAndTexture(Context, Info);
3085     Если (Resource == nullptr || !Resource->RequiresResourceStateTracking())
3087       Вызывает check(Resource || Info.Type == FRHITransitionInfo::EType::BVH)
3088       Переходит к следующей итерации — continue;
3091     Объявляет — const UE::RHICore::FResourceState ResourceState( Context, InTransitionData->SrcPipelines, InTransitionData->DstPipelines, Info);
3097     Объявляет — const bool bProcessDuringBegin = ProcessTransitionInfoDuringBegin( ResourceState, Texture);
3102     Если (bIsBegin && !bProcessDuringBegin)
3104       Переходит к следующей итерации — continue;
3107     Если (NeedToProcessTransitionEarlyToAvoidVAConflicts( ResourceState.AccessBefore, ResourceState.AccessAfter, Resource, Buffer, Texture, InVARangesToBeInitialized) != bProcessEarlyTransitions)
3116       Переходит к следующей итерации — continue;
3129     Объявляет — D3D12_BARRIER_SYNC SyncBefore = /* bEnteringThisPipe ? D3D12_BARRIER_SYNC_NONE : */ GetEBSync(ResourceState.AccessBefore, ResourceState.SrcPipelines, ED3D12BarrierHalf::Before);
3135     Объявляет — D3D12_BARRIER_SYNC SyncAfter = /* bLeavingThisPipe ? D3D12_BARRIER_SYNC_NONE : */ GetEBSync(ResourceState.AccessAfter, ResourceState.DstPipelines, ED3D12BarrierHalf::After);
3142     Объявляет — D3D12_BARRIER_ACCESS AccessBefore = GetEBAccess(ResourceState.AccessBefore, ResourceState.SrcPipelines);
3144     Объявляет — D3D12_BARRIER_ACCESS AccessAfter = GetEBAccess(ResourceState.AccessAfter, ResourceState.DstPipelines);
3147     Объявляет — D3D12_BARRIER_LAYOUT LayoutBefore = Texture ? GetEBLayout( ResourceState.AccessBefore, ResourceState.SrcPipelines, Texture) : D3D12_BARRIER_LAYOUT_UNDEFINED;
3155     Объявляет — D3D12_BARRIER_LAYOUT LayoutAfter = Texture ? GetEBLayout( ResourceState.AccessAfter, ResourceState.DstPipelines, Texture) : D3D12_BARRIER_LAYOUT_UNDEFINED;
3168     Объявляет — const bool bCreateIntermediateBarrier = bProcessDuringBegin && (!AccessIsCompatibleWithQueue( AccessAfter, ResourceState.SrcPipelines) || !LayoutIsCompatibleWithQueue( LayoutAfter, ResourceState.SrcPipelines));
3177     Если (!bIsBegin && bProcessDuringBegin && !bCreateIntermediateBarrier)
3180       Переходит к следующей итерации — continue;
3183     Если (bCreateIntermediateBarrier)
3188       Объявляет — const FD3D12BarrierValues IntermediateBarrierValues = ChooseIntermediateBarrierValues( SyncBefore, SyncAfter, AccessBefore, AccessAfter, LayoutBefore, LayoutAfter, ResourceState.SrcPipelines, ResourceState.DstPipelines);
3199       Если (bIsBegin)
3201         Записывает в SyncAfter значение IntermediateBarrierValues.Sync
3202         Записывает в AccessAfter значение IntermediateBarrierValues.Access
3203         Записывает в LayoutAfter значение IntermediateBarrierValues.Layout
3205       Иначе
3207         Записывает в SyncBefore значение IntermediateBarrierValues.Sync
3208         Записывает в AccessBefore значение IntermediateBarrierValues.Access
3209         Записывает в LayoutBefore значение IntermediateBarrierValues.Layout
3213     Объявляет — const ERHIPipeline ThisPipe = Context.GetPipeline();
3214     Записывает в SyncBefore значение FilterToQueueCompatibleSync(SyncBefore, ThisPipe)
3215     Записывает в SyncAfter значение FilterToQueueCompatibleSync(SyncAfter, ThisPipe)
3216     Записывает в AccessBefore значение FilterToQueueCompatibleAccess(AccessBefore, ThisPipe)
3217     Записывает в AccessAfter значение FilterToQueueCompatibleAccess(AccessAfter, ThisPipe)
3220     Если (ResourceState.AccessBefore != ERHIAccess::Present && SyncBefore == D3D12_BARRIER_SYNC_NONE && AccessBefore != D3D12_BARRIER_ACCESS_NO_ACCESS)
3224       Записывает в SyncBefore значение FilterToQueueCompatibleSync(GetAccessCompatibleSync(AccessBefore), ThisPipe)
3228     Если (ResourceState.AccessAfter != ERHIAccess::Present && SyncAfter == D3D12_BARRIER_SYNC_NONE && AccessAfter != D3D12_BARRIER_ACCESS_NO_ACCESS)
3232       Записывает в SyncAfter значение FilterToQueueCompatibleSync(GetAccessCompatibleSync(AccessAfter), ThisPipe)
3234     Вызывает check(!(ResourceState.AccessAfter != ERHIAccess::Present && SyncAfter == D3D12_BARRIER_SYNC_NONE && AccessAfter != D3D12_BARRIER_ACCESS_NO_ACCESS))
3238     Если (Texture)
3240       Объявляет — const bool bIsReallyWholeResource = Info.IsWholeResource() || (Resource->GetSubresourceCount() == 1);
3244       Если (!bIsReallyWholeResource)
3247         Вызывает check(Info.MipIndex != FRHISubresourceRange::kAllSubresources)
3248         Вызывает check(Info.ArraySlice != FRHISubresourceRange::kAllSubresources)
3249         Вызывает check(Info.PlaneSlice != FRHISubresourceRange::kAllSubresources)
3252       Объявляет — const uint32 SubresourceIdx = bIsReallyWholeResource ? D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES : D3D12CalcSubresource( Info.MipIndex, Info.ArraySlice, Info.PlaneSlice, Resource->GetMipLevels(), Resource->GetArraySize());
3262       Объявляет — const bool bDiscard = LayoutBefore == D3D12_BARRIER_LAYOUT_UNDEFINED && LayoutAfter != D3D12_BARRIER_LAYOUT_UNDEFINED && !(GD3D12DisableDiscardOfDepthResources && Resource->IsDepthStencilResource()) && GD3D12AllowDiscardResources;
3268       Вызывает Batcher->AddTextureBarrier( Context, Resource, SyncBefore, SyncAfter, AccessBefore, AccessAfter, LayoutBefore, LayoutAfter, SubresourceIdx, bDiscard)
3280     Иначе
3282       Вызывает Batcher->AddBufferBarrier( Context, Resource, SyncBefore, SyncAfter, AccessBefore, AccessAfter)
3291     Записывает в bAddedBarriers значение true
3295 Возвращает bAddedBarriers
```

<a id="sym-1267482"></a>

## FD3D12EnhancedBarriersForContext::HandleReservedResourceCommits

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.cpp, строка 3298 · function

```
void FD3D12EnhancedBarriersForContext::HandleReservedResourceCommits(FD3D12CommandContext & Context,const FD3D12EnhancedBarriersTransitionData * TransitionData)
```

AST · строки 3298–3317

```
3302 Перебор — for (const FRHITransitionInfo& Info : TransitionData->TransitionInfos)
3304   Если (const FRHICommitResourceInfo* CommitInfo = Info.CommitInfo.GetPtrOrNull())
3306     Если (Info.Type == FRHITransitionInfo::EType::Buffer)
3308       Объявляет — FD3D12Buffer* Buffer = Context.RetrieveObject<FD3D12Buffer>(Info.Buffer);
3309       Вызывает Context.SetReservedBufferCommitSize(Buffer, CommitInfo->SizeInBytes)
3311     Иначе
3313       Вызывает checkNoEntry()
```

<a id="sym-1267483"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetInitialLayout

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 29 · prototype

```
D3D12_BARRIER_LAYOUT FD3D12EnhancedBarriersForAdapterImpl::GetInitialLayout(ED3D12Access InD3D12Access,const FD3D12ResourceDesc & InDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267443)

<a id="sym-1267484"></a>

## FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 33 · prototype

```
void FD3D12EnhancedBarriersForAdapterImpl::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267444)

<a id="sym-1267485"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 37 · prototype

```
uint64 FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267445)

<a id="sym-1267486"></a>

## FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 38 · prototype

```
uint64 FD3D12EnhancedBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267446)

<a id="sym-1267487"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 40 · prototype

```
void FD3D12EnhancedBarriersForAdapterImpl::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267447)

<a id="sym-1267488"></a>

## FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 44 · prototype

```
void FD3D12EnhancedBarriersForAdapterImpl::ReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267448)

<a id="sym-1267489"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 47 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267449)

<a id="sym-1267490"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 56 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267450)

<a id="sym-1267491"></a>

## FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 63 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapterImpl::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 HeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267451)

<a id="sym-1267492"></a>

## FD3D12EnhancedBarriersForAdapter::~FD3D12EnhancedBarriersForAdapter

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 78 · prototype

```
FD3D12EnhancedBarriersForAdapter::~FD3D12EnhancedBarriersForAdapter()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267452)

<a id="sym-1267493"></a>

## FD3D12EnhancedBarriersForAdapter::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 80 · prototype

```
void FD3D12EnhancedBarriersForAdapter::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267453)

<a id="sym-1267494"></a>

## FD3D12EnhancedBarriersForAdapter::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 84 · prototype

```
uint64 FD3D12EnhancedBarriersForAdapter::GetTransitionDataSizeBytes() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267454)

<a id="sym-1267495"></a>

## FD3D12EnhancedBarriersForAdapter::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 85 · prototype

```
uint64 FD3D12EnhancedBarriersForAdapter::GetTransitionDataAlignmentBytes() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267455)

<a id="sym-1267496"></a>

## FD3D12EnhancedBarriersForAdapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 87 · prototype

```
void FD3D12EnhancedBarriersForAdapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267456)

<a id="sym-1267497"></a>

## FD3D12EnhancedBarriersForAdapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 91 · prototype

```
void FD3D12EnhancedBarriersForAdapter::ReleaseTransition(FRHITransition * Transition) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267457)

<a id="sym-1267498"></a>

## FD3D12EnhancedBarriersForAdapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 94 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267458)

<a id="sym-1267499"></a>

## FD3D12EnhancedBarriersForAdapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 103 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267459)

<a id="sym-1267500"></a>

## FD3D12EnhancedBarriersForAdapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 110 · prototype

```
HRESULT FD3D12EnhancedBarriersForAdapter::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 HeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267460)

<a id="sym-1267501"></a>

## FD3D12EnhancedBarriersForAdapter::GetImplementationName

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 119 · prototype

```
const TCHAR * FD3D12EnhancedBarriersForAdapter::GetImplementationName() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267461)

<a id="sym-1267502"></a>

## FD3D12EnhancedBarriersForContext::FD3D12EnhancedBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 126 · prototype

```
FD3D12EnhancedBarriersForContext::FD3D12EnhancedBarriersForContext()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267468)

<a id="sym-1267503"></a>

## FD3D12EnhancedBarriersForContext::~FD3D12EnhancedBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 127 · prototype

```
FD3D12EnhancedBarriersForContext::~FD3D12EnhancedBarriersForContext()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267469)

<a id="sym-1267504"></a>

## FD3D12EnhancedBarriersForContext::BeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 129 · prototype

```
void FD3D12EnhancedBarriersForContext::BeginTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267473)

<a id="sym-1267505"></a>

## FD3D12EnhancedBarriersForContext::EndTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 133 · prototype

```
void FD3D12EnhancedBarriersForContext::EndTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267474)

<a id="sym-1267506"></a>

## FD3D12EnhancedBarriersForContext::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 137 · prototype

```
void FD3D12EnhancedBarriersForContext::AddGlobalBarrier(FD3D12ContextCommon & Context,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267475)

<a id="sym-1267507"></a>

## FD3D12EnhancedBarriersForContext::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 142 · prototype

```
void FD3D12EnhancedBarriersForContext::AddBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267476)

<a id="sym-1267508"></a>

## FD3D12EnhancedBarriersForContext::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 149 · prototype

```
void FD3D12EnhancedBarriersForContext::FlushIntoCommandList(class FD3D12CommandList & CommandList,class FD3D12QueryAllocator & TimestampAllocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267477)

<a id="sym-1267509"></a>

## FD3D12EnhancedBarriersForContext::GetNumPendingBarriers

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 153 · prototype

```
int32 FD3D12EnhancedBarriersForContext::GetNumPendingBarriers() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267478)

<a id="sym-1267510"></a>

## FD3D12EnhancedBarriersForContext::AddBarriersForTransitionData

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 168 · prototype

```
bool FD3D12EnhancedBarriersForContext::AddBarriersForTransitionData(FD3D12CommandContext & Context,const FD3D12EnhancedBarriersTransitionData * InTransitionData,const class VARangeCollection & InVARangesToBeInitialized,EProcessEarlyTransitions InProcessEarlyTransitions,EBarrierPhase InBarrierPhase)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267481)

<a id="sym-1267511"></a>

## FD3D12EnhancedBarriersForContext::AddBarriersForTransitions

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 175 · prototype

```
void FD3D12EnhancedBarriersForContext::AddBarriersForTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > InTransitions,EBarrierPhase InBarrierPhase)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267480)

<a id="sym-1267512"></a>

## FD3D12EnhancedBarriersForContext::HandleReservedResourceCommits

Source/Runtime/D3D12RHI/Private/D3D12EnhancedBarriers.h, строка 180 · prototype

```
void FD3D12EnhancedBarriersForContext::HandleReservedResourceCommits(FD3D12CommandContext & Context,const FD3D12EnhancedBarriersTransitionData * TransitionData)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267482)

<a id="sym-1267513"></a>

## FD3D12ExplicitDescriptorHeap::FD3D12ExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 36 · function

```
FD3D12ExplicitDescriptorHeap::FD3D12ExplicitDescriptorHeap(FD3D12Device * Device)
```

AST · строки 36–40

```
37 Инициализирует — : FD3D12DeviceChild(Device) , D3DDevice(Device->GetDevice())
39 Пустое тело функции.
```

<a id="sym-1267514"></a>

## FD3D12ExplicitDescriptorHeapCache::~FD3D12ExplicitDescriptorHeapCache

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 42 · function

```
FD3D12ExplicitDescriptorHeapCache::~FD3D12ExplicitDescriptorHeapCache()
```

AST · строки 42–63

```
44 Вызывает check(NumAllocatedEntries == 0)
46 Объявляет — FScopeLock Lock(&CriticalSection);
47 Перебор — for (const FEntry& It : FreeList)
49   Если (It.Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
51     Вызывает DEC_DWORD_STAT(STAT_ExplicitViewDescriptorHeaps)
52     Вызывает DEC_DWORD_STAT_BY(STAT_ExplicitViewDescriptors, It.NumDescriptors)
54   Иначе
56     Вызывает DEC_DWORD_STAT(STAT_ExplicitSamplerDescriptorHeaps)
57     Вызывает DEC_DWORD_STAT_BY(STAT_ExplicitSamplerDescriptors, It.NumDescriptors)
60   Вызывает It.Heap->Release()
62 Вызывает FreeList.Empty()
```

<a id="sym-1267515"></a>

## FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 65 · function

```
void FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap(FD3D12ExplicitDescriptorHeapCache::FEntry && Entry)
```

AST · строки 65–72

```
67 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete( [Cache = this, Entry = MoveTemp(Entry)]() mutable { Cache->ReleaseHeap(MoveTemp(Entry)); })
```

<a id="sym-1267516"></a>

## FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap::__anonf8c496760102

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 69 · function

```
FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap::__anonf8c496760102()
```

Лямбда AST · строки 69–71

```
68 Захват лямбды — [Cache = this, Entry = MoveTemp(Entry)]
70 Вызывает Cache->ReleaseHeap(MoveTemp(Entry))
```

<a id="sym-1267517"></a>

## FD3D12ExplicitDescriptorHeapCache::ReleaseHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 74 · function

```
void FD3D12ExplicitDescriptorHeapCache::ReleaseHeap(FD3D12ExplicitDescriptorHeapCache::FEntry && Entry)
```

AST · строки 74–86

```
76 Объявляет — FScopeLock Lock(&CriticalSection);
78 Вызывает check(NumAllocatedEntries != 0)
80 Записывает в Entry.LastUsedFrame значение GetParentDevice()->GetParentAdapter()->GetFrameFence().GetNextFenceToSignal()
81 Записывает в Entry.LastUsedTime значение FPlatformTime::Seconds()
83 Вызывает FreeList.Add(MoveTemp(Entry))
85 Операция — --NumAllocatedEntries
```

<a id="sym-1267518"></a>

## FD3D12ExplicitDescriptorHeapCache::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 88 · function

```
FD3D12ExplicitDescriptorHeapCache::FEntry FD3D12ExplicitDescriptorHeapCache::AllocateHeap(D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 NumDescriptors)
```

AST · строки 88–150

```
90 Вызывает LLM_SCOPE_BYNAME(TEXT("RHIMisc/ExplicitDescriptorHeap"))
92 Объявляет — FScopeLock Lock(&CriticalSection);
95 Объявляет — const uint32 MaxDescriptors = (Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER) ? D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE : D3D12_MAX_SHADER_VISIBLE_DESCRIPTOR_HEAP_SIZE_TIER_1;
96 Записывает в NumDescriptors значение FMath::Clamp(FMath::RoundUpToPowerOfTwo(NumDescriptors), 0, MaxDescriptors)
98 Операция — ++NumAllocatedEntries
100 Объявляет — FEntry Result = {};
102 Цикл — for (int32 EntryIndex = 0; EntryIndex < FreeList.Num(); ++EntryIndex)
104   Объявляет — const FEntry& It = FreeList[EntryIndex];
105   Если (It.Type == Type && It.NumDescriptors >= NumDescriptors)
107     Записывает в Result значение It
108     Вызывает FreeList.RemoveAtSwap(EntryIndex, EAllowShrinking::No)
110     Возвращает Result
117 Вызывает ReleaseStaleEntries(100 /*MaxAgeInFrames*/, 5.0f /*MaxAgeInSeconds*/)
119 Объявляет — D3D12_DESCRIPTOR_HEAP_DESC Desc = {};
121 Записывает в Desc.Flags значение D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE
122 Записывает в Desc.Type значение Type
123 Записывает в Desc.NumDescriptors значение NumDescriptors
124 Записывает в Desc.NodeMask значение GetParentDevice()->GetGPUMask().GetNative()
126 Объявляет — ID3D12DescriptorHeap* D3D12Heap = nullptr;
128 Объявляет — const TCHAR* HeapName = Desc.Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV ? TEXT("Explicit View Heap") : TEXT("Explicit Sampler Heap");
129 Вызывает UE_LOGF(LogD3D12RHI, Log, "Creating %ls with %d entries", HeapName, NumDescriptors)
131 Вызывает VERIFYD3D12RESULT(GetParentDevice()->GetDevice()->CreateDescriptorHeap(&Desc, IID_PPV_ARGS(&D3D12Heap)))
132 Вызывает SetD3D12ObjectName(D3D12Heap, Desc.Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV ? L"Explicit View Heap" : L"Explicit Sampler Heap")
134 Записывает в Result.NumDescriptors значение NumDescriptors
135 Записывает в Result.Type значение Type
136 Записывает в Result.Heap значение D3D12Heap
138 Если (Desc.Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
140   Вызывает INC_DWORD_STAT(STAT_ExplicitViewDescriptorHeaps)
141   Вызывает INC_DWORD_STAT_BY(STAT_ExplicitViewDescriptors, NumDescriptors)
143 Иначе
145   Вызывает INC_DWORD_STAT(STAT_ExplicitSamplerDescriptorHeaps)
146   Вызывает INC_DWORD_STAT_BY(STAT_ExplicitSamplerDescriptors, NumDescriptors)
149 Возвращает Result
```

<a id="sym-1267519"></a>

## FD3D12ExplicitDescriptorHeapCache::ReleaseStaleEntries

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 152 · function

```
void FD3D12ExplicitDescriptorHeapCache::ReleaseStaleEntries(uint32 MaxAgeInFrames,float MaxAgeInSeconds)
```

AST · строки 152–185

```
154 Объявляет — const uint64 CurrentFrame = GetParentDevice()->GetParentAdapter()->GetFrameFence().GetNextFenceToSignal();
155 Объявляет — const double CurrentTime = FPlatformTime::Seconds();
157 Объявляет — int32 EntryIndex = 0;
158 Цикл с условием — while (EntryIndex < FreeList.Num())
160   Объявляет — FEntry& It = FreeList[EntryIndex];
162   Если ((It.LastUsedFrame + MaxAgeInFrames) <= CurrentFrame || (It.LastUsedTime + MaxAgeInSeconds) <= CurrentTime)
165     Если (It.Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
167       Вызывает DEC_DWORD_STAT(STAT_ExplicitViewDescriptorHeaps)
168       Вызывает DEC_DWORD_STAT_BY(STAT_ExplicitViewDescriptors, It.NumDescriptors)
170     Иначе
172       Вызывает DEC_DWORD_STAT(STAT_ExplicitSamplerDescriptorHeaps)
173       Вызывает DEC_DWORD_STAT_BY(STAT_ExplicitSamplerDescriptors, It.NumDescriptors)
176     Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(It.Heap)
178     Вызывает FreeList.RemoveAtSwap(EntryIndex, EAllowShrinking::No)
180   Иначе
182     Операция — EntryIndex++
```

<a id="sym-1267520"></a>

## FD3D12ExplicitDescriptorHeapCache::FlushFreeList

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 187 · function

```
void FD3D12ExplicitDescriptorHeapCache::FlushFreeList()
```

AST · строки 187–196

```
189 Объявляет — FScopeLock Lock(&CriticalSection);
191 Перебор — for (const FEntry& It : FreeList)
193   Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(It.Heap)
195 Вызывает FreeList.Empty()
```

<a id="sym-1267521"></a>

## FD3D12ExplicitDescriptorHeap::~FD3D12ExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 200 · function

```
FD3D12ExplicitDescriptorHeap::~FD3D12ExplicitDescriptorHeap()
```

AST · строки 200–206

```
202 Если (D3D12Heap)
204   Вызывает GetParentDevice()->GetExplicitDescriptorHeapCache()->DeferredReleaseHeap(MoveTemp(HeapCacheEntry))
```

<a id="sym-1267522"></a>

## FD3D12ExplicitDescriptorHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 208 · function

```
void FD3D12ExplicitDescriptorHeap::Init(uint32 InMaxNumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE InType)
```

AST с фрагментами · строки 208–242

```
210 Вызывает check(D3D12Heap == nullptr)
212 Записывает в Type значение InType
213 Записывает в HeapCacheEntry значение GetParentDevice()->GetExplicitDescriptorHeapCache()->AllocateHeap(Type, InMaxNumDescriptors)
215 Записывает в MaxNumDescriptors значение HeapCacheEntry.NumDescriptors
216 Записывает в D3D12Heap значение HeapCacheEntry.Heap
218 Записывает в CPUBase значение D3D12Heap->GetCPUDescriptorHandleForHeapStart()
219 Записывает в GPUBase значение D3D12Heap->GetGPUDescriptorHandleForHeapStart()
221 Вызывает checkf(CPUBase.ptr, TEXT("Explicit descriptor heap of type %d returned from descriptor heap cache is invalid."), Type)
223 Записывает в DescriptorSize значение GetParentDevice()->GetDevice()->GetDescriptorHandleIncrementSize(Type)
225 Записывает в bExhaustiveSamplerDeduplication значение GD3D12ExplicitDeduplicateSamplers == 1
227 Если (bExhaustiveSamplerDeduplication && InType == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
232   Вызывает Descriptors.SetNumZeroed(MaxNumDescriptors)
234 Ветка препроцессора — #if EXPLICIT_DESCRIPTOR_CACHE_FULL_COMPARE
235   Операция — else { // If exhaustive sampler deduplication is not used, then descriptor table copy is only used for validation. // Entries are guaranteed to be written before they're read, so we don't have to spend the time on initialization. Descriptors.SetNumUninitialized(MaxNumDescriptors); }
```

<a id="sym-1267523"></a>

## FD3D12ExplicitDescriptorHeap::Allocate

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 246 · function

```
int32 FD3D12ExplicitDescriptorHeap::Allocate(uint32 InNumDescriptors)
```

AST · строки 246–271

```
248 Объявляет — int32 Result = FPlatformAtomics::InterlockedAdd(&NumAllocatedDescriptors, InNumDescriptors);
250 Если (Result + InNumDescriptors > MaxNumDescriptors)
252   Если (Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
254     Вызывает UE_LOGF(LogD3D12RHI, Fatal, "Explicit sampler descriptor heap overflow. " "It is not possible to recover from this error, as maximum D3D12 sampler heap size is 2048.")
257   Иначе
257     Если ((uint32)GD3D12ExplicitViewDescriptorHeapSize <= MaxNumDescriptors && FPlatformAtomics::InterlockedOr(&GD3D12ExplicitViewDescriptorHeapOverflowReported, 1) == 0)
262       Вызывает UE_LOGF(LogD3D12RHI, Error, "Explicit view descriptor heap overflow. Current frame will not be rendered correctly. " "Increase r.D3D12.RayTracingViewDescriptorHeapSize to at least %d to fix this issue.", MaxNumDescriptors * 2)
267   Записывает в Result значение -1
270 Возвращает Result
```

<a id="sym-1267524"></a>

## FD3D12ExplicitDescriptorHeap::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 273 · function

```
void FD3D12ExplicitDescriptorHeap::CopyDescriptors(int32 BaseIndex,const D3D12_CPU_DESCRIPTOR_HANDLE * InDescriptors,uint32 InNumDescriptors)
```

AST · строки 273–284

```
275 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE DestDescriptor = GetDescriptorCPU(BaseIndex);
276 Вызывает FD3D12Device::CopyDescriptors(D3DDevice, DestDescriptor, InDescriptors, InNumDescriptors, Type)
278 Ветка препроцессора — #if EXPLICIT_DESCRIPTOR_CACHE_FULL_COMPARE
279   Цикл — for (uint32 i = 0; i < InNumDescriptors; ++i)
281     Записывает в Descriptors[BaseIndex + i].ptr значение InDescriptors[i].ptr
```

<a id="sym-1267525"></a>

## FD3D12ExplicitDescriptorHeap::CompareDescriptors

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 286 · function

```
bool FD3D12ExplicitDescriptorHeap::CompareDescriptors(int32 BaseIndex,const D3D12_CPU_DESCRIPTOR_HANDLE * InDescriptors,uint32 InNumDescriptors)
```

AST · строки 286–296

```
288 Цикл — for (uint32 i = 0; i < InNumDescriptors; ++i)
290   Если (Descriptors[BaseIndex + i].ptr != InDescriptors[i].ptr)
292     Возвращает false
295 Возвращает true
```

<a id="sym-1267526"></a>

## FD3D12ExplicitDescriptorHeap::GetDescriptorCPU

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 298 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12ExplicitDescriptorHeap::GetDescriptorCPU(uint32 Index) const
```

AST · строки 298–303

```
300 Вызывает checkSlow(Index < MaxNumDescriptors)
301 Объявляет — D3D12_CPU_DESCRIPTOR_HANDLE Result = { CPUBase.ptr + Index * DescriptorSize };
302 Возвращает Result
```

<a id="sym-1267527"></a>

## FD3D12ExplicitDescriptorHeap::GetDescriptorGPU

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 305 · function

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12ExplicitDescriptorHeap::GetDescriptorGPU(uint32 Index) const
```

AST · строки 305–310

```
307 Вызывает checkSlow(Index < MaxNumDescriptors)
308 Объявляет — D3D12_GPU_DESCRIPTOR_HANDLE Result = { GPUBase.ptr + Index * DescriptorSize };
309 Возвращает Result
```

<a id="sym-1267528"></a>

## FD3D12ExplicitDescriptorCache::Init

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 314 · function

```
void FD3D12ExplicitDescriptorCache::Init(uint32 NumConstantDescriptors,uint32 NumViewDescriptors,uint32 NumSamplerDescriptors,ERHIBindlessConfiguration BindlessConfig)
```

AST · строки 314–335

```
316 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
317   Объявляет — FD3D12BindlessDescriptorManager& BindlessManager = GetParentDevice()->GetBindlessDescriptorManager();
319   Записывает в BindlessConfiguration значение BindlessConfig
320   Записывает в bBindless значение (BindlessConfig != ERHIBindlessConfiguration::Disabled && BindlessManager.GetConfiguration() >= BindlessConfig)
321   Ветка препроцессора — #else
322     Объявляет — const bool bBindless = false;
325 Объявляет — const uint32 TotalViewDescriptors = NumConstantDescriptors + (bBindless ? 0 : NumViewDescriptors);
326 Если (TotalViewDescriptors)
328   Вызывает ViewHeap.Init(TotalViewDescriptors, D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
331 Если (!bBindless)
333   Вызывает SamplerHeap.Init(NumSamplerDescriptors, D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
```

<a id="sym-1267529"></a>

## FD3D12ExplicitDescriptorCache::AllocateDeduplicated

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 338 · function

```
int32 FD3D12ExplicitDescriptorCache::AllocateDeduplicated(const uint32 * DescriptorVersions,const D3D12_CPU_DESCRIPTOR_HANDLE * Descriptors,uint32 NumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 WorkerIndex)
```

AST с фрагментами · строки 338–391

```
340 Вызывает checkSlow(Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV || Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
342 Объявляет — FD3D12ExplicitDescriptorHeap& Heap = (Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) ? ViewHeap : SamplerHeap;
343 Объявляет — TDescriptorHashMap& Map = (Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) ? WorkerData[WorkerIndex].ViewDescriptorTableCache : WorkerData[WorkerIndex].SamplerDescriptorTableCache;
347 Объявляет — const uint64 VersionHash = FXxHash64::HashBuffer(DescriptorVersions, sizeof(DescriptorVersions[0]) * NumDescriptors).Hash;
348 Объявляет — const uint64 DescriptorHash = FXxHash64::HashBuffer(Descriptors, sizeof(Descriptors[0]) * NumDescriptors).Hash;
349 Объявляет — const uint64 Key = VersionHash ^ DescriptorHash;
351 Объявляет — int32& DescriptorTableBaseIndex = Map.FindOrAdd(Key, INDEX_NONE);
353 Если (DescriptorTableBaseIndex != INDEX_NONE)
355   Ветка препроцессора — #if EXPLICIT_DESCRIPTOR_CACHE_FULL_COMPARE
356     Если (ensureMsgf(Heap.CompareDescriptors(DescriptorTableBaseIndex, Descriptors, NumDescriptors), TEXT("Explicit descriptor cache hash collision detected!")))
357       Операция — 
360   Возвращает DescriptorTableBaseIndex
364 Если (Heap.bExhaustiveSamplerDeduplication && Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER && WorkerData.Num() > 1)
371   Объявляет — int32 FoundIndex = INDEX_NONE;
372   Объявляет — int32 SearchEndPos = Heap.NumWrittenSamplerDescriptors;
373   Цикл — for (int32 SearchIndex = 0; SearchIndex + int32(NumDescriptors) < SearchEndPos; ++SearchIndex)
375     Если (Heap.CompareDescriptors(SearchIndex, Descriptors, NumDescriptors))
377       Записывает в FoundIndex значение SearchIndex
378       Выходит из ближайшего цикла или switch — break;
382   Если (FoundIndex != INDEX_NONE)
384     Записывает в DescriptorTableBaseIndex значение FoundIndex
385     Возвращает DescriptorTableBaseIndex
389 Записывает в DescriptorTableBaseIndex значение Allocate(Descriptors, NumDescriptors, Type, WorkerIndex)
390 Возвращает DescriptorTableBaseIndex
```

<a id="sym-1267530"></a>

## FD3D12ExplicitDescriptorCache::Allocate

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.cpp, строка 394 · function

```
int32 FD3D12ExplicitDescriptorCache::Allocate(const D3D12_CPU_DESCRIPTOR_HANDLE * Descriptors,uint32 NumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 WorkerIndex)
```

AST · строки 394–444

```
396 Вызывает checkSlow(Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV || Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
398 Объявляет — FD3D12ExplicitDescriptorHeap& Heap = (Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV) ? ViewHeap : SamplerHeap;
400 Объявляет — int32 DescriptorTableBaseIndex = INDEX_NONE;
402 Если (Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
404   Записывает в DescriptorTableBaseIndex значение WorkerData[WorkerIndex].ReservedViewDescriptors.Allocate(NumDescriptors)
405   Если (DescriptorTableBaseIndex == INDEX_NONE)
407     Записывает в DescriptorTableBaseIndex значение Heap.Allocate(NumDescriptors)
410 Иначе
412   Записывает в DescriptorTableBaseIndex значение Heap.Allocate(NumDescriptors)
415 Если (DescriptorTableBaseIndex == INDEX_NONE)
417   Возвращает INDEX_NONE
420 Вызывает Heap.CopyDescriptors(DescriptorTableBaseIndex, Descriptors, NumDescriptors)
422 Если (Heap.bExhaustiveSamplerDeduplication && Type == D3D12_DESCRIPTOR_HEAP_TYPE_SAMPLER)
424   Вызывает FPlatformAtomics::InterlockedAdd(&Heap.NumWrittenSamplerDescriptors, NumDescriptors)
427 Если (Type == D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV)
429   Вызывает INC_DWORD_STAT_BY(STAT_ExplicitUsedViewDescriptors, NumDescriptors)
431 Иначе
433   Вызывает INC_DWORD_STAT_BY(STAT_ExplicitUsedSamplerDescriptors, NumDescriptors)
435   Объявляет — static uint64 GMaxNumUsedSamplerDescriptors = 0;
436   Если (Heap.NumAllocatedDescriptors > GMaxNumUsedSamplerDescriptors)
438     Записывает в GMaxNumUsedSamplerDescriptors значение Heap.NumAllocatedDescriptors
440   Вызывает SET_DWORD_STAT(STAT_ExplicitMaxUsedSamplerDescriptors, GMaxNumUsedSamplerDescriptors)
443 Возвращает DescriptorTableBaseIndex
```

<a id="sym-1267531"></a>

## FD3D12ExplicitDescriptorHeapCache::FD3D12ExplicitDescriptorHeapCache

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 41 · function

```
FD3D12ExplicitDescriptorHeapCache::FD3D12ExplicitDescriptorHeapCache(FD3D12Device * Device)
```

AST · строки 41–44

```
42 Инициализирует — : FD3D12DeviceChild(Device)
43 Пустое тело функции.
```

<a id="sym-1267532"></a>

## FD3D12ExplicitDescriptorHeapCache::~FD3D12ExplicitDescriptorHeapCache

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 46 · prototype

```
FD3D12ExplicitDescriptorHeapCache::~FD3D12ExplicitDescriptorHeapCache()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267514)

<a id="sym-1267533"></a>

## FD3D12ExplicitDescriptorHeapCache::AllocateHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 48 · prototype

```
FEntry FD3D12ExplicitDescriptorHeapCache::AllocateHeap(D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 NumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267518)

<a id="sym-1267534"></a>

## FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 49 · prototype

```
void FD3D12ExplicitDescriptorHeapCache::DeferredReleaseHeap(FEntry && Entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267535"></a>

## FD3D12ExplicitDescriptorHeapCache::FlushFreeList

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 51 · prototype

```
void FD3D12ExplicitDescriptorHeapCache::FlushFreeList()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267520)

<a id="sym-1267536"></a>

## FD3D12ExplicitDescriptorHeapCache::ReleaseHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 55 · prototype

```
void FD3D12ExplicitDescriptorHeapCache::ReleaseHeap(FEntry && Entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267537"></a>

## FD3D12ExplicitDescriptorHeapCache::ReleaseStaleEntries

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 58 · prototype

```
void FD3D12ExplicitDescriptorHeapCache::ReleaseStaleEntries(uint32 MaxAgeInFrames,float MaxAgeInSeconds)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267519)

Комментарий исходника

```
Assumes CriticalSection is already locked
```

<a id="sym-1267538"></a>

## FD3D12ExplicitDescriptorHeap::FD3D12ExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 69 · prototype

```
FD3D12ExplicitDescriptorHeap FD3D12ExplicitDescriptorHeap::FD3D12ExplicitDescriptorHeap(FD3D12Device * Device)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267539"></a>

## FD3D12ExplicitDescriptorHeap::~FD3D12ExplicitDescriptorHeap

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 70 · prototype

```
FD3D12ExplicitDescriptorHeap::~FD3D12ExplicitDescriptorHeap()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267521)

<a id="sym-1267540"></a>

## FD3D12ExplicitDescriptorHeap::Init

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 72 · prototype

```
void FD3D12ExplicitDescriptorHeap::Init(uint32 InMaxNumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE InType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267522)

<a id="sym-1267541"></a>

## FD3D12ExplicitDescriptorHeap::Allocate

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 76 · prototype

```
int32 FD3D12ExplicitDescriptorHeap::Allocate(uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267523)

Комментарий исходника

```
Returns descriptor heap base index or -1 if allocation is not possible.
Thread-safe (uses atomic linear allocation).
```

<a id="sym-1267542"></a>

## FD3D12ExplicitDescriptorHeap::CopyDescriptors

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 78 · prototype

```
void FD3D12ExplicitDescriptorHeap::CopyDescriptors(int32 BaseIndex,const D3D12_CPU_DESCRIPTOR_HANDLE * InDescriptors,uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267524)

<a id="sym-1267543"></a>

## FD3D12ExplicitDescriptorHeap::CompareDescriptors

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 80 · prototype

```
bool FD3D12ExplicitDescriptorHeap::CompareDescriptors(int32 BaseIndex,const D3D12_CPU_DESCRIPTOR_HANDLE * InDescriptors,uint32 InNumDescriptors)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267525)

<a id="sym-1267544"></a>

## FD3D12ExplicitDescriptorHeap::GetDescriptorCPU

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 82 · prototype

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12ExplicitDescriptorHeap::GetDescriptorCPU(uint32 Index) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267526)

<a id="sym-1267545"></a>

## FD3D12ExplicitDescriptorHeap::GetDescriptorGPU

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 83 · prototype

```
D3D12_GPU_DESCRIPTOR_HANDLE FD3D12ExplicitDescriptorHeap::GetDescriptorGPU(uint32 Index) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267527)

<a id="sym-1267546"></a>

## FD3D12ExplicitDescriptorCache::FD3D12ExplicitDescriptorCache

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 114 · function

```
FD3D12ExplicitDescriptorCache FD3D12ExplicitDescriptorCache::FD3D12ExplicitDescriptorCache(FD3D12Device * Device,uint32 MaxWorkerCount)
```

AST · строки 114–121

```
115 Инициализирует — : FD3D12DeviceChild(Device) , ViewHeap(Device) , SamplerHeap(Device)
119 Вызывает check(MaxWorkerCount > 0u)
120 Вызывает WorkerData.SetNum(MaxWorkerCount)
```

<a id="sym-1267547"></a>

## FD3D12ExplicitDescriptorCache::Init

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 123 · prototype

```
void FD3D12ExplicitDescriptorCache::Init(uint32 NumConstantDescriptors,uint32 NumViewDescriptors,uint32 NumSamplerDescriptors,ERHIBindlessConfiguration BindlessConfig)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267528)

<a id="sym-1267548"></a>

## FD3D12ExplicitDescriptorCache::Allocate

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 126 · prototype

```
int32 FD3D12ExplicitDescriptorCache::Allocate(const D3D12_CPU_DESCRIPTOR_HANDLE * Descriptors,uint32 NumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 WorkerIndex)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267530)

Комментарий исходника

```
Returns descriptor heap base index for this descriptor table allocation or -1 if allocation failed.
```

<a id="sym-1267549"></a>

## FD3D12ExplicitDescriptorCache::AllocateDeduplicated

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 129 · prototype

```
int32 FD3D12ExplicitDescriptorCache::AllocateDeduplicated(const uint32 * DescriptorVersions,const D3D12_CPU_DESCRIPTOR_HANDLE * Descriptors,uint32 NumDescriptors,D3D12_DESCRIPTOR_HEAP_TYPE Type,uint32 WorkerIndex)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267529)

Комментарий исходника

```
Returns descriptor heap base index for this descriptor table allocation (checking for duplicates and reusing existing tables) or -1 if allocation failed.
```

<a id="sym-1267550"></a>

## FD3D12ExplicitDescriptorCache::TIdentityHash::Matches

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 142 · function

```
bool FD3D12ExplicitDescriptorCache::TIdentityHash::Matches(KeyType A,KeyType B)
```

Результат определяет оператор == для левого операнда A и правого операнда B.

AST · строки 142–145

```
144 Возвращает A == B
```

<a id="sym-1267551"></a>

## FD3D12ExplicitDescriptorCache::TIdentityHash::GetKeyHash

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 146 · function

```
uint32 FD3D12ExplicitDescriptorCache::TIdentityHash::GetKeyHash(KeyType Key)
```

AST · строки 146–149

```
148 Возвращает (uint32)Key
```

<a id="sym-1267552"></a>

## FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::FDescriptorSlotRange

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 156 · prototype

```
FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::FDescriptorSlotRange()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267553"></a>

## FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::FDescriptorSlotRange

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 157 · function

```
FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::FDescriptorSlotRange(int32 BaseIndex,int32 Count)
```

AST · строки 157–162

```
158 Инициализирует — : Begin(BaseIndex) , Cursor(BaseIndex) , End(BaseIndex + Count)
161 Пустое тело функции.
```

<a id="sym-1267554"></a>

## FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::Allocate

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 168 · function

```
int32 FD3D12ExplicitDescriptorCache::FDescriptorSlotRange::Allocate(int32 Count)
```

AST · строки 168–177

```
170 Объявляет — int32 Result = INDEX_NONE;
171 Если (Cursor + Count <= End)
173   Записывает в Result значение Cursor
174   Обновляет Cursor операцией += с Count
176 Возвращает Result
```

<a id="sym-1267555"></a>

## FD3D12ExplicitDescriptorCache::ReserveViewDescriptors

Source/Runtime/D3D12RHI/Private/D3D12ExplicitDescriptorCache.h, строка 180 · function

```
void FD3D12ExplicitDescriptorCache::ReserveViewDescriptors(uint32 Count,uint32 WorkerIndex)
```

AST · строки 180–187

```
182 Объявляет — const int32 BaseIndex = ViewHeap.Allocate(Count);
183 Если (BaseIndex != INDEX_NONE)
185   Записывает в WorkerData[WorkerIndex].ReservedViewDescriptors значение FDescriptorSlotRange(BaseIndex, Count)
```

<a id="sym-1267556"></a>

## MatchIntelExtensionVersion

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 16 · function

```
bool MatchIntelExtensionVersion(const INTCExtensionVersion & ExtensionsVersion)
```

AST с фрагментами · строки 16–54

```
19 Объявляет — const INTCSupportedVersion SupportedExtensionsVersions[] = { #if INTEL_GPU_CRASH_DUMPS // Intel GPU crash dumps { { 4, 14, 0 }, &(*UE::RHICore::Intel::GPUCrashDumps::CVarIntelCrashDumps) }, #endif // INTEL_GPU_CRASH_DUMPS // Emulated Typed 64bit Atomics - this is required to run Nanite on ACM (DG2) { { 4, 8, 0 }, nullptr }, };
36 Перебор — for (const INTCSupportedVersion& SupportedVersion : SupportedExtensionsVersions)
38   Если (SupportedVersion.CVar && SupportedVersion.CVar->GetInt() == 0)
40     Переходит к следующей итерации — continue;
43   Если (ExtensionsVersion.HWFeatureLevel == SupportedVersion.Version.HWFeatureLevel && ExtensionsVersion.APIVersion == SupportedVersion.Version.APIVersion && ExtensionsVersion.Revision == SupportedVersion.Version.Revision)
48     Возвращает true
53 Возвращает false
```

<a id="sym-1267557"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::GetIntelExtensionContext

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 59 · function

```
INTCExtensionContext * UE::RHICore::Intel::GPUCrashDumps::D3D12::GetIntelExtensionContext()
```

AST · строки 59–62

```
61 Возвращает FD3D12DynamicRHI::GetD3DRHI()->GetIntelExtensionContext()
```

<a id="sym-1267558"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::GetEventMarkerBreadcrumbType

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 64 · function

```
uint32 UE::RHICore::Intel::GPUCrashDumps::D3D12::GetEventMarkerBreadcrumbType()
```

AST · строки 64–71

```
66 Ветка препроцессора — #if INTEL_BREADCRUMBS_USE_BREADCRUMB_PTRS
67   Возвращает INTC_EVENT_MARKER_PTR
68   Ветка препроцессора — #else
69     Возвращает INTC_EVENT_MARKER_WSTRING
```

<a id="sym-1267559"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::RegisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 73 · function

```
uint64_t UE::RHICore::Intel::GPUCrashDumps::D3D12::RegisterCommandList(ID3D12CommandList * pCommandList)
```

AST · строки 73–81

```
75 Если (!IsEnabled())
77   Возвращает 0
80 Возвращает INTC_D3D12_GetCommandListHandle(GetIntelExtensionContext(), pCommandList)
```

<a id="sym-1267560"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::BeginBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 84 · function

```
void UE::RHICore::Intel::GPUCrashDumps::D3D12::BeginBreadcrumb(ID3D12GraphicsCommandList * pCommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 84–96

```
86 Если (!IsEnabled())
88   Завершает вызов без значения
91 Объявляет — FMarker Marker(Breadcrumb);
92 Если (Marker)
94   Вызывает INTC_D3D12_SetEventMarker(GetIntelExtensionContext(), pCommandList, INTC_EVENT_MARKER_BEGIN | GetEventMarkerBreadcrumbType(), Marker.GetPtr(), Marker.GetSize())
```

<a id="sym-1267561"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::EndBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.cpp, строка 98 · function

```
void UE::RHICore::Intel::GPUCrashDumps::D3D12::EndBreadcrumb(ID3D12GraphicsCommandList * pCommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 98–110

```
100 Если (!IsEnabled())
102   Завершает вызов без значения
105 Объявляет — FMarker Marker(Breadcrumb);
106 Если (Marker)
108   Вызывает INTC_D3D12_SetEventMarker(GetIntelExtensionContext(), pCommandList, INTC_EVENT_MARKER_END | GetEventMarkerBreadcrumbType(), Marker.GetPtr(), Marker.GetSize())
```

<a id="sym-1267562"></a>

## MatchIntelExtensionVersion

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 26 · prototype

```
bool MatchIntelExtensionVersion(const INTCExtensionVersion & Version)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267556)

<a id="sym-1267563"></a>

## CreateIntelExtensionsContext

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 28 · prototype

```
INTCExtensionContext * CreateIntelExtensionsContext(ID3D12Device * Device,INTCExtensionInfo & INTCExtensionInfo,uint32 DeviceId=0)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269945)

<a id="sym-1267564"></a>

## DestroyIntelExtensionsContext

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 29 · prototype

```
void DestroyIntelExtensionsContext(INTCExtensionContext * IntelExtensionContext)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269946)

<a id="sym-1267565"></a>

## EnableIntelAtomic64Support

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 31 · prototype

```
bool EnableIntelAtomic64Support(INTCExtensionContext * IntelExtensionContext,INTCExtensionInfo & INTCExtensionInfo)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269947)

<a id="sym-1267566"></a>

## TryCheckIntelAsyncCompute

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 32 · prototype

```
bool TryCheckIntelAsyncCompute(ID3D12Device * Device,uint32 DeviceId,bool & bOutSupported)
```

[Разбор связанной реализации](symbols-1270.md#sym-1269948)

<a id="sym-1267567"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::RegisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 37 · prototype

```
uint64_t UE::RHICore::Intel::GPUCrashDumps::D3D12::RegisterCommandList(ID3D12CommandList * pCommandList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267559)

<a id="sym-1267568"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::BeginBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 41 · prototype

```
void UE::RHICore::Intel::GPUCrashDumps::D3D12::BeginBreadcrumb(ID3D12GraphicsCommandList * pCommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267560)

<a id="sym-1267569"></a>

## UE::RHICore::Intel::GPUCrashDumps::D3D12::EndBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12IntelExtensions.h, строка 42 · prototype

```
void UE::RHICore::Intel::GPUCrashDumps::D3D12::EndBreadcrumb(ID3D12GraphicsCommandList * pCommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267561)

<a id="sym-1267570"></a>

## GetSkipFastClearEliminateStateFlags

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 19 · prototype

```
D3D12_RESOURCE_STATES GetSkipFastClearEliminateStateFlags()
```

Комментарий исходника

```
Each platform must provide its own implementation of this
```

<a id="sym-1267571"></a>

## IsValidD3D12ResourceState

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 26 · function

```
bool IsValidD3D12ResourceState(D3D12_RESOURCE_STATES InState)
```

AST · строки 26–29

```
28 Возвращает (InState != D3D12_RESOURCE_STATE_TBD && InState != D3D12_RESOURCE_STATE_CORRUPT)
```

<a id="sym-1267572"></a>

## IsDirectQueueExclusiveD3D12State

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 31 · function

```
bool IsDirectQueueExclusiveD3D12State(D3D12_RESOURCE_STATES InState)
```

Возвращает результат EnumHasAnyFlags с аргументами InState, D3D12_RESOURCE_STATE_RENDER_TARGET | D3D12_RESOURCE_STATE_DEPTH_WRITE | D3D12_RESOURCE_STATE_DEPTH_READ | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–38

```
33 Возвращает EnumHasAnyFlags(InState, D3D12_RESOURCE_STATE_RENDER_TARGET | D3D12_RESOURCE_STATE_DEPTH_WRITE | D3D12_RESOURCE_STATE_DEPTH_READ | D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE)
```

<a id="sym-1267573"></a>

## ConvertToResourceStateString

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 55 · function

```
FString ConvertToResourceStateString(uint32 ResourceState)
```

AST · строки 55–103

```
58 Если (ResourceState == 0)
60   Возвращает TEXT("D3D12_RESOURCE_STATE_COMMON")
63 Если (ResourceState == D3D12_RESOURCE_STATE_TBD)
65   Возвращает TEXT("D3D12_RESOURCE_STATE_TBD")
68 Объявляет — const TCHAR* ResourceStateNames[] = { TEXT("D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER"), TEXT("D3D12_RESOURCE_STATE_INDEX_BUFFER"), TEXT("D3D12_RESOURCE_STATE_RENDER_TARGET"), TEXT("D3D12_RESOURCE_STATE_UNORDERED_ACCESS"), TEXT("D3D12_RESOURCE_STATE_DEPTH_WRITE"), TEXT("D3D12_RESOURCE_STATE_DEPTH_READ"), TEXT("D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE"), TEXT("D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE"), TEXT("D3D12_RESOURCE_STATE_STREAM_OUT"), TEXT("D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT"), TEXT("D3D12_RESOURCE_STATE_COPY_DEST"), TEXT("D3D12_RESOURCE_STATE_COPY_SOURCE"), TEXT("D3D12_RESOURCE_STATE_RESOLVE_DEST"), TEXT("D3D12_RESOURCE_STATE_RESOLVE_SOURCE"), };
86 Объявляет — FString ResourceStateString;
87 Объявляет — uint16 NumStates = 0;
88 Цикл — for (uint16 i = 0; ResourceState && i < ARRAYSIZE(ResourceStateNames); i++)
90   Если (ResourceState & 1)
92     Если (NumStates > 0)
94       Обновляет ResourceStateString операцией += с " | "
97     Обновляет ResourceStateString операцией += с ResourceStateNames[i]
98     Операция — NumStates++
100   Записывает в ResourceState значение ResourceState >> 1
102 Возвращает ResourceStateString
```

<a id="sym-1267574"></a>

## LogResourceBarriers

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 107 · function

```
void LogResourceBarriers(TConstArrayView<D3D12_RESOURCE_BARRIER> Barriers,ID3D12CommandList * const pCommandList,ED3D12QueueType QueueType)
```

AST · строки 107–192

```
113 Объявляет — const FString& Filter = GD3D12LogBarriersResourceFilter;
114 Объявляет — const bool bLogAll = true;
115 Объявляет — const bool bLogTransitionDepth = true;
116 Объявляет — const bool bLogTransitionRenderTarget = true;
117 Объявляет — const bool bLogTransitionUAV = true;
118 Объявляет — const bool bCheckResourceName = !Filter.IsEmpty();
121 Объявляет — uint32 ShouldLogMask = bLogAll ? static_cast<uint32>(-1) : 0;
122 Обновляет ShouldLogMask операцией |= с bLogTransitionDepth ? D3D12_RESOURCE_STATE_DEPTH_READ | D3D12_RESOURCE_STATE_DEPTH_WRITE : 0
123 Обновляет ShouldLogMask операцией |= с bLogTransitionRenderTarget ? D3D12_RESOURCE_STATE_RENDER_TARGET : 0
124 Обновляет ShouldLogMask операцией |= с bLogTransitionUAV ? D3D12_RESOURCE_STATE_UNORDERED_ACCESS : 0
126 Цикл — for (int32 i = 0; i < Barriers.Num(); i++)
128   Объявляет — const D3D12_RESOURCE_BARRIER& currentBarrier = Barriers[i];
130   Выбор ветви — switch (currentBarrier.Type)
132     Ветка D3D12_RESOURCE_BARRIER_TYPE_TRANSITION
134       Объявляет — const FString StateBefore = ConvertToResourceStateString(static_cast<uint32>(currentBarrier.Transition.StateBefore));
135       Объявляет — const FString StateAfter = ConvertToResourceStateString(static_cast<uint32>(currentBarrier.Transition.StateAfter));
137       Объявляет — bool bShouldLog = bLogAll;
138       Если (!bShouldLog)
141         Цикл — for (uint32 j = 0; (j < 2) && !bShouldLog; j++)
143           Объявляет — const D3D12_RESOURCE_STATES& State = (j == 0) ? currentBarrier.Transition.StateBefore : currentBarrier.Transition.StateAfter;
144           Записывает в bShouldLog значение (State & ShouldLogMask) > 0
148       Если (bShouldLog)
150         Объявляет — const FString BarrierResourceName = GetD312ObjectName(currentBarrier.Transition.pResource);
152         Если (!bCheckResourceName || BarrierResourceName.Contains(Filter))
154           Вызывает UE_LOGF(LogD3D12RHI, Log, "*** BARRIER (CmdList: %016llX, Queue: %ls) %u/%u: %ls %016llX (Sub: %u), %ls -> %ls", pCommandList, GetD3DCommandQueueTypeName(QueueType), i + 1, Barriers.Num(), *BarrierResourceName, currentBarrier.Transition.pResource, currentBarrier.Transition.Subresource, *StateBefore, *StateAfter)
162       Выходит из ближайшего цикла или switch — break;
165     Ветка D3D12_RESOURCE_BARRIER_TYPE_UAV
167       Объявляет — const FString BarrierResourceName = GetD312ObjectName(currentBarrier.UAV.pResource);
168       Если (!bCheckResourceName || BarrierResourceName.Contains(Filter))
170         Вызывает UE_LOGF(LogD3D12RHI, Log, "*** BARRIER (CmdList: %016llX, Queue: %ls) %u/%u: UAV Barrier %ls", pCommandList, GetD3DCommandQueueTypeName(QueueType), i + 1, Barriers.Num(), *BarrierResourceName)
173       Выходит из ближайшего цикла или switch — break;
175     Ветка D3D12_RESOURCE_BARRIER_TYPE_ALIASING
177       Объявляет — const FString BarrierResourceNameBefore = GetD312ObjectName(currentBarrier.Aliasing.pResourceBefore);
178       Объявляет — const FString BarrierResourceNameAfter = GetD312ObjectName(currentBarrier.Aliasing.pResourceAfter);
180       Если (!bCheckResourceName || BarrierResourceNameBefore.Contains(Filter) || BarrierResourceNameAfter.Contains(Filter))
182         Вызывает UE_LOGF(LogD3D12RHI, Log, "*** BARRIER (CmdList: %016llX, Queue: %ls) %u/%u: Aliasing Barrier, %016llX %ls -> %016llX %ls", pCommandList, GetD3DCommandQueueTypeName(QueueType), i + 1, Barriers.Num(), currentBarrier.Aliasing.pResourceBefore, *BarrierResourceNameBefore, currentBarrier.Aliasing.pResourceAfter, *BarrierResourceNameAfter)
185       Выходит из ближайшего цикла или switch — break;
187     Ветка default
188       Вызывает check(false)
189       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1267575"></a>

## GetDiscardedResourceState

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 196 · function

```
D3D12_RESOURCE_STATES GetDiscardedResourceState(const D3D12_RESOURCE_DESC & InDesc,ED3D12QueueType QueueType)
```

AST · строки 196–215

```
201 Объявляет — D3D12_RESOURCE_STATES State = D3D12_RESOURCE_STATE_COMMON;
202 Если (EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET) && QueueType == ED3D12QueueType::Direct)
204   Записывает в State значение D3D12_RESOURCE_STATE_RENDER_TARGET
206 Иначе
206   Если (EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL) && QueueType == ED3D12QueueType::Direct)
208     Записывает в State значение D3D12_RESOURCE_STATE_DEPTH_WRITE
210   Иначе
210     Если (EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS))
212       Записывает в State значение D3D12_RESOURCE_STATE_UNORDERED_ACCESS
214 Возвращает State
```

<a id="sym-1267576"></a>

## GetD3D12ResourceState

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 217 · function

```
D3D12_RESOURCE_STATES GetD3D12ResourceState(ED3D12Access InD3D12Access,ED3D12QueueType InQueueType,const FD3D12ResourceDesc & InResourceDesc,const FD3D12Texture * InRHID3D12Texture)
```

AST с фрагментами · строки 217–345

```
223 Если (InD3D12Access == ED3D12Access::Discard)
225   Возвращает GetDiscardedResourceState(InResourceDesc, InQueueType)
228 Объявляет — const ED3D12Access D3D12AccessWithoutDiscard = InD3D12Access & ~ED3D12Access::Discard;
231 Выбор ветви — switch (D3D12AccessWithoutDiscard)
234   Ветка ED3D12Access::Common
234     Возвращает D3D12_RESOURCE_STATE_COMMON
237   Ветка ED3D12Access::RTV
237     Возвращает D3D12_RESOURCE_STATE_RENDER_TARGET
238   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
239     Ветка ED3D12Access::BVHRead
240     Ветка ED3D12Access::BVHWrite
240       Возвращает D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE
242   Ветка ED3D12Access::UAVMask
243   Ветка ED3D12Access::UAVCompute
244   Ветка ED3D12Access::UAVGraphics
244     Возвращает D3D12_RESOURCE_STATE_UNORDERED_ACCESS
245   Ветка ED3D12Access::DSVWrite
245     Возвращает D3D12_RESOURCE_STATE_DEPTH_WRITE
246   Ветка ED3D12Access::CopyDest
246     Возвращает D3D12_RESOURCE_STATE_COPY_DEST
247   Ветка ED3D12Access::ResolveDst
247     Возвращает D3D12_RESOURCE_STATE_RESOLVE_DEST
248   Ветка ED3D12Access::Present
248     Возвращает D3D12_RESOURCE_STATE_PRESENT
251   Ветка ED3D12Access::GenericRead
252   Ветка ED3D12Access::ReadOnlyMask
253   Ветка ED3D12Access::ReadOnlyExclusiveMask
253     Возвращает D3D12_RESOURCE_STATE_GENERIC_READ
254   Ветка default
256     Объявляет — D3D12_RESOURCE_STATES ExtraReadState = {};
258     Если (InRHID3D12Texture)
265       Если (InRHID3D12Texture->SkipsFastClearFinalize())
267         Обновляет ExtraReadState операцией |= с GetSkipFastClearEliminateStateFlags()
272     Если (D3D12AccessWithoutDiscard == ED3D12Access(ED3D12Access::DSVRead | ED3D12Access::DSVWrite))
274       Возвращает D3D12_RESOURCE_STATE_DEPTH_WRITE
276     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
277       Объявляет — else if (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
279       Возвращает D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE
282     Операция — else { // Should be combination from read only flags (write flags covered above) check(!(EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::WritableMask)))
286     Вызывает check(EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::ReadOnlyMask))
288     Объявляет — D3D12_RESOURCE_STATES State = D3D12_RESOURCE_STATE_COMMON;
291     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::SRVGraphics) && InQueueType == ED3D12QueueType::Direct)
293       Обновляет State операцией |= с D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | ExtraReadState
295     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::SRVCompute))
297       Обновляет State операцией |= с D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE | ExtraReadState
299     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::VertexOrIndexBuffer) && InQueueType == ED3D12QueueType::Direct)
301       Обновляет State операцией |= с D3D12_RESOURCE_STATE_VERTEX_AND_CONSTANT_BUFFER | D3D12_RESOURCE_STATE_INDEX_BUFFER
303     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::CopySrc))
305       Обновляет State операцией |= с D3D12_RESOURCE_STATE_COPY_SOURCE
307     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::IndirectArgs))
309       Обновляет State операцией |= с D3D12_RESOURCE_STATE_INDIRECT_ARGUMENT
311     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::ResolveSrc) && InQueueType == ED3D12QueueType::Direct)
313       Обновляет State операцией |= с D3D12_RESOURCE_STATE_RESOLVE_SOURCE
315     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::DSVRead) && InQueueType == ED3D12QueueType::Direct)
317       Обновляет State операцией |= с D3D12_RESOURCE_STATE_DEPTH_READ
319     Если (EnumHasAnyFlags(D3D12AccessWithoutDiscard, ED3D12Access::ShadingRateSource) && InQueueType == ED3D12QueueType::Direct)
321       Ветка препроцессора — #if !UE_BUILD_SHIPPING
322         Если (GRHISupportsAttachmentVariableRateShading == false)
324           Объявляет — static bool bLogOnce = true;
325           Если (bLogOnce)
327             Вызывает UE_LOGF(LogD3D12RHI, Warning, "(%ls) Resource state is D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE but RHI does not support VRS.", InRHID3D12Texture == nullptr ? TEXT("Unknown") : *InRHID3D12Texture->GetName().GetPlainNameString())
329           Записывает в bLogOnce значение false
333       Ветка препроцессора — #if PLATFORM_SUPPORTS_VARIABLE_RATE_SHADING
334         Обновляет State операцией |= с D3D12_RESOURCE_STATE_SHADING_RATE_SOURCE
339     Вызывает check(State != D3D12_RESOURCE_STATE_COMMON)
341     Возвращает State
```

<a id="sym-1267577"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetInitialState

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 347 · function

```
D3D12_RESOURCE_STATES FD3D12LegacyBarriersForAdapterImpl::GetInitialState(ED3D12Access InD3D12Access,const FD3D12ResourceDesc & InDesc)
```

Возвращает результат GetD3D12ResourceState с аргументами InD3D12Access, ED3D12QueueType::Direct, InDesc, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–353

```
352 Возвращает GetD3D12ResourceState(InD3D12Access, ED3D12QueueType::Direct, InDesc, nullptr)
```

<a id="sym-1267578"></a>

## FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 355 · function

```
void FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug)
```

AST · строки 355–362

```
359 Вызывает FD3D12DynamicRHI::SetFormatAliasedTexturesMustBeCreatedUsingCommonLayout(true)
360 Записывает в GRHIGlobals.NeedsTransientDiscardStateTracking значение true
361 Записывает в GRHIGlobals.NeedsTransientDiscardOnGraphicsWorkaround значение true
```

<a id="sym-1267579"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 364 · function

```
uint64 FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

Возвращает результат sizeof с аргументами FD3D12LegacyBarriersTransitionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает sizeof(FD3D12LegacyBarriersTransitionData)
```

<a id="sym-1267580"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 369 · function

```
uint64 FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

Возвращает результат alignof с аргументами FD3D12LegacyBarriersTransitionData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–372

```
371 Возвращает alignof(FD3D12LegacyBarriersTransitionData)
```

<a id="sym-1267581"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 374 · function

```
void FD3D12LegacyBarriersForAdapterImpl::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

AST · строки 374–444

```
379 Объявляет — FD3D12LegacyBarriersTransitionData* Data = new (Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>()) FD3D12LegacyBarriersTransitionData;
383 Записывает в Data->SrcPipelines значение CreateInfo.SrcPipelines
384 Записывает в Data->DstPipelines значение CreateInfo.DstPipelines
385 Записывает в Data->CreateFlags значение CreateInfo.Flags
387 Объявляет — const bool bCrossPipeline = (CreateInfo.SrcPipelines != CreateInfo.DstPipelines) && (!EnumHasAnyFlags(Data->CreateFlags, ERHITransitionCreateFlags::NoFence));
388 Объявляет — const bool bAsyncToAllPipelines = ((CreateInfo.SrcPipelines == ERHIPipeline::AsyncCompute) && (CreateInfo.DstPipelines == ERHIPipeline::All));
390 Записывает в Data->bCrossPipeline значение bCrossPipeline
395 Если (bAsyncToAllPipelines)
397   Перебор — for (const FRHITransitionInfo& TransitionInfo : CreateInfo.TransitionInfos)
399     Если (EnumHasAnyFlags(TransitionInfo.AccessAfter, ERHIAccess::GraphicsReadableMask))
401       Записывает в Data->bAsyncToAllPipelines значение true
402       Записывает в Data->bCrossPipeline значение false
403       Выходит из ближайшего цикла или switch — break;
408 Если ((Data->bCrossPipeline) || (Data->bAsyncToAllPipelines))
411   Перебор — for (uint32 Index : FRHIGPUMask::All())
413     Объявляет — TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints.Emplace_GetRef();
414     Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(CreateInfo.SrcPipelines))
416       Записывает в DeviceSyncPoints[Pipeline] значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUOnly, UE_D3D12_STATIC_FNAME("Transition"))
421 Записывает в Data->TransitionInfos значение CreateInfo.TransitionInfos
422 Записывает в Data->AliasingInfos значение CreateInfo.AliasingInfos
424 Объявляет — uint32 AliasingOverlapCount = 0;
426 Перебор — for (const FRHITransientAliasingInfo& AliasingInfo : Data->AliasingInfos)
428   Обновляет AliasingOverlapCount операцией += с AliasingInfo.Overlaps.Num()
431 Вызывает Data->AliasingOverlaps.Reserve(AliasingOverlapCount)
433 Перебор — for (FRHITransientAliasingInfo& AliasingInfo : Data->AliasingInfos)
435   Объявляет — const int32 OverlapCount = AliasingInfo.Overlaps.Num();
437   Если (OverlapCount > 0)
439     Объявляет — const int32 OverlapOffset = Data->AliasingOverlaps.Num();
440     Вызывает Data->AliasingOverlaps.Append(AliasingInfo.Overlaps.GetData(), OverlapCount)
441     Записывает в AliasingInfo.Overlaps значение MakeArrayView(&Data->AliasingOverlaps[OverlapOffset], OverlapCount)
```

<a id="sym-1267582"></a>

## FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 446 · function

```
void FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition(FRHITransition * Transition)
```

AST · строки 446–451

```
450 Вызывает Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>()->~FD3D12LegacyBarriersTransitionData()
```

<a id="sym-1267583"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 453 · function

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST с фрагментами · строки 453–524

```
462 Объявляет — const D3D12_RESOURCE_STATES InitialState = GetInitialState(InInitialD3D12Access, InDesc);
465 Ветка препроцессора — #if INTEL_EXTENSIONS
466   Если (InDesc.bRequires64BitAtomicSupport && IsRHIDeviceIntel() && GDX12INTCAtomicUInt64Emulation)
468     Объявляет — D3D12_RESOURCE_DESC LocalDesc = InDesc;
469     Объявляет — INTC_D3D12_RESOURCE_DESC_0001 IntelLocalDesc{};
470     Записывает в IntelLocalDesc.pD3D12Desc значение &LocalDesc
471     Записывает в IntelLocalDesc.EmulatedTyped64bitAtomics значение true
473     Возвращает INTC_D3D12_CreateCommittedResource( FD3D12DynamicRHI::GetD3DRHI()->GetIntelExtensionContext(), &InHeapProps, InHeapFlags, &IntelLocalDesc, InitialState, InClearValue, IID_PPV_ARGS(OutResource.GetInitReference()))
483   Фрагмент с неоднозначным синтаксисом — else
485 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
486   Если (InDesc.SupportsUncompressedUAV())
489     Объявляет — const CD3DX12_RESOURCE_DESC1 LocalDesc1(InDesc);
492     Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = D3D12_BARRIER_LAYOUT_COMMON;
493     Вызывает checkf(InitialState == D3D12_RESOURCE_STATE_COMMON, TEXT("RESOURCE_STATE_COMMON is required for castable resources (Given: %d)"), InitialState)
495     Объявляет — ID3D12ProtectedResourceSession* ProtectedSession = nullptr;
497     Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
499     Возвращает Adapter.GetD3DDevice12()->CreateCommittedResource3( &InHeapProps, InHeapFlags, &LocalDesc1, InitialLayout, InClearValue, ProtectedSession, CastableFormats.Num(), CastableFormats.GetData(), IID_PPV_ARGS(OutResource.GetInitReference()))
511   Фрагмент с неоднозначным синтаксисом — else
515 Возвращает Adapter.GetD3DDevice()->CreateCommittedResource( &InHeapProps, InHeapFlags, &InDesc, InitialState, InClearValue, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267584"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 526 · function

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST с фрагментами · строки 526–566

```
533 Объявляет — const D3D12_RESOURCE_STATES InitialState = GetInitialState(InInitialD3D12Access, InDesc);
535 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
536   Если (InDesc.SupportsUncompressedUAV())
538     Вызывает checkf(InInitialD3D12Access == ED3D12Access::Common, TEXT("RESOURCE_STATE_COMMON is required for castable resources (Given: %d)"), EnumToUnderlyingType(InInitialD3D12Access))
541     Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = D3D12_BARRIER_LAYOUT_COMMON;
543     Объявляет — ID3D12ProtectedResourceSession* ProtectedSession = nullptr;
544     Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
546     Возвращает Adapter.GetD3DDevice12()->CreateReservedResource2( &InDesc, InitialLayout, InClearValue, ProtectedSession, CastableFormats.Num(), CastableFormats.GetData(), IID_PPV_ARGS(OutResource.GetInitReference()))
556   Фрагмент с неоднозначным синтаксисом — else
559 Возвращает Adapter.GetD3DDevice()->CreateReservedResource( &InDesc, InitialState, InClearValue, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267585"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 568 · function

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

AST с фрагментами · строки 568–635

```
577 Объявляет — const D3D12_RESOURCE_STATES InitialState = GetInitialState(InInitialD3D12Access, InDesc);
580 Ветка препроцессора — #if INTEL_EXTENSIONS
581   Если (InDesc.bRequires64BitAtomicSupport && IsRHIDeviceIntel() && GDX12INTCAtomicUInt64Emulation)
583     Объявляет — FD3D12ResourceDesc LocalDesc = InDesc;
584     Объявляет — INTC_D3D12_RESOURCE_DESC_0001 IntelLocalDesc{};
585     Записывает в IntelLocalDesc.pD3D12Desc значение &LocalDesc
586     Записывает в IntelLocalDesc.EmulatedTyped64bitAtomics значение true
588     Возвращает INTC_D3D12_CreatePlacedResource( FD3D12DynamicRHI::GetD3DRHI()->GetIntelExtensionContext(), Heap, InHeapOffset, &IntelLocalDesc, InitialState, InClearValue, IID_PPV_ARGS(OutResource.GetInitReference()))
597   Фрагмент с неоднозначным синтаксисом — else
599 Ветка препроцессора — #if D3D12RHI_SUPPORTS_UNCOMPRESSED_UAV
600   Если (InDesc.SupportsUncompressedUAV())
602     Вызывает checkf(InitialState == D3D12_RESOURCE_STATE_COMMON, TEXT("RESOURCE_STATE_COMMON is required for castable resources (Given: %d)"), InitialState)
605     Объявляет — const CD3DX12_RESOURCE_DESC1 LocalDesc1(InDesc);
608     Объявляет — const D3D12_BARRIER_LAYOUT InitialLayout = D3D12_BARRIER_LAYOUT_COMMON;
610     Объявляет — const TArray<DXGI_FORMAT, TInlineAllocator<4>> CastableFormats = InDesc.GetCastableFormats();
612     Возвращает Adapter.GetD3DDevice10()->CreatePlacedResource2( Heap, InHeapOffset, &LocalDesc1, InitialLayout, InClearValue, CastableFormats.Num(), CastableFormats.GetData(), IID_PPV_ARGS(OutResource.GetInitReference()))
623   Фрагмент с неоднозначным синтаксисом — else
626 Возвращает Adapter.GetD3DDevice()->CreatePlacedResource( Heap, InHeapOffset, &InDesc, InitialState, InClearValue, IID_PPV_ARGS(OutResource.GetInitReference()))
```

<a id="sym-1267586"></a>

## FD3D12LegacyBarriersForAdapter::~FD3D12LegacyBarriersForAdapter

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 637 · function

```
FD3D12LegacyBarriersForAdapter::~FD3D12LegacyBarriersForAdapter()
```

AST · строки 637–638

```
638 Пустое тело функции.
```

<a id="sym-1267587"></a>

## FD3D12LegacyBarriersForAdapter::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 640 · function

```
void FD3D12LegacyBarriersForAdapter::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice с аргументами  Device, InWithD3DDebug. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 640–648

```
644 Возвращает FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice( Device, InWithD3DDebug)
```

<a id="sym-1267588"></a>

## FD3D12LegacyBarriersForAdapter::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 650 · function

```
uint64 FD3D12LegacyBarriersForAdapter::GetTransitionDataSizeBytes() const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 650–653

```
652 Возвращает FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

<a id="sym-1267589"></a>

## FD3D12LegacyBarriersForAdapter::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 655 · function

```
uint64 FD3D12LegacyBarriersForAdapter::GetTransitionDataAlignmentBytes() const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

<a id="sym-1267590"></a>

## FD3D12LegacyBarriersForAdapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 660 · function

```
void FD3D12LegacyBarriersForAdapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::CreateTransition с аргументами  Transition, CreateInfo. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 660–668

```
664 Возвращает FD3D12LegacyBarriersForAdapterImpl::CreateTransition( Transition, CreateInfo)
```

<a id="sym-1267591"></a>

## FD3D12LegacyBarriersForAdapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 670 · function

```
void FD3D12LegacyBarriersForAdapter::ReleaseTransition(FRHITransition * Transition) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition с аргументами  Transition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 670–676

```
673 Возвращает FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition( Transition)
```

<a id="sym-1267592"></a>

## FD3D12LegacyBarriersForAdapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 678 · function

```
HRESULT FD3D12LegacyBarriersForAdapter::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource с аргументами  Adapter, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 678–696

```
687 Возвращает FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource( Adapter, InHeapProps, InHeapFlags, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267593"></a>

## FD3D12LegacyBarriersForAdapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 698 · function

```
HRESULT FD3D12LegacyBarriersForAdapter::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource с аргументами  Adapter, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–712

```
705 Возвращает FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource( Adapter, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267594"></a>

## FD3D12LegacyBarriersForAdapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 714 · function

```
HRESULT FD3D12LegacyBarriersForAdapter::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

Возвращает результат FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource с аргументами  Adapter, Heap, InHeapOffset, InDesc, InInitialD3D12Access, InClearValue, OutResource. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 714–732

```
723 Возвращает FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource( Adapter, Heap, InHeapOffset, InDesc, InInitialD3D12Access, InClearValue, OutResource)
```

<a id="sym-1267595"></a>

## FD3D12LegacyBarriersForAdapter::GetImplementationName

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 734 · function

```
const TCHAR * FD3D12LegacyBarriersForAdapter::GetImplementationName() const
```

Возвращает результат TEXT с аргументами "D3D12LegacyBarriers". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 734–737

```
736 Возвращает TEXT("D3D12LegacyBarriers")
```

<a id="sym-1267596"></a>

## FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::FD3D12ResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 751 · prototype

```
FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::FD3D12ResourceBarrier()
```

Явное объявление · строки 751–751

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267597"></a>

## FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::FD3D12ResourceBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 752 · function

```
FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::FD3D12ResourceBarrier(D3D12_RESOURCE_BARRIER && Barrier)
```

AST · строки 752–752

```
752 Инициализирует — : D3D12_RESOURCE_BARRIER(MoveTemp(Barrier))
752 Пустое тело функции.
```

<a id="sym-1267598"></a>

## FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::HasIdleFlag

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 754 · function

```
bool FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::HasIdleFlag() const
```

AST · строки 754–754

```
754 Возвращает !!(Flags & BarrierFlag_CountAsIdleTime)
```

<a id="sym-1267599"></a>

## FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::ClearIdleFlag

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 755 · function

```
void FD3D12LegacyBarriersBatcher::FD3D12ResourceBarrier::ClearIdleFlag()
```

AST · строки 755–755

```
755 Обновляет Flags операцией &= с ~BarrierFlag_CountAsIdleTime
```

<a id="sym-1267600"></a>

## FD3D12LegacyBarriersBatcher::AddUAV

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 769 · prototype

```
void FD3D12LegacyBarriersBatcher::AddUAV(FD3D12ContextCommon & Context)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267605)

Комментарий исходника

```
Add a UAV barrier to the batch. Ignoring the actual resource for now.
```

<a id="sym-1267601"></a>

## FD3D12LegacyBarriersBatcher::AddTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 773 · prototype

```
int32 FD3D12LegacyBarriersBatcher::AddTransition(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_RESOURCE_STATES Before,D3D12_RESOURCE_STATES After,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267606)

Комментарий исходника

```
Add a transition resource barrier to the batch. Returns the number of barriers added, which may be negative if an existing barrier was cancelled.
```

<a id="sym-1267602"></a>

## FD3D12LegacyBarriersBatcher::AddAliasingBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 780 · prototype

```
void FD3D12LegacyBarriersBatcher::AddAliasingBarrier(FD3D12ContextCommon & Context,ID3D12Resource * InResourceBefore,ID3D12Resource * InResourceAfter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267607)

<a id="sym-1267603"></a>

## FD3D12LegacyBarriersBatcher::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 785 · prototype

```
void FD3D12LegacyBarriersBatcher::FlushIntoCommandList(FD3D12CommandList & CommandList,FD3D12QueryAllocator & TimestampAllocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267608)

<a id="sym-1267604"></a>

## FD3D12LegacyBarriersBatcher::Num

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 789 · function

```
int32 FD3D12LegacyBarriersBatcher::Num() const
```

Возвращает результат Barriers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 789–789

```
789 Возвращает Barriers.Num()
```

<a id="sym-1267605"></a>

## FD3D12LegacyBarriersBatcher::AddUAV

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 796 · function

```
void FD3D12LegacyBarriersBatcher::AddUAV(FD3D12ContextCommon & Context)
```

AST · строки 796–818

```
799 Объявляет — FD3D12ResourceBarrier& Barrier = Barriers.Emplace_GetRef();
800 Записывает в Barrier.Type значение D3D12_RESOURCE_BARRIER_TYPE_UAV
801 Записывает в Barrier.Flags значение D3D12_RESOURCE_BARRIER_FLAG_NONE
802 Записывает в Barrier.UAV.pResource значение nullptr
804 Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
805   Если (GD3D12LogBarriers & D3D12LogBarriersWhenBatched)
807     Вызывает LogResourceBarriers( MakeConstArrayView<D3D12_RESOURCE_BARRIER>({Barrier}), Context.GetCommandList().BaseCommandList().Get(), Context.GetCommandList().QueueType)
814 Если (!GD3D12BatchResourceBarriers)
816   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
```

<a id="sym-1267606"></a>

## FD3D12LegacyBarriersBatcher::AddTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 821 · function

```
int32 FD3D12LegacyBarriersBatcher::AddTransition(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,D3D12_RESOURCE_STATES Before,D3D12_RESOURCE_STATES After,uint32 Subresource)
```

AST · строки 821–885

```
828 Вызывает check(Before != After)
830 Если (Barriers.Num())
833   Объявляет — FD3D12ResourceBarrier& Last = Barriers.Last();
834   Если (Last.Type == D3D12_RESOURCE_BARRIER_TYPE_TRANSITION && pResource->GetResource() == Last.Transition.pResource && Subresource == Last.Transition.Subresource // This should always be true (assuming the above are also true) but we don't want to obscure bugs by assuming it && Before == Last.Transition.StateAfter)
844     Если (After == Last.Transition.StateBefore)
846       Вызывает Barriers.RemoveAt(Barriers.Num() - 1)
847       Возвращает -1
853     Иначе
855       Записывает в Last.Transition.StateAfter значение After
856       Возвращает 0
861 Вызывает check(IsValidD3D12ResourceState(Before) && IsValidD3D12ResourceState(After))
863 Объявляет — FD3D12ResourceBarrier& Barrier = Barriers.Emplace_GetRef(CD3DX12_RESOURCE_BARRIER::Transition(pResource->GetResource(), Before, After, Subresource));
864 Если (pResource->IsBackBuffer() && EnumHasAnyFlags(After, BackBufferBarrierWriteTransitionTargets))
866   Обновляет Barrier.Flags операцией |= с BarrierFlag_CountAsIdleTime
869 Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
870   Если (GD3D12LogBarriers & D3D12LogBarriersWhenBatched)
872     Вызывает LogResourceBarriers( MakeConstArrayView<D3D12_RESOURCE_BARRIER>({Barrier}), Context.GetCommandList().BaseCommandList().Get(), Context.GetCommandList().QueueType)
879 Если (!GD3D12BatchResourceBarriers)
881   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
884 Возвращает 1
```

<a id="sym-1267607"></a>

## FD3D12LegacyBarriersBatcher::AddAliasingBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 887 · function

```
void FD3D12LegacyBarriersBatcher::AddAliasingBarrier(FD3D12ContextCommon & Context,ID3D12Resource * InResourceBefore,ID3D12Resource * InResourceAfter)
```

AST · строки 887–912

```
892 Объявляет — FD3D12ResourceBarrier& Barrier = Barriers.Emplace_GetRef();
893 Записывает в Barrier.Type значение D3D12_RESOURCE_BARRIER_TYPE_ALIASING
894 Записывает в Barrier.Flags значение D3D12_RESOURCE_BARRIER_FLAG_NONE
895 Записывает в Barrier.Aliasing.pResourceBefore значение InResourceBefore
896 Записывает в Barrier.Aliasing.pResourceAfter значение InResourceAfter
898 Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
899   Если (GD3D12LogBarriers & D3D12LogBarriersWhenBatched)
901     Вызывает LogResourceBarriers( MakeConstArrayView<D3D12_RESOURCE_BARRIER>({Barrier}), Context.GetCommandList().BaseCommandList().Get(), Context.GetCommandList().QueueType)
908 Если (!GD3D12BatchResourceBarriers)
910   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
```

<a id="sym-1267608"></a>

## FD3D12LegacyBarriersBatcher::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 914 · function

```
void FD3D12LegacyBarriersBatcher::FlushIntoCommandList(FD3D12CommandList & CommandList,FD3D12QueryAllocator & TimestampAllocator)
```

AST · строки 914–975

```
918 Объявляет — auto InsertTimestamp = [&](bool bBegin) { if (bBegin) { auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>(); CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampBOP, &Event.GPUTimestampBOP)); } else { // CPUTimestamp is filled in at submission time in FlushProfilerEvents auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0); CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampTOP, &Event.GPUTimestampTOP)); } };
933 Цикл — for (int32 BatchStart = 0, BatchEnd = 0; BatchStart < Barriers.Num(); BatchStart = BatchEnd)
936   Объявляет — bool const bIdle = Barriers[BatchEnd].HasIdleFlag();
938   Цикл с условием — while (BatchEnd < Barriers.Num() && bIdle == Barriers[BatchEnd].HasIdleFlag())
942     Вызывает Barriers[BatchEnd++].ClearIdleFlag()
946   Если (bIdle)
948     Вызывает InsertTimestamp(true)
951   Ветка препроцессора — #if D3D12RHI_BARRIER_LOGGING
952     Если (GD3D12LogBarriers & D3D12LogBarriersWhenFlushed)
954       Объявляет — TArrayView<FD3D12ResourceBarrier> SubsetBarriers(Barriers.GetData() + BatchStart, BatchEnd - BatchStart);
955       Объявляет — TConstArrayView<D3D12_RESOURCE_BARRIER> ConstArrayView(reinterpret_cast<const D3D12_RESOURCE_BARRIER*>(SubsetBarriers.GetData()), SubsetBarriers.Num());
956       Вызывает LogResourceBarriers(ConstArrayView, CommandList.BaseCommandList().Get(), CommandList.QueueType)
959   Вызывает CommandList.GraphicsCommandList()->ResourceBarrier(BatchEnd - BatchStart, &Barriers[BatchStart])
960   Ветка препроцессора — #if DEBUG_RESOURCE_STATES
962     Цикл — for(int i = BatchStart; i < BatchEnd - BatchStart - 1; i++)
964       Вызывает CommandList.State.ResourceBarriers.Emplace(Barriers[i])
968   Если (bIdle)
970     Вызывает InsertTimestamp(false)
974 Вызывает Barriers.Reset()
```

<a id="sym-1267609"></a>

## FD3D12LegacyBarriersBatcher::FlushIntoCommandList::__anon8078ce500102

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 919 · function

```
FD3D12LegacyBarriersBatcher::FlushIntoCommandList::__anon8078ce500102(bool bBegin)
```

Лямбда AST · строки 919–931

```
918 Захват лямбды — [&]
920 Если (bBegin)
922   Объявляет — auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
923   Вызывает CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampBOP, &Event.GPUTimestampBOP))
925 Иначе
928   Объявляет — auto& Event = CommandList.EmplaceProfilerEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(0);
929   Вызывает CommandList.EndQuery(TimestampAllocator.Allocate(ED3D12QueryType::ProfilerTimestampTOP, &Event.GPUTimestampTOP))
```

<a id="sym-1267610"></a>

## FD3D12LegacyBarriersForContext::FD3D12LegacyBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 977 · function

```
FD3D12LegacyBarriersForContext::FD3D12LegacyBarriersForContext()
```

AST · строки 977–980

```
978 Инициализирует — : ID3D12BarriersForContext() , Batcher(MakeUnique<FD3D12LegacyBarriersBatcher>())
980 Пустое тело функции.
```

<a id="sym-1267611"></a>

## FD3D12LegacyBarriersForContext::~FD3D12LegacyBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 982 · function

```
FD3D12LegacyBarriersForContext::~FD3D12LegacyBarriersForContext()
```

AST · строки 982–983

```
983 Пустое тело функции.
```

<a id="sym-1267612"></a>

## EnumerateSubresources

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 987 · function

```
void EnumerateSubresources(FD3D12Resource * Resource,const FRHITransitionInfo & Info,FD3D12Texture * Texture,FunctionType Function)
```

AST · строки 987–1037

```
989 Объявляет — uint32 FirstMipSlice = 0;
990 Объявляет — uint32 FirstArraySlice = 0;
991 Объявляет — uint32 FirstPlaneSlice = 0;
993 Объявляет — uint32 MipCount = Resource->GetMipLevels();
994 Объявляет — uint32 ArraySize = Resource->GetArraySize();
995 Объявляет — uint32 PlaneCount = Resource->GetPlaneCount();
997 Объявляет — uint32 IterationMipCount = MipCount;
998 Объявляет — uint32 IterationArraySize = ArraySize;
999 Объявляет — uint32 IterationPlaneCount = PlaneCount;
1001 Если (!Info.IsAllMips())
1003   Записывает в FirstMipSlice значение Info.MipIndex
1004   Записывает в IterationMipCount значение 1
1007 Если (!Info.IsAllArraySlices())
1009   Записывает в FirstArraySlice значение Info.ArraySlice
1010   Записывает в IterationArraySize значение 1
1013 Если (!Info.IsAllPlaneSlices())
1015   Записывает в FirstPlaneSlice значение Info.PlaneSlice
1016   Записывает в IterationPlaneCount значение 1
1019 Цикл — for (uint32 PlaneSlice = FirstPlaneSlice; PlaneSlice < FirstPlaneSlice + IterationPlaneCount; ++PlaneSlice)
1021   Цикл — for (uint32 ArraySlice = FirstArraySlice; ArraySlice < FirstArraySlice + IterationArraySize; ++ArraySlice)
1023     Цикл — for (uint32 MipSlice = FirstMipSlice; MipSlice < FirstMipSlice + IterationMipCount; ++MipSlice)
1025       Объявляет — const uint32 Subresource = D3D12CalcSubresource(MipSlice, ArraySlice, PlaneSlice, MipCount, ArraySize);
1026       Объявляет — const FD3D12RenderTargetView* RTV = nullptr;
1027       Ветка препроцессора — #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND
1028         Если (Texture)
1030           Записывает в RTV значение Texture->GetRenderTargetView(MipSlice, ArraySlice)
1033       Вызывает Function(Subresource, RTV)
```

<a id="sym-1267613"></a>

## GetResourceAndTexture

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1040 · function

```
std::tuple<FD3D12Resource *,FD3D12Texture * > GetResourceAndTexture(FD3D12CommandContext & Context,const FRHITransitionInfo & Info)
```

AST · строки 1040–1086

```
1042 Выбор ветви — switch (Info.Type)
1044   Ветка FRHITransitionInfo::EType::UAV
1046     Объявляет — FD3D12UnorderedAccessView* UAV = Context.RetrieveObject<FD3D12UnorderedAccessView_RHI>(Info.UAV);
1047     Вызывает check(UAV)
1048     Если (UAV)
1050       Возвращает { UAV->GetResource(), nullptr }
1052     Возвращает { nullptr, nullptr }
1054   Ветка FRHITransitionInfo::EType::Buffer
1057     Объявляет — FD3D12Buffer* Buffer = Context.RetrieveObject<FD3D12Buffer>(Info.Buffer);
1059     Если (Buffer)
1061       Возвращает { Buffer->GetResource(), nullptr }
1063     Возвращает { nullptr, nullptr }
1065   Ветка FRHITransitionInfo::EType::Texture
1068     Объявляет — FD3D12Texture* Texture = Context.RetrieveTexture(Info.Texture);
1070     Если (Texture)
1072       Возвращает { Texture->GetResource(), Texture }
1074     Возвращает { nullptr, nullptr }
1076   Ветка FRHITransitionInfo::EType::BVH
1079     Возвращает { nullptr, nullptr }
1081   Ветка default
1082     Вызывает checkNoEntry()
1083     Возвращает { nullptr, nullptr }
1084     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1267614"></a>

## ProcessResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1089 · function

```
void ProcessResource(FD3D12CommandContext & Context,const FRHITransitionInfo & Info,FunctionType Function)
```

AST · строки 1089–1108

```
1091 Объявляет — auto [Resource, Texture] = GetResourceAndTexture(Context, Info);
1092 Объявляет — FD3D12Texture* DiscardTextureOut = nullptr;
1094 Если ((Info.Type == FRHITransitionInfo::EType::Texture) && Texture)
1096   Ветка препроцессора — #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND
1097     Если (Texture->GetRequiresTypelessResourceDiscardWorkaround())
1099       Записывает в DiscardTextureOut значение Texture
1104 Если (Resource)
1106   Вызывает Function(Info, Resource, Texture, DiscardTextureOut)
```

<a id="sym-1267615"></a>

## ProcessTransitionDuringBegin

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1111 · function

```
bool ProcessTransitionDuringBegin(const FD3D12LegacyBarriersTransitionData * Data)
```

AST · строки 1111–1127

```
1115 Объявляет — const bool bSrcPipelinesNotAll = !EnumHasAllFlags(Data->SrcPipelines, ERHIPipeline::All);
1118 Объявляет — const bool bSrcDstPipelinesDiffer = Data->SrcPipelines != Data->DstPipelines;
1121 Объявляет — const bool bDstPipelineNotGraphics = Data->DstPipelines != ERHIPipeline::Graphics;
1124 Объявляет — const bool bDstPipelinesIncludeAll = EnumHasAllFlags(Data->DstPipelines, ERHIPipeline::All);
1126 Возвращает bSrcPipelinesNotAll && ( (bSrcDstPipelinesDiffer && bDstPipelineNotGraphics) || bDstPipelinesIncludeAll )
```

<a id="sym-1267616"></a>

## ShouldProcessTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1129 · function

```
bool ShouldProcessTransition(const FD3D12LegacyBarriersTransitionData * Data,bool bIsBeginTransition,ERHIPipeline ExecutingPipeline)
```

AST · строки 1129–1151

```
1135 Если (Data->bAsyncToAllPipelines)
1137   Если ((bIsBeginTransition == false) && (ExecutingPipeline == ERHIPipeline::Graphics))
1139     Возвращает true
1142   Если ((bIsBeginTransition) && (ExecutingPipeline == ERHIPipeline::AsyncCompute))
1144     Возвращает true
1147   Возвращает false
1150 Возвращает (bIsBeginTransition ? ProcessTransitionDuringBegin(Data) : !ProcessTransitionDuringBegin(Data))
```

<a id="sym-1267617"></a>

## FD3D12LegacyBarriersForContext::FD3D12DiscardResource::FD3D12DiscardResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1155 · function

```
FD3D12LegacyBarriersForContext::FD3D12DiscardResource::FD3D12DiscardResource(FD3D12Resource * InResource,EResourceTransitionFlags InFlags,uint32 InSubresource=D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES,const FD3D12Texture * InTexture=nullptr,const FD3D12RenderTargetView * InRTV=nullptr)
```

AST · строки 1155–1168

```
1161 Инициализирует — : Resource(InResource) , Flags(InFlags) , Subresource(InSubresource) #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND , Texture(InTexture) , RTV(InRTV)
1168 Пустое тело функции.
```

<a id="sym-1267618"></a>

## FD3D12LegacyBarriersForContext::HandleReservedResourceCommits

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1179 · function

```
void FD3D12LegacyBarriersForContext::HandleReservedResourceCommits(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData)
```

AST · строки 1179–1198

```
1183 Перебор — for (const FRHITransitionInfo& Info : TransitionData->TransitionInfos)
1185   Если (const FRHICommitResourceInfo* CommitInfo = Info.CommitInfo.GetPtrOrNull())
1187     Если (Info.Type == FRHITransitionInfo::EType::Buffer)
1189       Объявляет — FD3D12Buffer* Buffer = Context.RetrieveObject<FD3D12Buffer>(Info.Buffer);
1190       Вызывает Context.SetReservedBufferCommitSize(Buffer, CommitInfo->SizeInBytes)
1192     Иначе
1194       Вызывает checkNoEntry()
```

<a id="sym-1267619"></a>

## IsImpossibleAsyncDiscardTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1200 · function

```
bool IsImpossibleAsyncDiscardTransition(ERHIPipeline Pipeline,FRHITexture * Texture)
```

AST · строки 1200–1208

```
1204 Возвращает Pipeline == ERHIPipeline::AsyncCompute && Texture && EnumHasAnyFlags(Texture->GetDesc().Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::DepthStencilTargetable)
```

<a id="sym-1267620"></a>

## FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1210 · function

```
void FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData,TArray<FD3D12DiscardResource> & ResourcesToDiscard)
```

AST · строки 1210–1281

```
1215 Перебор — for (const FRHITransitionInfo& Info : TransitionData->TransitionInfos)
1217   Объявляет — const UE::RHICore::FResourceState ResourceState(Context, TransitionData->SrcPipelines, TransitionData->DstPipelines, Info);
1219   Если (!EnumHasAnyFlags(ResourceState.AccessBefore, ERHIAccess::Discard))
1221     Переходит к следующей итерации — continue;
1224   Вызывает ProcessResource(Context, Info, [&](const FRHITransitionInfo& Info, FD3D12Resource* Resource, FD3D12Texture* Texture, FD3D12Texture* DiscardTexture) { const ED3D12QueueType QueueType = Context.GetCommandList().QueueType; D3D12_RESOURCE_STATES StateAfter = GetDiscardedResourceState(Resource->GetDesc(), QueueType); D3D12_RESOURCE_STATES StateBefore = StateAfter; if (ResourceState.AccessBefore != ERHIAccess::Discard) { StateBefore = GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessBefore & ~ERHIAccess::Discard), QueueType, Resource->GetDesc(), Texture); } const bool bTransition = StateBefore != StateAfter; if (bTransition) { // Transitions here should only occur on the Direct queue and when the prior Discard operation failed due to being on async compute. ensure(IsImpossibleAsyncDiscardTransition(ResourceState.SrcPipelines, Texture) && QueueType == ED3D12QueueType::Direct); } if (Info.IsWholeResource() || Resource->GetSubresourceCount() == 1) { if (bTransition) { TransitionResource(Context, Resource, StateBefore, StateAfter, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); } else { Context.UpdateResidency(Resource); } const FD3D12RenderTargetView* RTV = nullptr; #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND if (DiscardTexture) { RTV = DiscardTexture->GetRenderTargetView(0, -1); } #endif // #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND ResourcesToDiscard.Emplace(Resource, Info.Flags, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, Texture, RTV); } else { EnumerateSubresources(Resource, Info, DiscardTexture, [&](uint32 Subresource, const FD3D12RenderTargetView* RTV) { if (bTransition) { TransitionResource(Context, Resource, StateBefore, StateAfter, Subresource); } else { Context.UpdateResidency(Resource); } ResourcesToDiscard.Emplace(Resource, Info.Flags, Subresource, DiscardTexture, RTV); }); } })
```

<a id="sym-1267621"></a>

## FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions::__anon8078ce500202

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1225 · function

```
FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions::__anon8078ce500202(const FRHITransitionInfo& Info, FD3D12Resource* Resource, FD3D12Texture* Texture, FD3D12Texture* DiscardTexture)
```

Лямбда AST · строки 1225–1279

```
1224 Захват лямбды — [&]
1226 Объявляет — const ED3D12QueueType QueueType = Context.GetCommandList().QueueType;
1227 Объявляет — D3D12_RESOURCE_STATES StateAfter = GetDiscardedResourceState(Resource->GetDesc(), QueueType);
1228 Объявляет — D3D12_RESOURCE_STATES StateBefore = StateAfter;
1230 Если (ResourceState.AccessBefore != ERHIAccess::Discard)
1232   Записывает в StateBefore значение GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessBefore & ~ERHIAccess::Discard), QueueType, Resource->GetDesc(), Texture)
1235 Объявляет — const bool bTransition = StateBefore != StateAfter;
1237 Если (bTransition)
1240   Вызывает ensure(IsImpossibleAsyncDiscardTransition(ResourceState.SrcPipelines, Texture) && QueueType == ED3D12QueueType::Direct)
1243 Если (Info.IsWholeResource() || Resource->GetSubresourceCount() == 1)
1245   Если (bTransition)
1247     Вызывает TransitionResource(Context, Resource, StateBefore, StateAfter, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1249   Иначе
1251     Вызывает Context.UpdateResidency(Resource)
1254   Объявляет — const FD3D12RenderTargetView* RTV = nullptr;
1255   Ветка препроцессора — #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND
1256     Если (DiscardTexture)
1258       Записывает в RTV значение DiscardTexture->GetRenderTargetView(0, -1)
1261   Вызывает ResourcesToDiscard.Emplace(Resource, Info.Flags, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES, Texture, RTV)
1263 Иначе
1265   Вызывает EnumerateSubresources(Resource, Info, DiscardTexture, [&](uint32 Subresource, const FD3D12RenderTargetView* RTV) { if (bTransition) { TransitionResource(Context, Resource, StateBefore, StateAfter, Subresource); } else { Context.UpdateResidency(Resource); } ResourcesToDiscard.Emplace(Resource, Info.Flags, Subresource, DiscardTexture, RTV); })
```

<a id="sym-1267622"></a>

## FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions::__anon8078ce500202::__anon8078ce500302

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1266 · function

```
FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions::__anon8078ce500202::__anon8078ce500302(uint32 Subresource, const FD3D12RenderTargetView* RTV)
```

Лямбда AST · строки 1266–1277

```
1265 Захват лямбды — [&]
1267 Если (bTransition)
1269   Вызывает TransitionResource(Context, Resource, StateBefore, StateAfter, Subresource)
1271 Иначе
1273   Вызывает Context.UpdateResidency(Resource)
1276 Вызывает ResourcesToDiscard.Emplace(Resource, Info.Flags, Subresource, DiscardTexture, RTV)
```

<a id="sym-1267623"></a>

## FD3D12LegacyBarriersForContext::HandleDiscardResources

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1283 · function

```
void FD3D12LegacyBarriersForContext::HandleDiscardResources(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions,bool bIsBeginTransition)
```

AST с фрагментами · строки 1283–1344

```
1288 Объявляет — TArray<FD3D12DiscardResource> ResourcesToDiscard;
1290 Перебор — for (const FRHITransition* Transition : Transitions)
1292   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1295   Если (ProcessTransitionDuringBegin(Data) == bIsBeginTransition)
1297     Вызывает HandleResourceDiscardTransitions(Context, Data, ResourcesToDiscard)
1301 Если (!GD3D12AllowDiscardResources)
1303   Завершает вызов без значения
1306 Если (!ResourcesToDiscard.IsEmpty())
1308   Вызывает FlushIntoCommandList(Context.GetCommandList(), Context.GetTimestampQueries())
1311 Перебор — for (const FD3D12DiscardResource& DiscardResource : ResourcesToDiscard)
1313   Ветка препроцессора — #if PLATFORM_REQUIRES_TYPELESS_RESOURCE_DISCARD_WORKAROUND
1314     Если (DiscardResource.Texture && DiscardResource.RTV && DiscardResource.Texture->GetRequiresTypelessResourceDiscardWorkaround())
1316       Объявляет — FLinearColor ClearColor = DiscardResource.Texture->GetClearColor();
1317       Вызывает Context.GetCommandList().GraphicsCommandList()->ClearRenderTargetView(DiscardResource.RTV->GetOfflineCpuHandle(), reinterpret_cast<float*>(&ClearColor), 0, nullptr)
1318       Вызывает Context.UpdateResidency(DiscardResource.RTV->GetResource())
1320     Фрагмент с неоднозначным синтаксисом — else
1323   Если (GD3D12DisableDiscardOfDepthResources && DiscardResource.Resource->IsDepthStencilResource())
1325     Переходит к следующей итерации — continue;
1328   Если (DiscardResource.Subresource == D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1330     Вызывает Context.GetCommandList().GraphicsCommandList()->DiscardResource(DiscardResource.Resource->GetResource(), nullptr)
1332   Иначе
1334     Объявляет — D3D12_DISCARD_REGION Region;
1335     Записывает в Region.NumRects значение 0
1336     Записывает в Region.pRects значение nullptr
1337     Записывает в Region.FirstSubresource значение DiscardResource.Subresource
1338     Записывает в Region.NumSubresources значение 1
1340     Вызывает Context.GetCommandList().GraphicsCommandList()->DiscardResource(DiscardResource.Resource->GetResource(), &Region)
```

<a id="sym-1267624"></a>

## FD3D12LegacyBarriersForContext::HandleTransientAliasing

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1346 · function

```
void FD3D12LegacyBarriersForContext::HandleTransientAliasing(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData)
```

AST · строки 1346–1389

```
1350 Перебор — for (const FRHITransientAliasingInfo& Info : TransitionData->AliasingInfos)
1352   Объявляет — FD3D12BaseShaderResource* BaseShaderResource = nullptr;
1353   Выбор ветви — switch (Info.Type)
1355     Ветка FRHITransientAliasingInfo::EType::Buffer
1358       Объявляет — FD3D12Buffer* Buffer = Context.RetrieveObject<FD3D12Buffer>(Info.Buffer);
1359       Вызывает check(Buffer || GNumExplicitGPUsForRendering > 1)
1360       Записывает в BaseShaderResource значение Buffer
1361       Выходит из ближайшего цикла или switch — break;
1363     Ветка FRHITransientAliasingInfo::EType::Texture
1366       Объявляет — FD3D12Texture* Texture = Context.RetrieveTexture(Info.Texture);
1367       Вызывает check(Texture || GNumExplicitGPUsForRendering > 1)
1368       Записывает в BaseShaderResource значение Texture
1369       Выходит из ближайшего цикла или switch — break;
1371     Ветка default
1372       Вызывает checkNoEntry()
1373       Выходит из ближайшего цикла или switch — break;
1377   Если (!BaseShaderResource)
1379     Переходит к следующей итерации — continue;
1382   Объявляет — FD3D12Resource* Resource = BaseShaderResource->ResourceLocation.GetResource();
1383   Если (Info.Action == FRHITransientAliasingInfo::EAction::Acquire)
1385     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::AcquireTransient)
1386     Вызывает Batcher->AddAliasingBarrier(Context, nullptr, Resource->GetResource())
```

<a id="sym-1267625"></a>

## FD3D12LegacyBarriersForContext::HandleResourceTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1391 · function

```
void FD3D12LegacyBarriersForContext::HandleResourceTransitions(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData,bool & bUAVBarrier)
```

AST · строки 1391–1476

```
1396 Перебор — for (const FRHITransitionInfo& Info : TransitionData->TransitionInfos)
1398   Если (!Info.Resource)
1400     Переходит к следующей итерации — continue;
1403   Объявляет — UE::RHICore::FResourceState ResourceState(Context, TransitionData->SrcPipelines, TransitionData->DstPipelines, Info);
1405   Обновляет bUAVBarrier операцией |= с EnumHasAnyFlags(ResourceState.AccessBefore, ERHIAccess::UAVMask) && EnumHasAnyFlags(ResourceState.AccessAfter, ERHIAccess::UAVMask)
1410   Если (ResourceState.AccessBefore == ResourceState.AccessAfter)
1412     Переходит к следующей итерации — continue;
1415   Объявляет — const ED3D12QueueType QueueType = Context.GetCommandList().QueueType;
1422   Если (TransitionData->bAsyncToAllPipelines && EnumHasAllFlags(ResourceState.AccessAfter, ERHIAccess::SRVMask) && (QueueType == ED3D12QueueType::Direct))
1424     Записывает в ResourceState.AccessBefore значение ERHIAccess::SRVCompute
1429   Вызывает ProcessResource(Context, Info, [&](const FRHITransitionInfo& Info, FD3D12Resource* Resource, FD3D12Texture* Texture, FD3D12Texture* DiscardTexture) { if (!Resource->RequiresResourceStateTracking()) { return; } if (ResourceState.AccessAfter == ERHIAccess::Discard && IsImpossibleAsyncDiscardTransition(ResourceState.DstPipelines, Texture)) { return; } D3D12_RESOURCE_STATES StateBefore; if (EnumHasAnyFlags(ResourceState.AccessBefore, ERHIAccess::Discard)) { StateBefore = GetDiscardedResourceState(Resource->GetDesc(), QueueType); } else { StateBefore = GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessBefore), QueueType, Resource->GetDesc(), Texture); } if (ResourceState.AccessBefore != ERHIAccess::Present) { check(StateBefore != D3D12_RESOURCE_STATE_COMMON); } D3D12_RESOURCE_STATES StateAfter = GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessAfter), QueueType, Resource->GetDesc(), Texture); // enqueue the correct transitions if (Info.IsWholeResource() || Resource->GetSubresourceCount() == 1) { TransitionResource(Context, Resource, StateBefore, StateAfter, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES); } else { // high level rendering is controlling transition ranges, at this level this is an index not a range check(Info.MipIndex != FRHISubresourceRange::kAllSubresources); check(Info.ArraySlice != FRHISubresourceRange::kAllSubresources); check(Info.PlaneSlice != FRHISubresourceRange::kAllSubresources); const uint32 Subresource = D3D12CalcSubresource(Info.MipIndex, Info.ArraySlice, Info.PlaneSlice, Resource->GetMipLevels(), Resource->GetArraySize()); check(Subresource < Resource->GetSubresourceCount()); TransitionResource(Context, Resource, StateBefore, StateAfter, Subresource); } })
```

<a id="sym-1267626"></a>

## FD3D12LegacyBarriersForContext::HandleResourceTransitions::__anon8078ce500402

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1430 · function

```
FD3D12LegacyBarriersForContext::HandleResourceTransitions::__anon8078ce500402(const FRHITransitionInfo& Info, FD3D12Resource* Resource, FD3D12Texture* Texture, FD3D12Texture* DiscardTexture)
```

Лямбда AST · строки 1430–1474

```
1429 Захват лямбды — [&]
1431 Если (!Resource->RequiresResourceStateTracking())
1433   Завершает вызов без значения
1436 Если (ResourceState.AccessAfter == ERHIAccess::Discard && IsImpossibleAsyncDiscardTransition(ResourceState.DstPipelines, Texture))
1438   Завершает вызов без значения
1441 Объявляет — D3D12_RESOURCE_STATES StateBefore;
1443 Если (EnumHasAnyFlags(ResourceState.AccessBefore, ERHIAccess::Discard))
1445   Записывает в StateBefore значение GetDiscardedResourceState(Resource->GetDesc(), QueueType)
1447 Иначе
1449   Записывает в StateBefore значение GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessBefore), QueueType, Resource->GetDesc(), Texture)
1452 Если (ResourceState.AccessBefore != ERHIAccess::Present)
1454   Вызывает check(StateBefore != D3D12_RESOURCE_STATE_COMMON)
1457 Объявляет — D3D12_RESOURCE_STATES StateAfter = GetD3D12ResourceState(ConvertToD3D12Access(ResourceState.AccessAfter), QueueType, Resource->GetDesc(), Texture);
1460 Если (Info.IsWholeResource() || Resource->GetSubresourceCount() == 1)
1462   Вызывает TransitionResource(Context, Resource, StateBefore, StateAfter, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1464 Иначе
1467   Вызывает check(Info.MipIndex != FRHISubresourceRange::kAllSubresources)
1468   Вызывает check(Info.ArraySlice != FRHISubresourceRange::kAllSubresources)
1469   Вызывает check(Info.PlaneSlice != FRHISubresourceRange::kAllSubresources)
1470   Объявляет — const uint32 Subresource = D3D12CalcSubresource(Info.MipIndex, Info.ArraySlice, Info.PlaneSlice, Resource->GetMipLevels(), Resource->GetArraySize());
1471   Вызывает check(Subresource < Resource->GetSubresourceCount())
1472   Вызывает TransitionResource(Context, Resource, StateBefore, StateAfter, Subresource)
```

<a id="sym-1267627"></a>

## IsTransitionNeeded

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1478 · function

```
bool IsTransitionNeeded(D3D12_RESOURCE_STATES Before,D3D12_RESOURCE_STATES After,const FD3D12Resource * InResource=nullptr)
```

AST · строки 1478–1496

```
1483 Вызывает check(Before != D3D12_RESOURCE_STATE_CORRUPT && After != D3D12_RESOURCE_STATE_CORRUPT)
1484 Вызывает check(Before != D3D12_RESOURCE_STATE_TBD && After != D3D12_RESOURCE_STATE_TBD)
1488 Если (After == D3D12_RESOURCE_STATE_COMMON)
1491   Вызывает check(Before != D3D12_RESOURCE_STATE_COMMON)
1492   Возвращает true
1495 Возвращает Before != After
```

<a id="sym-1267628"></a>

## FD3D12LegacyBarriersForContext::TransitionResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1498 · function

```
void FD3D12LegacyBarriersForContext::TransitionResource(FD3D12ContextCommon & Context,const FD3D12Resource * InResource,D3D12_RESOURCE_STATES InBeforeState,D3D12_RESOURCE_STATES InAfterState,uint32 InSubresourceIndex)
```

AST с фрагментами · строки 1498–1541

```
1505 Вызывает check(InResource)
1507 Вызывает check(!((InAfterState & (D3D12_RESOURCE_STATE_PIXEL_SHADER_RESOURCE | D3D12_RESOURCE_STATE_NON_PIXEL_SHADER_RESOURCE)) && (InResource->GetDesc().Flags & D3D12_RESOURCE_FLAG_DENY_SHADER_RESOURCE)))
1508 Вызывает check(InBeforeState != D3D12_RESOURCE_STATE_TBD)
1509 Вызывает check(InAfterState != D3D12_RESOURCE_STATE_TBD)
1511 Ветка препроцессора — #ifdef PLATFORM_SUPPORTS_RESOURCE_COMPRESSION
1512   Обновляет After операцией |= с Resource->GetCompressedState()
1515 Ветка препроцессора — #if ENABLE_RHI_VALIDATION
1516   Объявляет — FString IncompatibilityReason;
1517   Если (CheckResourceStateCompatibility(InAfterState, InResource->GetDesc().Flags, IncompatibilityReason) == false)
1519     Вызывает UE_LOGF(LogRHI, Error, "Incompatible Transition State for Resource %ls - %ls", *InResource->GetName().ToString(), *IncompatibilityReason)
1523 Вызывает Context.UpdateResidency(InResource)
1525 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
1530   Если (InBeforeState == D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE && InAfterState == D3D12_RESOURCE_STATE_RAYTRACING_ACCELERATION_STRUCTURE)
1533     Вызывает Batcher->AddUAV(Context)
1535   Фрагмент с неоднозначным синтаксисом — else
1537 Если (IsTransitionNeeded(InBeforeState, InAfterState, InResource))
1539   Вызывает Batcher->AddTransition(Context, InResource, InBeforeState, InAfterState, InSubresourceIndex)
```

<a id="sym-1267629"></a>

## FD3D12LegacyBarriersForContext::BeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1543 · function

```
void FD3D12LegacyBarriersForContext::BeginTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1543–1597

```
1547 Объявляет — const ERHIPipeline CurrentPipeline = Context.GetPipeline();
1548 Объявляет — const bool bIsBeginTransition = true;
1550 Перебор — for (const FRHITransition* Transition : Transitions)
1552   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1555   Если (ShouldProcessTransition (Data, bIsBeginTransition, CurrentPipeline))
1557     Вызывает HandleTransientAliasing(Context, Data)
1561 Вызывает HandleDiscardResources(Context, Transitions, bIsBeginTransition)
1563 Объявляет — bool bUAVBarrier = false;
1565 Перебор — for (const FRHITransition* Transition : Transitions)
1567   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1571   Если (ShouldProcessTransition(Data, bIsBeginTransition, CurrentPipeline))
1573     Вызывает HandleResourceTransitions(Context, Data, bUAVBarrier)
1577 Если (bUAVBarrier)
1579   Вызывает Context.StateCache.FlushComputeShaderCache(true)
1583 Перебор — for (const FRHITransition* Transition : Transitions)
1585   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1587   Если (Data->bCrossPipeline)
1589     Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
1591     Если (DeviceSyncPoints[CurrentPipeline])
1593       Вызывает Context.SignalSyncPoint(DeviceSyncPoints[CurrentPipeline])
```

<a id="sym-1267630"></a>

## FD3D12LegacyBarriersForContext::EndTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1599 · function

```
void FD3D12LegacyBarriersForContext::EndTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1599–1693

```
1603 Объявляет — const ERHIPipeline CurrentPipeline = Context.GetPipeline();
1604 Объявляет — const bool bIsBeginTransition = false;
1608 Перебор — for (const FRHITransition* Transition : Transitions)
1610   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1613   Если (Data->bAsyncToAllPipelines)
1615     Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
1616     Если (CurrentPipeline == ERHIPipeline::Graphics)
1618       Вызывает Context.WaitSyncPoint(DeviceSyncPoints[ERHIPipeline::AsyncCompute])
1621   Иначе
1621     Если (Data->bCrossPipeline)
1623       Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
1625       Перебор — for (ERHIPipeline SrcPipeline : MakeFlagsRange(Data->SrcPipelines))
1627         Если (SrcPipeline != CurrentPipeline && DeviceSyncPoints[SrcPipeline])
1629           Вызывает Context.WaitSyncPoint(DeviceSyncPoints[SrcPipeline])
1637 Перебор — for (const FRHITransition* Transition : Transitions)
1639   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1642   Вызывает HandleReservedResourceCommits(Context, Data)
1645 Перебор — for (const FRHITransition* Transition : Transitions)
1647   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1650   Если (ShouldProcessTransition(Data, bIsBeginTransition, CurrentPipeline))
1652     Вызывает HandleTransientAliasing(Context, Data)
1656 Вызывает HandleDiscardResources(Context, Transitions, false /** bIsBeginTransitions */)
1658 Объявляет — bool bUAVBarrier = false;
1660 Перебор — for (const FRHITransition* Transition : Transitions)
1662   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1666   Если (ShouldProcessTransition(Data, bIsBeginTransition, CurrentPipeline))
1668     Вызывает HandleResourceTransitions(Context, Data, bUAVBarrier)
1672 Если (bUAVBarrier)
1674   Вызывает Context.StateCache.FlushComputeShaderCache(true)
1678 Перебор — for (const FRHITransition* Transition : Transitions)
1680   Объявляет — const FD3D12LegacyBarriersTransitionData* Data = Transition->GetPrivateData<FD3D12LegacyBarriersTransitionData>();
1683   Если ((Data->bAsyncToAllPipelines) && (CurrentPipeline == ERHIPipeline::AsyncCompute))
1685     Объявляет — const TRHIPipelineArray<FD3D12SyncPointRef>& DeviceSyncPoints = Data->SyncPoints[Context.GetGPUIndex()];
1687     Если (DeviceSyncPoints[CurrentPipeline])
1689       Вызывает Context.SignalSyncPoint(DeviceSyncPoints[CurrentPipeline])
```

<a id="sym-1267631"></a>

## FD3D12LegacyBarriersForContext::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1695 · function

```
void FD3D12LegacyBarriersForContext::AddGlobalBarrier(FD3D12ContextCommon & Context,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter)
```

AST · строки 1695–1709

```
1700 Если (EnumOnlyContainsFlags(D3D12AccessBefore, ED3D12Access::UAVMask | ED3D12Access::BVHRead | ED3D12Access::BVHWrite) && EnumOnlyContainsFlags(D3D12AccessAfter, ED3D12Access::UAVMask | ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
1703   Вызывает Batcher->AddUAV(Context)
1705 Иначе
1707   Вызывает Batcher->AddAliasingBarrier(Context, nullptr, nullptr)
```

<a id="sym-1267632"></a>

## FD3D12LegacyBarriersForContext::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1711 · function

```
void FD3D12LegacyBarriersForContext::AddBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter,uint32 Subresource)
```

AST · строки 1711–1743

```
1718 Вызывает check(pResource)
1720 Объявляет — const ED3D12QueueType QueueType = Context.GetCommandList().QueueType;
1723 Объявляет — const D3D12_RESOURCE_STATES StateBefore = GetD3D12ResourceState( D3D12AccessBefore, QueueType, pResource->GetDesc(), nullptr);
1730 Объявляет — const D3D12_RESOURCE_STATES StateAfter = GetD3D12ResourceState( D3D12AccessAfter, QueueType, pResource->GetDesc(), nullptr);
1737 Вызывает TransitionResource( Context, pResource, StateBefore, StateAfter, Subresource)
```

<a id="sym-1267633"></a>

## FD3D12LegacyBarriersForContext::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1745 · function

```
void FD3D12LegacyBarriersForContext::FlushIntoCommandList(class FD3D12CommandList & CommandList,class FD3D12QueryAllocator & TimestampAllocator)
```

Передаёт управление Batcher->FlushIntoCommandList с аргументами CommandList, TimestampAllocator. Сам вызов записан как отдельная инструкция.

AST · строки 1745–1750

```
1749 Вызывает Batcher->FlushIntoCommandList(CommandList, TimestampAllocator)
```

<a id="sym-1267634"></a>

## FD3D12LegacyBarriersForContext::GetNumPendingBarriers

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.cpp, строка 1752 · function

```
int32 FD3D12LegacyBarriersForContext::GetNumPendingBarriers() const
```

Возвращает результат Batcher->Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1752–1755

```
1754 Возвращает Batcher->Num()
```

<a id="sym-1267635"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetInitialState

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 24 · prototype

```
D3D12_RESOURCE_STATES FD3D12LegacyBarriersForAdapterImpl::GetInitialState(ED3D12Access InD3D12Access,const FD3D12ResourceDesc & InDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267577)

<a id="sym-1267636"></a>

## FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 28 · prototype

```
void FD3D12LegacyBarriersForAdapterImpl::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267578)

<a id="sym-1267637"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 32 · prototype

```
uint64 FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataSizeBytes()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267579)

<a id="sym-1267638"></a>

## FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 33 · prototype

```
uint64 FD3D12LegacyBarriersForAdapterImpl::GetTransitionDataAlignmentBytes()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267580)

<a id="sym-1267639"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 35 · prototype

```
void FD3D12LegacyBarriersForAdapterImpl::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267581)

<a id="sym-1267640"></a>

## FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 39 · prototype

```
void FD3D12LegacyBarriersForAdapterImpl::ReleaseTransition(FRHITransition * Transition)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267582)

<a id="sym-1267641"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 42 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267583)

<a id="sym-1267642"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 51 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267584)

<a id="sym-1267643"></a>

## FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 58 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapterImpl::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267585)

<a id="sym-1267644"></a>

## FD3D12LegacyBarriersForAdapter::~FD3D12LegacyBarriersForAdapter

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 73 · prototype

```
FD3D12LegacyBarriersForAdapter::~FD3D12LegacyBarriersForAdapter()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267586)

<a id="sym-1267645"></a>

## FD3D12LegacyBarriersForAdapter::ConfigureDevice

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 75 · prototype

```
void FD3D12LegacyBarriersForAdapter::ConfigureDevice(ID3D12Device * Device,bool InWithD3DDebug) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267587)

<a id="sym-1267646"></a>

## FD3D12LegacyBarriersForAdapter::GetTransitionDataSizeBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 79 · prototype

```
uint64 FD3D12LegacyBarriersForAdapter::GetTransitionDataSizeBytes() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267588)

<a id="sym-1267647"></a>

## FD3D12LegacyBarriersForAdapter::GetTransitionDataAlignmentBytes

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 80 · prototype

```
uint64 FD3D12LegacyBarriersForAdapter::GetTransitionDataAlignmentBytes() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267589)

<a id="sym-1267648"></a>

## FD3D12LegacyBarriersForAdapter::CreateTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 82 · prototype

```
void FD3D12LegacyBarriersForAdapter::CreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267590)

<a id="sym-1267649"></a>

## FD3D12LegacyBarriersForAdapter::ReleaseTransition

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 86 · prototype

```
void FD3D12LegacyBarriersForAdapter::ReleaseTransition(FRHITransition * Transition) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267591)

<a id="sym-1267650"></a>

## FD3D12LegacyBarriersForAdapter::CreateCommittedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 89 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapter::CreateCommittedResource(FD3D12Adapter & Adapter,const D3D12_HEAP_PROPERTIES & InHeapProps,D3D12_HEAP_FLAGS InHeapFlags,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267592)

<a id="sym-1267651"></a>

## FD3D12LegacyBarriersForAdapter::CreateReservedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 98 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapter::CreateReservedResource(FD3D12Adapter & Adapter,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267593)

<a id="sym-1267652"></a>

## FD3D12LegacyBarriersForAdapter::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 105 · prototype

```
HRESULT FD3D12LegacyBarriersForAdapter::CreatePlacedResource(FD3D12Adapter & Adapter,ID3D12Heap * Heap,uint64 InHeapOffset,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,TRefCountPtr<ID3D12Resource> & OutResource) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267594)

<a id="sym-1267653"></a>

## FD3D12LegacyBarriersForAdapter::GetImplementationName

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 114 · prototype

```
const TCHAR * FD3D12LegacyBarriersForAdapter::GetImplementationName() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267595)

<a id="sym-1267654"></a>

## FD3D12LegacyBarriersForContext::FD3D12LegacyBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 121 · prototype

```
FD3D12LegacyBarriersForContext::FD3D12LegacyBarriersForContext()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267610)

<a id="sym-1267655"></a>

## FD3D12LegacyBarriersForContext::~FD3D12LegacyBarriersForContext

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 122 · prototype

```
FD3D12LegacyBarriersForContext::~FD3D12LegacyBarriersForContext()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267611)

<a id="sym-1267656"></a>

## FD3D12LegacyBarriersForContext::BeginTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 124 · prototype

```
void FD3D12LegacyBarriersForContext::BeginTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267629)

<a id="sym-1267657"></a>

## FD3D12LegacyBarriersForContext::EndTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 128 · prototype

```
void FD3D12LegacyBarriersForContext::EndTransitions(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267630)

<a id="sym-1267658"></a>

## FD3D12LegacyBarriersForContext::AddGlobalBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 132 · prototype

```
void FD3D12LegacyBarriersForContext::AddGlobalBarrier(FD3D12ContextCommon & Context,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267631)

<a id="sym-1267659"></a>

## FD3D12LegacyBarriersForContext::AddBarrier

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 137 · prototype

```
void FD3D12LegacyBarriersForContext::AddBarrier(FD3D12ContextCommon & Context,const FD3D12Resource * pResource,ED3D12Access D3D12AccessBefore,ED3D12Access D3D12AccessAfter,uint32 Subresource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267632)

<a id="sym-1267660"></a>

## FD3D12LegacyBarriersForContext::FlushIntoCommandList

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 144 · prototype

```
void FD3D12LegacyBarriersForContext::FlushIntoCommandList(class FD3D12CommandList & CommandList,class FD3D12QueryAllocator & TimestampAllocator)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267633)

<a id="sym-1267661"></a>

## FD3D12LegacyBarriersForContext::GetNumPendingBarriers

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 148 · prototype

```
int32 FD3D12LegacyBarriersForContext::GetNumPendingBarriers() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267634)

<a id="sym-1267662"></a>

## FD3D12LegacyBarriersForContext::HandleReservedResourceCommits

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 153 · prototype

```
void FD3D12LegacyBarriersForContext::HandleReservedResourceCommits(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267618)

<a id="sym-1267663"></a>

## FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 157 · prototype

```
void FD3D12LegacyBarriersForContext::HandleResourceDiscardTransitions(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData,TArray<FD3D12DiscardResource> & ResourcesToDiscard)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267620)

<a id="sym-1267664"></a>

## FD3D12LegacyBarriersForContext::HandleDiscardResources

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 162 · prototype

```
void FD3D12LegacyBarriersForContext::HandleDiscardResources(FD3D12CommandContext & Context,TArrayView<const FRHITransition * > Transitions,bool bIsBeginTransition)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267623)

<a id="sym-1267665"></a>

## FD3D12LegacyBarriersForContext::HandleTransientAliasing

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 167 · prototype

```
void FD3D12LegacyBarriersForContext::HandleTransientAliasing(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267624)

<a id="sym-1267666"></a>

## FD3D12LegacyBarriersForContext::HandleResourceTransitions

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 171 · prototype

```
void FD3D12LegacyBarriersForContext::HandleResourceTransitions(FD3D12CommandContext & Context,const FD3D12LegacyBarriersTransitionData * TransitionData,bool & bUAVBarrier)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267625)

<a id="sym-1267667"></a>

## FD3D12LegacyBarriersForContext::TransitionResource

Source/Runtime/D3D12RHI/Private/D3D12LegacyBarriers.h, строка 176 · prototype

```
void FD3D12LegacyBarriersForContext::TransitionResource(FD3D12ContextCommon & Context,const FD3D12Resource * InResource,D3D12_RESOURCE_STATES InBeforeState,D3D12_RESOURCE_STATES InAfterState,uint32 InSubresourceIndex)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267628)

<a id="sym-1267668"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 29 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice(ID3D12Device * RootDevice)
```

AST · строки 29–35

```
31 Вызывает UE::RHICore::Nvidia::Aftermath::InitializeDevice([&](uint32 Flags) { return GFSDK_Aftermath_DX12_Initialize(GFSDK_Aftermath_Version_API, Flags, RootDevice); })
```

<a id="sym-1267669"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice::__anon5e88466c0102

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 32 · function

```
UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice::__anon5e88466c0102(uint32 Flags)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [&]
33 Возвращает GFSDK_Aftermath_DX12_Initialize(GFSDK_Aftermath_Version_API, Flags, RootDevice)
```

<a id="sym-1267670"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::RegisterShader

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 38 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::RegisterShader(T * Value)
```

AST · строки 38–41

```
40 Вызывает RegisterShaderBinary(Value->Code.GetData(), Value->Code.Num(), Value->HasShaderName() ? Value->GetShaderName() : nullptr)
```

<a id="sym-1267671"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::ConditionallyAddShader

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 44 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::ConditionallyAddShader(T * Value,TArray<FRHIShader * > & Shaders,TSet<FRHIShader * > & ShaderSet)
```

AST · строки 44–51

```
46 Если (Value && !ShaderSet.Contains(Value))
48   Вызывает Shaders.Add(Value)
49   Вызывает ShaderSet.Add(Value)
```

<a id="sym-1267672"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::IsPipelineUnused

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 53 · function

```
bool UE::RHICore::Nvidia::Aftermath::D3D12::IsPipelineUnused(FD3D12Adapter * Adapter,const D3D12ResourceFrameCounter & Counter,uint32_t Threshold)
```

AST · строки 53–60

```
55 Объявляет — const uint32 AdapterFrameIndex = Adapter->GetFrameFence().GetNextFenceToSignal();
56 Объявляет — const uint32 PipelineFrameIndex = Counter.Get();
59 Возвращает (PipelineFrameIndex <= AdapterFrameIndex) && (AdapterFrameIndex - PipelineFrameIndex) > Threshold
```

<a id="sym-1267673"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 62 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations(float TimeLimitSeconds,uint32 FrameLimit)
```

AST · строки 62–230

```
64 Объявляет — uint64 CycleStart = FPlatformTime::Cycles64();
66 Вызывает UE_LOGF(LogD3D12RHI, Log, "Starting late shader associations...")
68 Объявляет — TArray<FRHIShader*> Shaders;
69 Объявляет — TSet<FRHIShader*> ShaderSet;
71 Объявляет — uint32_t IgnoredPipelines = 0;
74 Объявляет — TArray<TRefCountPtr<FRHIResource>> PipelineResources;
75 Вызывает PipelineStateCache::GetPipelineStates(PipelineResources, true, FTimeout(FTimespan::FromSeconds(1)))
78 Перебор — for (FRHIResource* Resource : PipelineResources)
80   Если (!Resource)
82     Переходит к следующей итерации — continue;
85   Выбор ветви — switch (Resource->GetType())
87     Ветка default
88       Вызывает checkNoEntry()
89     Ветка RRT_GraphicsPipelineState
91       Объявляет — auto* Pipeline = static_cast<FD3D12GraphicsPipelineState*>(Resource);
93       Если (IsPipelineUnused(Pipeline->PipelineState->GetParentAdapter(), Pipeline->FrameCounter, FrameLimit))
95         Операция — IgnoredPipelines++
96         Переходит к следующей итерации — continue;
99       Вызывает ConditionallyAddShader(static_cast<FD3D12VertexShader*>(Pipeline->PipelineStateInitializer.BoundShaderState.GetVertexShader()), Shaders, ShaderSet)
100       Вызывает ConditionallyAddShader(static_cast<FD3D12GeometryShader*>(Pipeline->PipelineStateInitializer.BoundShaderState.GetGeometryShader()), Shaders, ShaderSet)
101       Вызывает ConditionallyAddShader(static_cast<FD3D12AmplificationShader*>(Pipeline->PipelineStateInitializer.BoundShaderState.GetAmplificationShader()), Shaders, ShaderSet)
102       Вызывает ConditionallyAddShader(static_cast<FD3D12MeshShader*>(Pipeline->PipelineStateInitializer.BoundShaderState.GetMeshShader()), Shaders, ShaderSet)
103       Вызывает ConditionallyAddShader(static_cast<FD3D12PixelShader*>(Pipeline->PipelineStateInitializer.BoundShaderState.GetPixelShader()), Shaders, ShaderSet)
104       Выходит из ближайшего цикла или switch — break;
106     Ветка RRT_ComputePipelineState
108       Объявляет — auto* Pipeline = static_cast<FD3D12ComputePipelineState*>(Resource);
110       Если (IsPipelineUnused(Pipeline->PipelineState->GetParentAdapter(), Pipeline->FrameCounter, FrameLimit))
112         Операция — IgnoredPipelines++
113         Переходит к следующей итерации — continue;
116       Вызывает ConditionallyAddShader(static_cast<FD3D12ComputeShader*>(Pipeline->GetComputeShader()), Shaders, ShaderSet)
117       Выходит из ближайшего цикла или switch — break;
119     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
120       Ветка RRT_RayTracingPipelineState
122         Объявляет — auto* Pipeline = static_cast<FD3D12RayTracingPipelineState*>(Resource);
124         Если (IsPipelineUnused(Pipeline->Device->GetParentAdapter(), Pipeline->FrameCounter, FrameLimit))
126           Операция — IgnoredPipelines++
127           Переходит к следующей итерации — continue;
130         Перебор — for (const TRefCountPtr<FD3D12RayTracingShader>& Shader : Pipeline->RayGenShaders.Shaders)
132           Вызывает ConditionallyAddShader(Shader.GetReference(), Shaders, ShaderSet)
134         Перебор — for (const TRefCountPtr<FD3D12RayTracingShader>& Shader : Pipeline->CallableShaders.Shaders)
136           Вызывает ConditionallyAddShader(Shader.GetReference(), Shaders, ShaderSet)
138         Перебор — for (const TRefCountPtr<FD3D12RayTracingShader>& Shader : Pipeline->HitGroupShaders.Shaders)
140           Вызывает ConditionallyAddShader(Shader.GetReference(), Shaders, ShaderSet)
142         Перебор — for (const TRefCountPtr<FD3D12RayTracingShader>& Shader : Pipeline->MissShaders.Shaders)
144           Вызывает ConditionallyAddShader(Shader.GetReference(), Shaders, ShaderSet)
146         Выходит из ближайшего цикла или switch — break;
149     Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
150       Ветка RRT_WorkGraphPipelineState
152         Объявляет — auto* Pipeline = static_cast<FD3D12WorkGraphPipelineState*>(Resource);
154         Если (IsPipelineUnused(Pipeline->Device->GetParentAdapter(), Pipeline->FrameCounter, FrameLimit))
156           Операция — IgnoredPipelines++
157           Переходит к следующей итерации — continue;
160         Перебор — for (FRHIShader* Shader : Pipeline->Shaders)
162           Объявляет — auto* ShaderTyped = static_cast<FD3D12WorkGraphShader*>(Shader);
163           Вызывает ConditionallyAddShader(ShaderTyped, Shaders, ShaderSet)
165         Выходит из ближайшего цикла или switch — break;
171 Вызывает UE_LOGF(LogD3D12RHI, Log, "Late shader associations ignored %u pipelines based on frame fences", IgnoredPipelines)
174 Вызывает ParallelFor(Shaders.Num(), [CycleStart, TimeLimitSeconds, &Shaders](int32 Index) { // Aftermath handling is time constrained, if we hit the limit just stop float Elapsed = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CycleStart); if (Elapsed >= TimeLimitSeconds) { UE_CALL_ONCE([Elapsed] { UE_LOGF(LogD3D12RHI, Warning, "Late shader associations timed out at %.0fs", Elapsed); }); return; } FRHIShader* Shader = Shaders[Index]; switch (Shader->GetFrequency()) { default: checkNoEntry(); break; case SF_Vertex: RegisterShader(static_cast<FD3D12VertexShader*>(Shader)); break; case SF_Amplification: RegisterShader(static_cast<FD3D12AmplificationShader*>(Shader)); break; case SF_Mesh: RegisterShader(static_cast<FD3D12MeshShader*>(Shader)); break; case SF_Geometry: RegisterShader(static_cast<FD3D12GeometryShader*>(Shader)); break; case SF_Pixel: RegisterShader(static_cast<FD3D12PixelShader*>(Shader)); break; case SF_Compute: RegisterShader(static_cast<FD3D12ComputeShader*>(Shader)); break; #if D3D12_RHI_RAYTRACING case SF_RayGen: case SF_RayCallable: case SF_RayHitGroup: case SF_RayMiss: RegisterShader(static_cast<FD3D12RayTracingShader*>(Shader)); break; #endif // D3D12_RHI_RAYTRACING #if D3D12_RHI_WORKGRAPHS case SF_WorkGraphRoot: case SF_WorkGraphComputeNode: RegisterShader(static_cast<FD3D12WorkGraphShader*>(Shader)); break; #endif // D3D12_RHI_WORKGRAPHS } })
228 Объявляет — double TimeMS = FPlatformTime::ToMilliseconds64(FPlatformTime::Cycles64() - CycleStart);
229 Вызывает UE_LOGF(LogD3D12RHI, Log, "Created late shader associations, took %.0fms", TimeMS)
```

<a id="sym-1267674"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations::__anon5e88466c0202

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 175 · function

```
UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations::__anon5e88466c0202(int32 Index)
```

Лямбда AST · строки 175–226

```
174 Захват лямбды — [CycleStart, TimeLimitSeconds, &Shaders]
177 Объявляет — float Elapsed = FPlatformTime::ToSeconds64(FPlatformTime::Cycles64() - CycleStart);
178 Если (Elapsed >= TimeLimitSeconds)
180   Вызывает UE_CALL_ONCE([Elapsed] { UE_LOGF(LogD3D12RHI, Warning, "Late shader associations timed out at %.0fs", Elapsed); })
184   Завершает вызов без значения
187 Объявляет — FRHIShader* Shader = Shaders[Index];
188 Выбор ветви — switch (Shader->GetFrequency())
190   Ветка default
191     Вызывает checkNoEntry()
192     Выходит из ближайшего цикла или switch — break;
193   Ветка SF_Vertex
194     Вызывает RegisterShader(static_cast<FD3D12VertexShader*>(Shader))
195     Выходит из ближайшего цикла или switch — break;
196   Ветка SF_Amplification
197     Вызывает RegisterShader(static_cast<FD3D12AmplificationShader*>(Shader))
198     Выходит из ближайшего цикла или switch — break;
199   Ветка SF_Mesh
200     Вызывает RegisterShader(static_cast<FD3D12MeshShader*>(Shader))
201     Выходит из ближайшего цикла или switch — break;
202   Ветка SF_Geometry
203     Вызывает RegisterShader(static_cast<FD3D12GeometryShader*>(Shader))
204     Выходит из ближайшего цикла или switch — break;
205   Ветка SF_Pixel
206     Вызывает RegisterShader(static_cast<FD3D12PixelShader*>(Shader))
207     Выходит из ближайшего цикла или switch — break;
208   Ветка SF_Compute
209     Вызывает RegisterShader(static_cast<FD3D12ComputeShader*>(Shader))
210     Выходит из ближайшего цикла или switch — break;
211   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
212     Ветка SF_RayGen
213     Ветка SF_RayCallable
214     Ветка SF_RayHitGroup
215     Ветка SF_RayMiss
216       Вызывает RegisterShader(static_cast<FD3D12RayTracingShader*>(Shader))
217       Выходит из ближайшего цикла или switch — break;
219   Ветка препроцессора — #if D3D12_RHI_WORKGRAPHS
220     Ветка SF_WorkGraphRoot
221     Ветка SF_WorkGraphComputeNode
222       Вызывает RegisterShader(static_cast<FD3D12WorkGraphShader*>(Shader))
223       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1267675"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations::__anon5e88466c0202::__anon5e88466c0302

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 181 · function

```
UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations::__anon5e88466c0202::__anon5e88466c0302
```

Лямбда AST · строки 181–183

```
180 Захват лямбды — [Elapsed]
182 Вызывает UE_LOGF(LogD3D12RHI, Warning, "Late shader associations timed out at %.0fs", Elapsed)
```

<a id="sym-1267676"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::RegisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 232 · function

```
FCommandList UE::RHICore::Nvidia::Aftermath::D3D12::RegisterCommandList(ID3D12CommandList * D3DCommandList)
```

AST · строки 232–246

```
234 Объявляет — FCommandList Handle{};
235 Если (IsEnabled())
237   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_DX12_CreateContextHandle(D3DCommandList, &Handle);
238   Если (Result != GFSDK_Aftermath_Result_Success)
240     Вызывает UE_LOGF(LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_DX12_CreateContextHandle failed: 0x%08x", Result)
241     Записывает в Handle значение {}
245 Возвращает Handle
```

<a id="sym-1267677"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 248 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterCommandList(FCommandList CommandList)
```

AST · строки 248–255

```
250 Если (IsEnabled() && CommandList)
252   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_ReleaseContextHandle(CommandList);
253   Вызывает UE_CLOGF(Result != GFSDK_Aftermath_Result_Success, LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_ReleaseContextHandle failed: 0x%08x", Result)
```

<a id="sym-1267678"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::RegisterResource

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 257 · function

```
FResource UE::RHICore::Nvidia::Aftermath::D3D12::RegisterResource(ID3D12Resource * D3DResource)
```

AST · строки 257–270

```
259 Объявляет — FResource Handle{};
260 Если (IsResourceTrackingEnabled())
262   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_DX12_RegisterResource(D3DResource, &Handle);
263   Если (Result != GFSDK_Aftermath_Result_Success)
265     Вызывает UE_LOGF(LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_DX12_RegisterResource failed: 0x%08x", Result)
266     Записывает в Handle значение {}
269 Возвращает Handle
```

<a id="sym-1267679"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterResource

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 272 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterResource(FResource Resource)
```

AST · строки 272–279

```
274 Если (IsResourceTrackingEnabled() && Resource)
276   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_DX12_UnregisterResource(Resource);
277   Вызывает UE_CLOGF(Result != GFSDK_Aftermath_Result_Success, LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_DX12_UnregisterResource failed: 0x%08x", Result)
```

<a id="sym-1267680"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::BeginBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 282 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::BeginBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 282–290

```
284 Объявляет — FMarker Marker(Breadcrumb);
285 Если (Marker)
287   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_SetEventMarker(CommandList, Marker.GetPtr(), Marker.GetSize());
288   Вызывает UE_CLOGF(Result != GFSDK_Aftermath_Result_Success, LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_SetEventMarker failed in BeginBreadcrumb: 0x%08x", Result)
```

<a id="sym-1267681"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::EndBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.cpp, строка 292 · function

```
void UE::RHICore::Nvidia::Aftermath::D3D12::EndBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 292–300

```
294 Объявляет — FMarker Marker(Breadcrumb->GetParent());
295 Если (Marker)
297   Объявляет — GFSDK_Aftermath_Result Result = GFSDK_Aftermath_SetEventMarker(CommandList, Marker.GetPtr(), Marker.GetSize());
298   Вызывает UE_CLOGF(Result != GFSDK_Aftermath_Result_Success, LogD3D12RHI, VeryVerbose, "GFSDK_Aftermath_SetEventMarker failed in EndBreadcrumb: 0x%08x", Result)
```

<a id="sym-1267682"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 27 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::InitializeDevice(ID3D12Device * RootDevice)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267668)

<a id="sym-1267683"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 28 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::CreateShaderAssociations(float TimeLimitSeconds,uint32 FrameLimit)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267673)

<a id="sym-1267684"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::RegisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 30 · prototype

```
FCommandList UE::RHICore::Nvidia::Aftermath::D3D12::RegisterCommandList(ID3D12CommandList * D3DCommandList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267676)

<a id="sym-1267685"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterCommandList

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 31 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterCommandList(FCommandList CommandList)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267677)

<a id="sym-1267686"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::RegisterResource

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 33 · prototype

```
FResource UE::RHICore::Nvidia::Aftermath::D3D12::RegisterResource(ID3D12Resource * D3DResource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267678)

<a id="sym-1267687"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterResource

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 34 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::UnregisterResource(FResource Resource)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267679)

<a id="sym-1267688"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::BeginBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 37 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::BeginBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267680)

<a id="sym-1267689"></a>

## UE::RHICore::Nvidia::Aftermath::D3D12::EndBreadcrumb

Source/Runtime/D3D12RHI/Private/D3D12NvidiaExtensions.h, строка 38 · prototype

```
void UE::RHICore::Nvidia::Aftermath::D3D12::EndBreadcrumb(FCommandList CommandList,FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267681)

<a id="sym-1267690"></a>

## FD3D12_GRAPHICS_PIPELINE_STATE_DESC::PipelineStateStream

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 86 · prototype

```
FD3D12_GRAPHICS_PIPELINE_STATE_STREAM FD3D12_GRAPHICS_PIPELINE_STATE_DESC::PipelineStateStream() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270029)

<a id="sym-1267691"></a>

## FD3D12_GRAPHICS_PIPELINE_STATE_DESC::MeshPipelineStateStream

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 88 · prototype

```
FD3D12_MESH_PIPELINE_STATE_STREAM FD3D12_GRAPHICS_PIPELINE_STATE_DESC::MeshPipelineStateStream() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270030)

<a id="sym-1267692"></a>

## FD3D12LowLevelGraphicsPipelineStateDesc::UsesMeshShaders

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 106 · function

```
bool FD3D12LowLevelGraphicsPipelineStateDesc::UsesMeshShaders() const
```

Результат определяет оператор > для левого операнда Desc.MS.BytecodeLength и правого операнда 0.

AST · строки 106–109

```
108 Возвращает Desc.MS.BytecodeLength > 0
```

<a id="sym-1267693"></a>

## FD3D12LowLevelGraphicsPipelineStateDesc::HasVendorExtensions

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 121 · function

```
bool FD3D12LowLevelGraphicsPipelineStateDesc::HasVendorExtensions() const
```

AST · строки 121–129

```
123 Возвращает ( VSExtensions != nullptr || MSExtensions != nullptr || ASExtensions != nullptr || PSExtensions != nullptr || GSExtensions != nullptr)
```

<a id="sym-1267694"></a>

## FD3D12LowLevelGraphicsPipelineStateDesc::GetName

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 132 · function

```
FString FD3D12LowLevelGraphicsPipelineStateDesc::GetName() const
```

AST · строки 132–132

```
132 Возвращает FString::Printf(TEXT("%llu"), CombinedHash)
```

<a id="sym-1267695"></a>

## FD3D12LowLevelGraphicsPipelineStateDesc::Destroy

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 135 · prototype

```
void FD3D12LowLevelGraphicsPipelineStateDesc::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1267696"></a>

## FD3D12_COMPUTE_PIPELINE_STATE_DESC::PipelineStateStream

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 142 · prototype

```
FD3D12_COMPUTE_PIPELINE_STATE_STREAM FD3D12_COMPUTE_PIPELINE_STATE_DESC::PipelineStateStream() const
```

[Разбор связанной реализации](symbols-1271.md#sym-1270031)

<a id="sym-1267697"></a>

## FD3D12ComputePipelineStateDesc::HasVendorExtensions

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 155 · function

```
bool FD3D12ComputePipelineStateDesc::HasVendorExtensions() const
```

AST · строки 155–155

```
155 Возвращает (Extensions != nullptr)
```

<a id="sym-1267698"></a>

## FD3D12ComputePipelineStateDesc::GetName

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 158 · function

```
FString FD3D12ComputePipelineStateDesc::GetName() const
```

AST · строки 158–158

```
158 Возвращает FString::Printf(TEXT("%llu"), CombinedHash)
```

<a id="sym-1267699"></a>

## FD3D12ComputePipelineStateDesc::Destroy

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 161 · prototype

```
void FD3D12ComputePipelineStateDesc::Destroy()
```

Реализация для этой записи пока не установлена.

<a id="sym-1267700"></a>

## equality_pipeline_state_desc::operator ()

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 183 · function

```
bool equality_pipeline_state_desc::operator ()(const FD3D12LowLevelGraphicsPipelineStateDesc & lhs,const FD3D12LowLevelGraphicsPipelineStateDesc & rhs)
```

AST с фрагментами · строки 183–248

```
186 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.PS.BytecodeLength)
187 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.VS.BytecodeLength)
188 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.MS.BytecodeLength)
189 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.AS.BytecodeLength)
190 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.GS.BytecodeLength)
191 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.NumElements)
192 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.RTFormatArray.NumRenderTargets)
193 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.DSVFormat)
194 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.PrimitiveTopologyType)
195 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.Flags)
196 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.pRootSignature)
197 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS
198   Вызывает PSO_IF_MEMCMP_FAILS_RETURN_FALSE(Desc.BlendState)
200 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO
201   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.SampleMask)
202   Вызывает PSO_IF_MEMCMP_FAILS_RETURN_FALSE(Desc.RasterizerState)
203   Вызывает PSO_IF_MEMCMP_FAILS_RETURN_FALSE(Desc.DepthStencilState)
205 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.IBStripCutValue)
206 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.NodeMask)
207 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.SampleDesc.Count)
208 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.SampleDesc.Quality)
210 Цикл — for (uint32 i = 0; i < lhs.Desc.RTFormatArray.NumRenderTargets; i++)
212   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.RTFormatArray.RTFormats[i])
218 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(VSHash)
219 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(MSHash)
220 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(ASHash)
221 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(PSHash)
222 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(GSHash)
224 Если (lhs.Desc.InputLayout.pInputElementDescs != rhs.Desc.InputLayout.pInputElementDescs && lhs.Desc.InputLayout.NumElements)
227   Цикл — for (uint32 i = 0; i < lhs.Desc.InputLayout.NumElements; i++)
229     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].SemanticIndex)
230     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].Format)
231     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].InputSlot)
232     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].AlignedByteOffset)
233     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].InputSlotClass)
234     Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].InstanceDataStepRate)
235     Вызывает PSO_IF_STRING_COMPARE_FAILS_RETURN_FALSE(Desc.InputLayout.pInputElementDescs[i].SemanticName)
239 Ветка препроцессора — #if PLATFORM_WINDOWS
240   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(VSExtensions)
241   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(MSExtensions)
242   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(ASExtensions)
243   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(PSExtensions)
244   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(GSExtensions)
247 Возвращает true
```

<a id="sym-1267701"></a>

## equality_pipeline_state_desc::operator ()

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 253 · function

```
bool equality_pipeline_state_desc::operator ()(const FD3D12ComputePipelineStateDesc & lhs,const FD3D12ComputePipelineStateDesc & rhs)
```

AST с фрагментами · строки 253–272

```
255 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.CS.BytecodeLength)
256 Ветка препроцессора — #if PLATFORM_WINDOWS
257   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.Flags)
259 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.pRootSignature)
260 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Desc.NodeMask)
265 Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(CSHash)
267 Ветка препроцессора — #if PLATFORM_WINDOWS
268   Вызывает PSO_IF_NOT_EQUAL_RETURN_FALSE(Extensions)
271 Возвращает true
```

<a id="sym-1267702"></a>

## FD3D12PipelineStateWorker::FD3D12PipelineStateWorker

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 282 · prototype

```
FD3D12PipelineStateWorker::FD3D12PipelineStateWorker(FD3D12Adapter * Adapter,const ComputePipelineCreationArgs & InArgs)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267771)

<a id="sym-1267703"></a>

## FD3D12PipelineStateWorker::FD3D12PipelineStateWorker

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 283 · prototype

```
FD3D12PipelineStateWorker::FD3D12PipelineStateWorker(FD3D12Adapter * Adapter,const GraphicsPipelineCreationArgs & InArgs)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267772)

<a id="sym-1267704"></a>

## FD3D12PipelineStateWorker::DoWork

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 285 · prototype

```
void FD3D12PipelineStateWorker::DoWork()
```

[Разбор связанной реализации](symbols-1271.md#sym-1270063)

<a id="sym-1267705"></a>

## FD3D12PipelineStateWorker::GetStatId

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 287 · function

```
TStatId FD3D12PipelineStateWorker::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FD3D12PipelineStateWorker, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 287–287

```
287 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FD3D12PipelineStateWorker, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-1267706"></a>

## FD3D12PipelineState::FD3D12PipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 302 · prototype

```
FD3D12PipelineState::FD3D12PipelineState(FD3D12Adapter * Parent)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267778)

<a id="sym-1267707"></a>

## FD3D12PipelineState::~FD3D12PipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 303 · prototype

```
FD3D12PipelineState::~FD3D12PipelineState()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267779)

<a id="sym-1267708"></a>

## FD3D12PipelineState::Create

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 305 · prototype

```
void FD3D12PipelineState::Create(const ComputePipelineCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270059)

<a id="sym-1267709"></a>

## FD3D12PipelineState::CreateAsync

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 306 · prototype

```
void FD3D12PipelineState::CreateAsync(const ComputePipelineCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270060)

<a id="sym-1267710"></a>

## FD3D12PipelineState::Create

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 309 · prototype

```
void FD3D12PipelineState::Create(const FGraphicsPipelineStateInitializer & Initializer,FD3D12PipelineState * BasePSO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267711"></a>

## FD3D12PipelineState::Create

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 312 · prototype

```
void FD3D12PipelineState::Create(const GraphicsPipelineCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270061)

<a id="sym-1267712"></a>

## FD3D12PipelineState::CreateAsync

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 313 · prototype

```
void FD3D12PipelineState::CreateAsync(const GraphicsPipelineCreationArgs & InCreationArgs)
```

[Разбор связанной реализации](symbols-1271.md#sym-1270062)

<a id="sym-1267713"></a>

## FD3D12PipelineState::IsValid

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 315 · function

```
bool FD3D12PipelineState::IsValid()
```

AST · строки 315–318

```
317 Возвращает (GetPipelineState() != nullptr)
```

<a id="sym-1267714"></a>

## FD3D12PipelineState::GetPipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 320 · function

```
ID3D12PipelineState * FD3D12PipelineState::GetPipelineState()
```

Границы Ctags · строки 320–330

```
322 Если (InitState == PSOInitState::Initialized)
324   Возвращает PipelineState.GetReference()
326 Иначе
328   Возвращает InternalGetPipelineState()
```

<a id="sym-1267715"></a>

## FD3D12PipelineState::GetContextSortKey

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 332 · function

```
uint64 FD3D12PipelineState::GetContextSortKey() const
```

AST · строки 332–335

```
334 Возвращает ContextSortKey
```

<a id="sym-1267716"></a>

## FD3D12PipelineState::SetContextSortKey

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 337 · function

```
void FD3D12PipelineState::SetContextSortKey(uint64 InContextSortKey)
```

Выполняет присваивание ContextSortKey из InContextSortKey. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в ContextSortKey значение InContextSortKey
```

<a id="sym-1267717"></a>

## FD3D12PipelineState::operator =

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 342 · prototype

```
FD3D12PipelineState & FD3D12PipelineState::operator =(const FD3D12PipelineState & other)
```

Явное объявление · строки 342–342

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1267718"></a>

## FD3D12PipelineState::UsePSORefCounting

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 344 · prototype

```
bool FD3D12PipelineState::UsePSORefCounting()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267780)

<a id="sym-1267719"></a>

## FD3D12PipelineState::InternalGetPipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 347 · prototype

```
ID3D12PipelineState * FD3D12PipelineState::InternalGetPipelineState()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267781)

<a id="sym-1267720"></a>

## D3D12ResourceFrameCounter::Set

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 368 · function

```
void D3D12ResourceFrameCounter::Set(uint32_t Frame) const
```

Передаёт управление LastUsedFrame.store с аргументами Frame, std::memory_order::relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 368–371

```
370 Вызывает LastUsedFrame.store(Frame, std::memory_order::relaxed)
```

<a id="sym-1267721"></a>

## D3D12ResourceFrameCounter::Get

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 373 · function

```
uint32 D3D12ResourceFrameCounter::Get() const
```

Возвращает результат LastUsedFrame.load с аргументами std::memory_order::relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 373–376

```
375 Возвращает LastUsedFrame.load(std::memory_order::relaxed)
```

<a id="sym-1267722"></a>

## FD3D12PipelineStateCommonData::FD3D12PipelineStateCommonData

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 384 · prototype

```
FD3D12PipelineStateCommonData::FD3D12PipelineStateCommonData(const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267782)

<a id="sym-1267723"></a>

## FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 395 · prototype

```
FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState()
```

Явное объявление · строки 395–395

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267724"></a>

## FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 396 · prototype

```
FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267783)

<a id="sym-1267725"></a>

## FD3D12GraphicsPipelineState::~FD3D12GraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 397 · prototype

```
FD3D12GraphicsPipelineState::~FD3D12GraphicsPipelineState()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267784)

<a id="sym-1267726"></a>

## FD3D12GraphicsPipelineState::GetVertexShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 399 · function

```
FD3D12VertexShader * FD3D12GraphicsPipelineState::GetVertexShader() const
```

AST · строки 399–399

```
399 Возвращает (FD3D12VertexShader*)PipelineStateInitializer.BoundShaderState.GetVertexShader()
```

<a id="sym-1267727"></a>

## FD3D12GraphicsPipelineState::GetPixelShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 400 · function

```
FD3D12PixelShader * FD3D12GraphicsPipelineState::GetPixelShader() const
```

AST · строки 400–400

```
400 Возвращает (FD3D12PixelShader*)PipelineStateInitializer.BoundShaderState.GetPixelShader()
```

<a id="sym-1267728"></a>

## FD3D12GraphicsPipelineState::GetMeshShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 401 · function

```
FD3D12MeshShader * FD3D12GraphicsPipelineState::GetMeshShader() const
```

AST · строки 401–401

```
401 Возвращает (FD3D12MeshShader*)PipelineStateInitializer.BoundShaderState.GetMeshShader()
```

<a id="sym-1267729"></a>

## FD3D12GraphicsPipelineState::GetAmplificationShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 402 · function

```
FD3D12AmplificationShader * FD3D12GraphicsPipelineState::GetAmplificationShader() const
```

AST · строки 402–402

```
402 Возвращает (FD3D12AmplificationShader*)PipelineStateInitializer.BoundShaderState.GetAmplificationShader()
```

<a id="sym-1267730"></a>

## FD3D12GraphicsPipelineState::GetGeometryShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 403 · function

```
FD3D12GeometryShader * FD3D12GraphicsPipelineState::GetGeometryShader() const
```

AST · строки 403–403

```
403 Возвращает (FD3D12GeometryShader*)PipelineStateInitializer.BoundShaderState.GetGeometryShader()
```

<a id="sym-1267731"></a>

## FD3D12GraphicsPipelineState::GetShader

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 405 · function

```
FRHIGraphicsShader * FD3D12GraphicsPipelineState::GetShader(EShaderFrequency Frequency) const
```

AST · строки 405–416

```
407 Выбор ветви — switch (Frequency)
409   Ветка SF_Vertex
409     Возвращает PipelineStateInitializer.BoundShaderState.GetVertexShader()
410   Ветка SF_Mesh
410     Возвращает PipelineStateInitializer.BoundShaderState.GetMeshShader()
411   Ветка SF_Amplification
411     Возвращает PipelineStateInitializer.BoundShaderState.GetAmplificationShader()
412   Ветка SF_Pixel
412     Возвращает PipelineStateInitializer.BoundShaderState.GetPixelShader()
413   Ветка SF_Geometry
413     Возвращает PipelineStateInitializer.BoundShaderState.GetGeometryShader()
414   Ветка default
414     Возвращает nullptr
```

<a id="sym-1267732"></a>

## FD3D12ComputePipelineState::FD3D12ComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 425 · prototype

```
FD3D12ComputePipelineState::FD3D12ComputePipelineState()
```

Явное объявление · строки 425–425

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267733"></a>

## FD3D12ComputePipelineState::FD3D12ComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 426 · prototype

```
FD3D12ComputePipelineState::FD3D12ComputePipelineState(const FComputePipelineStateInitializer & InInitializer,const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267785)

<a id="sym-1267734"></a>

## FD3D12ComputePipelineState::~FD3D12ComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 427 · prototype

```
FD3D12ComputePipelineState::~FD3D12ComputePipelineState()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267786)

<a id="sym-1267735"></a>

## FInitializerToGPSOMapKey::FInitializerToGPSOMapKey

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 439 · prototype

```
FInitializerToGPSOMapKey::FInitializerToGPSOMapKey()
```

Явное объявление · строки 439–439

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267736"></a>

## FInitializerToGPSOMapKey::FInitializerToGPSOMapKey

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 441 · function

```
FInitializerToGPSOMapKey::FInitializerToGPSOMapKey(const FGraphicsPipelineStateInitializer * InInitializer,uint32 InHash)
```

AST · строки 441–444

```
441 Инициализирует — : Initializer(InInitializer), Hash(InHash)
444 Пустое тело функции.
```

<a id="sym-1267737"></a>

## FInitializerToGPSOMapKey::operator ==

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 446 · function

```
bool FInitializerToGPSOMapKey::operator ==(const FInitializerToGPSOMapKey & Other) const
```

AST · строки 446–449

```
448 Возвращает *Initializer == *Other.Initializer
```

<a id="sym-1267738"></a>

## GetTypeHash

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 452 · function

```
uint32 GetTypeHash(const FInitializerToGPSOMapKey & Key)
```

AST · строки 452–455

```
454 Возвращает Key.Hash
```

<a id="sym-1267739"></a>

## FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::GetSetKey

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 474 · function

```
KeyInitType FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::GetSetKey(ElementInitType Element)
```

AST · строки 474–477

```
476 Возвращает Element.Key
```

<a id="sym-1267740"></a>

## FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::Matches

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 478 · function

```
bool FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 478–482

```
480 Объявляет — equality_pipeline_state_desc<TDesc> equal;
481 Возвращает equal(A, B)
```

<a id="sym-1267741"></a>

## FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::GetKeyHash

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 483 · function

```
uint32 FD3D12PipelineStateCacheBase::TStateCacheKeyFuncs::GetKeyHash(KeyInitType Key)
```

AST · строки 483–486

```
485 Возвращает Key.CombinedHash
```

<a id="sym-1267742"></a>

## FD3D12PipelineStateCacheBase::CleanupPipelineStateCaches

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 509 · prototype

```
void FD3D12PipelineStateCacheBase::CleanupPipelineStateCaches()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267787)

<a id="sym-1267743"></a>

## FD3D12PipelineStateCacheBase::AddToRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 515 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::AddToRuntimeCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,FD3D12PipelineState * PipelineState)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267788)

<a id="sym-1267744"></a>

## FD3D12PipelineStateCacheBase::AddToRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 516 · prototype

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::AddToRuntimeCache(FD3D12ComputeShader * ComputeShader,FD3D12PipelineState * PipelineState)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267795)

<a id="sym-1267745"></a>

## FD3D12PipelineStateCacheBase::FindInLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 519 · prototype

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::FindInLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267789)

<a id="sym-1267746"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 520 · prototype

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267790)

<a id="sym-1267747"></a>

## FD3D12PipelineStateCacheBase::AddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 521 · prototype

```
void FD3D12PipelineStateCacheBase::AddToLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc,FD3D12PipelineState ** OutPipelineState,const FPostCreateGraphicCallback & PostCreateCallback)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267794)

<a id="sym-1267748"></a>

## FD3D12PipelineStateCacheBase::OnPSOCreated

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 522 · prototype

```
void FD3D12PipelineStateCacheBase::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

Явное объявление · строки 522–522

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1267749"></a>

## FD3D12PipelineStateCacheBase::FindInLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 524 · prototype

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::FindInLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267796)

<a id="sym-1267750"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 525 · prototype

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267797)

<a id="sym-1267751"></a>

## FD3D12PipelineStateCacheBase::AddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 526 · prototype

```
void FD3D12PipelineStateCacheBase::AddToLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc,FD3D12PipelineState ** OutPipelineState,const FPostCreateComputeCallback & PostCreateCallback)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267799)

<a id="sym-1267752"></a>

## FD3D12PipelineStateCacheBase::OnPSOCreated

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 527 · prototype

```
void FD3D12PipelineStateCacheBase::OnPSOCreated(FD3D12PipelineState * PipelineState,const FD3D12ComputePipelineStateDesc & Desc)
```

Явное объявление · строки 527–527

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1267753"></a>

## FD3D12PipelineStateCacheBase::FindInLoadedCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 530 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::FindInLoadedCache(const FGraphicsPipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,FD3D12LowLevelGraphicsPipelineStateDesc & OutLowLevelDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267754"></a>

## FD3D12PipelineStateCacheBase::CreateAndAdd

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 531 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::CreateAndAdd(const FGraphicsPipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,const FD3D12LowLevelGraphicsPipelineStateDesc & LowLevelDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1267755"></a>

## FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 534 · prototype

```
void FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache(FD3D12PipelineState * PipelineState,const FGraphicsPipelineStateInitializer & PipelineStateInitializer,const FD3D12RootSignature * RootSignature)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267792)

<a id="sym-1267756"></a>

## FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 535 · prototype

```
void FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache(FD3D12PipelineState * PipelineState,const FD3D12ComputeShader * ComputeShader,const FD3D12RootSignature * RootSignature)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267793)

<a id="sym-1267757"></a>

## FD3D12PipelineStateCacheBase::FindInRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 538 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::FindInRuntimeCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 & OutHash)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267800)

<a id="sym-1267758"></a>

## FD3D12PipelineStateCacheBase::FindInLoadedCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 539 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::FindInLoadedCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,FD3D12LowLevelGraphicsPipelineStateDesc & OutLowLevelDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267801)

<a id="sym-1267759"></a>

## FD3D12PipelineStateCacheBase::CreateAndAdd

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 540 · prototype

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::CreateAndAdd(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,const FD3D12LowLevelGraphicsPipelineStateDesc & LowLevelDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267802)

<a id="sym-1267760"></a>

## FD3D12PipelineStateCacheBase::FindInRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 542 · prototype

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::FindInRuntimeCache(const FD3D12ComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267803)

<a id="sym-1267761"></a>

## FD3D12PipelineStateCacheBase::FindInLoadedCache

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 544 · prototype

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::FindInLoadedCache(const FComputePipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,FD3D12ComputePipelineStateDesc & OutLowLevelDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267804)

<a id="sym-1267762"></a>

## FD3D12PipelineStateCacheBase::CreateAndAdd

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 545 · prototype

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::CreateAndAdd(const FComputePipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,const FD3D12ComputePipelineStateDesc & LowLevelDesc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267805)

<a id="sym-1267763"></a>

## FD3D12PipelineStateCacheBase::HashPSODesc

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 547 · prototype

```
uint64 FD3D12PipelineStateCacheBase::HashPSODesc(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267774)

<a id="sym-1267764"></a>

## FD3D12PipelineStateCacheBase::HashPSODesc

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 548 · prototype

```
uint64 FD3D12PipelineStateCacheBase::HashPSODesc(const FD3D12ComputePipelineStateDesc & Desc)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267775)

<a id="sym-1267765"></a>

## FD3D12PipelineStateCacheBase::HashData

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 550 · prototype

```
uint64 FD3D12PipelineStateCacheBase::HashData(const void * Data,int32 NumBytes)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267773)

<a id="sym-1267766"></a>

## FD3D12PipelineStateCacheBase::FD3D12PipelineStateCacheBase

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 552 · prototype

```
FD3D12PipelineStateCacheBase::FD3D12PipelineStateCacheBase(FD3D12Adapter * InParent)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267776)

<a id="sym-1267767"></a>

## FD3D12PipelineStateCacheBase::~FD3D12PipelineStateCacheBase

Source/Runtime/D3D12RHI/Private/D3D12PipelineState.h, строка 553 · prototype

```
FD3D12PipelineStateCacheBase::~FD3D12PipelineStateCacheBase()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267777)

<a id="sym-1267768"></a>

## TranslateRenderTargetFormats

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 38 · function

```
void TranslateRenderTargetFormats(const FGraphicsPipelineStateInitializer & PsoInit,D3D12_RT_FORMAT_ARRAY & RTFormatArray,DXGI_FORMAT & DSVFormat)
```

AST · строки 38–60

```
43 Записывает в RTFormatArray.NumRenderTargets значение PsoInit.ComputeNumValidRenderTargets()
45 Цикл — for (uint32 RTIdx = 0; RTIdx < PsoInit.RenderTargetsEnabled; ++RTIdx)
47   Вызывает checkSlow(PsoInit.RenderTargetFormats[RTIdx] == PF_Unknown || GPixelFormats[PsoInit.RenderTargetFormats[RTIdx]].Supported)
49   Объявляет — DXGI_FORMAT PlatformFormat = (DXGI_FORMAT)GPixelFormats[PsoInit.RenderTargetFormats[RTIdx]].PlatformFormat;
50   Объявляет — ETextureCreateFlags Flags = PsoInit.RenderTargetFlags[RTIdx];
52   Записывает в RTFormatArray.RTFormats[RTIdx] значение UE::DXGIUtilities::FindShaderResourceFormat(UE::DXGIUtilities::GetPlatformTextureResourceFormat(PlatformFormat, Flags), EnumHasAnyFlags(Flags, ETextureCreateFlags::SRGB))
55 Вызывает checkSlow(PsoInit.DepthStencilTargetFormat == PF_Unknown || GPixelFormats[PsoInit.DepthStencilTargetFormat].Supported)
57 Объявляет — DXGI_FORMAT PlatformFormat = (DXGI_FORMAT)GPixelFormats[PsoInit.DepthStencilTargetFormat].PlatformFormat;
59 Записывает в DSVFormat значение UE::DXGIUtilities::FindDepthStencilFormat(UE::DXGIUtilities::GetPlatformTextureResourceFormat(PlatformFormat, PsoInit.DepthStencilTargetFlag))
```

<a id="sym-1267769"></a>

## GetLowLevelGraphicsPipelineStateDesc

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 62 · function

```
FD3D12LowLevelGraphicsPipelineStateDesc GetLowLevelGraphicsPipelineStateDesc(const FGraphicsPipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature)
```

AST · строки 62–142

```
64 Объявляет — FD3D12LowLevelGraphicsPipelineStateDesc Desc{};
66 Записывает в Desc.pRootSignature значение RootSignature
67 Записывает в Desc.Desc.pRootSignature значение RootSignature->GetRootSignature()
69 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS
70   Записывает в Desc.Desc.BlendState значение Initializer.BlendState ? FD3D12DynamicRHI::ResourceCast(Initializer.BlendState)->Desc : CD3DX12_BLEND_DESC(D3D12_DEFAULT)
72 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO
73   Записывает в Desc.Desc.SampleMask значение 0xFFFFFFFF
74   Записывает в Desc.Desc.RasterizerState значение Initializer.RasterizerState ? FD3D12DynamicRHI::ResourceCast(Initializer.RasterizerState)->Desc : CD3DX12_RASTERIZER_DESC(D3D12_DEFAULT)
75   Записывает в Desc.Desc.DepthStencilState значение Initializer.DepthStencilState ? CD3DX12_DEPTH_STENCIL_DESC1(FD3D12DynamicRHI::ResourceCast(Initializer.DepthStencilState)->Desc) : CD3DX12_DEPTH_STENCIL_DESC1(D3D12_DEFAULT)
78 Записывает в Desc.Desc.PrimitiveTopologyType значение D3D12PrimitiveTypeToTopologyType(TranslatePrimitiveType(Initializer.PrimitiveType))
80 Вызывает TranslateRenderTargetFormats(Initializer, Desc.Desc.RTFormatArray, Desc.Desc.DSVFormat)
82 Записывает в Desc.Desc.SampleDesc.Count значение Initializer.NumSamples
83 Записывает в Desc.Desc.SampleDesc.Quality значение GetMaxMSAAQuality(Initializer.NumSamples)
85 Если (FD3D12VertexDeclaration* InputLayout = (FD3D12VertexDeclaration*) Initializer.BoundShaderState.VertexDeclarationRHI)
87   Записывает в Desc.Desc.InputLayout.NumElements значение InputLayout->VertexElements.Num()
88   Записывает в Desc.Desc.InputLayout.pInputElementDescs значение InputLayout->VertexElements.GetData()
89   Записывает в Desc.InputLayoutHash значение InputLayout->HashNoStrides
92 Операция — #define COPY_SHADER(Initial, Name) \ if (FD3D12##Name##Shader* Shader = (FD3D12##Name##Shader*) Initializer.BoundShaderState.Get##Name##Shader()) \ { \ Desc.Desc.Initial##S = Shader->GetShaderBytecode(); \ Desc.Initial##SHash = Shader->GetBytecodeHash(); \ }
98 Вызывает COPY_SHADER(V, Vertex)
99 Вызывает COPY_SHADER(M, Mesh)
100 Вызывает COPY_SHADER(A, Amplification)
101 Вызывает COPY_SHADER(P, Pixel)
102 Вызывает COPY_SHADER(G, Geometry)
103 Операция — #undef COPY_SHADER
105 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
106   Операция — #define EXT_SHADER(Initial, Name) \ if (FD3D12##Name##Shader* Shader = (FD3D12##Name##Shader*) Initializer.BoundShaderState.Get##Name##Shader()) \ { \ if (Shader->VendorExtensions.Num() > 0) \ { \ Desc.Initial##SExtensions = &Shader->VendorExtensions; \ } \ }
114   Вызывает EXT_SHADER(V, Vertex)
115   Вызывает EXT_SHADER(M, Mesh)
116   Вызывает EXT_SHADER(A, Amplification)
117   Вызывает EXT_SHADER(P, Pixel)
118   Вызывает EXT_SHADER(G, Geometry)
119   Операция — #undef EXT_SHADER
122 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO
124   Записывает в Desc.Desc.DepthStencilState.DepthBoundsTestEnable значение GSupportsDepthBoundsTest && Initializer.bDepthBounds
132 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS
133   Цикл — for (UINT RenderTarget = Desc.Desc.RTFormatArray.NumRenderTargets; RenderTarget < 8; ++RenderTarget)
135     Записывает в Desc.Desc.BlendState.RenderTarget[RenderTarget] значение D3D12_RENDER_TARGET_BLEND_DESC{}
139 Записывает в Desc.bFromPSOFileCache значение Initializer.bFromPSOFileCache
141 Возвращает Desc
```

<a id="sym-1267770"></a>

## GetComputePipelineStateDesc

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 144 · function

```
FD3D12ComputePipelineStateDesc GetComputePipelineStateDesc(const FD3D12ComputeShader * ComputeShader,const FD3D12RootSignature * RootSignature)
```

AST · строки 144–160

```
146 Объявляет — FD3D12ComputePipelineStateDesc Desc{};
148 Записывает в Desc.pRootSignature значение RootSignature
149 Записывает в Desc.Desc.pRootSignature значение RootSignature->GetRootSignature()
150 Записывает в Desc.Desc.CS значение ComputeShader->GetShaderBytecode()
151 Записывает в Desc.CSHash значение ComputeShader->GetBytecodeHash()
152 Ветка препроцессора — #if D3D12RHI_NEEDS_VENDOR_EXTENSIONS
153   Если (ComputeShader->VendorExtensions.Num() > 0)
155     Записывает в Desc.Extensions значение &ComputeShader->VendorExtensions
159 Возвращает Desc
```

<a id="sym-1267771"></a>

## FD3D12PipelineStateWorker::FD3D12PipelineStateWorker

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 162 · function

```
FD3D12PipelineStateWorker::FD3D12PipelineStateWorker(FD3D12Adapter * Adapter,const ComputePipelineCreationArgs & InArgs)
```

AST · строки 162–168

```
163 Инициализирует — : FD3D12AdapterChild(Adapter) , bIsGraphics(false)
166 Записывает в CreationArgs.ComputeArgs значение new ComputePipelineCreationArgs_POD()
167 Вызывает CreationArgs.ComputeArgs->Init(InArgs.Args)
```

<a id="sym-1267772"></a>

## FD3D12PipelineStateWorker::FD3D12PipelineStateWorker

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 170 · function

```
FD3D12PipelineStateWorker::FD3D12PipelineStateWorker(FD3D12Adapter * Adapter,const GraphicsPipelineCreationArgs & InArgs)
```

AST · строки 170–176

```
171 Инициализирует — : FD3D12AdapterChild(Adapter) , bIsGraphics(true)
174 Записывает в CreationArgs.GraphicsArgs значение new GraphicsPipelineCreationArgs_POD()
175 Вызывает CreationArgs.GraphicsArgs->Init(InArgs.Args)
```

<a id="sym-1267773"></a>

## FD3D12PipelineStateCacheBase::HashData

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 180 · function

```
uint64 FD3D12PipelineStateCacheBase::HashData(const void * Data,int32 NumBytes)
```

AST · строки 180–183

```
182 Возвращает CityHash64((const char*) Data, NumBytes)
```

<a id="sym-1267774"></a>

## FD3D12PipelineStateCacheBase::HashPSODesc

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 185 · function

```
uint64 FD3D12PipelineStateCacheBase::HashPSODesc(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

AST · строки 185–268

```
187 Операция — struct GraphicsPSOData { ShaderBytecodeHash VSHash; ShaderBytecodeHash MSHash; ShaderBytecodeHash ASHash; ShaderBytecodeHash GSHash; ShaderBytecodeHash PSHash; uint32 InputLayoutHash; #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS uint8 AlphaToCoverageEnable; uint8 IndependentBlendEnable; #endif // #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS #if !D3D12_USE_DERIVED_PSO uint32 SampleMask; D3D12_RASTERIZER_DESC RasterizerState; D3D12_DEPTH_STENCIL_DESC1 DepthStencilState; #endif // #if !D3D12_USE_DERIVED_PSO D3D12_INDEX_BUFFER_STRIP_CUT_VALUE IBStripCutValue; D3D12_PRIMITIVE_TOPOLOGY_TYPE PrimitiveTopologyType; DXGI_FORMAT DSVFormat; DXGI_SAMPLE_DESC SampleDesc; uint32 NodeMask; D3D12_PIPELINE_STATE_FLAGS Flags; }
215 Операция — struct RenderTargetData { DXGI_FORMAT Format; #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS D3D12_RENDER_TARGET_BLEND_DESC BlendDesc; #endif // #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS }
224 Объявляет — const int32 NumRenderTargets = Desc.Desc.RTFormatArray.NumRenderTargets;
226 Объявляет — const size_t GraphicsPSODataSize = sizeof(GraphicsPSOData);
227 Объявляет — const size_t RenderTargetDataSize = NumRenderTargets * sizeof(RenderTargetData);
228 Объявляет — const size_t TotalDataSize = GraphicsPSODataSize + RenderTargetDataSize;
230 Объявляет — char Data[GraphicsPSODataSize + 8 * sizeof(RenderTargetData)];
231 Вызывает FMemory::Memzero(Data, TotalDataSize)
233 Объявляет — GraphicsPSOData* PSOData = (GraphicsPSOData*) Data;
234 Объявляет — RenderTargetData* RTData = (RenderTargetData*) (Data + GraphicsPSODataSize);
236 Записывает в PSOData->VSHash значение Desc.VSHash
237 Записывает в PSOData->MSHash значение Desc.MSHash
238 Записывает в PSOData->ASHash значение Desc.ASHash
239 Записывает в PSOData->GSHash значение Desc.GSHash
240 Записывает в PSOData->PSHash значение Desc.PSHash
241 Записывает в PSOData->InputLayoutHash значение Desc.InputLayoutHash
243 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS
244   Записывает в PSOData->AlphaToCoverageEnable значение Desc.Desc.BlendState.AlphaToCoverageEnable
245   Записывает в PSOData->IndependentBlendEnable значение Desc.Desc.BlendState.IndependentBlendEnable
247 Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO
248   Записывает в PSOData->SampleMask значение Desc.Desc.SampleMask
249   Записывает в PSOData->RasterizerState значение Desc.Desc.RasterizerState
250   Записывает в PSOData->DepthStencilState значение Desc.Desc.DepthStencilState
252 Записывает в PSOData->IBStripCutValue значение Desc.Desc.IBStripCutValue
253 Записывает в PSOData->PrimitiveTopologyType значение Desc.Desc.PrimitiveTopologyType
254 Записывает в PSOData->DSVFormat значение Desc.Desc.DSVFormat
255 Записывает в PSOData->SampleDesc значение Desc.Desc.SampleDesc
256 Записывает в PSOData->NodeMask значение Desc.Desc.NodeMask
257 Записывает в PSOData->Flags значение Desc.Desc.Flags
259 Цикл — for (int32 RT = 0; RT < NumRenderTargets; RT++)
261   Записывает в RTData[RT].Format значение Desc.Desc.RTFormatArray.RTFormats[RT]
262   Ветка препроцессора — #if !D3D12_USE_DERIVED_PSO || D3D12_USE_DERIVED_PSO_SHADER_EXPORTS
263     Записывает в RTData[RT].BlendDesc значение Desc.Desc.BlendState.RenderTarget[RT]
267 Возвращает HashData(Data, TotalDataSize)
```

<a id="sym-1267775"></a>

## FD3D12PipelineStateCacheBase::HashPSODesc

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 270 · function

```
uint64 FD3D12PipelineStateCacheBase::HashPSODesc(const FD3D12ComputePipelineStateDesc & Desc)
```

AST · строки 270–285

```
272 Операция — struct ComputePSOData { ShaderBytecodeHash CSHash; UINT NodeMask; D3D12_PIPELINE_STATE_FLAGS Flags; }
278 Объявляет — ComputePSOData Data;
279 Вызывает FMemory::Memzero(Data)
280 Записывает в Data.CSHash значение Desc.CSHash
281 Записывает в Data.NodeMask значение Desc.Desc.NodeMask
282 Записывает в Data.Flags значение Desc.Desc.Flags
284 Возвращает HashData(&Data, sizeof(Data))
```

<a id="sym-1267776"></a>

## FD3D12PipelineStateCacheBase::FD3D12PipelineStateCacheBase

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 287 · function

```
FD3D12PipelineStateCacheBase::FD3D12PipelineStateCacheBase(FD3D12Adapter * InParent)
```

AST · строки 287–290

```
288 Инициализирует — : FD3D12AdapterChild(InParent)
289 Пустое тело функции.
```

<a id="sym-1267777"></a>

## FD3D12PipelineStateCacheBase::~FD3D12PipelineStateCacheBase

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 292 · function

```
FD3D12PipelineStateCacheBase::~FD3D12PipelineStateCacheBase()
```

Передаёт управление CleanupPipelineStateCaches без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает CleanupPipelineStateCaches()
```

<a id="sym-1267778"></a>

## FD3D12PipelineState::FD3D12PipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 298 · function

```
FD3D12PipelineState::FD3D12PipelineState(FD3D12Adapter * Parent)
```

AST · строки 298–305

```
299 Инициализирует — : FD3D12AdapterChild(Parent) , FD3D12MultiNodeGPUObject(FRHIGPUMask::All(), FRHIGPUMask::All()) //Create on all, visible on all , Worker(nullptr) , InitState(PSOInitState::Uninitialized)
304 Вызывает INC_DWORD_STAT(STAT_D3D12NumPSOs)
```

<a id="sym-1267779"></a>

## FD3D12PipelineState::~FD3D12PipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 307 · function

```
FD3D12PipelineState::~FD3D12PipelineState()
```

AST · строки 307–324

```
309 Вызывает check(!UsePSORefCounting() || GetRefCount() == 0)
310 Если (Worker)
312   Вызывает Worker->EnsureCompletion(true)
313   Операция — delete Worker
314   Записывает в Worker значение nullptr
317 Если (UsePSORefCounting())
319   Вызывает PipelineState->AddRef()
320   Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(PipelineState)
323 Вызывает DEC_DWORD_STAT(STAT_D3D12NumPSOs)
```

<a id="sym-1267780"></a>

## FD3D12PipelineState::UsePSORefCounting

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 326 · function

```
bool FD3D12PipelineState::UsePSORefCounting()
```

AST · строки 326–335

```
328 Ветка препроцессора — #if D3D12_USE_DERIVED_PSO
329   Возвращает false
330   Ветка препроцессора — #else
331     Объявляет — bool bShouldRefCountForPSOPrecaching = PipelineStateCache::IsPSOPrecachingEnabled() && !GLowLevelCacheKeepPrecachedPSOs;
332     Объявляет — bool bShouldRefCountForUsedPSOs = !GLowLevelCacheKeepUsedPSOs;
333     Возвращает bShouldRefCountForPSOPrecaching || bShouldRefCountForUsedPSOs
```

<a id="sym-1267781"></a>

## FD3D12PipelineState::InternalGetPipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 337 · function

```
ID3D12PipelineState * FD3D12PipelineState::InternalGetPipelineState()
```

AST · строки 337–379

```
341 Объявляет — FRWScopeLock Lock(GetPipelineStateMutex, SLT_Write);
343 Если (Worker)
345   Вызывает check(InitState == PSOInitState::Uninitialized)
347   Вызывает Worker->EnsureCompletion(true)
348   Вызывает check(Worker->IsWorkDone())
350   Записывает в PipelineState значение Worker->GetTask().PSO.GetReference()
353   Операция — delete Worker
354   Записывает в Worker значение nullptr
356   Записывает в InitState значение (PipelineState.GetReference() != nullptr)? PSOInitState::Initialized : PSOInitState::CreationFailed
358 Иначе
361   Если (InitState == PSOInitState::Uninitialized)
363     Объявляет — double StartTime = FPlatformTime::Seconds();
364     Объявляет — double BusyWaitWarningTime = CVarPSOStallWarningThresholdInMs.GetValueOnAnyThread() * 0.001;
365     Цикл с условием — while (InitState == PSOInitState::Uninitialized)
367       Объявляет — const double Time = FPlatformTime::Seconds();
369       Если (Time - StartTime > BusyWaitWarningTime)
371         Вызывает UE_LOGF(LogD3D12RHI, Log, "Waited for PSO creation for %fms", BusyWaitWarningTime * 1000.0)
372         Обновляет BusyWaitWarningTime операцией *= с 2.0
378 Возвращает PipelineState.GetReference()
```

<a id="sym-1267782"></a>

## FD3D12PipelineStateCommonData::FD3D12PipelineStateCommonData

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 381 · function

```
FD3D12PipelineStateCommonData::FD3D12PipelineStateCommonData(const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

AST · строки 381–385

```
382 Инициализирует — : RootSignature(InRootSignature) , PipelineState(InPipelineState)
384 Пустое тело функции.
```

<a id="sym-1267783"></a>

## FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 387 · function

```
FD3D12GraphicsPipelineState::FD3D12GraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer,const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

AST · строки 387–423

```
391 Инициализирует — : FD3D12PipelineStateCommonData(InRootSignature, InPipelineState) , PipelineStateInitializer(Initializer) , StreamStrides(InPlace, 0)
396 Вызывает PipelineStateInitializer.BoundShaderState.AddRefResources()
397 Если (PipelineStateInitializer.BlendState)
399   Вызывает PipelineStateInitializer.BlendState->AddRef()
401 Если (PipelineStateInitializer.RasterizerState)
403   Вызывает PipelineStateInitializer.RasterizerState->AddRef()
405 Если (PipelineStateInitializer.DepthStencilState)
407   Вызывает PipelineStateInitializer.DepthStencilState->AddRef()
410 Если (Initializer.BoundShaderState.VertexDeclarationRHI)
412   Записывает в StreamStrides значение static_cast<FD3D12VertexDeclaration*>(Initializer.BoundShaderState.VertexDeclarationRHI)->StreamStrides
415 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Vertex] значение GetVertexShader() && GetVertexShader()->UsesGlobalUniformBuffer()
416 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Mesh] значение GetMeshShader() && GetMeshShader()->UsesGlobalUniformBuffer()
417 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Amplification] значение GetAmplificationShader() && GetAmplificationShader()->UsesGlobalUniformBuffer()
418 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Pixel] значение GetPixelShader() && GetPixelShader()->UsesGlobalUniformBuffer()
419 Записывает в bShaderNeedsGlobalConstantBuffer[SF_Geometry] значение GetGeometryShader() && GetGeometryShader()->UsesGlobalUniformBuffer()
422 Вызывает SetSortKey(InPipelineState->GetContextSortKey())
```

<a id="sym-1267784"></a>

## FD3D12GraphicsPipelineState::~FD3D12GraphicsPipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 425 · function

```
FD3D12GraphicsPipelineState::~FD3D12GraphicsPipelineState()
```

AST · строки 425–467

```
431 Ветка препроцессора — #if D3D12_USE_DERIVED_PSO
432   Операция — delete PipelineState
433   Записывает в PipelineState значение nullptr
434   Ветка препроцессора — #else
435     Если (FD3D12PipelineState::UsePSORefCounting() && PipelineState != nullptr)
437       Объявляет — uint32 RefCount = PipelineState->Release();
438       Вызывает check(RefCount > 0)
441       Объявляет — bool bRemovePrecachedPSO = PipelineStateInitializer.bPSOPrecache && !GLowLevelCacheKeepPrecachedPSOs;
442       Объявляет — bool bRemoveUsedPSO = !PipelineStateInitializer.bPSOPrecache && !GLowLevelCacheKeepUsedPSOs;
443       Если (RefCount == 1 && (bRemoveUsedPSO || bRemovePrecachedPSO))
445         Объявляет — FD3D12DynamicRHI* D3D12RHI = FD3D12DynamicRHI::GetD3DRHI();
446         Объявляет — FD3D12PipelineStateCache& PSOCache = D3D12RHI->GetAdapter().GetPSOCache();
448         Вызывает PSOCache.RemoveFromLowLevelCache(PipelineState, PipelineStateInitializer, RootSignature)
454 Вызывает PipelineStateInitializer.BoundShaderState.ReleaseResources()
455 Если (PipelineStateInitializer.BlendState)
457   Вызывает PipelineStateInitializer.BlendState->Release()
459 Если (PipelineStateInitializer.RasterizerState)
461   Вызывает PipelineStateInitializer.RasterizerState->Release()
463 Если (PipelineStateInitializer.DepthStencilState)
465   Вызывает PipelineStateInitializer.DepthStencilState->Release()
```

<a id="sym-1267785"></a>

## FD3D12ComputePipelineState::FD3D12ComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 469 · function

```
FD3D12ComputePipelineState::FD3D12ComputePipelineState(const FComputePipelineStateInitializer & InInitializer,const FD3D12RootSignature * InRootSignature,FD3D12PipelineState * InPipelineState)
```

AST · строки 469–476

```
470 Инициализирует — : FRHIComputePipelineState(InInitializer.ComputeShader) , FD3D12PipelineStateCommonData(InRootSignature, InPipelineState)
473 Объявляет — FD3D12ComputeShader* D3D12ComputeShader = static_cast<FD3D12ComputeShader*>(InInitializer.ComputeShader);
474 Записывает в bShaderNeedsGlobalConstantBuffer значение D3D12ComputeShader && D3D12ComputeShader->UsesGlobalUniformBuffer()
475 Записывает в bPSOPrecache значение InInitializer.bPSOPrecache
```

<a id="sym-1267786"></a>

## FD3D12ComputePipelineState::~FD3D12ComputePipelineState

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 478 · function

```
FD3D12ComputePipelineState::~FD3D12ComputePipelineState()
```

AST · строки 478–497

```
483 Если (FD3D12PipelineState::UsePSORefCounting() && PipelineState != nullptr)
485   Объявляет — uint32 RefCount = PipelineState->Release();
486   Вызывает check(RefCount > 0)
487   Объявляет — bool bRemovePrecachedPSO = bPSOPrecache && !GLowLevelCacheKeepPrecachedPSOs;
488   Объявляет — bool bRemoveUsedPSO = !bPSOPrecache && !GLowLevelCacheKeepUsedPSOs;
489   Если (RefCount == 1 && (bRemoveUsedPSO || bRemovePrecachedPSO))
491     Объявляет — FD3D12DynamicRHI* D3D12RHI = FD3D12DynamicRHI::GetD3DRHI();
492     Объявляет — FD3D12PipelineStateCache& PSOCache = D3D12RHI->GetAdapter().GetPSOCache();
494     Вызывает PSOCache.RemoveFromLowLevelCache(PipelineState, static_cast<FD3D12ComputeShader*>(GetComputeShader()), RootSignature)
```

<a id="sym-1267787"></a>

## FD3D12PipelineStateCacheBase::CleanupPipelineStateCaches

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 499 · function

```
void FD3D12PipelineStateCacheBase::CleanupPipelineStateCaches()
```

AST · строки 499–565

```
501 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
505   Объявляет — FRWScopeLock Lock(InitializerToGraphicsPipelineMapMutex, FRWScopeLockType::SLT_Write);
506   Перебор — for (auto Pair : InitializerToGraphicsPipelineMap)
508     Объявляет — FD3D12GraphicsPipelineState* GraphicsPipelineState = Pair.Value;
509     Вызывает ensure(GIsRHIInitialized || (!GIsRHIInitialized && GraphicsPipelineState->GetRefCount() == 1))
510     Вызывает GraphicsPipelineState->Release()
512   Вызывает InitializerToGraphicsPipelineMap.Reset()
516   Объявляет — FRWScopeLock Lock(ComputeShaderToComputePipelineMapMutex, FRWScopeLockType::SLT_Write);
517   Перебор — for (auto Pair : ComputeShaderToComputePipelineMap)
519     Объявляет — FD3D12ComputePipelineState* ComputePipelineState = Pair.Value;
520     Вызывает ensure(GIsRHIInitialized || (!GIsRHIInitialized && ComputePipelineState->GetRefCount() == 1))
521     Вызывает ComputePipelineState->Release()
523   Вызывает ComputeShaderToComputePipelineMap.Reset()
527 Объявляет — FRWScopeLock Lock(LowLevelGraphicsPipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
528 Цикл — for (auto Iter = LowLevelGraphicsPipelineStateCache.CreateConstIterator(); Iter; ++Iter)
530   Объявляет — const FD3D12PipelineState* const PipelineState = Iter.Value();
531   Если (FD3D12PipelineState::UsePSORefCounting())
533     Если (PipelineState)
535       Вызывает PipelineState->Release()
538   Иначе
540     Операция — delete PipelineState
543 Вызывает LowLevelGraphicsPipelineStateCache.Empty()
547 Объявляет — FRWScopeLock Lock(ComputePipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
548 Цикл — for (auto Iter = ComputePipelineStateCache.CreateConstIterator(); Iter; ++Iter)
550   Объявляет — const FD3D12PipelineState* const PipelineState = Iter.Value();
551   Если (FD3D12PipelineState::UsePSORefCounting())
553     Если (PipelineState)
555       Вызывает PipelineState->Release()
558   Иначе
560     Операция — delete PipelineState
563 Вызывает ComputePipelineStateCache.Empty()
```

<a id="sym-1267788"></a>

## FD3D12PipelineStateCacheBase::AddToRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 568 · function

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::AddToRuntimeCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,FD3D12PipelineState * PipelineState)
```

AST · строки 568–585

```
572 Объявляет — FD3D12GraphicsPipelineState* const GraphicsPipelineState = new FD3D12GraphicsPipelineState(Initializer, RootSignature, PipelineState);
573 Вызывает GraphicsPipelineState->AddRef()
575 Вызывает check(GraphicsPipelineState && InitializerHash != 0)
576 Вызывает check(GraphicsPipelineState->PipelineState != nullptr)
579 Объявляет — FRWScopeLock Lock(InitializerToGraphicsPipelineMapMutex, FRWScopeLockType::SLT_Write);
580 Вызывает InitializerToGraphicsPipelineMap.Add(FInitializerToGPSOMapKey(&GraphicsPipelineState->PipelineStateInitializer, InitializerHash), GraphicsPipelineState)
583 Вызывает INC_DWORD_STAT(STAT_PSOGraphicsNumHighlevelCacheEntries)
584 Возвращает GraphicsPipelineState
```

<a id="sym-1267789"></a>

## FD3D12PipelineStateCacheBase::FindInLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 588 · function

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::FindInLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

AST · строки 588–609

```
590 Вызывает check(Desc.CombinedHash != 0)
593 Объявляет — FRWScopeLock Lock(LowLevelGraphicsPipelineStateCacheMutex, FRWScopeLockType::SLT_ReadOnly);
594 Объявляет — FD3D12PipelineState** Found = LowLevelGraphicsPipelineStateCache.Find(Desc);
595 Если (Found)
597   Вызывает INC_DWORD_STAT(STAT_PSOGraphicsLowlevelCacheHit)
598   Если (FD3D12PipelineState::UsePSORefCounting())
600     Объявляет — const uint32 Refs = (*Found)->AddRef();
601     Вызывает checkSlow(Refs >= 2)
603   Возвращает *Found
607 Вызывает INC_DWORD_STAT(STAT_PSOGraphicsLowlevelCacheMiss)
608 Возвращает nullptr
```

<a id="sym-1267790"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 611 · function

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc)
```

AST · строки 611–621

```
614 Объявляет — FD3D12PipelineState* PipelineState = nullptr;
615 Вызывает AddToLowLevelCache(Desc, &PipelineState, [this](FD3D12PipelineState** PipelineState, const FD3D12LowLevelGraphicsPipelineStateDesc& Desc) { OnPSOCreated(*PipelineState, Desc); })
620 Возвращает PipelineState
```

<a id="sym-1267791"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache::__anonf0bcc3780102

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 616 · function

```
FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache::__anonf0bcc3780102(FD3D12PipelineState** PipelineState, const FD3D12LowLevelGraphicsPipelineStateDesc& Desc)
```

Лямбда AST · строки 616–618

```
615 Захват лямбды — [this]
617 Вызывает OnPSOCreated(*PipelineState, Desc)
```

<a id="sym-1267792"></a>

## FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 623 · function

```
void FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache(FD3D12PipelineState * PipelineState,const FGraphicsPipelineStateInitializer & PipelineStateInitializer,const FD3D12RootSignature * RootSignature)
```

AST · строки 623–647

```
625 Если (!FD3D12PipelineState::UsePSORefCounting())
627   Вызывает checkNoEntry()
628   Завершает вызов без значения
631 Объявляет — FRWScopeLock Lock(LowLevelGraphicsPipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
633 Если (PipelineState->Release() == 0)
635   Объявляет — FD3D12LowLevelGraphicsPipelineStateDesc LowLevelDesc = GetLowLevelGraphicsPipelineStateDesc(PipelineStateInitializer, RootSignature);
636   Записывает в LowLevelDesc.Desc.NodeMask значение FRHIGPUMask::All().GetNative()
637   Записывает в LowLevelDesc.CombinedHash значение FD3D12PipelineStateCacheBase::HashPSODesc(LowLevelDesc)
638   Объявляет — int32 ElementsRemoved = LowLevelGraphicsPipelineStateCache.Remove(LowLevelDesc);
639   Вызывает ensure(ElementsRemoved == 1)
641 Иначе
644   Объявляет — const uint32 Refs = PipelineState->AddRef();
645   Вызывает checkSlow(Refs >= 2)
```

<a id="sym-1267793"></a>

## FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 649 · function

```
void FD3D12PipelineStateCacheBase::RemoveFromLowLevelCache(FD3D12PipelineState * PipelineState,const FD3D12ComputeShader * ComputeShader,const FD3D12RootSignature * RootSignature)
```

AST · строки 649–673

```
651 Если (!FD3D12PipelineState::UsePSORefCounting())
653   Вызывает checkNoEntry()
654   Завершает вызов без значения
657 Объявляет — FRWScopeLock Lock(ComputePipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
659 Если (PipelineState->Release() == 0)
661   Объявляет — FD3D12ComputePipelineStateDesc LowLevelDesc = GetComputePipelineStateDesc(ComputeShader, RootSignature);
662   Записывает в LowLevelDesc.Desc.NodeMask значение FRHIGPUMask::All().GetNative()
663   Записывает в LowLevelDesc.CombinedHash значение FD3D12PipelineStateCacheBase::HashPSODesc(LowLevelDesc)
664   Объявляет — int32 ElementsRemoved = ComputePipelineStateCache.Remove(LowLevelDesc);
665   Вызывает ensure(ElementsRemoved == 1)
667 Иначе
670   Объявляет — const uint32 Refs = PipelineState->AddRef();
671   Вызывает checkSlow(Refs >= 2)
```

<a id="sym-1267794"></a>

## FD3D12PipelineStateCacheBase::AddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 675 · function

```
void FD3D12PipelineStateCacheBase::AddToLowLevelCache(const FD3D12LowLevelGraphicsPipelineStateDesc & Desc,FD3D12PipelineState ** OutPipelineState,const FPostCreateGraphicCallback & PostCreateCallback)
```

AST · строки 675–719

```
677 Вызывает check(Desc.CombinedHash != 0)
682 Объявляет — FRWScopeLock Lock(LowLevelGraphicsPipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
683 Объявляет — FD3D12PipelineState** const PipelineState = LowLevelGraphicsPipelineStateCache.Find(Desc);
684 Если (PipelineState)
687   Записывает в *OutPipelineState значение *PipelineState
688   Если (FD3D12PipelineState::UsePSORefCounting())
690     Вызывает (*OutPipelineState)->AddRef()
692   Завершает вызов без значения
697 Вызывает INC_DWORD_STAT(STAT_PSOGraphicsNumLowlevelCacheEntries)
698 Объявляет — FD3D12PipelineState* NewPipelineState = new FD3D12PipelineState(GetParentAdapter());
699 Вызывает LowLevelGraphicsPipelineStateCache.Add(Desc, NewPipelineState)
702 Если (FD3D12PipelineState::UsePSORefCounting())
704   Вызывает NewPipelineState->AddRef()
707 Записывает в *OutPipelineState значение NewPipelineState
710 Если (FD3D12PipelineState::UsePSORefCounting())
712   Вызывает (*OutPipelineState)->AddRef()
718 Вызывает PostCreateCallback(OutPipelineState, Desc)
```

<a id="sym-1267795"></a>

## FD3D12PipelineStateCacheBase::AddToRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 722 · function

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::AddToRuntimeCache(FD3D12ComputeShader * ComputeShader,FD3D12PipelineState * PipelineState)
```

AST · строки 722–739

```
726 Объявляет — FD3D12ComputePipelineState* const ComputePipelineState = new FD3D12ComputePipelineState(ComputeShader, PipelineState);
727 Вызывает ComputePipelineState->AddRef()
729 Вызывает check(ComputePipelineState && ComputeShader != nullptr)
730 Вызывает check(ComputePipelineState->PipelineState != nullptr)
733 Объявляет — FRWScopeLock Lock(ComputeShaderToComputePipelineMapMutex, FRWScopeLockType::SLT_Write);
734 Вызывает ComputeShaderToComputePipelineMap.Add(ComputeShader, ComputePipelineState)
737 Вызывает INC_DWORD_STAT(STAT_PSOComputeNumHighlevelCacheEntries)
738 Возвращает ComputePipelineState
```

<a id="sym-1267796"></a>

## FD3D12PipelineStateCacheBase::FindInLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 742 · function

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::FindInLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc)
```

AST · строки 742–763

```
744 Вызывает check(Desc.CombinedHash != 0)
747 Объявляет — FRWScopeLock Lock(ComputePipelineStateCacheMutex, FRWScopeLockType::SLT_ReadOnly);
748 Объявляет — FD3D12PipelineState** Found = ComputePipelineStateCache.Find(Desc);
749 Если (Found)
751   Вызывает INC_DWORD_STAT(STAT_PSOComputeLowlevelCacheHit)
752   Если (FD3D12PipelineState::UsePSORefCounting())
754     Объявляет — const uint32 Refs = (*Found)->AddRef();
755     Вызывает checkSlow(Refs >= 2)
757   Возвращает *Found
761 Вызывает INC_DWORD_STAT(STAT_PSOComputeLowlevelCacheMiss)
762 Возвращает nullptr
```

<a id="sym-1267797"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 765 · function

```
FD3D12PipelineState * FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc)
```

AST · строки 765–776

```
768 Объявляет — FD3D12PipelineState* PipelineState = nullptr;
770 Вызывает AddToLowLevelCache(Desc, &PipelineState, [&](FD3D12PipelineState* PipelineState, const FD3D12ComputePipelineStateDesc& Desc) { OnPSOCreated(PipelineState, Desc); })
775 Возвращает PipelineState
```

<a id="sym-1267798"></a>

## FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache::__anonf0bcc3780202

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 771 · function

```
FD3D12PipelineStateCacheBase::CreateAndAddToLowLevelCache::__anonf0bcc3780202(FD3D12PipelineState* PipelineState, const FD3D12ComputePipelineStateDesc& Desc)
```

Лямбда AST · строки 771–773

```
770 Захват лямбды — [&]
772 Вызывает OnPSOCreated(PipelineState, Desc)
```

<a id="sym-1267799"></a>

## FD3D12PipelineStateCacheBase::AddToLowLevelCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 778 · function

```
void FD3D12PipelineStateCacheBase::AddToLowLevelCache(const FD3D12ComputePipelineStateDesc & Desc,FD3D12PipelineState ** OutPipelineState,const FPostCreateComputeCallback & PostCreateCallback)
```

AST · строки 778–821

```
780 Вызывает check(Desc.CombinedHash != 0)
785 Объявляет — FRWScopeLock Lock(ComputePipelineStateCacheMutex, FRWScopeLockType::SLT_Write);
786 Объявляет — FD3D12PipelineState** const PipelineState = ComputePipelineStateCache.Find(Desc);
787 Если (PipelineState)
790   Записывает в *OutPipelineState значение *PipelineState
791   Если (FD3D12PipelineState::UsePSORefCounting())
793     Вызывает (*OutPipelineState)->AddRef()
795   Завершает вызов без значения
800 Вызывает INC_DWORD_STAT(STAT_PSOComputeNumLowlevelCacheEntries)
801 Объявляет — FD3D12PipelineState* NewPipelineState = new FD3D12PipelineState(GetParentAdapter());
802 Вызывает ComputePipelineStateCache.Add(Desc, NewPipelineState)
805 Если (FD3D12PipelineState::UsePSORefCounting())
807   Вызывает NewPipelineState->AddRef()
810 Записывает в *OutPipelineState значение NewPipelineState
813 Если (FD3D12PipelineState::UsePSORefCounting())
815   Вызывает (*OutPipelineState)->AddRef()
820 Вызывает PostCreateCallback(*OutPipelineState, Desc)
```

<a id="sym-1267800"></a>

## FD3D12PipelineStateCacheBase::FindInRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 824 · function

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::FindInRuntimeCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 & OutHash)
```

AST · строки 824–840

```
826 Записывает в OutHash значение HashData(&Initializer, sizeof(Initializer))
829 Объявляет — FRWScopeLock Lock(InitializerToGraphicsPipelineMapMutex, FRWScopeLockType::SLT_ReadOnly);
830 Объявляет — FD3D12GraphicsPipelineState** GraphicsPipelineState = InitializerToGraphicsPipelineMap.Find(FInitializerToGPSOMapKey(&Initializer, OutHash));
831 Если (GraphicsPipelineState)
833   Вызывает INC_DWORD_STAT(STAT_PSOGraphicsHighlevelCacheHit)
834   Возвращает *GraphicsPipelineState
838 Вызывает INC_DWORD_STAT(STAT_PSOGraphicsHighlevelCacheMiss)
839 Возвращает nullptr
```

<a id="sym-1267801"></a>

## FD3D12PipelineStateCacheBase::FindInLoadedCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 843 · function

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::FindInLoadedCache(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,FD3D12LowLevelGraphicsPipelineStateDesc & OutLowLevelDesc)
```

AST · строки 843–877

```
852 Записывает в OutLowLevelDesc значение GetLowLevelGraphicsPipelineStateDesc(Initializer, RootSignature)
853 Записывает в OutLowLevelDesc.Desc.NodeMask значение FRHIGPUMask::All().GetNative()
855 Записывает в OutLowLevelDesc.CombinedHash значение FD3D12PipelineStateCacheBase::HashPSODesc(OutLowLevelDesc)
858 Объявляет — FD3D12PipelineState* PipelineState = FindInLowLevelCache(OutLowLevelDesc);
859 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
860   Если (PipelineState)
863     Возвращает AddToRuntimeCache(Initializer, InitializerHash, RootSignature, PipelineState)
868   Возвращает nullptr
869   Ветка препроцессора — #else
870     Если (PipelineState && PipelineState->IsValid())
872       Возвращает new FD3D12GraphicsPipelineState(Initializer, RootSignature, PipelineState)
875     Возвращает nullptr
```

<a id="sym-1267802"></a>

## FD3D12PipelineStateCacheBase::CreateAndAdd

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 879 · function

```
FD3D12GraphicsPipelineState * FD3D12PipelineStateCacheBase::CreateAndAdd(const FGraphicsPipelineStateInitializer & Initializer,uint32 InitializerHash,const FD3D12RootSignature * RootSignature,const FD3D12LowLevelGraphicsPipelineStateDesc & LowLevelDesc)
```

AST · строки 879–904

```
887 Объявляет — FD3D12PipelineState* const PipelineState = CreateAndAddToLowLevelCache(LowLevelDesc);
888 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
889   Если (PipelineState == nullptr)
891     Возвращает nullptr
895   Возвращает AddToRuntimeCache(Initializer, InitializerHash, RootSignature, PipelineState)
896   Ветка препроцессора — #else
897     Если (PipelineState && PipelineState->IsValid())
899       Возвращает new FD3D12GraphicsPipelineState(Initializer, RootSignature, PipelineState)
902     Возвращает nullptr
```

<a id="sym-1267803"></a>

## FD3D12PipelineStateCacheBase::FindInRuntimeCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 907 · function

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::FindInRuntimeCache(const FD3D12ComputeShader * ComputeShader)
```

AST · строки 907–921

```
910 Объявляет — FRWScopeLock Lock(ComputeShaderToComputePipelineMapMutex, FRWScopeLockType::SLT_ReadOnly);
911 Объявляет — FD3D12ComputePipelineState** ComputePipelineState = ComputeShaderToComputePipelineMap.Find(ComputeShader);
912 Если (ComputePipelineState)
914   Вызывает INC_DWORD_STAT(STAT_PSOComputeHighlevelCacheHit)
915   Возвращает *ComputePipelineState
919 Вызывает INC_DWORD_STAT(STAT_PSOComputeHighlevelCacheMiss)
920 Возвращает nullptr
```

<a id="sym-1267804"></a>

## FD3D12PipelineStateCacheBase::FindInLoadedCache

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 924 · function

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::FindInLoadedCache(const FComputePipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,FD3D12ComputePipelineStateDesc & OutLowLevelDesc)
```

AST · строки 924–951

```
927 Записывает в OutLowLevelDesc значение GetComputePipelineStateDesc(static_cast<FD3D12ComputeShader*>(Initializer.ComputeShader), RootSignature)
928 Записывает в OutLowLevelDesc.Desc.NodeMask значение FRHIGPUMask::All().GetNative()
929 Записывает в OutLowLevelDesc.CombinedHash значение FD3D12PipelineStateCacheBase::HashPSODesc(OutLowLevelDesc)
932 Объявляет — FD3D12PipelineState* PipelineState = FindInLowLevelCache(OutLowLevelDesc);
933 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
934   Если (PipelineState)
937     Возвращает AddToRuntimeCache(ComputeShader, PipelineState)
942   Возвращает nullptr
943   Ветка препроцессора — #else
944     Если (PipelineState && PipelineState->IsValid())
946       Возвращает new FD3D12ComputePipelineState(Initializer, RootSignature, PipelineState)
949     Возвращает nullptr
```

<a id="sym-1267805"></a>

## FD3D12PipelineStateCacheBase::CreateAndAdd

Source/Runtime/D3D12RHI/Private/D3D12Pipelinestate.cpp, строка 953 · function

```
FD3D12ComputePipelineState * FD3D12PipelineStateCacheBase::CreateAndAdd(const FComputePipelineStateInitializer & Initializer,const FD3D12RootSignature * RootSignature,const FD3D12ComputePipelineStateDesc & LowLevelDesc)
```

AST · строки 953–967

```
955 Объявляет — FD3D12PipelineState* const PipelineState = CreateAndAddToLowLevelCache(LowLevelDesc);
956 Ветка препроцессора — #if D3D12RHI_USE_HIGH_LEVEL_PSO_CACHE
958   Возвращает AddToRuntimeCache(ComputeShader, PipelineState)
959   Ветка препроцессора — #else
960     Если (PipelineState && PipelineState->IsValid())
962       Возвращает new FD3D12ComputePipelineState(Initializer, RootSignature, PipelineState)
965     Возвращает nullptr
```

<a id="sym-1267806"></a>

## LLM_DECLARE_TAG

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 7 · prototype

```
LLM_DECLARE_TAG(D3D12AllocatorUnused)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-1267807"></a>

## FD3D12MemoryPool::FD3D12MemoryPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 13 · function

```
FD3D12MemoryPool::FD3D12MemoryPool(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & InName,EResourceAllocationStrategy InAllocationStrategy,int16 InPoolIndex,uint64 InPoolSize,uint32 InPoolAlignment,ERHIPoolResourceTypes InSupportedResourceTypes,EFreeListOrder InFreeListOrder,HeapId InTraceParentHeapId)
```

AST · строки 13–37

```
26 Инициализирует — : FRHIMemoryPool(InPoolIndex, InPoolSize, InPoolAlignment, InSupportedResourceTypes, InFreeListOrder) , FD3D12DeviceChild(ParentDevice) , FD3D12MultiNodeGPUObject(ParentDevice->GetGPUMask(), VisibleNodes) , InitConfig(InInitConfig) , Name(InName) , AllocationStrategy(InAllocationStrategy) , LastUsedFrameFence(0)
34 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
35   Записывает в TraceHeapId значение MemoryTrace_HeapSpec(InTraceParentHeapId, AllocationStrategy == EResourceAllocationStrategy::kPlacedResource ? TEXT("D3D12MemoryPool (PlacedResource)") : TEXT("D3D12MemoryPool (ManualSubAllocation)"))
```

<a id="sym-1267808"></a>

## FD3D12MemoryPool::~FD3D12MemoryPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 40 · function

```
FD3D12MemoryPool::~FD3D12MemoryPool()
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1267809"></a>

## FD3D12MemoryPool::Init

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 45 · function

```
void FD3D12MemoryPool::Init()
```

AST · строки 45–164

```
47 Если (PoolSize == 0)
49   Завершает вызов без значения
52 Объявляет — FD3D12Device* Device = GetParentDevice();
53 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
55 Если (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
58   Вызывает check(PoolAlignment == D3D12_SMALL_RESOURCE_PLACEMENT_ALIGNMENT || PoolAlignment == D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT)
60   Объявляет — D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InitConfig.HeapType);
61   Записывает в HeapProps.CreationNodeMask значение GetGPUMask().GetNative()
62   Записывает в HeapProps.VisibleNodeMask значение GetVisibilityMask().GetNative()
64   Объявляет — D3D12_HEAP_DESC Desc = {};
65   Записывает в Desc.SizeInBytes значение PoolSize
66   Записывает в Desc.Properties значение HeapProps
67   Записывает в Desc.Alignment значение 0
68   Записывает в Desc.Flags значение InitConfig.HeapFlags
72   Если (Adapter->IsTrackingAllAllocations())
74     Записывает в Desc.Flags значение D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES
77   Если (Adapter->IsHeapNotZeroedSupported())
79     Обновляет Desc.Flags операцией |= с FD3D12_HEAP_FLAG_CREATE_NOT_ZEROED
82   Вызывает CA_SUPPRESS(6286)
83   Объявляет — const bool bShouldTrackResource = (GNumExplicitGPUsForRendering == 1) || IsGPUOnly(HeapProps.Type);
85   Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
86     Если (!GD3D12StartResourceResident && bShouldTrackResource)
88       Обновляет Desc.Flags операцией |= с D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
92   Объявляет — ID3D12Heap* Heap = nullptr;
94   Вызывает LLM_PLATFORM_SCOPE(ELLMTag::GraphicsPlatform)
96   Ветка препроцессора — #if PLATFORM_WINDOWS
98     Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
99     Ветка препроцессора — #else
100       Вызывает LLM_SCOPE_BYTAG(D3D12AllocatorUnused)
102   Вызывает VERIFYD3D12RESULT(Adapter->GetD3DDevice()->CreateHeap(&Desc, IID_PPV_ARGS(&Heap)))
105   Записывает в BackingHeap значение new FD3D12Heap(GetParentDevice(), GetVisibilityMask(), TraceHeapId)
106   Вызывает BackingHeap->SetHeap(Heap, TEXT("PoolAllocator Heap"))
108   Если (bShouldTrackResource)
110     Вызывает BackingHeap->BeginTrackingResidency(Desc.SizeInBytes)
113 Иначе
116   Ветка препроцессора — #if PLATFORM_WINDOWS
117     Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
118     Ветка препроцессора — #else
119       Вызывает LLM_SCOPE_BYTAG(D3D12AllocatorUnused)
121   Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InitConfig.HeapType, GetGPUMask().GetNative(), GetVisibilityMask().GetNative());
122   Вызывает VERIFYD3D12RESULT(Adapter->CreateBuffer( HeapProps, GetGPUMask(), InitConfig.InitialD3D12Access, ED3D12ResourceStateMode::SingleState, InitConfig.InitialD3D12Access, PoolSize, BackingResource.GetInitReference(), TEXT("Resource PoolAllocator Underlying Buffer"), InitConfig.ResourceFlags))
133   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
134     Вызывает MemoryTrace_MarkAllocAsHeap(BackingResource->GetGPUVirtualAddress(), TraceHeapId)
138   Если (IsCPUAccessible(InitConfig.HeapType))
140     Вызывает BackingResource->Map()
144 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
146   Если (IsGPUOnly(InitConfig.HeapType) && EnumHasAnyFlags(InitConfig.InitialD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite))
149     Перебор — for (uint32 GPUIndex : GetGPUMask())
151       Объявляет — ID3D12Pageable* HeapResource = AllocationStrategy == EResourceAllocationStrategy::kPlacedResource ? BackingHeap->GetHeap() : BackingResource->GetPageable();
154       Объявляет — const D3D12_RESIDENCY_PRIORITY HeapPriority = D3D12_RESIDENCY_PRIORITY_HIGH;
155       Вызывает Adapter->SetResidencyPriority(HeapResource, HeapPriority, GPUIndex, PoolSize)
160 Ветка препроцессора — #if PLATFORM_WINDOWS
161   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, int64(PoolSize), ELLMTracker::Platform, ELLMAllocType::System)
163 Вызывает FRHIMemoryPool::Init()
```

<a id="sym-1267810"></a>

## FD3D12MemoryPool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 167 · function

```
void FD3D12MemoryPool::Destroy()
```

AST · строки 167–184

```
169 Ветка препроцессора — #if PLATFORM_WINDOWS
170   Вызывает LLM_SCOPED_PAUSE_TRACKING_FOR_TRACKER(ELLMTracker::Default, ELLMAllocType::System)
173 Вызывает FRHIMemoryPool::Destroy()
175 Если (BackingResource)
177   Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
178     Вызывает MemoryTrace_UnmarkAllocAsHeap(BackingResource->GetGPUVirtualAddress(), TraceHeapId)
179     Вызывает MemoryTrace_Free(BackingResource->GetGPUVirtualAddress(), EMemoryTraceRootHeap::VideoMemory)
181   Вызывает ensure(BackingResource->GetRefCount() == 1 || GNumExplicitGPUsForRendering > 1)
182   Записывает в BackingResource значение nullptr
```

<a id="sym-1267811"></a>

## FD3D12PoolAllocator::GetResourceAllocatorInitConfig

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 192 · function

```
FD3D12ResourceInitConfig FD3D12PoolAllocator::GetResourceAllocatorInitConfig(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage)
```

AST с фрагментами · строки 192–229

```
194 Объявляет — FD3D12ResourceInitConfig InitConfig;
195 Записывает в InitConfig.HeapType значение InHeapType
196 Записывает в InitConfig.ResourceFlags значение InResourceFlags
198 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
200   Если (EnumHasAnyFlags(InBufferUsage, BUF_AccelerationStructure))
203     Вызывает check(InBufferUsage == BUF_AccelerationStructure)
204     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::BVHRead | ED3D12Access::BVHWrite
206   Фрагмент с неоднозначным синтаксисом — else
208 Если (InitConfig.HeapType == D3D12_HEAP_TYPE_READBACK)
210   Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::CopyDest
212 Иначе
212   Если (EnumHasAnyFlags(InBufferUsage, BUF_UnorderedAccess))
214     Вызывает check(InResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS)
215     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::UAVMask
217   Иначе
219     Записывает в InitConfig.InitialD3D12Access значение ED3D12Access::GenericRead
222 Записывает в InitConfig.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS
223 Если (EnumHasAnyFlags(InBufferUsage, BUF_DrawIndirect))
225   Обновляет InitConfig.HeapFlags операцией |= с D3D12RHI_HEAP_FLAG_ALLOW_INDIRECT_BUFFERS
228 Возвращает InitConfig
```

<a id="sym-1267812"></a>

## FD3D12PoolAllocator::GetResourceAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 231 · function

```
EResourceAllocationStrategy FD3D12PoolAllocator::GetResourceAllocationStrategy(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

AST · строки 231–247

```
233 Если (Alignment > kD3D12ManualSubAllocationAlignment)
235   Возвращает EResourceAllocationStrategy::kPlacedResource
239 Объявляет — ED3D12ResourceStateMode ResourceStateMode = InResourceStateMode;
240 Если (ResourceStateMode == ED3D12ResourceStateMode::Default)
242   Записывает в ResourceStateMode значение (InResourceFlags & D3D12_RESOURCE_FLAG_ALLOW_UNORDERED_ACCESS) ? ED3D12ResourceStateMode::MultiState : ED3D12ResourceStateMode::SingleState
246 Возвращает (ResourceStateMode == ED3D12ResourceStateMode::MultiState) ? EResourceAllocationStrategy::kPlacedResource : EResourceAllocationStrategy::kManualSubAllocation
```

<a id="sym-1267813"></a>

## FD3D12PoolAllocator::FD3D12PoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 250 · function

```
FD3D12PoolAllocator::FD3D12PoolAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & InName,EResourceAllocationStrategy InAllocationStrategy,uint64 InDefaultPoolSize,uint32 InPoolAlignment,uint32 InMaxAllocationSize,FRHIMemoryPool::EFreeListOrder InFreeListOrder,bool bInDefragEnabled,HeapId InTraceParentHeapId,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

AST · строки 250–262

```
251 Инициализирует — : FRHIPoolAllocator(InDefaultPoolSize, InPoolAlignment, InMaxAllocationSize, InFreeListOrder, bInDefragEnabled, InPoolAllocationStrategy, InOverFlowPoolsCount), FD3D12DeviceChild(ParentDevice), FD3D12MultiNodeGPUObject(ParentDevice->GetGPUMask(), VisibleNodes), InitConfig(InInitConfig), Name(InName), AllocationStrategy(InAllocationStrategy)
259 Ветка препроцессора — #if UE_MEMORY_TRACE_ENABLED
260   Записывает в TraceHeapId значение MemoryTrace_HeapSpec(InTraceParentHeapId, *Name)
```

<a id="sym-1267814"></a>

## FD3D12PoolAllocator::~FD3D12PoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 265 · function

```
FD3D12PoolAllocator::~FD3D12PoolAllocator()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает Destroy()
```

<a id="sym-1267815"></a>

## FD3D12PoolAllocator::SupportsAllocation

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 271 · function

```
bool FD3D12PoolAllocator::SupportsAllocation(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment) const
```

AST · строки 271–293

```
273 Ветка препроцессора — #if WITH_MGPU
275   Если (EnumHasAnyFlags(InBufferUsage, EBufferUsageFlags::NNE) && VisibilityMask != FRHIGPUMask::GPU0())
277     Возвращает false
281 Объявляет — FD3D12ResourceInitConfig InInitConfig = GetResourceAllocatorInitConfig(InHeapType, InResourceFlags, InBufferUsage);
282 Объявляет — EResourceAllocationStrategy InAllocationStrategy = GetResourceAllocationStrategy(InResourceFlags, InResourceStateMode, Alignment);
285 Если (InAllocationStrategy == EResourceAllocationStrategy::kPlacedResource && AllocationStrategy == InAllocationStrategy)
287   Возвращает (InitConfig.HeapType == InInitConfig.HeapType && InitConfig.HeapFlags == InInitConfig.HeapFlags)
289 Иначе
291   Возвращает (InitConfig == InInitConfig && AllocationStrategy == InAllocationStrategy)
```

<a id="sym-1267816"></a>

## FD3D12PoolAllocator::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 296 · function

```
void FD3D12PoolAllocator::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,uint32 InAllocationAlignment,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 296–342

```
306 Ветка препроцессора — #if DO_CHECK
308   Если (InHeapType == D3D12_HEAP_TYPE_READBACK)
310     Вызывает check(InCreateD3D12Access == ED3D12Access::CopyDest)
312   Иначе
312     Если (InHeapType == D3D12_HEAP_TYPE_UPLOAD)
314       Вызывает check(InCreateD3D12Access == ED3D12Access::GenericRead)
316     Иначе
316       Если (InBufferUsage == BUF_UnorderedAccess && InResourceStateMode == ED3D12ResourceStateMode::SingleState)
318         Вызывает check(InCreateD3D12Access == ED3D12Access::UAVMask)
320   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
321     Вложенное определение — else if (EnumHasAnyFlags(InBufferUsage, BUF_AccelerationStructure))
330 Вызывает AllocateResource( GetParentDevice()->GetGPUIndex(), InHeapType, InDesc, InDesc.Width, InAllocationAlignment, InCreateD3D12Access, InResourceStateMode, InCreateD3D12Access, nullptr, InName, ResourceLocation)
```

<a id="sym-1267817"></a>

## FD3D12PoolAllocator::AllocateResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 345 · function

```
void FD3D12PoolAllocator::AllocateResource(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,uint64 InSize,uint32 InAllocationAlignment,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

AST · строки 345–564

```
358 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(D3D12RHI::AllocatePoolResource)
361 Вызывает ResourceLocation.Clear()
362 Если (InSize == 0)
364   Завершает вызов без значения
367 Объявляет — FD3D12Device* Device = GetParentDevice();
368 Объявляет — FD3D12Adapter* Adapter = Device->GetParentAdapter();
370 Вызывает check(GPUIndex == Device->GetGPUIndex())
372 Объявляет — const bool bSharedResource = EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS);
374 Объявляет — bool bPoolResource = InSize <= MaxAllocationSize && !bSharedResource;
375 Объявляет — bool bPlacedResource = bPoolResource && (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource);
376 Если (bPlacedResource)
380   Если (InAllocationAlignment > PoolAlignment || InDesc.Alignment > PoolAlignment)
382     Записывает в bPoolResource значение false
383     Записывает в bPlacedResource значение false
387 Если (bPoolResource)
389   Объявляет — uint32 AllocationAlignment = InAllocationAlignment;
392   Если (bPlacedResource)
396     Записывает в AllocationAlignment значение PoolAlignment
398   Иначе
401     Вызывает check(InDesc.Flags == InitConfig.ResourceFlags)
405   Объявляет — ERHIPoolResourceTypes AllocationResourceType;
406   Если (InDesc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
408     Записывает в AllocationResourceType значение ERHIPoolResourceTypes::Buffers
410   Иначе
410     Если (EnumHasAnyFlags(InDesc.Flags, D3D12_RESOURCE_FLAG_ALLOW_RENDER_TARGET | D3D12_RESOURCE_FLAG_ALLOW_DEPTH_STENCIL))
412       Записывает в AllocationResourceType значение ERHIPoolResourceTypes::RTDSTextures
414     Иначе
416       Записывает в AllocationResourceType значение ERHIPoolResourceTypes::NonRTDSTextures
420   Объявляет — FRHIPoolAllocationData& AllocationData = ResourceLocation.GetPoolAllocatorPrivateData().PoolData;
421   Вызывает verify(TryAllocateInternal(InSize, AllocationAlignment, AllocationResourceType, AllocationData))
424   Вызывает ResourceLocation.SetType(FD3D12ResourceLocation::ResourceLocationType::eSubAllocation)
425   Вызывает ResourceLocation.SetPoolAllocator(this)
426   Вызывает ResourceLocation.SetSize(InSize)
428   Вызывает AllocationData.SetOwner(&ResourceLocation)
430   Если (AllocationStrategy == EResourceAllocationStrategy::kManualSubAllocation)
432     Объявляет — FD3D12Resource* BackingResource = GetBackingResource(ResourceLocation);
434     Вызывает ResourceLocation.SetOffsetFromBaseOfResource(AllocationData.GetOffset())
435     Вызывает ResourceLocation.SetResource(BackingResource)
436     Вызывает ResourceLocation.SetGPUVirtualAddress(BackingResource->GetGPUVirtualAddress() + AllocationData.GetOffset())
438     Если (IsCPUAccessible(InitConfig.HeapType))
440       Вызывает ResourceLocation.SetMappedBaseAddress((uint8*)BackingResource->GetResourceBaseAddress() + AllocationData.GetOffset())
443   Иначе
445     Вызывает check(ResourceLocation.GetResource() == nullptr)
447     Объявляет — FD3D12ResourceDesc Desc = InDesc;
448     Записывает в Desc.Alignment значение AllocationAlignment
450     Объявляет — FD3D12Resource* NewResource = CreatePlacedResource( AllocationData, Desc, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InClearValue, InName);
460     Вызывает ResourceLocation.SetResource(NewResource)
461     Вызывает ResourceLocation.SetGPUVirtualAddress(NewResource->GetGPUVirtualAddress())
464   Вызывает UpdateAllocationTracking(ResourceLocation, EAllocationType::Allocate)
466 Иначе
468   Объявляет — FD3D12Resource* NewResource = nullptr;
469   Объявляет — const D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES(InHeapType, GetGPUMask().GetNative(), GetVisibilityMask().GetNative());
472   Если (Adapter->IsTrackingAllAllocations() && (InDesc.Dimension != D3D12_RESOURCE_DIMENSION_BUFFER) && !bSharedResource)
474     Объявляет — D3D12_HEAP_DESC HeapDesc = {};
475     Записывает в HeapDesc.SizeInBytes значение FMath::Max((uint64)D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT, InSize)
476     Записывает в HeapDesc.Properties значение HeapProps
477     Записывает в HeapDesc.Alignment значение InDesc.SampleDesc.Count > 1 ? D3D12_DEFAULT_MSAA_RESOURCE_PLACEMENT_ALIGNMENT : 0
478     Записывает в HeapDesc.Flags значение D3D12_HEAP_FLAG_ALLOW_ALL_BUFFERS_AND_TEXTURES
479     Если (Adapter->IsHeapNotZeroedSupported())
481       Обновляет HeapDesc.Flags операцией |= с FD3D12_HEAP_FLAG_CREATE_NOT_ZEROED
484     Если (InDesc.Flags & D3D12_RESOURCE_FLAG_ALLOW_SIMULTANEOUS_ACCESS)
486       Обновляет HeapDesc.Flags операцией |= с D3D12_HEAP_FLAG_SHARED
489     Вызывает CA_SUPPRESS(6286)
490     Объявляет — const bool bShouldTrackResource = (GNumExplicitGPUsForRendering == 1) || IsGPUOnly(HeapProps.Type);
492     Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
493       Если (!GD3D12StartResourceResident && bShouldTrackResource)
495         Обновляет HeapDesc.Flags операцией |= с D3D12_HEAP_FLAG_CREATE_NOT_RESIDENT
499     Объявляет — ID3D12Heap* Heap = nullptr;
500     Вызывает VERIFYD3D12RESULT(Adapter->GetD3DDevice()->CreateHeap(&HeapDesc, IID_PPV_ARGS(&Heap)))
501     Объявляет — TRefCountPtr<FD3D12Heap> BackingHeap = new FD3D12Heap(GetParentDevice(), GetVisibilityMask(), TraceHeapId);
502     Объявляет — bool bTrack = false;
503     Вызывает BackingHeap->SetHeap(Heap, InName, bTrack)
505     Если (bShouldTrackResource)
507       Вызывает BackingHeap->BeginTrackingResidency(HeapDesc.SizeInBytes)
510     Вызывает VERIFYD3D12RESULT( Adapter->CreatePlacedResource( InDesc, BackingHeap, 0, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InClearValue, &NewResource, InName))
522   Иначе
525     Объявляет — const ED3D12Access DefaultAccess = (InResourceStateMode == ED3D12ResourceStateMode::Default) ? ED3D12Access::Unknown : InDefaultD3D12Access;
531     Объявляет — FD3D12ResourceDesc Desc = InDesc;
532     Если (InDesc.Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
534       Записывает в Desc.Alignment значение D3D12_DEFAULT_RESOURCE_PLACEMENT_ALIGNMENT
537     Вызывает VERIFYD3D12RESULT( Adapter->CreateCommittedResource( Desc, GetGPUMask(), HeapProps, InInitialD3D12Access, InResourceStateMode, DefaultAccess, InClearValue, &NewResource, InName, false))
551   Вызывает ResourceLocation.AsStandAlone(NewResource, InSize)
554 Ветка препроцессора — #if D3D12_RHI_RAYTRACING
557   Если (EnumHasAnyFlags(InInitialD3D12Access, ED3D12Access::BVHRead | ED3D12Access::BVHWrite) && ResourceLocation.GetAllocatorType() != FD3D12ResourceLocation::AT_Pool)
560     Объявляет — ID3D12Pageable* HeapResource = ResourceLocation.GetResource()->GetPageable();
561     Вызывает Adapter->SetResidencyPriority(HeapResource, D3D12_RESIDENCY_PRIORITY_HIGH, GPUIndex, InSize)
```

<a id="sym-1267818"></a>

## FD3D12PoolAllocator::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 567 · function

```
FD3D12Resource * FD3D12PoolAllocator::CreatePlacedResource(const FRHIPoolAllocationData & InAllocationData,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName)
```

AST · строки 567–592

```
576 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
577 Объявляет — FD3D12HeapAndOffset HeapAndOffset = GetBackingHeapAndAllocationOffsetInBytes(InAllocationData);
579 Объявляет — FD3D12Resource* NewResource = nullptr;
580 Вызывает VERIFYD3D12RESULT( Adapter->CreatePlacedResource( InDesc, HeapAndOffset.Heap, HeapAndOffset.Offset, InInitialD3D12Access, InResourceStateMode, InDefaultD3D12Access, InClearValue, &NewResource, InName))
591 Возвращает NewResource
```

<a id="sym-1267819"></a>

## FD3D12PoolAllocator::DeallocateResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 595 · function

```
void FD3D12PoolAllocator::DeallocateResource(FD3D12ResourceLocation & ResourceLocation,bool bDefragFree)
```

AST · строки 595–667

```
597 Вызывает check(IsOwner(ResourceLocation))
599 Вызывает UpdateAllocationTracking(ResourceLocation, bDefragFree ? EAllocationType::DefragFree : EAllocationType::Free)
601 Объявляет — FScopeLock Lock(&CS);
604 Объявляет — FRHIPoolAllocationData& AllocationData = ResourceLocation.GetPoolAllocatorPrivateData().PoolData;
605 Вызывает check(AllocationData.IsAllocated())
610 Если (AllocationData.IsLocked())
612   Перебор — for (FrameFencedAllocationData& Operation : FrameFencedOperations)
614     Если (Operation.AllocationData == &AllocationData)
616       Вызывает check(Operation.Operation == FrameFencedAllocationData::EOperation::Unlock)
617       Записывает в Operation.Operation значение FrameFencedAllocationData::EOperation::Nop
618       Записывает в Operation.AllocationData значение nullptr
619       Выходит из ближайшего цикла или switch — break;
624   Перебор — for (FD3D12VRAMCopyOperation& CopyOperation : PendingCopyOps)
626     Если (CopyOperation.SrcResource == ResourceLocation.GetResource() || CopyOperation.DstResource == ResourceLocation.GetResource())
629       Записывает в CopyOperation.SrcResource значение nullptr
630       Записывает в CopyOperation.DstResource значение nullptr
631       Выходит из ближайшего цикла или switch — break;
636 Объявляет — int16 PoolIndex = AllocationData.GetPoolIndex();
637 Объявляет — FRHIPoolAllocationData* ReleasedAllocationData = (AllocationDataPool.Num() > 0) ? AllocationDataPool.Pop(EAllowShrinking::No) : new FRHIPoolAllocationData();
638 Объявляет — bool bLocked = true;
639 Вызывает ReleasedAllocationData->MoveFrom(AllocationData, bLocked)
642 Вызывает ResourceLocation.ClearAllocator()
645 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
646 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
648 Объявляет — FrameFencedAllocationData& DeleteRequest = FrameFencedOperations.Emplace_GetRef();
649 Записывает в DeleteRequest.Operation значение FrameFencedAllocationData::EOperation::Deallocate
650 Записывает в DeleteRequest.FrameFence значение FrameFence.GetNextFenceToSignal()
651 Записывает в DeleteRequest.AllocationData значение ReleasedAllocationData
653 Обновляет PendingDeleteRequestSize операцией += с DeleteRequest.AllocationData->GetSize()
656 Вызывает ((FD3D12MemoryPool*)Pools[PoolIndex])->UpdateLastUsedFrameFence(DeleteRequest.FrameFence)
659 Если (ResourceLocation.GetResource()->IsPlacedResource())
661   Записывает в DeleteRequest.PlacedResource значение ResourceLocation.GetResource()
663 Иначе
665   Записывает в DeleteRequest.PlacedResource значение nullptr
```

<a id="sym-1267820"></a>

## FD3D12PoolAllocator::CreateNewPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 670 · function

```
FRHIMemoryPool * FD3D12PoolAllocator::CreateNewPool(int16 InPoolIndex,uint32 InMinimumAllocationSize,ERHIPoolResourceTypes InAllocationResourceType)
```

AST · строки 670–687

```
672 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FD3D12PoolAllocator::CreateNewPool)
676 Объявляет — uint32 PoolSize = DefaultPoolSize;
677 Если (InMinimumAllocationSize > PoolSize)
679   Вызывает check(InMinimumAllocationSize <= MaxAllocationSize)
680   Записывает в PoolSize значение FMath::Min(FMath::RoundUpToPowerOfTwo(InMinimumAllocationSize), (uint32)MaxAllocationSize)
683 Объявляет — FD3D12MemoryPool* NewPool = new FD3D12MemoryPool(GetParentDevice(), GetVisibilityMask(), InitConfig, Name, AllocationStrategy, InPoolIndex, PoolSize, PoolAlignment, InAllocationResourceType, FreeListOrder, TraceHeapId);
685 Вызывает NewPool->Init()
686 Возвращает NewPool
```

<a id="sym-1267821"></a>

## FD3D12PoolAllocator::HandleDefragRequest

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 690 · function

```
bool FD3D12PoolAllocator::HandleDefragRequest(FRHIContextArray const & Contexts,FRHIPoolAllocationData * InSourceBlock,FRHIPoolAllocationData & InTmpTargetBlock)
```

AST · строки 690–777

```
693 Объявляет — FD3D12ResourceLocation* Owner = (FD3D12ResourceLocation*)InSourceBlock->GetOwner();
694 Объявляет — uint64 CurrentOffset = Owner->GetOffsetFromBaseOfResource();
695 Объявляет — FD3D12Resource* CurrentResource = Owner->GetResource();
697 Объявляет — ED3D12Access SrcD3D12Access = ED3D12Access::Unknown;
698 Если (CurrentResource->RequiresResourceStateTracking())
701   Объявляет — FD3D12Texture* CurrentResourceRHITexture = nullptr;
702   Если (Owner->Owner)
704     Если (CurrentResource->GetDesc().Dimension == D3D12_RESOURCE_DIMENSION_BUFFER)
706       Объявляет — FD3D12Buffer* CurrentResourceRHIBuffer = (FD3D12Buffer*)Owner->Owner;
707       Записывает в SrcD3D12Access значение ConvertToD3D12Access(CurrentResourceRHIBuffer->GetTrackedAccess_Unsafe())
709     Иначе
711       Записывает в CurrentResourceRHITexture значение (FD3D12Texture*)Owner->Owner
712       Записывает в SrcD3D12Access значение ConvertToD3D12Access(CurrentResourceRHITexture->GetTrackedAccess_Unsafe())
716   Вызывает check(SrcD3D12Access != ED3D12Access::Unknown)
718 Иначе
721   Вызывает check(SrcD3D12Access == ED3D12Access::Unknown)
725 Объявляет — bool bDefragFree = true;
726 Вызывает DeallocateResource(*Owner, bDefragFree)
729 Объявляет — bool bLocked = true;
730 Вызывает InSourceBlock->MoveFrom(InTmpTargetBlock, bLocked)
731 Вызывает InSourceBlock->SetOwner(Owner)
732 Вызывает Owner->SetPoolAllocator(this)
735 Объявляет — ED3D12Access DstD3D12Access = ED3D12Access::Unknown;
736 Вызывает Owner->OnAllocationMoved(Contexts, InSourceBlock, DstD3D12Access)
738 Вызывает check(IsValidAccess(DstD3D12Access))
739 Если (!Owner->GetResource()->RequiresResourceStateTracking())
742   Записывает в DstD3D12Access значение ED3D12Access::Unknown
746 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
747 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
749 Объявляет — FrameFencedAllocationData& UnlockRequest = FrameFencedOperations.Emplace_GetRef();
750 Записывает в UnlockRequest.Operation значение FrameFencedAllocationData::EOperation::Unlock
751 Записывает в UnlockRequest.FrameFence значение FrameFence.GetNextFenceToSignal()
752 Записывает в UnlockRequest.AllocationData значение InSourceBlock
755 Объявляет — FD3D12VRAMCopyOperation CopyOp = { .SrcResource = CurrentResource, .SrcResourcED3D12Access = SrcD3D12Access, .SrcOffset = static_cast<uint32>(CurrentOffset), .DstResource = Owner->GetResource(), .DstResourcED3D12Access = DstD3D12Access, .DstOffset = static_cast<uint32>(Owner->GetOffsetFromBaseOfResource()), .Size = InSourceBlock->GetSize(), .CopyType = (AllocationStrategy == EResourceAllocationStrategy::kManualSubAllocation) ? FD3D12VRAMCopyOperation::ECopyType::BufferRegion : FD3D12VRAMCopyOperation::ECopyType::Resource, };
768 Вызывает check(CopyOp.SrcResource != nullptr)
769 Вызывает check(CopyOp.DstResource != nullptr)
770 Вызывает PendingCopyOps.Add(MoveTemp(CopyOp))
772 Вызывает UpdateAllocationTracking(*Owner, EAllocationType::Allocate)
776 Возвращает true
```

<a id="sym-1267822"></a>

## FD3D12PoolAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 780 · function

```
void FD3D12PoolAllocator::CleanUpAllocations(uint64 InFrameLag,bool bForceFree)
```

AST · строки 780–863

```
782 Объявляет — FScopeLock Lock(&CS);
784 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
785 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
787 Объявляет — uint32 PopCount = 0;
788 Цикл — for (int32 i = 0; i < FrameFencedOperations.Num(); i++)
790   Объявляет — FrameFencedAllocationData& Operation = FrameFencedOperations[i];
791   Если (bForceFree || FrameFence.IsFenceComplete(Operation.FrameFence, /* bUpdateCachedFenceValue */ false))
793     Выбор ветви — switch (Operation.Operation)
795       Ветка FrameFencedAllocationData::EOperation::Deallocate
798         Вызывает check(PendingDeleteRequestSize >= Operation.AllocationData->GetSize())
799         Обновляет PendingDeleteRequestSize операцией -= с Operation.AllocationData->GetSize()
801         Вызывает DeallocateInternal(*Operation.AllocationData)
802         Вызывает Operation.AllocationData->Reset()
803         Вызывает AllocationDataPool.Add(Operation.AllocationData)
806         Если (AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
809           Вызывает check(Operation.PlacedResource != nullptr)
810           Вызывает Operation.PlacedResource->Release()
811           Записывает в Operation.PlacedResource значение nullptr
813         Иначе
815           Вызывает check(Operation.PlacedResource == nullptr)
817         Выходит из ближайшего цикла или switch — break;
819       Ветка FrameFencedAllocationData::EOperation::Unlock
821         Вызывает Operation.AllocationData->Unlock()
822         Выходит из ближайшего цикла или switch — break;
824       Ветка FrameFencedAllocationData::EOperation::Nop
826         Выходит из ближайшего цикла или switch — break;
828       Ветка default
828         Вызывает check(false)
831     Записывает в PopCount значение i + 1
833   Иначе
835     Выходит из ближайшего цикла или switch — break;
839 Если (PopCount)
842   Вызывает FrameFencedOperations.RemoveAt(0, PopCount, EAllowShrinking::No)
846 Объявляет — const uint64 CompletedFence = FrameFence.GetCompletedFenceValue(/* bUpdateCachedFenceValue */ true);
847 Цикл — for (int32 PoolIndex = 0; PoolIndex < Pools.Num(); ++PoolIndex)
849   Объявляет — FD3D12MemoryPool* MemoryPool = (FD3D12MemoryPool*) Pools[PoolIndex];
850   Если (MemoryPool != nullptr && MemoryPool->IsEmpty() && (bForceFree || (MemoryPool->GetLastUsedFrameFence() + InFrameLag <= CompletedFence)))
852     Ветка препроцессора — #if PLATFORM_WINDOWS
853       Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - int64(MemoryPool->GetPoolSize()), ELLMTracker::Platform, ELLMAllocType::System)
855     Вызывает MemoryPool->Destroy()
856     Операция — delete(MemoryPool)
857     Записывает в Pools[PoolIndex] значение nullptr
862 Вызывает SortPools()
```

<a id="sym-1267823"></a>

## FD3D12PoolAllocator::TransferOwnership

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 866 · function

```
void FD3D12PoolAllocator::TransferOwnership(FD3D12ResourceLocation & InSource,FD3D12ResourceLocation & InDest)
```

AST · строки 866–900

```
868 Объявляет — FScopeLock Lock(&CS);
870 Вызывает check(IsOwner(InSource))
873 Вызывает FMemory::Memmove(&InDest, &InSource, sizeof(FD3D12ResourceLocation))
875 Объявляет — FRHIPoolAllocationData& SourcePoolData = InSource.GetPoolAllocatorPrivateData().PoolData;
876 Объявляет — FRHIPoolAllocationData& DestinationPoolData = InDest.GetPoolAllocatorPrivateData().PoolData;
880 Если (SourcePoolData.IsLocked())
882   Объявляет — bool bFound = false;
883   Перебор — for (FrameFencedAllocationData& Operation : FrameFencedOperations)
885     Если (Operation.AllocationData == &SourcePoolData)
887       Вызывает check(Operation.Operation == FrameFencedAllocationData::EOperation::Unlock)
888       Записывает в Operation.AllocationData значение &DestinationPoolData
889       Записывает в bFound значение true
890       Выходит из ближайшего цикла или switch — break;
893   Вызывает check(bFound)
897 Объявляет — bool bLocked = SourcePoolData.IsLocked();
898 Вызывает DestinationPoolData.MoveFrom(InSource.GetPoolAllocatorPrivateData().PoolData, bLocked)
899 Вызывает DestinationPoolData.SetOwner(&InDest)
```

<a id="sym-1267824"></a>

## FD3D12PoolAllocator::GetBackingResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 902 · function

```
FD3D12Resource * FD3D12PoolAllocator::GetBackingResource(FD3D12ResourceLocation & InResourceLocation) const
```

AST · строки 902–907

```
904 Вызывает check(IsOwner(InResourceLocation))
905 Объявляет — FRHIPoolAllocationData& AllocationData = InResourceLocation.GetPoolAllocatorPrivateData().PoolData;
906 Возвращает ((FD3D12MemoryPool*)Pools[AllocationData.GetPoolIndex()])->GetBackingResource()
```

<a id="sym-1267825"></a>

## FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 910 · function

```
FD3D12HeapAndOffset FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes(FD3D12ResourceLocation & InResourceLocation) const
```

AST · строки 910–915

```
912 Вызывает check(IsOwner(InResourceLocation))
914 Возвращает GetBackingHeapAndAllocationOffsetInBytes(InResourceLocation.GetPoolAllocatorPrivateData().PoolData)
```

<a id="sym-1267826"></a>

## FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 918 · function

```
FD3D12HeapAndOffset FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes(const FRHIPoolAllocationData & InAllocationData) const
```

AST · строки 918–924

```
920 Объявляет — FD3D12HeapAndOffset HeapAndOffset;
921 Записывает в HeapAndOffset.Heap значение ((FD3D12MemoryPool*)Pools[InAllocationData.GetPoolIndex()])->GetBackingHeap()
922 Записывает в HeapAndOffset.Offset значение uint64(AlignDown(InAllocationData.GetOffset(), PoolAlignment))
923 Возвращает HeapAndOffset
```

<a id="sym-1267827"></a>

## FD3D12PoolAllocator::UpdateAllocationTracking

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 927 · function

```
void FD3D12PoolAllocator::UpdateAllocationTracking(FD3D12ResourceLocation & InAllocation,EAllocationType InAllocationType)
```

AST · строки 927–976

```
929 Ветка препроцессора — #if TRACK_RESOURCE_ALLOCATIONS
930   Вызывает check(IsOwner(InAllocation))
931   Объявляет — FRHIPoolAllocationData& AllocationData = InAllocation.GetPoolAllocatorPrivateData().PoolData;
932   Вызывает check(AllocationData.IsAllocated())
933   Объявляет — uint64 AllocationSize = AllocationData.GetSize();
936   Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
937   Если (InitConfig.HeapType == D3D12_HEAP_TYPE_DEFAULT && AllocationStrategy == EResourceAllocationStrategy::kPlacedResource && Adapter->IsTrackingAllAllocations())
939     Если (InAllocationType == EAllocationType::Allocate)
941       Объявляет — bool bCollectCallstack = false;
942       Вызывает Adapter->TrackAllocationData(&InAllocation, AllocationSize, bCollectCallstack)
944     Иначе
946       Объявляет — bool bDefragFree = InAllocationType == EAllocationType::DefragFree;
947       Вызывает Adapter->ReleaseTrackedAllocationData(&InAllocation, bDefragFree)
952 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
954   Объявляет — int64 AllocSize = int64(InAllocation.GetPoolAllocatorPrivateData().PoolData.GetSize());
956   Если (InAllocationType == EAllocationType::Allocate)
958     Ветка препроцессора — #if PLATFORM_WINDOWS
959       Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - AllocSize, ELLMTracker::Platform, ELLMAllocType::System)
960       Ветка препроцессора — #else
961         Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, InAllocation.GetAddressForLLMTracking(), AllocSize))
962         Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, 0 - AllocSize, ELLMTracker::Default, ELLMAllocType::System)
965   Иначе
967     Ветка препроцессора — #if PLATFORM_WINDOWS
968       Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, AllocSize, ELLMTracker::Platform, ELLMAllocType::System)
969       Ветка препроцессора — #else
970         Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, InAllocation.GetAddressForLLMTracking()))
971         Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT_BYTAG(D3D12AllocatorUnused, AllocSize, ELLMTracker::Default, ELLMAllocType::System)
```

<a id="sym-1267828"></a>

## FD3D12PoolAllocator::FlushPendingCopyOps

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.cpp, строка 979 · function

```
void FD3D12PoolAllocator::FlushPendingCopyOps(FD3D12CommandContext & InCommandContext)
```

AST с фрагментами · строки 979–1075

```
981 Объявляет — FScopeLock Lock(&CS);
985 Объявляет — FD3D12Adapter* Adapter = GetParentDevice()->GetParentAdapter();
986 Объявляет — FD3D12ManualFence& FrameFence = Adapter->GetFrameFence();
988 Перебор — for (FD3D12VRAMCopyOperation& CopyOperation : PendingCopyOps)
991   Если (CopyOperation.SrcResource == nullptr || CopyOperation.DstResource == nullptr)
993     Переходит к следующей итерации — continue;
996   Ветка препроцессора — #if D3D12_RHI_RAYTRACING
997     Если (!CopyOperation.SrcResource->RequiresResourceStateTracking() && EnumHasAnyFlags(CopyOperation.SrcResource->GetDesc().Flags, D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE))
1001       Вызывает check(EnumHasAnyFlags(CopyOperation.DstResource->GetDesc().Flags, D3D12_RESOURCE_FLAG_RAYTRACING_ACCELERATION_STRUCTURE))
1003       Объявляет — D3D12_GPU_VIRTUAL_ADDRESS SrcAddress = CopyOperation.SrcResource->GetResource()->GetGPUVirtualAddress() + CopyOperation.SrcOffset;
1004       Объявляет — D3D12_GPU_VIRTUAL_ADDRESS DestAddress = CopyOperation.DstResource->GetResource()->GetGPUVirtualAddress() + CopyOperation.DstOffset;
1005       Вызывает InCommandContext.RayTracingCommandList()->CopyRaytracingAccelerationStructure(DestAddress, SrcAddress, D3D12_RAYTRACING_ACCELERATION_STRUCTURE_COPY_MODE_CLONE)
1007     Фрагмент с неоднозначным синтаксисом — else
1012   Объявляет — FScopedResourceBarrier ScopedResourceBarrierSrc( InCommandContext, CopyOperation.SrcResource, CopyOperation.SrcResourcED3D12Access, ED3D12Access::CopySrc, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES);
1018   Объявляет — FScopedResourceBarrier ScopedResourceBarrierDst( InCommandContext, CopyOperation.DstResource, CopyOperation.DstResourcED3D12Access, ED3D12Access::CopyDest, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES);
1025   Вызывает InCommandContext.FlushResourceBarriers()
1027   Выбор ветви — switch (CopyOperation.CopyType)
1029     Ветка FD3D12VRAMCopyOperation::BufferRegion
1031       Вызывает InCommandContext.CopyBufferRegionChecked( CopyOperation.DstResource->GetResource(), CopyOperation.DstResource->GetName(), CopyOperation.DstOffset, CopyOperation.SrcResource->GetResource(), CopyOperation.SrcResource->GetName(), CopyOperation.SrcOffset, CopyOperation.Size )
1038       Выходит из ближайшего цикла или switch — break;
1040     Ветка FD3D12VRAMCopyOperation::Resource
1042       Вызывает InCommandContext.GraphicsCommandList()->CopyResource( CopyOperation.DstResource->GetResource(), CopyOperation.SrcResource->GetResource() )
1046       Выходит из ближайшего цикла или switch — break;
1052   Если (CopyOperation.SrcResource->RequiresResourceStateTracking())
1054     Вызывает check(CopyOperation.DstResource->RequiresResourceStateTracking())
1055     Вызывает check(IsValidAccess(CopyOperation.SrcResourcED3D12Access))
1057     Если (CopyOperation.SrcResourcED3D12Access != CopyOperation.DstResourcED3D12Access)
1059       Вызывает InCommandContext.AddBarrier( CopyOperation.DstResource, CopyOperation.DstResourcED3D12Access, CopyOperation.SrcResourcED3D12Access, D3D12_RESOURCE_BARRIER_ALL_SUBRESOURCES)
1068   Вызывает InCommandContext.UpdateResidency(CopyOperation.SrcResource)
1069   Вызывает InCommandContext.UpdateResidency(CopyOperation.DstResource)
1072 Вызывает InCommandContext.ConditionalSplitCommandList()
1074 Вызывает PendingCopyOps.Empty(PendingCopyOps.Num())
```

<a id="sym-1267829"></a>

## FD3D12ResourceInitConfig::CreateUpload

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 25 · function

```
FD3D12ResourceInitConfig FD3D12ResourceInitConfig::CreateUpload()
```

AST · строки 25–33

```
27 Объявляет — FD3D12ResourceInitConfig Config;
28 Записывает в Config.HeapType значение D3D12_HEAP_TYPE_UPLOAD
29 Записывает в Config.HeapFlags значение D3D12_HEAP_FLAG_ALLOW_ONLY_BUFFERS
30 Записывает в Config.ResourceFlags значение D3D12_RESOURCE_FLAG_NONE
31 Записывает в Config.InitialD3D12Access значение ED3D12Access::GenericRead
32 Возвращает Config
```

<a id="sym-1267830"></a>

## FD3D12ResourceInitConfig::operator ==

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 35 · function

```
bool FD3D12ResourceInitConfig::operator ==(const FD3D12ResourceInitConfig & InOther) const
```

AST · строки 35–41

```
37 Возвращает HeapType == InOther.HeapType && HeapFlags == InOther.HeapFlags && ResourceFlags == InOther.ResourceFlags && InitialD3D12Access == InOther.InitialD3D12Access
```

<a id="sym-1267831"></a>

## FD3D12MemoryPool::FD3D12MemoryPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 91 · prototype

```
FD3D12MemoryPool::FD3D12MemoryPool(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & Name,EResourceAllocationStrategy InAllocationStrategy,int16 InPoolIndex,uint64 InPoolSize,uint32 InPoolAlignment,ERHIPoolResourceTypes InSupportedResourceTypes,EFreeListOrder InFreeListOrder,HeapId InTraceParentHeapId)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267807)

Комментарий исходника

```
Constructor
```

<a id="sym-1267832"></a>

## FD3D12MemoryPool::~FD3D12MemoryPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 93 · prototype

```
FD3D12MemoryPool::~FD3D12MemoryPool()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267808)

<a id="sym-1267833"></a>

## FD3D12MemoryPool::Init

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 96 · prototype

```
void FD3D12MemoryPool::Init()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267809)

Комментарий исходника

```
Setup/Shutdown
```

<a id="sym-1267834"></a>

## FD3D12MemoryPool::Destroy

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 97 · prototype

```
void FD3D12MemoryPool::Destroy()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267810)

<a id="sym-1267835"></a>

## FD3D12MemoryPool::GetBackingResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 99 · function

```
FD3D12Resource * FD3D12MemoryPool::GetBackingResource()
```

AST · строки 99–99

```
99 Вызывает check(AllocationStrategy == EResourceAllocationStrategy::kManualSubAllocation)
99 Возвращает BackingResource.GetReference()
```

<a id="sym-1267836"></a>

## FD3D12MemoryPool::GetBackingHeap

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 100 · function

```
FD3D12Heap * FD3D12MemoryPool::GetBackingHeap()
```

AST · строки 100–100

```
100 Вызывает check(AllocationStrategy == EResourceAllocationStrategy::kPlacedResource)
100 Возвращает BackingHeap.GetReference()
```

<a id="sym-1267837"></a>

## FD3D12MemoryPool::GetLastUsedFrameFence

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 102 · function

```
uint64 FD3D12MemoryPool::GetLastUsedFrameFence() const
```

AST · строки 102–102

```
102 Возвращает LastUsedFrameFence
```

<a id="sym-1267838"></a>

## FD3D12MemoryPool::UpdateLastUsedFrameFence

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 103 · function

```
void FD3D12MemoryPool::UpdateLastUsedFrameFence(uint64 InFrameFence)
```

AST · строки 103–103

```
103 Записывает в LastUsedFrameFence значение FMath::Max(LastUsedFrameFence, InFrameFence)
```

<a id="sym-1267839"></a>

## FD3D12PoolAllocator::FD3D12PoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 134 · prototype

```
FD3D12PoolAllocator::FD3D12PoolAllocator(FD3D12Device * ParentDevice,FRHIGPUMask VisibleNodes,const FD3D12ResourceInitConfig & InInitConfig,const FString & InName,EResourceAllocationStrategy InAllocationStrategy,uint64 InDefaultPoolSize,uint32 InPoolAlignment,uint32 InMaxAllocationSize,FRHIMemoryPool::EFreeListOrder InFreeListOrder,bool bInDefragEnabled,HeapId InTraceParentHeapId,ERHIPoolAllocationStrategy InPoolAllocationStrategy,uint16 InOverFlowPoolsCount)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267813)

Комментарий исходника

```
Constructor
```

<a id="sym-1267840"></a>

## FD3D12PoolAllocator::~FD3D12PoolAllocator

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 136 · prototype

```
FD3D12PoolAllocator::~FD3D12PoolAllocator()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267814)

<a id="sym-1267841"></a>

## FD3D12PoolAllocator::SupportsAllocation

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 139 · prototype

```
bool FD3D12PoolAllocator::SupportsAllocation(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267815)

Комментарий исходника

```
Function names currently have to match with FD3D12DefaultBufferPool until we can make full replacement of the allocator
```

<a id="sym-1267842"></a>

## FD3D12PoolAllocator::AllocDefaultResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 140 · prototype

```
void FD3D12PoolAllocator::AllocDefaultResource(D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,EBufferUsageFlags InBufferUsage,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InCreateD3D12Access,uint32 InAlignment,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267816)

<a id="sym-1267843"></a>

## FD3D12PoolAllocator::DeallocateResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 149 · prototype

```
void FD3D12PoolAllocator::DeallocateResource(FD3D12ResourceLocation & ResourceLocation,bool bDefragFree=false)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267819)

<a id="sym-1267844"></a>

## FD3D12PoolAllocator::AllocateResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 152 · prototype

```
void FD3D12PoolAllocator::AllocateResource(uint32 GPUIndex,D3D12_HEAP_TYPE InHeapType,const FD3D12ResourceDesc & InDesc,uint64 InSize,uint32 InAllocationAlignment,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName,FD3D12ResourceLocation & ResourceLocation)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267817)

Комментарий исходника

```
Implementation of ID3D12ResourceAllocator
```

<a id="sym-1267845"></a>

## FD3D12PoolAllocator::CleanUpAllocations

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 165 · prototype

```
void FD3D12PoolAllocator::CleanUpAllocations(uint64 InFrameLag,bool bForceFree=false)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267822)

<a id="sym-1267846"></a>

## FD3D12PoolAllocator::FlushPendingCopyOps

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 166 · prototype

```
void FD3D12PoolAllocator::FlushPendingCopyOps(FD3D12CommandContext & InCommandContext)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267828)

<a id="sym-1267847"></a>

## FD3D12PoolAllocator::TransferOwnership

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 168 · prototype

```
void FD3D12PoolAllocator::TransferOwnership(FD3D12ResourceLocation & InSource,FD3D12ResourceLocation & InDest)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267823)

<a id="sym-1267848"></a>

## FD3D12PoolAllocator::IsOwner

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 169 · function

```
bool FD3D12PoolAllocator::IsOwner(FD3D12ResourceLocation & ResourceLocation) const
```

AST · строки 169–169

```
169 Возвращает ResourceLocation.GetPoolAllocator() == this
```

<a id="sym-1267849"></a>

## FD3D12PoolAllocator::GetAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 171 · function

```
EResourceAllocationStrategy FD3D12PoolAllocator::GetAllocationStrategy() const
```

AST · строки 171–171

```
171 Возвращает AllocationStrategy
```

<a id="sym-1267850"></a>

## FD3D12PoolAllocator::GetBackingResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 172 · prototype

```
FD3D12Resource * FD3D12PoolAllocator::GetBackingResource(FD3D12ResourceLocation & InResourceLocation) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267824)

<a id="sym-1267851"></a>

## FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 173 · prototype

```
FD3D12HeapAndOffset FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes(FD3D12ResourceLocation & InResourceLocation) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267825)

<a id="sym-1267852"></a>

## FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 174 · prototype

```
FD3D12HeapAndOffset FD3D12PoolAllocator::GetBackingHeapAndAllocationOffsetInBytes(const FRHIPoolAllocationData & InAllocationData) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267826)

<a id="sym-1267853"></a>

## FD3D12PoolAllocator::GetPendingDeleteRequestSize

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 175 · function

```
uint64 FD3D12PoolAllocator::GetPendingDeleteRequestSize() const
```

AST · строки 175–175

```
175 Возвращает PendingDeleteRequestSize
```

<a id="sym-1267854"></a>

## FD3D12PoolAllocator::GetResourceAllocatorInitConfig

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 177 · prototype

```
FD3D12ResourceInitConfig FD3D12PoolAllocator::GetResourceAllocatorInitConfig(D3D12_HEAP_TYPE InHeapType,D3D12_RESOURCE_FLAGS InResourceFlags,EBufferUsageFlags InBufferUsage)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267811)

<a id="sym-1267855"></a>

## FD3D12PoolAllocator::GetResourceAllocationStrategy

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 178 · prototype

```
EResourceAllocationStrategy FD3D12PoolAllocator::GetResourceAllocationStrategy(D3D12_RESOURCE_FLAGS InResourceFlags,ED3D12ResourceStateMode InResourceStateMode,uint32 Alignment)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267812)

<a id="sym-1267856"></a>

## FD3D12PoolAllocator::CreateNewPool

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 183 · prototype

```
FRHIMemoryPool * FD3D12PoolAllocator::CreateNewPool(int16 InPoolIndex,uint32 InMinimumAllocationSize,ERHIPoolResourceTypes InAllocationResourceType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267820)

Комментарий исходника

```
Implementation of FRHIPoolAllocator pure virtuals
```

<a id="sym-1267857"></a>

## FD3D12PoolAllocator::HandleDefragRequest

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 184 · prototype

```
bool FD3D12PoolAllocator::HandleDefragRequest(FRHIContextArray const & Contexts,FRHIPoolAllocationData * InSourceBlock,FRHIPoolAllocationData & InTmpTargetBlock)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267821)

<a id="sym-1267858"></a>

## FD3D12PoolAllocator::CreatePlacedResource

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 187 · prototype

```
FD3D12Resource * FD3D12PoolAllocator::CreatePlacedResource(const FRHIPoolAllocationData & InAllocationData,const FD3D12ResourceDesc & InDesc,ED3D12Access InInitialD3D12Access,ED3D12ResourceStateMode InResourceStateMode,ED3D12Access InDefaultD3D12Access,const D3D12_CLEAR_VALUE * InClearValue,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267818)

Комментарий исходника

```
Placed resource allocation helper function which can be overriden
```

<a id="sym-1267859"></a>

## FD3D12PoolAllocator::UpdateAllocationTracking

Source/Runtime/D3D12RHI/Private/D3D12PoolAllocator.h, строка 203 · prototype

```
void FD3D12PoolAllocator::UpdateAllocationTracking(FD3D12ResourceLocation & InAllocation,EAllocationType InAllocationType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267827)

<a id="sym-1267860"></a>

## FD3D12RenderQuery::FD3D12RenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 30 · function

```
FD3D12RenderQuery::FD3D12RenderQuery(FD3D12Device * Parent,ERenderQueryType InQueryType)
```

AST · строки 30–34

```
31 Инициализирует — : FD3D12DeviceChild(Parent) , Type(InQueryType) , Result((uint64*)FMemory::Malloc(sizeof(uint64), alignof(uint64)))
34 Пустое тело функции.
```

<a id="sym-1267861"></a>

## FD3D12RenderQuery::~FD3D12RenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 36 · function

```
FD3D12RenderQuery::~FD3D12RenderQuery()
```

AST · строки 36–40

```
38 Вызывает FD3D12DynamicRHI::GetD3DRHI()->DeferredDelete(Result, FD3D12DeferredDeleteObject::EType::CPUAllocation)
39 Записывает в Result значение nullptr
```

<a id="sym-1267862"></a>

## FD3D12QueryHeap::FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 42 · function

```
FD3D12QueryHeap::FD3D12QueryHeap(FD3D12Device * Device,D3D12_QUERY_TYPE QueryType,D3D12_QUERY_HEAP_TYPE HeapType)
```

AST с фрагментами · строки 42–125

```
43 Инициализирует — : FD3D12SingleNodeGPUObject(Device->GetGPUMask()) , Device(Device) , QueryType(QueryType) , HeapType(HeapType) , NumQueries(MaxHeapSize / GetResultSize())
49 Вызывает INC_DWORD_STAT(STAT_D3D12NumQueryHeaps)
51 Объявляет — TCHAR const *QueryHeapName, *ResultBufferName;
53 Выбор ветви — switch (HeapType)
55   Ветка default
55     Вызывает checkNoEntry()
55     Операция — [[fallthrough]];
56   Ветка D3D12_QUERY_HEAP_TYPE_OCCLUSION
57     Записывает в QueryHeapName значение TEXT("Occlusion Query Heap")
58     Записывает в ResultBufferName значение TEXT("Occlusion Query Heap Result Buffer")
59     Выходит из ближайшего цикла или switch — break;
61   Ветка D3D12_QUERY_HEAP_TYPE_TIMESTAMP
62     Записывает в QueryHeapName значение TEXT("Timestamp Query Heap")
63     Записывает в ResultBufferName значение TEXT("Timestamp Query Heap Result Buffer")
64     Выходит из ближайшего цикла или switch — break;
66   Ветка D3D12_QUERY_HEAP_TYPE_COPY_QUEUE_TIMESTAMP
67     Записывает в QueryHeapName значение TEXT("Timestamp Query Heap (Copy)")
68     Записывает в ResultBufferName значение TEXT("Timestamp Query Heap Result Buffer (Copy)")
69     Выходит из ближайшего цикла или switch — break;
71   Ветка D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS
72     Записывает в QueryHeapName значение TEXT("Pipeline Statistics Query Heap (Copy)")
73     Записывает в ResultBufferName значение TEXT("Pipeline Statistics Query Heap Result Buffer (Copy)")
74     Выходит из ближайшего цикла или switch — break;
77 Объявляет — const static FLazyName D3D12QueryHeapName(TEXT("FD3D12QueryHeap"));
78 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(FName(ResultBufferName), D3D12QueryHeapName, NAME_None)
81 Ветка препроцессора — #if D3D12RHI_PLATFORM_USES_TIMESTAMP_QUERIES == 0
82   Если (HeapType != D3D12_QUERY_HEAP_TYPE_TIMESTAMP)
82     Операция — 
85 Объявляет — D3D12_QUERY_HEAP_DESC QueryHeapDesc = {};
86 Записывает в QueryHeapDesc.Type значение HeapType
87 Записывает в QueryHeapDesc.Count значение NumQueries
88 Записывает в QueryHeapDesc.NodeMask значение GetGPUMask().GetNative()
90 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateQueryHeap(&QueryHeapDesc, IID_PPV_ARGS(D3DQueryHeap.GetInitReference())))
91 Вызывает SetD3D12ObjectName(D3DQueryHeap, QueryHeapName)
93 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT && 0 // Temporary workaround for missing resource usage tracking for query heap
94   Вызывает D3DX12Residency::Initialize(ResidencyHandle, D3DQueryHeap, GetResultSize() * NumQueries, this)
95   Вызывает D3DX12Residency::BeginTrackingObject(Device->GetResidencyManager(), ResidencyHandle)
101 Объявляет — D3D12_HEAP_PROPERTIES HeapProps = CD3DX12_HEAP_PROPERTIES( D3D12_HEAP_TYPE_READBACK, GetGPUMask().GetNative(), GetVisibilityMask().GetNative());
106 Объявляет — D3D12_RESOURCE_DESC BufferDesc = CD3DX12_RESOURCE_DESC::Buffer(GetResultSize() * NumQueries);
109 Вызывает VERIFYD3D12RESULT( Device->GetParentAdapter()->CreateCommittedResource( BufferDesc, GetGPUMask(), HeapProps, ED3D12Access::CopyDest, nullptr, ResultBuffer.GetInitReference(), ResultBufferName ))
119 Вызывает SetD3D12ResourceName(ResultBuffer, ResultBufferName)
124 Записывает в ResultPtr значение static_cast<uint8 const*>(ResultBuffer->Map())
```

<a id="sym-1267863"></a>

## FD3D12QueryHeap::~FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 127 · function

```
FD3D12QueryHeap::~FD3D12QueryHeap()
```

AST · строки 127–143

```
129 Если (ResultPtr)
131   Вызывает ResultBuffer->Unmap()
132   Записывает в ResultPtr значение nullptr
135 Ветка препроцессора — #if ENABLE_RESIDENCY_MANAGEMENT
136   Если (D3DX12Residency::IsInitialized(ResidencyHandle))
138     Вызывает D3DX12Residency::EndTrackingObject(Device->GetResidencyManager(), ResidencyHandle)
142 Вызывает DEC_DWORD_STAT(STAT_D3D12NumQueryHeaps)
```

<a id="sym-1267864"></a>

## FD3D12QueryHeap::Release

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 145 · function

```
uint32 FD3D12QueryHeap::Release()
```

AST · строки 145–153

```
147 Объявляет — uint32 Refs = uint32(NumRefs.Decrement());
148 Если (Refs == 0)
150   Вызывает Device->ReleaseQueryHeap(this)
152 Возвращает Refs
```

<a id="sym-1267865"></a>

## FD3D12DynamicRHI::RHICreateRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 155 · function

```
FRenderQueryRHIRef FD3D12DynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 155–162

```
157 Вызывает check(QueryType == RQT_Occlusion || QueryType == RQT_AbsoluteTime)
158 Возвращает GetAdapter().CreateLinkedObject<FD3D12RenderQuery>(FRHIGPUMask::All(), [QueryType](FD3D12Device* Device, FD3D12RenderQuery* FirstLinkedObject) { return new FD3D12RenderQuery(Device, QueryType); })
```

<a id="sym-1267866"></a>

## FD3D12DynamicRHI::RHICreateRenderQuery::__anon09acd4570102

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 159 · function

```
FD3D12DynamicRHI::RHICreateRenderQuery::__anon09acd4570102(FD3D12Device* Device, FD3D12RenderQuery* FirstLinkedObject)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [QueryType]
160 Возвращает new FD3D12RenderQuery(Device, QueryType)
```

<a id="sym-1267867"></a>

## FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 164 · function

```
void FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 164–196

```
167 Перебор — for (uint32 GPUIndex : RHICmdList.GetGPUMask())
169   Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
170   Вызывает checkf(QueryBatchData[GPUIndex] == nullptr, TEXT("A query batch for this type has already begun on this command list."))
172   Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, GetRenderQueryTypeName(QueryType));
175   Записывает в QueryBatchData[GPUIndex] значение SyncPoint.GetReference()
176   Вызывает SyncPoint->AddRef()
179 Если (QueryType == RQT_Occlusion && RHIConsoleVariables::GInsertOuterOcclusionQuery)
182   Вызывает RHICmdList.EnqueueLambda([](FRHICommandListBase& ExecutingCmdList) { for (uint32 GPUIndex : ExecutingCmdList.GetGPUMask()) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); if (!Context.OuterOcclusionQuery.IsValid()) Context.OuterOcclusionQuery = GDynamicRHI->RHICreateRenderQuery(RQT_Occlusion); Context.RHIBeginRenderQuery(Context.OuterOcclusionQuery); Context.bOuterOcclusionQuerySubmitted = true; } })
```

<a id="sym-1267868"></a>

## FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe::__anon09acd4570202

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 183 · function

```
FD3D12DynamicRHI::RHIBeginRenderQueryBatch_TopOfPipe::__anon09acd4570202(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 183–194

```
182 Захват лямбды — []
184 Перебор — for (uint32 GPUIndex : ExecutingCmdList.GetGPUMask())
186   Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
188   Если (!Context.OuterOcclusionQuery.IsValid())
189     Записывает в Context.OuterOcclusionQuery значение GDynamicRHI->RHICreateRenderQuery(RQT_Occlusion)
191   Вызывает Context.RHIBeginRenderQuery(Context.OuterOcclusionQuery)
192   Записывает в Context.bOuterOcclusionQuerySubmitted значение true
```

<a id="sym-1267869"></a>

## FD3D12CommandContext::RHIBeginRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 198 · function

```
void FD3D12CommandContext::RHIBeginRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 198–207

```
200 Объявляет — FD3D12RenderQuery* Query = RetrieveObject<FD3D12RenderQuery>(QueryRHI);
201 Вызывает checkf(Query->Type == RQT_Occlusion, TEXT("Only occlusion queries support RHIBeginRenderQuery()."))
203 Записывает в Query->ActiveLocation значение AllocateQuery(ED3D12QueryType::Occlusion, Query->Result)
204 Вызывает BeginQuery(Query->ActiveLocation)
206 Операция — ActiveQueries++
```

<a id="sym-1267870"></a>

## FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 209 · function

```
void FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 209–236

```
211 Перебор — for (uint32 GPUIndex : RHICmdList.GetGPUMask())
213   Объявляет — FD3D12RenderQuery* Query = ResourceCast(RenderQuery, GPUIndex);
214   Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(Query->Type);
216   Если (QueryBatchData[GPUIndex])
219     Записывает в Query->SyncPoint значение static_cast<FD3D12SyncPoint*>(QueryBatchData[GPUIndex])
221   Иначе
224     Записывает в Query->SyncPoint значение FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, GetRenderQueryTypeName(Query->Type))
226     Вызывает RHICmdList.EnqueueLambda([SyncPoint = Query->SyncPoint, GPUIndex](FRHICommandListBase& ExecutingCmdList) mutable { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); Context.BatchedSyncPoints.ToSignal.Emplace(MoveTemp(SyncPoint)); })
235 Вызывает FDynamicRHI::RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1267871"></a>

## FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon09acd4570302

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 227 · function

```
FD3D12DynamicRHI::RHIEndRenderQuery_TopOfPipe::__anon09acd4570302(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [SyncPoint = Query->SyncPoint, GPUIndex]
228 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
229 Вызывает Context.BatchedSyncPoints.ToSignal.Emplace(MoveTemp(SyncPoint))
```

<a id="sym-1267872"></a>

## FD3D12CommandContext::RHIEndRenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 238 · function

```
void FD3D12CommandContext::RHIEndRenderQuery(FRHIRenderQuery * QueryRHI)
```

AST · строки 238–259

```
240 Объявляет — FD3D12RenderQuery* Query = RetrieveObject<FD3D12RenderQuery>(QueryRHI);
241 Выбор ветви — switch (Query->Type)
243   Ветка default
244     Вызывает checkNoEntry()
245     Завершает вызов без значения
247   Ветка RQT_Occlusion
248     Вызывает check(ActiveQueries > 0)
249     Операция — ActiveQueries--
251     Вызывает EndQuery(Query->ActiveLocation)
252     Записывает в Query->ActiveLocation значение {}
253     Выходит из ближайшего цикла или switch — break;
255   Ветка RQT_AbsoluteTime
256     Вызывает InsertTimestamp(ED3D12Units::Microseconds, Query->Result)
257     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1267873"></a>

## FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 261 · function

```
void FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

AST · строки 261–290

```
263 Перебор — for (uint32 GPUIndex : RHICmdList.GetGPUMask())
265   Объявляет — auto& QueryBatchData = RHICmdList.GetQueryBatchData(QueryType);
266   Вызывает checkf(QueryBatchData[GPUIndex], TEXT("A query batch for this type is not open on this command list."))
268   Объявляет — FD3D12SyncPointRef SyncPoint = static_cast<FD3D12SyncPoint*>(QueryBatchData[GPUIndex]);
271   Вызывает SyncPoint->Release()
272   Записывает в QueryBatchData[GPUIndex] значение nullptr
274   Вызывает RHICmdList.EnqueueLambda([GPUIndex, SyncPoint = MoveTemp(SyncPoint), QueryType](FRHICommandListBase& ExecutingCmdList) { FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex); Context.BatchedSyncPoints.ToSignal.Add(SyncPoint); if (QueryType == RQT_Occlusion) { // End the outer query if (Context.bOuterOcclusionQuerySubmitted) { Context.RHIEndRenderQuery(Context.OuterOcclusionQuery); Context.bOuterOcclusionQuerySubmitted = false; } } })
```

<a id="sym-1267874"></a>

## FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon09acd4570402

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 275 · function

```
FD3D12DynamicRHI::RHIEndRenderQueryBatch_TopOfPipe::__anon09acd4570402(FRHICommandListBase& ExecutingCmdList)
```

Лямбда AST · строки 275–288

```
274 Захват лямбды — [GPUIndex, SyncPoint = MoveTemp(SyncPoint), QueryType]
276 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, GPUIndex);
277 Вызывает Context.BatchedSyncPoints.ToSignal.Add(SyncPoint)
279 Если (QueryType == RQT_Occlusion)
282   Если (Context.bOuterOcclusionQuerySubmitted)
284     Вызывает Context.RHIEndRenderQuery(Context.OuterOcclusionQuery)
285     Записывает в Context.bOuterOcclusionQuerySubmitted значение false
```

<a id="sym-1267875"></a>

## FD3D12DynamicRHI::RHIGetRenderQueryResult

Source/Runtime/D3D12RHI/Private/D3D12Query.cpp, строка 292 · function

```
bool FD3D12DynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * QueryRHI,uint64 & OutResult,bool bWait,uint32 QueryGPUIndex)
```

AST · строки 292–346

```
294 Объявляет — FD3D12RenderQuery* Query;
297 Если (GNumExplicitGPUsForRendering <= 1)
299   Записывает в Query значение FD3D12DynamicRHI::ResourceCast(QueryRHI, 0)
301 Иначе
301   Если (QueryGPUIndex != INDEX_NONE)
303     Записывает в Query значение FD3D12DynamicRHI::ResourceCast(QueryRHI, QueryGPUIndex)
305   Иначе
310     Объявляет — FD3D12RenderQuery::FLinkedObjectIterator CurrentQuery((FD3D12RenderQuery*)QueryRHI);
311     Записывает в Query значение CurrentQuery.Get()
313     Если (!Query->SyncPoint.IsValid())
315       Цикл — for (++CurrentQuery; CurrentQuery; ++CurrentQuery)
317         Записывает в Query значение CurrentQuery.Get()
318         Если (Query->SyncPoint.IsValid())
320           Выходит из ближайшего цикла или switch — break;
326 Если (!ensureMsgf(Query->SyncPoint, TEXT("Attempt to get result data for an FRHIRenderQuery that was never used in a command list.")))
328   Записывает в OutResult значение 0
329   Возвращает false
332 Если (!Query->SyncPoint->IsComplete())
334   Если (bWait)
336     Вызывает Query->SyncPoint->Wait()
338   Иначе
340     Возвращает false
344 Записывает в OutResult значение *Query->Result
345 Возвращает true
```

<a id="sym-1267876"></a>

## FD3D12QueryHeap::FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 50 · prototype

```
FD3D12QueryHeap::FD3D12QueryHeap(FD3D12QueryHeap const &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267877"></a>

## FD3D12QueryHeap::FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 51 · prototype

```
FD3D12QueryHeap::FD3D12QueryHeap(FD3D12QueryHeap &&)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1267878"></a>

## FD3D12QueryHeap::FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 53 · prototype

```
FD3D12QueryHeap::FD3D12QueryHeap(FD3D12Device * Device,D3D12_QUERY_TYPE QueryType,D3D12_QUERY_HEAP_TYPE HeapType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267862)

<a id="sym-1267879"></a>

## FD3D12QueryHeap::~FD3D12QueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 56 · prototype

```
FD3D12QueryHeap::~FD3D12QueryHeap()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267863)

<a id="sym-1267880"></a>

## FD3D12QueryHeap::GetResultSize

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 64 · function

```
uint32 FD3D12QueryHeap::GetResultSize() const
```

AST · строки 64–76

```
66 Выбор ветви — switch (QueryType)
68   Ветка default
68     Вызывает checkNoEntry()
68     Операция — [[fallthrough]];
69   Ветка D3D12_QUERY_TYPE_TIMESTAMP
70   Ветка D3D12_QUERY_TYPE_OCCLUSION
71     Возвращает sizeof(uint64)
73   Ветка D3D12_QUERY_TYPE_PIPELINE_STATISTICS
74     Возвращает sizeof(D3D12_QUERY_DATA_PIPELINE_STATISTICS)
```

<a id="sym-1267881"></a>

## FD3D12QueryHeap::GetD3DQueryHeap

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 78 · function

```
ID3D12QueryHeap * FD3D12QueryHeap::GetD3DQueryHeap() const
```

AST · строки 78–78

```
78 Возвращает D3DQueryHeap
```

<a id="sym-1267882"></a>

## FD3D12QueryHeap::GetResultBuffer

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 79 · function

```
FD3D12Resource * FD3D12QueryHeap::GetResultBuffer() const
```

AST · строки 79–79

```
79 Возвращает ResultBuffer
```

<a id="sym-1267883"></a>

## FD3D12QueryHeap::GetHeapResidencyHandle

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 81 · function

```
FD3D12ResidencyHandle & FD3D12QueryHeap::GetHeapResidencyHandle()
```

Границы Ctags · строки 81–81

```
81 Возвращает ResidencyHandle
```

<a id="sym-1267884"></a>

## FD3D12QueryHeap::AddRef

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 84 · function

```
uint32 FD3D12QueryHeap::AddRef()
```

AST · строки 84–84

```
84 Возвращает uint32(NumRefs.Increment())
```

<a id="sym-1267885"></a>

## FD3D12QueryHeap::Release

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 85 · prototype

```
uint32 FD3D12QueryHeap::Release()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267864)

<a id="sym-1267886"></a>

## FD3D12QueryRange::FD3D12QueryRange

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 100 · prototype

```
FD3D12QueryRange::FD3D12QueryRange()
```

Явное объявление · строки 100–100

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267887"></a>

## FD3D12QueryRange::FD3D12QueryRange

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 101 · function

```
FD3D12QueryRange::FD3D12QueryRange(uint32 Start,uint32 End)
```

AST · строки 101–104

```
102 Инициализирует — : Start(Start) , End(End)
104 Пустое тело функции.
```

<a id="sym-1267888"></a>

## FD3D12QueryRange::IsFull

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 106 · prototype

```
bool FD3D12QueryRange::IsFull(FD3D12QueryHeap * Heap) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267898)

<a id="sym-1267889"></a>

## FD3D12QueryRange::operator ==

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 108 · function

```
bool FD3D12QueryRange::operator ==(FD3D12QueryRange const & RHS) const
```

AST · строки 108–112

```
110 Возвращает Start == RHS.Start && End == RHS.End
```

<a id="sym-1267890"></a>

## FD3D12QueryRange::operator <

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 114 · function

```
bool FD3D12QueryRange::operator <(FD3D12QueryRange const & RHS) const
```

Результат определяет оператор < для левого операнда Start и правого операнда RHS.Start.

AST · строки 114–117

```
116 Возвращает Start < RHS.Start
```

<a id="sym-1267891"></a>

## FD3D12QueryLocation::CopyResultTo

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 135 · prototype

```
void FD3D12QueryLocation::CopyResultTo(void * Dst) const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267896)

Комментарий исходника

```
Reads the query result from the heap
```

<a id="sym-1267892"></a>

## FD3D12QueryLocation::GetResult

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 138 · prototype

```
TValueType FD3D12QueryLocation::GetResult() const
```

[Разбор связанной реализации](symbols-1268.md#sym-1267897)

<a id="sym-1267893"></a>

## FD3D12QueryLocation::FD3D12QueryLocation

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 140 · prototype

```
FD3D12QueryLocation::FD3D12QueryLocation()
```

Явное объявление · строки 140–140

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1267894"></a>

## FD3D12QueryLocation::FD3D12QueryLocation

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 141 · function

```
FD3D12QueryLocation::FD3D12QueryLocation(FD3D12QueryHeap * Heap,uint32 Index,ED3D12QueryType Type,void * Target)
```

AST · строки 141–146

```
142 Инициализирует — : Heap (Heap ) , Index (Index ) , Type (Type ) , Target(Target)
146 Пустое тело функции.
```

<a id="sym-1267895"></a>

## FD3D12QueryLocation::operator bool

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 148 · function

```
FD3D12QueryLocation::operator bool() const
```

Результат определяет оператор != для левого операнда Heap и правого операнда nullptr.

Границы Ctags · строки 148–148

```
148 Возвращает Heap != nullptr
```

<a id="sym-1267896"></a>

## FD3D12QueryLocation::CopyResultTo

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 151 · function

```
void FD3D12QueryLocation::CopyResultTo(void * Dst) const
```

AST · строки 151–159

```
153 Вызывает check(Dst)
154 Вызывает check(Index < Heap->NumQueries)
155 Вызывает check(Heap->ResultPtr)
157 Объявляет — void const* Src = Heap->ResultPtr + Index * Heap->GetResultSize();
158 Вызывает FMemory::Memcpy(Dst, Src, Heap->GetResultSize())
```

<a id="sym-1267897"></a>

## FD3D12QueryLocation::GetResult

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 162 · function

```
TValueType FD3D12QueryLocation::GetResult() const
```

AST · строки 162–169

```
164 Вызывает check(sizeof(TValueType) >= Heap->GetResultSize())
166 Объявляет — TValueType Value;
167 Вызывает CopyResultTo(&Value)
168 Возвращает Value
```

<a id="sym-1267898"></a>

## FD3D12QueryRange::IsFull

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 171 · function

```
bool FD3D12QueryRange::IsFull(FD3D12QueryHeap * Heap) const
```

Результат определяет оператор >= для левого операнда End и правого операнда Heap->NumQueries.

AST · строки 171–174

```
173 Возвращает End >= Heap->NumQueries
```

<a id="sym-1267899"></a>

## FD3D12QueryAllocator::FD3D12QueryAllocator

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 179 · function

```
FD3D12QueryAllocator::FD3D12QueryAllocator(FD3D12Device * Device,ED3D12QueueType const QueueType,D3D12_QUERY_TYPE QueryType)
```

AST · строки 179–183

```
180 Инициализирует — : Device(Device) , QueueType(QueueType) , QueryType(QueryType)
183 Пустое тело функции.
```

<a id="sym-1267900"></a>

## FD3D12QueryAllocator::Allocate

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 191 · prototype

```
FD3D12QueryLocation FD3D12QueryAllocator::Allocate(ED3D12QueryType Type,void * Target)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266531)

Комментарий исходника

```
Allocate a query on a query heap, returning its location.
The "target" is where the interrupt thread will write the result when completed by the GPU.
```

<a id="sym-1267901"></a>

## FD3D12QueryAllocator::CloseAndReset

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 194 · prototype

```
void FD3D12QueryAllocator::CloseAndReset(TMap<TRefCountPtr<FD3D12QueryHeap>,TArray<FD3D12QueryRange>> & OutRanges)
```

[Разбор связанной реализации](symbols-1267.md#sym-1266532)

Комментарий исходника

```
Resets the allocator and returns the used query ranges
```

<a id="sym-1267902"></a>

## FD3D12QueryAllocator::HasQueries

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 196 · function

```
bool FD3D12QueryAllocator::HasQueries() const
```

AST · строки 196–199

```
198 Возвращает !(CurrentRange == nullptr || CurrentRange->Start == CurrentRange->End)
```

<a id="sym-1267903"></a>

## FD3D12RenderQuery::FD3D12RenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 212 · prototype

```
FD3D12RenderQuery::FD3D12RenderQuery(FD3D12Device * Parent,ERenderQueryType InQueryType)
```

[Разбор связанной реализации](symbols-1268.md#sym-1267860)

<a id="sym-1267904"></a>

## FD3D12RenderQuery::~FD3D12RenderQuery

Source/Runtime/D3D12RHI/Private/D3D12Query.h, строка 213 · prototype

```
FD3D12RenderQuery::~FD3D12RenderQuery()
```

[Разбор связанной реализации](symbols-1268.md#sym-1267861)

<a id="sym-1267905"></a>

## GetD3DCommandQueueType

Source/Runtime/D3D12RHI/Private/D3D12Queue.h, строка 21 · function

```
ED3D12QueueType GetD3DCommandQueueType(ERHIPipeline Pipeline)
```

AST · строки 21–29

```
23 Выбор ветви — switch (Pipeline)
25   Ветка default
25     Вызывает checkNoEntry()
26   Ветка ERHIPipeline::Graphics
26     Возвращает ED3D12QueueType::Direct
27   Ветка ERHIPipeline::AsyncCompute
27     Возвращает ED3D12QueueType::Async
```

<a id="sym-1267906"></a>

## GetD3DCommandQueueTypeName

Source/Runtime/D3D12RHI/Private/D3D12Queue.h, строка 31 · function

```
const TCHAR * GetD3DCommandQueueTypeName(ED3D12QueueType QueueType)
```

AST · строки 31–40

```
33 Выбор ветви — switch (QueueType)
35   Ветка default
35     Вызывает checkNoEntry()
36   Ветка ED3D12QueueType::Direct
36     Возвращает TEXT("3D")
37   Ветка ED3D12QueueType::Async
37     Возвращает TEXT("Compute")
38   Ветка ED3D12QueueType::Copy
38     Возвращает TEXT("Copy")
```

<a id="sym-1267907"></a>

## GetD3DCommandQueueTypeFName

Source/Runtime/D3D12RHI/Private/D3D12Queue.h, строка 42 · function

```
FName GetD3DCommandQueueTypeFName(ED3D12QueueType QueueType)
```

AST · строки 42–51

```
44 Выбор ветви — switch (QueueType)
46   Ветка default
46     Вызывает checkNoEntry()
47   Ветка ED3D12QueueType::Direct
47     Объявляет — static const FName Name(TEXT("3D"));
47     Возвращает Name
48   Ветка ED3D12QueueType::Async
48     Объявляет — static const FName Name(TEXT("Compute"));
48     Возвращает Name
49   Ветка ED3D12QueueType::Copy
49     Объявляет — static const FName Name(TEXT("Copy"));
49     Возвращает Name
```

<a id="sym-1267908"></a>

## GetD3DCommandListType

Source/Runtime/D3D12RHI/Private/D3D12Queue.h, строка 53 · function

```
D3D12_COMMAND_LIST_TYPE GetD3DCommandListType(ED3D12QueueType QueueType)
```

AST · строки 53–62

```
55 Выбор ветви — switch (QueueType)
57   Ветка default
57     Вызывает checkNoEntry()
58   Ветка ED3D12QueueType::Direct
58     Возвращает D3D12_COMMAND_LIST_TYPE_DIRECT
59   Ветка ED3D12QueueType::Copy
59     Возвращает D3D12RHI_PLATFORM_COPY_COMMAND_LIST_TYPE
60   Ветка ED3D12QueueType::Async
60     Возвращает D3D12_COMMAND_LIST_TYPE_COMPUTE
```

<a id="sym-1267909"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(LogD3D12RHI)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1267910"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 25 · prototype

```
DEFINE_LOG_CATEGORY(LogD3D12GapRecorder)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1267911"></a>

## FD3D12DynamicRHI::FD3D12DynamicRHI

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 76 · function

```
FD3D12DynamicRHI::FD3D12DynamicRHI(TSharedPtr<FD3D12Adapter> & InChosenAdapter,bool bInPixEventEnabled)
```

AST · строки 76–176

```
77 Инициализирует — : ChosenAdapter(InChosenAdapter) , bPixEventEnabled(bInPixEventEnabled) , AmdAgsContext(nullptr) , AmdSupportedExtensionFlags(0) , FlipEvent(INVALID_HANDLE_VALUE)
84 Вызывает check(SingleD3DRHI == nullptr)
85 Записывает в SingleD3DRHI значение this
88 Вызывает check(IsInGameThread())
89 Вызывает check(!GIsThreadedRendering)
92 Записывает в FeatureLevel значение GetAdapter().GetFeatureLevel()
93 Вызывает check(FeatureLevel >= D3D_FEATURE_LEVEL_11_0)
95 Ветка препроцессора — #if PLATFORM_WINDOWS
98   Записывает в ZeroBufferSize значение FMath::Max(CVarD3D12ZeroBufferSizeInMB.GetValueOnAnyThread(), 0) * (1 << 20)
99   Записывает в ZeroBuffer значение FMemory::Malloc(ZeroBufferSize)
100   Вызывает FMemory::Memzero(ZeroBuffer, ZeroBufferSize)
101   Ветка препроцессора — #else
102     Записывает в ZeroBufferSize значение 0
103     Записывает в ZeroBuffer значение nullptr
106 Записывает в bDriverCacheAwarePSOPrecaching значение GPSOPrecacheD3D12DriverCacheAware
108 Записывает в GRHIGlobals.SupportsMultiDrawIndirect значение true
110 Записывает в GRHISupportsMultithreading значение true
111 Записывает в GRHISupportsMultithreadedResources значение true
112 Записывает в GRHISupportsAsyncGetRenderQueryResult значение true
113 Записывает в GRHIMultiPipelineMergeableAccessMask значение GRHIMergeableAccessMask
114 Вызывает EnumRemoveFlags(GRHIMultiPipelineMergeableAccessMask, ERHIAccess::UAVMask)
116 Записывает в GPoolSizeVRAMPercentage значение 0
117 Записывает в GTexturePoolSize значение 0
118 Вызывает GConfig->GetInt(TEXT("TextureStreaming"), TEXT("PoolSizeVRAMPercentage"), GPoolSizeVRAMPercentage, GEngineIni)
121 Вызывает InitializeD3D12PixelFormats(CVarD3D12UseD24.GetValueOnAnyThread() != 0)
125 Записывает в GSupportsSeparateRenderTargetBlendState значение true
126 Записывает в GMaxTextureDimensions значение D3D12_REQ_TEXTURE2D_U_OR_V_DIMENSION
127 Записывает в GMaxCubeTextureDimensions значение D3D12_REQ_TEXTURECUBE_DIMENSION
128 Записывает в GMaxTextureArrayLayers значение D3D12_REQ_TEXTURE2D_ARRAY_AXIS_DIMENSION
129 Записывает в GRHISupportsMSAADepthSampleAccess значение true
131 Записывает в GMaxTextureMipCount значение FMath::CeilLogTwo(GMaxTextureDimensions) + 1
132 Записывает в GMaxTextureMipCount значение FMath::Min<int32>(MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount)
133 Записывает в GMaxShadowDepthBufferSizeX значение GMaxTextureDimensions
134 Записывает в GMaxShadowDepthBufferSizeY значение GMaxTextureDimensions
135 Записывает в GRHISupportsArrayIndexFromAnyShader значение true
137 Записывает в GMaxTextureSamplers значение FMath::Min<int32>(MAX_SAMPLERS, (GetAdapter().GetResourceBindingTier() >= D3D12_RESOURCE_BINDING_TIER_2 ? D3D12_MAX_SHADER_VISIBLE_SAMPLER_HEAP_SIZE : D3D12_COMMONSHADER_SAMPLER_REGISTER_COUNT))
139 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.X значение D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
140 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Y значение D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
141 Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Z значение D3D12_CS_DISPATCH_MAX_THREAD_GROUPS_PER_DIMENSION
143 Записывает в GRHISupportsRHIThread значение true
145 Записывает в GRHISupportsParallelRHIExecute значение true
146 Записывает в GRHIGlobals.ParallelRenderPasses.Supported значение true
148 Записывает в GRHISupportsRawViewsForAnyBuffer значение true
150 Записывает в GSupportsTimestampRenderQueries значение true
151 Записывает в GSupportsParallelOcclusionQueries значение true
154 Записывает в GRHISupportsRayTracingAsyncBuildAccelerationStructure значение true
156 Записывает в GRHISupportsPipelineFileCache значение PLATFORM_WINDOWS
157 Записывает в GRHISupportsPSOPrecaching значение PLATFORM_WINDOWS
159 Записывает в GRHISupportsMapWriteNoOverwrite значение true
161 Записывает в GRHISupportsFrameCyclesBubblesRemoval значение true
162 Записывает в GRHISupportsGPUTimestampBubblesRemoval значение true
163 Записывает в GRHISupportsRHIOnTaskThread значение true
165 Записывает в GRHIGlobals.NeedsShaderUnbinds значение true
169 Записывает в GRHIGlobals.SupportsVertexShaderUAVs значение true
171 Записывает в GRHIGlobals.NeedsExtraTransitions значение true
173 Ветка препроцессора — #if PLATFORM_WINDOWS
174   Вызывает InitializeDeviceAgnosticVendorAPI()
```

<a id="sym-1267912"></a>

## FD3D12DynamicRHI::PostInit

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 178 · function

```
void FD3D12DynamicRHI::PostInit()
```

AST · строки 178–189

```
180 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
182   Вызывает Adapter->InitializeExplicitDescriptorHeap()
184   Если (GRHISupportsRayTracing)
186     Вызывает Adapter->InitializeRayTracing()
```

<a id="sym-1267913"></a>

## FD3D12DynamicRHI::~FD3D12DynamicRHI

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 191 · function

```
FD3D12DynamicRHI::~FD3D12DynamicRHI()
```

AST · строки 191–196

```
193 Вызывает UE_LOGF(LogD3D12RHI, Log, "~FD3D12DynamicRHI")
195 Вызывает check(!ChosenAdapter.IsValid())
```

<a id="sym-1267914"></a>

## FD3D12DynamicRHI::ForEachQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 198 · function

```
void FD3D12DynamicRHI::ForEachQueue(TFunctionRef<void (FD3D12Queue &)> Callback)
```

AST · строки 198–210

```
200 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
202   Перебор — for (FD3D12Device* const Device : Adapter->GetDevices())
204     Перебор — for (FD3D12Queue& Queue : Device->GetQueues())
206       Вызывает Callback(Queue)
```

<a id="sym-1267915"></a>

## FD3D12DynamicRHI::GetRHIDevice

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 212 · function

```
FD3D12Device * FD3D12DynamicRHI::GetRHIDevice(uint32 GPUIndex) const
```

AST · строки 212–215

```
214 Возвращает GetAdapter().GetDevice(GPUIndex)
```

<a id="sym-1267916"></a>

## FD3D12DynamicRHI::Shutdown

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 217 · function

```
void FD3D12DynamicRHI::Shutdown()
```

AST · строки 217–284

```
219 Вызывает check(IsInGameThread() && IsInRenderingThread())
222 Записывает в GIsRHIInitialized значение false
224 Ветка препроцессора — #if WITH_NVAPI_RAYTRACING_VALIDATION
225   Если (RayTracingValidationCallbackHandle)
227     Объявляет — const NvAPI_Status NvStatus = NvAPI_D3D12_UnregisterRaytracingValidationMessageCallback(GetAdapter().GetD3DDevice5(), RayTracingValidationCallbackHandle);
228     Вызывает check(NvStatus == NVAPI_OK)
229     Записывает в RayTracingValidationCallbackHandle значение nullptr
233 Ветка препроцессора — #if WITH_AMD_AGS
234   Если (AmdAgsContext)
237     Вызывает agsDeInitialize(AmdAgsContext)
238     Записывает в AmdAgsContext значение nullptr
242 Ветка препроцессора — #if INTEL_EXTENSIONS
243   Если (IntelExtensionContext)
245     Вызывает DestroyIntelExtensionsContext(IntelExtensionContext)
246     Записывает в IntelExtensionContext значение nullptr
251 Вызывает FRenderResource::ReleaseRHIForAllResources()
253 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
255   Вызывает Adapter->CleanupResources()
256   Вызывает Adapter->BlockUntilIdle()
260 Вызывает FRHICommandListImmediate::Get().ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
262 Вызывает RHIShutdownFlipTracking()
263 Вызывает ShutdownSubmissionPipe()
265 Вызывает check(ObjectsToDelete.Num() == 0)
268 Вызывает ChosenAdapter.Reset()
270 Вызывает check(ObjectsToDelete.Num() == 0)
273 Вызывает FMemory::Free(ZeroBuffer)
274 Записывает в ZeroBuffer значение NULL
275 Записывает в ZeroBufferSize значение 0
277 Ветка препроцессора — #if D3D12RHI_SUPPORTS_WIN_PIX
278   Если (WinPixGpuCapturerHandle)
280     Вызывает FPlatformProcess::FreeDllHandle(WinPixGpuCapturerHandle)
281     Записывает в WinPixGpuCapturerHandle значение nullptr
```

<a id="sym-1267917"></a>

## FD3D12DynamicRHI::RHIGetMemoryStats

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 286 · function

```
void FD3D12DynamicRHI::RHIGetMemoryStats(FRHIMemoryStats & OutStats)
```

Выполняет присваивание OutStats из MemoryStats. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в OutStats значение MemoryStats
```

<a id="sym-1267918"></a>

## FD3D12DynamicRHI::CreateCommandContext

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 291 · function

```
FD3D12CommandContext * FD3D12DynamicRHI::CreateCommandContext(FD3D12Device * InParent,ED3D12QueueType InQueueType,bool InIsDefaultContext)
```

AST · строки 291–294

```
293 Возвращает new FD3D12CommandContext(InParent, InQueueType, InIsDefaultContext)
```

<a id="sym-1267919"></a>

## FD3D12DynamicRHI::CreateCommandQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 296 · function

```
void FD3D12DynamicRHI::CreateCommandQueue(FD3D12Device * Device,const D3D12_COMMAND_QUEUE_DESC & Desc,TRefCountPtr<ID3D12CommandQueue> & OutCommandQueue)
```

AST · строки 296–299

```
298 Вызывает VERIFYD3D12RESULT(Device->GetDevice()->CreateCommandQueue(&Desc, IID_PPV_ARGS(OutCommandQueue.GetInitReference())))
```

<a id="sym-1267920"></a>

## FD3D12DynamicRHI::RHIGetDefaultContext

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 301 · function

```
IRHICommandContext * FD3D12DynamicRHI::RHIGetDefaultContext()
```

AST · строки 301–318

```
303 Объявляет — FD3D12Adapter& Adapter = GetAdapter();
305 Объявляет — IRHICommandContext* DefaultCommandContext = nullptr;
306 Если (GNumExplicitGPUsForRendering > 1)
308   Записывает в DefaultCommandContext значение static_cast<IRHICommandContext*>(&Adapter.GetDefaultContextRedirector())
310 Иначе
312   Объявляет — FD3D12Device* Device = Adapter.GetDevice(0);
313   Записывает в DefaultCommandContext значение static_cast<IRHICommandContext*>(&Device->GetDefaultCommandContext())
316 Вызывает check(DefaultCommandContext)
317 Возвращает DefaultCommandContext
```

<a id="sym-1267921"></a>

## FD3D12DynamicRHI::EnqueueEndOfPipeTask

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 320 · function

```
void FD3D12DynamicRHI::EnqueueEndOfPipeTask(TUniqueFunction<void ()> TaskFunc,TUniqueFunction<void (FD3D12Payload &)> ModifyPayloadCallback)
```

AST · строки 320–361

```
322 Вызывает SCOPED_NAMED_EVENT_TEXT("EnqueueEndOfPipeTask", FColor::Yellow)
324 Объявляет — FGraphEventArray Prereqs;
325 Вызывает Prereqs.Reserve(GD3D12MaxNumQueues + 1)
326 Если (EopTask)
328   Вызывает Prereqs.Add(EopTask)
331 Объявляет — TArray<FD3D12Payload*> Payloads;
332 Вызывает Payloads.Reserve(GD3D12MaxNumQueues)
334 Вызывает ForEachQueue([&](FD3D12Queue& Queue) { FD3D12Payload* Payload = new FD3D12Payload(Queue); FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, GetD3DCommandQueueTypeFName(Queue.QueueType)); Payload->SyncPointsToSignal.Emplace(SyncPoint); Prereqs.Add(SyncPoint->GetGraphEvent()); IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SignalSyncPoint(Payload, SyncPoint)); if (ModifyPayloadCallback) ModifyPayloadCallback(*Payload); Payloads.Add(Payload); })
350 Вызывает SubmitPayloads(MoveTemp(Payloads))
352 Записывает в EopTask значение FFunctionGraphTask::CreateAndDispatchWhenReady( [Func = MoveTemp(TaskFunc)]() { SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask", FColor::Red); Func(); }, QUICK_USE_CYCLE_STAT(FExecuteRHIThreadTask, STATGROUP_TaskGraphTasks), &Prereqs )
```

<a id="sym-1267922"></a>

## FD3D12DynamicRHI::EnqueueEndOfPipeTask::__anon6fe0c7440102

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 335 · function

```
FD3D12DynamicRHI::EnqueueEndOfPipeTask::__anon6fe0c7440102(FD3D12Queue& Queue)
```

Лямбда AST · строки 335–348

```
334 Захват лямбды — [&]
336 Объявляет — FD3D12Payload* Payload = new FD3D12Payload(Queue);
338 Объявляет — FD3D12SyncPointRef SyncPoint = FD3D12SyncPoint::Create(ED3D12SyncPointType::GPUAndCPU, GetD3DCommandQueueTypeFName(Queue.QueueType));
339 Вызывает Payload->SyncPointsToSignal.Emplace(SyncPoint)
340 Вызывает Prereqs.Add(SyncPoint->GetGraphEvent())
342 Вызывает IF_RENDER_TRACING_ENABLED(RenderTracing::D3D12::SignalSyncPoint(Payload, SyncPoint))
344 Если (ModifyPayloadCallback)
345   Вызывает ModifyPayloadCallback(*Payload)
347 Вызывает Payloads.Add(Payload)
```

<a id="sym-1267923"></a>

## FD3D12DynamicRHI::EnqueueEndOfPipeTask::__anon6fe0c7440202

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 354 · function

```
FD3D12DynamicRHI::EnqueueEndOfPipeTask::__anon6fe0c7440202()
```

Лямбда AST · строки 354–357

```
353 Захват лямбды — [Func = MoveTemp(TaskFunc)]
355 Вызывает SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask", FColor::Red)
356 Вызывает Func()
```

<a id="sym-1267924"></a>

## FD3D12DynamicRHI::RHIProcessDeleteQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 363 · function

```
void FD3D12DynamicRHI::RHIProcessDeleteQueue()
```

AST · строки 363–477

```
365 Вызывает ProcessDeferredDeletionQueue_Platform()
367 Объявляет — TArray<FD3D12DeferredDeleteObject> Local;
369 Объявляет — FScopeLock Lock(&ObjectsToDeleteCS);
370 Записывает в Local значение MoveTemp(ObjectsToDelete)
373 Если (Local.Num())
375   Вызывает EnqueueEndOfPipeTask([Array = MoveTemp(Local)]() { SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask_RHIProcessDeleteQueue", FColor::Silver); for (FD3D12DeferredDeleteObject const& ObjectToDelete : Array) { switch (ObjectToDelete.Type) { case FD3D12DeferredDeleteObject::EType::RHIObject: // This should be a final release. check(ObjectToDelete.RHIObject->GetRefCount() == 1); ObjectToDelete.RHIObject->Release(); break; case FD3D12DeferredDeleteObject::EType::Heap: // Heaps can have additional references active. ObjectToDelete.Heap->Release(); break; case FD3D12DeferredDeleteObject::EType::DescriptorHeap: ObjectToDelete.DescriptorHeap->Release(); break; case FD3D12DeferredDeleteObject::EType::D3DObject: ObjectToDelete.D3DObject->Release(); break; #if PLATFORM_SUPPORTS_BINDLESS_RENDERING case FD3D12DeferredDeleteObject::EType::DescriptorAllocation: ObjectToDelete.DescriptorAllocation.Device->GetBindlessDescriptorAllocator().FreeDescriptors( ObjectToDelete.DescriptorAllocation.Allocation, ObjectToDelete.DescriptorAllocation.TypeMask ); break; case FD3D12DeferredDeleteObject::EType::BindlessDescriptor: ObjectToDelete.BindlessDescriptor.Device->GetBindlessDescriptorManager().ImmediateFree(ObjectToDelete.BindlessDescriptor.Handle); break; case FD3D12DeferredDeleteObject::EType::BindlessDescriptorHeap: ObjectToDelete.DescriptorHeap->GetParentDevice()->GetBindlessDescriptorManager().Recycle(ObjectToDelete.DescriptorHeap); break; #endif case FD3D12DeferredDeleteObject::EType::CPUAllocation: FMemory::Free(ObjectToDelete.CPUAllocation); break; case FD3D12DeferredDeleteObject::EType::DescriptorBlock: ObjectToDelete.DescriptorBlock.Manager->Recycle(ObjectToDelete.DescriptorBlock.Block); break; #if PLATFORM_SUPPORTS_VIRTUAL_TEXTURES case FD3D12DeferredDeleteObject::EType::VirtualAllocation: FD3D12DynamicRHI::GetD3DRHI()->DestroyVirtualTexture( ObjectToDelete.VirtualAllocDescriptor.Flags, ObjectToDelete.VirtualAllocDescriptor.RawMemory, const_cast<FPlatformMemory::FPlatformVirtualMemoryBlock&>(ObjectToDelete.VirtualAllocDescriptor.VirtualBlock), ObjectToDelete.VirtualAllocDescriptor.CommittedTextureSize); break; #endif case FD3D12DeferredDeleteObject::EType::Func: (*ObjectToDelete.Func)(); delete ObjectToDelete.Func; break; case FD3D12DeferredDeleteObject::EType::TextureStagingBuffer: ObjectToDelete.TextureStagingBufferData.Texture->ReuseStagingBuffer(MoveTemp(*(TUniquePtr<FD3D12LockedResource>*)ObjectToDelete.TextureStagingBufferData.LockedResourceStorage), ObjectToDelete.TextureStagingBufferData.Subresource); ObjectToDelete.TextureStagingBufferData.Texture->Release(); break; default: checkf(false, TEXT("Unknown ED3D12DeferredDeleteObjectType")); break; } } })
447 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
449   Перебор — for (FD3D12Device* const Device : Adapter->GetDevices())
451     Вызывает Device->GetDefaultCommandContext().ClearState(FD3D12ContextCommon::EClearStateMode::TransientOnly)
457 Если (GD3D12DeleteQueueMaxEOPTimeDeltaInSeconds > 0.0)
459   Объявляет — const double Now = FPlatformTime::Seconds();
461   Если (EopTask)
463     Вызывает EopTaskQueue.Add(TPair<FGraphEventRef, double>(EopTask, Now))
466   Цикл с условием — while (!EopTaskQueue.IsEmpty())
468     Если ((Now - EopTaskQueue[0].Value) < GD3D12DeleteQueueMaxEOPTimeDeltaInSeconds)
470       Выходит из ближайшего цикла или switch — break;
473     Вызывает ProcessInterruptQueueUntil(EopTaskQueue[0].Key)
474     Вызывает EopTaskQueue.RemoveAt(0)
```

<a id="sym-1267925"></a>

## FD3D12DynamicRHI::RHIProcessDeleteQueue::__anon6fe0c7440302

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 376 · function

```
FD3D12DynamicRHI::RHIProcessDeleteQueue::__anon6fe0c7440302()
```

Лямбда AST · строки 376–443

```
375 Захват лямбды — [Array = MoveTemp(Local)]
377 Вызывает SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask_RHIProcessDeleteQueue", FColor::Silver)
379 Перебор — for (FD3D12DeferredDeleteObject const& ObjectToDelete : Array)
381   Выбор ветви — switch (ObjectToDelete.Type)
383     Ветка FD3D12DeferredDeleteObject::EType::RHIObject
385       Вызывает check(ObjectToDelete.RHIObject->GetRefCount() == 1)
386       Вызывает ObjectToDelete.RHIObject->Release()
387       Выходит из ближайшего цикла или switch — break;
388     Ветка FD3D12DeferredDeleteObject::EType::Heap
390       Вызывает ObjectToDelete.Heap->Release()
391       Выходит из ближайшего цикла или switch — break;
392     Ветка FD3D12DeferredDeleteObject::EType::DescriptorHeap
393       Вызывает ObjectToDelete.DescriptorHeap->Release()
394       Выходит из ближайшего цикла или switch — break;
395     Ветка FD3D12DeferredDeleteObject::EType::D3DObject
396       Вызывает ObjectToDelete.D3DObject->Release()
397       Выходит из ближайшего цикла или switch — break;
398     Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
399       Ветка FD3D12DeferredDeleteObject::EType::DescriptorAllocation
400         Вызывает ObjectToDelete.DescriptorAllocation.Device->GetBindlessDescriptorAllocator().FreeDescriptors( ObjectToDelete.DescriptorAllocation.Allocation, ObjectToDelete.DescriptorAllocation.TypeMask )
404         Выходит из ближайшего цикла или switch — break;
405       Ветка FD3D12DeferredDeleteObject::EType::BindlessDescriptor
406         Вызывает ObjectToDelete.BindlessDescriptor.Device->GetBindlessDescriptorManager().ImmediateFree(ObjectToDelete.BindlessDescriptor.Handle)
407         Выходит из ближайшего цикла или switch — break;
408       Ветка FD3D12DeferredDeleteObject::EType::BindlessDescriptorHeap
409         Вызывает ObjectToDelete.DescriptorHeap->GetParentDevice()->GetBindlessDescriptorManager().Recycle(ObjectToDelete.DescriptorHeap)
410         Выходит из ближайшего цикла или switch — break;
412     Ветка FD3D12DeferredDeleteObject::EType::CPUAllocation
413       Вызывает FMemory::Free(ObjectToDelete.CPUAllocation)
414       Выходит из ближайшего цикла или switch — break;
415     Ветка FD3D12DeferredDeleteObject::EType::DescriptorBlock
416       Вызывает ObjectToDelete.DescriptorBlock.Manager->Recycle(ObjectToDelete.DescriptorBlock.Block)
417       Выходит из ближайшего цикла или switch — break;
418     Ветка препроцессора — #if PLATFORM_SUPPORTS_VIRTUAL_TEXTURES
419       Ветка FD3D12DeferredDeleteObject::EType::VirtualAllocation
420         Вызывает FD3D12DynamicRHI::GetD3DRHI()->DestroyVirtualTexture( ObjectToDelete.VirtualAllocDescriptor.Flags, ObjectToDelete.VirtualAllocDescriptor.RawMemory, const_cast<FPlatformMemory::FPlatformVirtualMemoryBlock&>(ObjectToDelete.VirtualAllocDescriptor.VirtualBlock), ObjectToDelete.VirtualAllocDescriptor.CommittedTextureSize)
425         Выходит из ближайшего цикла или switch — break;
428     Ветка FD3D12DeferredDeleteObject::EType::Func
429       Вызывает (*ObjectToDelete.Func)()
430       Операция — delete ObjectToDelete.Func
431       Выходит из ближайшего цикла или switch — break;
433     Ветка FD3D12DeferredDeleteObject::EType::TextureStagingBuffer
434       Вызывает ObjectToDelete.TextureStagingBufferData.Texture->ReuseStagingBuffer(MoveTemp(*(TUniquePtr<FD3D12LockedResource>*)ObjectToDelete.TextureStagingBufferData.LockedResourceStorage), ObjectToDelete.TextureStagingBufferData.Subresource)
435       Вызывает ObjectToDelete.TextureStagingBufferData.Texture->Release()
436       Выходит из ближайшего цикла или switch — break;
438     Ветка default
439       Вызывает checkf(false, TEXT("Unknown ED3D12DeferredDeleteObjectType"))
440       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1267926"></a>

## FD3D12DynamicRHI::RHIEndFrame_RenderThread

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 479 · function

```
void FD3D12DynamicRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

AST · строки 479–511

```
481 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
483   Вызывает Adapter->GetFrameFence().AdvanceTOP()
487 Вызывает FDynamicRHI::RHIEndFrame_RenderThread(RHICmdList)
490 Вызывает RHICmdList.EnqueueLambdaMultiPipe(GetEnabledRHIPipelines(), FRHICommandListBase::EThreadFence::Enabled, TEXT("D3D12 BeginFrame"), [this](FD3D12ContextArray const& Contexts) { if (FD3D12Adapter* const Adapter = ChosenAdapter.Get()) { for (FD3D12Device* const Device : Adapter->GetDevices()) { Device->GetDefaultBufferAllocator().BeginFrame(Contexts); Device->GetTextureAllocator().BeginFrame(Contexts); #if D3D12_RHI_RAYTRACING // @todo dev-pr - explicit use of graphics context - nothing is synchronizing async compute - needs refactor FD3D12RayTracingCompactionRequestHandler* const RayTracingCompactionRequestHandler = Device->GetRayTracingCompactionRequestHandler(); if (RayTracingCompactionRequestHandler) { RayTracingCompactionRequestHandler->Update(*Contexts[ERHIPipeline::Graphics]->GetSingleDeviceContext(Device->GetGPUIndex())); } #endif } } })
```

<a id="sym-1267927"></a>

## FD3D12DynamicRHI::RHIEndFrame_RenderThread::__anon6fe0c7440402

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 492 · function

```
FD3D12DynamicRHI::RHIEndFrame_RenderThread::__anon6fe0c7440402(FD3D12ContextArray const& Contexts)
```

Лямбда AST · строки 492–510

```
491 Захват лямбды — [this]
493 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
495   Перебор — for (FD3D12Device* const Device : Adapter->GetDevices())
497     Вызывает Device->GetDefaultBufferAllocator().BeginFrame(Contexts)
498     Вызывает Device->GetTextureAllocator().BeginFrame(Contexts)
500     Ветка препроцессора — #if D3D12_RHI_RAYTRACING
502       Объявляет — FD3D12RayTracingCompactionRequestHandler* const RayTracingCompactionRequestHandler = Device->GetRayTracingCompactionRequestHandler();
503       Если (RayTracingCompactionRequestHandler)
505         Вызывает RayTracingCompactionRequestHandler->Update(*Contexts[ERHIPipeline::Graphics]->GetSingleDeviceContext(Device->GetGPUIndex()))
```

<a id="sym-1267928"></a>

## FD3D12DynamicRHI::FlushRaytracingValidationMessages

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 514 · function

```
void FD3D12DynamicRHI::FlushRaytracingValidationMessages()
```

AST · строки 514–521

```
516 Если (RayTracingValidationCallbackHandle)
518   Объявляет — const NvAPI_Status NvStatus = NvAPI_D3D12_FlushRaytracingValidationMessages(GetAdapter().GetD3DDevice5());
519   Вызывает ensure(NvStatus == NVAPI_OK)
```

<a id="sym-1267929"></a>

## FD3D12DynamicRHI::RHIEndFrame

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 524 · function

```
void FD3D12DynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 524–589

```
526 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
528   Вызывает Adapter->EndFrame()
530   Перебор — for (auto& Device : Adapter->GetDevices())
532     Вызывает Device->GetTextureAllocator().CleanUpAllocations()
536     Объявляет — uint64 BufferPoolDeletionFrameLag = 20;
537     Вызывает Device->GetDefaultBufferAllocator().CleanupFreeBlocks(BufferPoolDeletionFrameLag)
539     Объявляет — uint64 FastAllocatorDeletionFrameLag = 10;
540     Вызывает Device->GetDefaultFastAllocator().CleanupPages(FastAllocatorDeletionFrameLag)
543   Вызывает Adapter->GetFrameFence().AdvanceBOP()
546 Вызывает UpdateMemoryStats()
549 Объявляет — auto Lambda = [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]() { SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask_RHIEndFrame", FColor::Orange); ProcessTimestamps(OldTiming); };
555 Вызывает EnqueueEndOfPipeTask(MoveTemp(Lambda), [&](FD3D12Payload& Payload) { // Modify the payloads the EOP task will submit to include // a new timing struct and a frame boundary event. Payload.Timing = CurrentTimingPerQueue.CreateNew(Payload.Queue); ERHIPipeline Pipeline; switch (Payload.Queue.QueueType) { default: checkNoEntry(); [[fallthrough]]; case ED3D12QueueType::Direct: Pipeline = ERHIPipeline::Graphics; break; case ED3D12QueueType::Async: Pipeline = ERHIPipeline::AsyncCompute; break; case ED3D12QueueType::Copy: // There is currently no high level RHI copy queue support Pipeline = ERHIPipeline::None; break; } // CPU timestamp for the frame boundary event is filled in by the submission thread Payload.EndFrameEvent = UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0); })
579 Ветка препроцессора — #if WITH_NVAPI_RAYTRACING_VALIDATION
580   Если (RayTracingValidationCallbackHandle)
582     Вызывает EnqueueEndOfPipeTask([this]() { FlushRaytracingValidationMessages(); })
588 Вызывает ProcessInterruptQueueUntil(nullptr)
```

<a id="sym-1267930"></a>

## FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440502

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 550 · function

```
FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440502()
```

Лямбда AST · строки 550–553

```
549 Захват лямбды — [this, OldTiming = MoveTemp(CurrentTimingPerQueue)]
551 Вызывает SCOPED_NAMED_EVENT_TEXT("EndOfPipeTask_RHIEndFrame", FColor::Orange)
552 Вызывает ProcessTimestamps(OldTiming)
```

<a id="sym-1267931"></a>

## FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440602

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 556 · function

```
FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440602(FD3D12Payload& Payload)
```

Лямбда AST · строки 556–577

```
555 Захват лямбды — [&]
560 Записывает в Payload.Timing значение CurrentTimingPerQueue.CreateNew(Payload.Queue)
562 Объявляет — ERHIPipeline Pipeline;
563 Выбор ветви — switch (Payload.Queue.QueueType)
565   Ветка default
565     Вызывает checkNoEntry()
565     Операция — [[fallthrough]];
566   Ветка ED3D12QueueType::Direct
566     Записывает в Pipeline значение ERHIPipeline::Graphics
566     Выходит из ближайшего цикла или switch — break;
567   Ветка ED3D12QueueType::Async
567     Записывает в Pipeline значение ERHIPipeline::AsyncCompute
567     Выходит из ближайшего цикла или switch — break;
569   Ветка ED3D12QueueType::Copy
571     Записывает в Pipeline значение ERHIPipeline::None
572     Выходит из ближайшего цикла или switch — break;
576 Записывает в Payload.EndFrameEvent значение UE::RHI::GPUProfiler::FEvent::FFrameBoundary(Pipeline, Args, 0)
```

<a id="sym-1267932"></a>

## FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440702

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 582 · function

```
FD3D12DynamicRHI::RHIEndFrame::__anon6fe0c7440702()
```

Лямбда AST · строки 582–582

```
582 Захват лямбды — [this]
582 Вызывает FlushRaytracingValidationMessages()
```

<a id="sym-1267933"></a>

## FD3D12DynamicRHI::RHIGetAdapterDescs

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 591 · function

```
TArray<FD3D12MinimalAdapterDesc> FD3D12DynamicRHI::RHIGetAdapterDescs() const
```

AST · строки 591–605

```
593 Объявляет — TArray<FD3D12MinimalAdapterDesc> Result;
595 Если (FD3D12Adapter* const Adapter = ChosenAdapter.Get())
597   Объявляет — FD3D12MinimalAdapterDesc Desc{};
598   Записывает в Desc.Desc значение Adapter->GetDesc().Desc
599   Записывает в Desc.NumDeviceNodes значение Adapter->GetDesc().NumDeviceNodes
601   Вызывает Result.Add(Desc)
604 Возвращает Result
```

<a id="sym-1267934"></a>

## FD3D12DynamicRHI::RHIIsPixEnabled

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 607 · function

```
bool FD3D12DynamicRHI::RHIIsPixEnabled() const
```

Возвращает результат IsPixEventEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 607–610

```
609 Возвращает IsPixEventEnabled()
```

<a id="sym-1267935"></a>

## FD3D12DynamicRHI::RHIGetCommandQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 612 · function

```
ID3D12CommandQueue * FD3D12DynamicRHI::RHIGetCommandQueue() const
```

AST · строки 612–616

```
615 Возвращает GetAdapter().GetDevice(0)->GetQueue(ED3D12QueueType::Direct).D3DCommandQueue
```

<a id="sym-1267936"></a>

## FD3D12DynamicRHI::RHIGetDevice_NoMGPU

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 618 · function

```
ID3D12Device * FD3D12DynamicRHI::RHIGetDevice_NoMGPU() const
```

AST с фрагментами · строки 618–626

```
620 Вызывает ensureMsgf(GNumExplicitGPUsForRendering == 1, TEXT("Use of RHIGetDevice_NoMGPU() while multi-GPU is enabled. ") TEXT("The calling code may not be handling multi-GPU scenarios correctly. ") TEXT("Switch to using RHIGetDevice(N) where N is the GPU index if the calling code supports MGPU.") )
625 Возвращает GetAdapter().GetDevice(0)->GetDevice()
```

<a id="sym-1267937"></a>

## FD3D12DynamicRHI::RHIGetDevice

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 628 · function

```
ID3D12Device * FD3D12DynamicRHI::RHIGetDevice(uint32 InIndex) const
```

AST · строки 628–631

```
630 Возвращает GetAdapter().GetDevice(InIndex)->GetDevice()
```

<a id="sym-1267938"></a>

## FD3D12DynamicRHI::RHIGetDeviceNodeMask

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 633 · function

```
uint32 FD3D12DynamicRHI::RHIGetDeviceNodeMask(uint32 InIndex) const
```

AST · строки 633–636

```
635 Возвращает GetAdapter().GetDevice(InIndex)->GetGPUMask().GetNative()
```

<a id="sym-1267939"></a>

## FD3D12DynamicRHI::RHIGetGraphicsCommandList

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 638 · function

```
ID3D12GraphicsCommandList * FD3D12DynamicRHI::RHIGetGraphicsCommandList(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex) const
```

AST · строки 638–642

```
640 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, InDeviceIndex);
641 Возвращает Context.GraphicsCommandList().Get()
```

<a id="sym-1267940"></a>

## FD3D12DynamicRHI::RHIGetSingletonViewport

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 644 · function

```
FRHIViewport * FD3D12DynamicRHI::RHIGetSingletonViewport() const
```

AST · строки 644–649

```
646 Возвращает ChosenAdapter->GetViewports().Num() == 1 ? ChosenAdapter->GetViewports()[0] : nullptr
```

<a id="sym-1267941"></a>

## FD3D12DynamicRHI::RHIGetSwapChainFormat

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 651 · function

```
DXGI_FORMAT FD3D12DynamicRHI::RHIGetSwapChainFormat(EPixelFormat InFormat) const
```

AST · строки 651–655

```
653 Объявляет — const DXGI_FORMAT PlatformFormat = UE::DXGIUtilities::FindDepthStencilFormat(static_cast<DXGI_FORMAT>(GPixelFormats[InFormat].PlatformFormat));
654 Возвращает UE::DXGIUtilities::FindShaderResourceFormat(PlatformFormat, true)
```

<a id="sym-1267942"></a>

## FD3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 657 · function

```
ID3D12Resource * FD3D12DynamicRHI::RHIGetResource(FRHIBuffer * InBuffer) const
```

AST · строки 657–661

```
659 Объявляет — FD3D12Buffer* D3D12Buffer = ResourceCast(InBuffer);
660 Возвращает D3D12Buffer->GetResource()->GetResource()
```

<a id="sym-1267943"></a>

## FD3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 663 · function

```
uint32 FD3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHIBuffer * InBuffer) const
```

AST · строки 663–667

```
665 Объявляет — FD3D12Buffer* D3D12Buffer = ResourceCast(InBuffer);
666 Возвращает D3D12Buffer->GetParentDevice()->GetGPUIndex()
```

<a id="sym-1267944"></a>

## FD3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 669 · function

```
int64 FD3D12DynamicRHI::RHIGetResourceMemorySize(FRHIBuffer * InBuffer) const
```

AST · строки 669–673

```
671 Объявляет — FD3D12Buffer* D3D12Buffer = ResourceCast(InBuffer);
672 Возвращает D3D12Buffer->ResourceLocation.GetSize()
```

<a id="sym-1267945"></a>

## FD3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 675 · function

```
bool FD3D12DynamicRHI::RHIIsResourcePlaced(FRHIBuffer * InBuffer) const
```

AST · строки 675–679

```
677 Объявляет — FD3D12Buffer* D3D12Buffer = ResourceCast(InBuffer);
678 Возвращает D3D12Buffer->GetResource()->IsPlacedResource()
```

<a id="sym-1267946"></a>

## FD3D12DynamicRHI::RHIGetResource

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 681 · function

```
ID3D12Resource * FD3D12DynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

AST · строки 681–684

```
683 Возвращает (ID3D12Resource*)InTexture->GetNativeResource()
```

<a id="sym-1267947"></a>

## FD3D12DynamicRHI::RHIGetResourceDeviceIndex

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 686 · function

```
uint32 FD3D12DynamicRHI::RHIGetResourceDeviceIndex(FRHITexture * InTexture) const
```

AST · строки 686–690

```
688 Объявляет — FD3D12Texture* D3D12Texture = GetD3D12TextureFromRHITexture(InTexture);
689 Возвращает D3D12Texture->GetParentDevice()->GetGPUIndex()
```

<a id="sym-1267948"></a>

## FD3D12DynamicRHI::RHIGetResourceMemorySize

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 692 · function

```
int64 FD3D12DynamicRHI::RHIGetResourceMemorySize(FRHITexture * InTexture) const
```

AST · строки 692–696

```
694 Объявляет — FD3D12Texture* D3D12Texture = GetD3D12TextureFromRHITexture(InTexture);
695 Возвращает D3D12Texture->ResourceLocation.GetSize()
```

<a id="sym-1267949"></a>

## FD3D12DynamicRHI::RHIIsResourcePlaced

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 698 · function

```
bool FD3D12DynamicRHI::RHIIsResourcePlaced(FRHITexture * InTexture) const
```

AST · строки 698–702

```
700 Объявляет — FD3D12Texture* D3D12Texture = GetD3D12TextureFromRHITexture(InTexture);
701 Возвращает D3D12Texture->GetResource()->IsPlacedResource()
```

<a id="sym-1267950"></a>

## FD3D12DynamicRHI::RHIGetRenderTargetView

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 704 · function

```
D3D12_CPU_DESCRIPTOR_HANDLE FD3D12DynamicRHI::RHIGetRenderTargetView(FRHITexture * InTexture,int32 InMipIndex,int32 InArraySliceIndex) const
```

AST · строки 704–709

```
706 Объявляет — FD3D12Texture* D3D12Texture = GetD3D12TextureFromRHITexture(InTexture);
707 Объявляет — FD3D12RenderTargetView* RTV = D3D12Texture->GetRenderTargetView(InMipIndex, InArraySliceIndex);
708 Возвращает RTV ? RTV->GetOfflineCpuHandle() : D3D12_CPU_DESCRIPTOR_HANDLE{}
```

<a id="sym-1267951"></a>

## FD3D12DynamicRHI::RHIFinishExternalComputeWork

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 711 · function

```
void FD3D12DynamicRHI::RHIFinishExternalComputeWork(FRHICommandListBase & ExecutingCmdList,uint32 InDeviceIndex,ID3D12GraphicsCommandList * InCommandList)
```

AST · строки 711–728

```
713 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(ExecutingCmdList, InDeviceIndex);
714 Вызывает check(InCommandList == Context.GraphicsCommandList().GetNoRefCount())
716 Вызывает Context.StateCache.ForceSetComputeRootSignature()
718 Объявляет — ED3D12SetDescriptorHeapsFlags SetHeapFlags = ED3D12SetDescriptorHeapsFlags::ForceChanged;
719 Ветка препроцессора — #if PLATFORM_SUPPORTS_BINDLESS_RENDERING
721   Если (Context.StateCache.GetDescriptorCache()->IsUsingBindlessHeap())
723     Вызывает EnumAddFlags(SetHeapFlags, ED3D12SetDescriptorHeapsFlags::Bindless)
727 Вызывает Context.StateCache.GetDescriptorCache()->SetDescriptorHeaps(SetHeapFlags)
```

<a id="sym-1267952"></a>

## FD3D12DynamicRHI::RHITransitionResource

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 730 · function

```
void FD3D12DynamicRHI::RHITransitionResource(FRHICommandList & RHICmdList,FRHITexture * InTexture,D3D12_RESOURCE_STATES InState,uint32 InSubResource)
```

AST · строки 730–733

```
732 Вызывает UE_LOGF(LogD3D12RHI, Error, "RHITransitionResource is no longer functional. Please use RHICmdList.Transition() instead.")
```

<a id="sym-1267953"></a>

## FD3D12DynamicRHI::RHISignalManualFence

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 735 · function

```
void FD3D12DynamicRHI::RHISignalManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value)
```

AST · строки 735–742

```
737 Вызывает checkf(FRHIGPUMask::All() == FRHIGPUMask::GPU0(), TEXT("RHISignalManualFence cannot be used by multi-GPU code"))
738 Объявляет — const uint32 GPUIndex = 0;
740 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(RHICmdList, GPUIndex);
741 Вызывает Context.SignalManualFence(Fence, Value)
```

<a id="sym-1267954"></a>

## FD3D12DynamicRHI::RHIWaitManualFence

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 744 · function

```
void FD3D12DynamicRHI::RHIWaitManualFence(FRHICommandList & RHICmdList,ID3D12Fence * Fence,uint64 Value,const TSharedPtr<std::atomic<bool>> & bHasSignalled)
```

AST · строки 744–751

```
746 Вызывает checkf(FRHIGPUMask::All() == FRHIGPUMask::GPU0(), TEXT("RHIWaitManualFence cannot be used by multi-GPU code"))
747 Объявляет — const uint32 GPUIndex = 0;
749 Объявляет — FD3D12CommandContext& Context = FD3D12CommandContext::Get(RHICmdList, GPUIndex);
750 Вызывает Context.WaitManualFence(Fence, Value, bHasSignalled)
```

<a id="sym-1267955"></a>

## FD3D12DynamicRHI::RHIVerifyResult

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 753 · function

```
void FD3D12DynamicRHI::RHIVerifyResult(ID3D12Device * Device,HRESULT Result,const ANSICHAR * Code,const ANSICHAR * Filename,uint32 Line,FString Message) const
```

Передаёт управление D3D12RHI::VerifyD3D12Result с аргументами Result, Code, Filename, Line, Device, Message. Сам вызов записан как отдельная инструкция.

AST · строки 753–756

```
755 Вызывает D3D12RHI::VerifyD3D12Result(Result, Code, Filename, Line, Device, Message)
```

<a id="sym-1267956"></a>

## FD3D12DynamicRHI::RHIFlushResourceBarriers

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 758 · function

```
void FD3D12DynamicRHI::RHIFlushResourceBarriers(FRHICommandListBase & RHICmdList,uint32 InGPUIndex)
```

AST · строки 758–761

```
760 Вызывает FD3D12CommandContext::Get(RHICmdList, InGPUIndex).FlushResourceBarriers()
```

<a id="sym-1267957"></a>

## FD3D12DynamicRHI::RHIUpdateResourceResidency

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 763 · function

```
void FD3D12DynamicRHI::RHIUpdateResourceResidency(FRHICommandListBase & RHICmdList,uint32 InGPUIndex,FRHIResource * InResource)
```

AST · строки 763–775

```
765 Если (InResource->GetType() == RRT_Buffer)
767   Объявляет — FD3D12Buffer* D3D12Buffer = ResourceCast(static_cast<FRHIBuffer*>(InResource), InGPUIndex);
768   Вызывает FD3D12CommandContext::Get(RHICmdList, InGPUIndex).UpdateResidency(D3D12Buffer->GetResource())
770 Иначе
770   Если (InResource->GetType() == RRT_Texture || InResource->GetType() == RRT_TextureReference)
772     Объявляет — FD3D12Texture* D3D12Texture = GetD3D12TextureFromRHITexture(static_cast<FRHITexture*>(InResource), InGPUIndex);
773     Вызывает FD3D12CommandContext::Get(RHICmdList, InGPUIndex).UpdateResidency(D3D12Texture->GetResource())
```

<a id="sym-1267958"></a>

## FD3D12DynamicRHI::RHIGetNativeDevice

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 777 · function

```
void * FD3D12DynamicRHI::RHIGetNativeDevice()
```

AST · строки 777–780

```
779 Возвращает (void*)GetAdapter().GetD3DDevice()
```

<a id="sym-1267959"></a>

## FD3D12DynamicRHI::RHIGetNativeGraphicsQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 782 · function

```
void * FD3D12DynamicRHI::RHIGetNativeGraphicsQueue()
```

AST · строки 782–785

```
784 Возвращает (void*)RHIGetCommandQueue()
```

<a id="sym-1267960"></a>

## FD3D12DynamicRHI::RHIGetNativeComputeQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 787 · function

```
void * FD3D12DynamicRHI::RHIGetNativeComputeQueue()
```

AST · строки 787–790

```
789 Возвращает (void*)RHIGetCommandQueue()
```

<a id="sym-1267961"></a>

## FD3D12DynamicRHI::RHIGetSupportedResolution

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 797 · function

```
void FD3D12DynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 797–878

```
799 Объявляет — uint32 InitializedMode = false;
800 Объявляет — DXGI_MODE_DESC BestMode;
801 Записывает в BestMode.Width значение 0
802 Записывает в BestMode.Height значение 0
805 Объявляет — TRefCountPtr<IDXGIAdapter> Adapter;
806 Объявляет — HRESULT HResult = GetAdapter().EnumAdapters(Adapter.GetInitReference());
807 Если (DXGI_ERROR_NOT_FOUND == HResult)
809   Завершает вызов без значения
811 Если (FAILED(HResult))
813   Завершает вызов без значения
817 Объявляет — DXGI_ADAPTER_DESC AdapterDesc;
818 Вызывает VERIFYD3D12RESULT(Adapter->GetDesc(&AdapterDesc))
820 Ветка препроцессора — #if D3D12_PLATFORM_NEEDS_DISPLAY_MODE_ENUMERATION
823   Цикл — for (uint32 o = 0; o < 1; o++)
825     Объявляет — TRefCountPtr<IDXGIOutput> Output;
826     Записывает в HResult значение Adapter->EnumOutputs(o, Output.GetInitReference())
827     Если (DXGI_ERROR_NOT_FOUND == HResult)
829       Выходит из ближайшего цикла или switch — break;
831     Если (FAILED(HResult))
833       Завершает вызов без значения
838     Объявляет — DXGI_FORMAT Format = DXGI_FORMAT_R8G8B8A8_UNORM;
839     Объявляет — uint32 NumModes = 0;
840     Записывает в HResult значение Output->GetDisplayModeList(Format, 0, &NumModes, NULL)
841     Если (HResult == DXGI_ERROR_NOT_FOUND)
843       Завершает вызов без значения
845     Иначе
845       Если (HResult == DXGI_ERROR_NOT_CURRENTLY_AVAILABLE)
847         Вызывает UE_LOGF(LogD3D12RHI, Fatal, "This application cannot be run over a remote desktop configuration" )
850         Завершает вызов без значения
852     Объявляет — DXGI_MODE_DESC* ModeList = new DXGI_MODE_DESC[NumModes];
853     Вызывает VERIFYD3D12RESULT(Output->GetDisplayModeList(Format, 0, &NumModes, ModeList))
855     Цикл — for (uint32 m = 0; m < NumModes; m++)
860       Вызывает CA_SUPPRESS(6385)
861       Объявляет — bool IsEqualOrBetterWidth = FMath::Abs((int32)ModeList[m].Width - (int32)Width) <= FMath::Abs((int32)BestMode.Width - (int32)Width);
862       Объявляет — bool IsEqualOrBetterHeight = FMath::Abs((int32)ModeList[m].Height - (int32)Height) <= FMath::Abs((int32)BestMode.Height - (int32)Height);
863       Если (!InitializedMode || (IsEqualOrBetterWidth && IsEqualOrBetterHeight))
865         Записывает в BestMode значение ModeList[m]
866         Записывает в InitializedMode значение true
870     Операция — delete[] ModeList
875 Вызывает check(InitializedMode)
876 Записывает в Width значение BestMode.Width
877 Записывает в Height значение BestMode.Height
```

<a id="sym-1267962"></a>

## FD3D12DynamicRHI::GetBestSupportedMSAASetting

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 880 · function

```
void FD3D12DynamicRHI::GetBestSupportedMSAASetting(DXGI_FORMAT PlatformFormat,uint32 MSAACount,uint32 & OutBestMSAACount,uint32 & OutMSAAQualityLevels)
```

AST · строки 880–898

```
883 Цикл — for (uint32 SampleCount = MSAACount; SampleCount > 0; SampleCount--)
886   Объявляет — D3D12_FEATURE_DATA_MULTISAMPLE_QUALITY_LEVELS multisampleQualityLevels = {};
887   Записывает в multisampleQualityLevels.SampleCount значение SampleCount
889   Если (SUCCEEDED(GetAdapter().GetD3DDevice()->CheckFeatureSupport(D3D12_FEATURE_MULTISAMPLE_QUALITY_LEVELS, &multisampleQualityLevels, sizeof(multisampleQualityLevels))))
891     Записывает в OutBestMSAACount значение SampleCount
892     Записывает в OutMSAAQualityLevels значение multisampleQualityLevels.NumQualityLevels
893     Выходит из ближайшего цикла или switch — break;
897 Завершает вызов без значения
```

<a id="sym-1267963"></a>

## FD3D12DynamicRHI::HandleGpuTimeout

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 900 · function

```
void FD3D12DynamicRHI::HandleGpuTimeout(FD3D12Payload * Payload,double SecondsSinceSubmission)
```

AST · строки 900–918

```
902 Вызывает UE_LOGF(LogD3D12RHI, Warning, "GPU timeout: A payload (0x%p) on the [0x%p, %ls] queue has not completed after %f seconds." , Payload , &Payload->Queue , GetD3DCommandQueueTypeName(Payload->Queue.QueueType) , SecondsSinceSubmission )
909 Ветка препроцессора — #if WITH_RHI_BREADCRUMBS
910   Вызывает DumpActiveBreadcrumbs(FRHIBreadcrumbState::EVerbosity::Warning)
913 Если (GD3D12RequestExitOnGPUTimeout)
915   Записывает в GIsCriticalError значение true
916   Вызывает FPlatformMisc::RequestExit(true, TEXT("FD3D12DynamicRHI::HandleGpuTimeout"))
```

<a id="sym-1267964"></a>

## FD3D12DynamicRHI::SetupD3D12Debug

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 920 · function

```
void FD3D12DynamicRHI::SetupD3D12Debug()
```

AST · строки 920–943

```
923 Если (FParse::Param(FCommandLine::Get(), TEXT("d3ddebug")) || FParse::Param(FCommandLine::Get(), TEXT("d3debug")) || FParse::Param(FCommandLine::Get(), TEXT("dxdebug")))
927   Вызывает GD3D12DebugCvar->Set(1, ECVF_SetByCommandline)
929 Если (FParse::Param(FCommandLine::Get(), TEXT("d3dlogwarnings")))
931   Вызывает GD3D12DebugCvar->Set(2, ECVF_SetByCommandline)
933 Если (FParse::Param(FCommandLine::Get(), TEXT("d3dbreakonwarning")))
935   Вызывает GD3D12DebugCvar->Set(3, ECVF_SetByCommandline)
937 Если (FParse::Param(FCommandLine::Get(), TEXT("d3dcontinueonerrors")))
939   Вызывает GD3D12DebugCvar->Set(4, ECVF_SetByCommandline)
941 Записывает в GRHIGlobals.IsDebugLayerEnabled значение (GD3D12DebugCvar.GetValueOnAnyThread() > 0)
```

<a id="sym-1267965"></a>

## FD3D12DynamicRHI::RHIRunOnQueue

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 945 · function

```
void FD3D12DynamicRHI::RHIRunOnQueue(ED3D12RHIRunOnQueueType QueueType,TFunction<void (ID3D12CommandQueue *)> && CodeToRun,bool bWaitForSubmission)
```

AST · строки 945–967

```
947 Объявляет — FGraphEventRef SubmissionEvent;
949 Объявляет — TArray<FD3D12Payload*> Payloads;
950 Объявляет — FD3D12Payload* Payload = new FD3D12Payload(GetRHIDevice(0)->GetQueue((QueueType == ED3D12RHIRunOnQueueType::Graphics) ? ED3D12QueueType::Direct : ED3D12QueueType::Copy));
951 Вызывает Payloads.Add(Payload)
953 Записывает в Payload->PreExecuteCallback значение MoveTemp(CodeToRun)
955 Если (bWaitForSubmission)
957   Записывает в SubmissionEvent значение FGraphEvent::CreateGraphEvent()
958   Записывает в Payload->SubmissionEvent значение SubmissionEvent
961 Вызывает SubmitPayloads(MoveTemp(Payloads))
963 Если (SubmissionEvent && !SubmissionEvent->IsComplete())
965   Вызывает SubmissionEvent->Wait()
```

<a id="sym-1267966"></a>

## LexToString

Source/Runtime/D3D12RHI/Private/D3D12RHI.cpp, строка 969 · function

```
const TCHAR * LexToString(DXGI_FORMAT Format)
```

AST · строки 969–1096

```
971 Выбор ветви — switch (Format)
973   Ветка default
974   Ветка DXGI_FORMAT_UNKNOWN
974     Возвращает TEXT("DXGI_FORMAT_UNKNOWN")
975   Ветка DXGI_FORMAT_R32G32B32A32_TYPELESS
975     Возвращает TEXT("DXGI_FORMAT_R32G32B32A32_TYPELESS")
976   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
976     Возвращает TEXT("DXGI_FORMAT_R32G32B32A32_FLOAT")
977   Ветка DXGI_FORMAT_R32G32B32A32_UINT
977     Возвращает TEXT("DXGI_FORMAT_R32G32B32A32_UINT")
978   Ветка DXGI_FORMAT_R32G32B32A32_SINT
978     Возвращает TEXT("DXGI_FORMAT_R32G32B32A32_SINT")
979   Ветка DXGI_FORMAT_R32G32B32_TYPELESS
979     Возвращает TEXT("DXGI_FORMAT_R32G32B32_TYPELESS")
980   Ветка DXGI_FORMAT_R32G32B32_FLOAT
980     Возвращает TEXT("DXGI_FORMAT_R32G32B32_FLOAT")
981   Ветка DXGI_FORMAT_R32G32B32_UINT
981     Возвращает TEXT("DXGI_FORMAT_R32G32B32_UINT")
982   Ветка DXGI_FORMAT_R32G32B32_SINT
982     Возвращает TEXT("DXGI_FORMAT_R32G32B32_SINT")
983   Ветка DXGI_FORMAT_R16G16B16A16_TYPELESS
983     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_TYPELESS")
984   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
984     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_FLOAT")
985   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
985     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_UNORM")
986   Ветка DXGI_FORMAT_R16G16B16A16_UINT
986     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_UINT")
987   Ветка DXGI_FORMAT_R16G16B16A16_SNORM
987     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_SNORM")
988   Ветка DXGI_FORMAT_R16G16B16A16_SINT
988     Возвращает TEXT("DXGI_FORMAT_R16G16B16A16_SINT")
989   Ветка DXGI_FORMAT_R32G32_TYPELESS
989     Возвращает TEXT("DXGI_FORMAT_R32G32_TYPELESS")
990   Ветка DXGI_FORMAT_R32G32_FLOAT
990     Возвращает TEXT("DXGI_FORMAT_R32G32_FLOAT")
991   Ветка DXGI_FORMAT_R32G32_UINT
991     Возвращает TEXT("DXGI_FORMAT_R32G32_UINT")
992   Ветка DXGI_FORMAT_R32G32_SINT
992     Возвращает TEXT("DXGI_FORMAT_R32G32_SINT")
993   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
993     Возвращает TEXT("DXGI_FORMAT_R32G8X24_TYPELESS")
994   Ветка DXGI_FORMAT_D32_FLOAT_S8X24_UINT
994     Возвращает TEXT("DXGI_FORMAT_D32_FLOAT_S8X24_UINT")
995   Ветка DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS
995     Возвращает TEXT("DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS")
996   Ветка DXGI_FORMAT_X32_TYPELESS_G8X24_UINT
996     Возвращает TEXT("DXGI_FORMAT_X32_TYPELESS_G8X24_UINT")
997   Ветка DXGI_FORMAT_R10G10B10A2_TYPELESS
997     Возвращает TEXT("DXGI_FORMAT_R10G10B10A2_TYPELESS")
998   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
998     Возвращает TEXT("DXGI_FORMAT_R10G10B10A2_UNORM")
999   Ветка DXGI_FORMAT_R10G10B10A2_UINT
999     Возвращает TEXT("DXGI_FORMAT_R10G10B10A2_UINT")
1000   Ветка DXGI_FORMAT_R11G11B10_FLOAT
1000     Возвращает TEXT("DXGI_FORMAT_R11G11B10_FLOAT")
1001   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
1001     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_TYPELESS")
1002   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
1002     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_UNORM")
1003   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
1003     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_UNORM_SRGB")
1004   Ветка DXGI_FORMAT_R8G8B8A8_UINT
1004     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_UINT")
1005   Ветка DXGI_FORMAT_R8G8B8A8_SNORM
1005     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_SNORM")
1006   Ветка DXGI_FORMAT_R8G8B8A8_SINT
1006     Возвращает TEXT("DXGI_FORMAT_R8G8B8A8_SINT")
1007   Ветка DXGI_FORMAT_R16G16_TYPELESS
1007     Возвращает TEXT("DXGI_FORMAT_R16G16_TYPELESS")
1008   Ветка DXGI_FORMAT_R16G16_FLOAT
1008     Возвращает TEXT("DXGI_FORMAT_R16G16_FLOAT")
1009   Ветка DXGI_FORMAT_R16G16_UNORM
1009     Возвращает TEXT("DXGI_FORMAT_R16G16_UNORM")
1010   Ветка DXGI_FORMAT_R16G16_UINT
1010     Возвращает TEXT("DXGI_FORMAT_R16G16_UINT")
1011   Ветка DXGI_FORMAT_R16G16_SNORM
1011     Возвращает TEXT("DXGI_FORMAT_R16G16_SNORM")
1012   Ветка DXGI_FORMAT_R16G16_SINT
1012     Возвращает TEXT("DXGI_FORMAT_R16G16_SINT")
1013   Ветка DXGI_FORMAT_R32_TYPELESS
1013     Возвращает TEXT("DXGI_FORMAT_R32_TYPELESS")
1014   Ветка DXGI_FORMAT_D32_FLOAT
1014     Возвращает TEXT("DXGI_FORMAT_D32_FLOAT")
1015   Ветка DXGI_FORMAT_R32_FLOAT
1015     Возвращает TEXT("DXGI_FORMAT_R32_FLOAT")
1016   Ветка DXGI_FORMAT_R32_UINT
1016     Возвращает TEXT("DXGI_FORMAT_R32_UINT")
1017   Ветка DXGI_FORMAT_R32_SINT
1017     Возвращает TEXT("DXGI_FORMAT_R32_SINT")
1018   Ветка DXGI_FORMAT_R24G8_TYPELESS
1018     Возвращает TEXT("DXGI_FORMAT_R24G8_TYPELESS")
1019   Ветка DXGI_FORMAT_D24_UNORM_S8_UINT
1019     Возвращает TEXT("DXGI_FORMAT_D24_UNORM_S8_UINT")
1020   Ветка DXGI_FORMAT_R24_UNORM_X8_TYPELESS
1020     Возвращает TEXT("DXGI_FORMAT_R24_UNORM_X8_TYPELESS")
1021   Ветка DXGI_FORMAT_X24_TYPELESS_G8_UINT
1021     Возвращает TEXT("DXGI_FORMAT_X24_TYPELESS_G8_UINT")
1022   Ветка DXGI_FORMAT_R8G8_TYPELESS
1022     Возвращает TEXT("DXGI_FORMAT_R8G8_TYPELESS")
1023   Ветка DXGI_FORMAT_R8G8_UNORM
1023     Возвращает TEXT("DXGI_FORMAT_R8G8_UNORM")
1024   Ветка DXGI_FORMAT_R8G8_UINT
1024     Возвращает TEXT("DXGI_FORMAT_R8G8_UINT")
1025   Ветка DXGI_FORMAT_R8G8_SNORM
1025     Возвращает TEXT("DXGI_FORMAT_R8G8_SNORM")
1026   Ветка DXGI_FORMAT_R8G8_SINT
1026     Возвращает TEXT("DXGI_FORMAT_R8G8_SINT")
1027   Ветка DXGI_FORMAT_R16_TYPELESS
1027     Возвращает TEXT("DXGI_FORMAT_R16_TYPELESS")
1028   Ветка DXGI_FORMAT_R16_FLOAT
1028     Возвращает TEXT("DXGI_FORMAT_R16_FLOAT")
1029   Ветка DXGI_FORMAT_D16_UNORM
1029     Возвращает TEXT("DXGI_FORMAT_D16_UNORM")
1030   Ветка DXGI_FORMAT_R16_UNORM
1030     Возвращает TEXT("DXGI_FORMAT_R16_UNORM")
1031   Ветка DXGI_FORMAT_R16_UINT
1031     Возвращает TEXT("DXGI_FORMAT_R16_UINT")
1032   Ветка DXGI_FORMAT_R16_SNORM
1032     Возвращает TEXT("DXGI_FORMAT_R16_SNORM")
1033   Ветка DXGI_FORMAT_R16_SINT
1033     Возвращает TEXT("DXGI_FORMAT_R16_SINT")
1034   Ветка DXGI_FORMAT_R8_TYPELESS
1034     Возвращает TEXT("DXGI_FORMAT_R8_TYPELESS")
1035   Ветка DXGI_FORMAT_R8_UNORM
1035     Возвращает TEXT("DXGI_FORMAT_R8_UNORM")
1036   Ветка DXGI_FORMAT_R8_UINT
1036     Возвращает TEXT("DXGI_FORMAT_R8_UINT")
1037   Ветка DXGI_FORMAT_R8_SNORM
1037     Возвращает TEXT("DXGI_FORMAT_R8_SNORM")
1038   Ветка DXGI_FORMAT_R8_SINT
1038     Возвращает TEXT("DXGI_FORMAT_R8_SINT")
1039   Ветка DXGI_FORMAT_A8_UNORM
1039     Возвращает TEXT("DXGI_FORMAT_A8_UNORM")
1040   Ветка DXGI_FORMAT_R1_UNORM
1040     Возвращает TEXT("DXGI_FORMAT_R1_UNORM")
1041   Ветка DXGI_FORMAT_R9G9B9E5_SHAREDEXP
1041     Возвращает TEXT("DXGI_FORMAT_R9G9B9E5_SHAREDEXP")
1042   Ветка DXGI_FORMAT_R8G8_B8G8_UNORM
1042     Возвращает TEXT("DXGI_FORMAT_R8G8_B8G8_UNORM")
1043   Ветка DXGI_FORMAT_G8R8_G8B8_UNORM
1043     Возвращает TEXT("DXGI_FORMAT_G8R8_G8B8_UNORM")
1044   Ветка DXGI_FORMAT_BC1_TYPELESS
1044     Возвращает TEXT("DXGI_FORMAT_BC1_TYPELESS")
1045   Ветка DXGI_FORMAT_BC1_UNORM
1045     Возвращает TEXT("DXGI_FORMAT_BC1_UNORM")
1046   Ветка DXGI_FORMAT_BC1_UNORM_SRGB
1046     Возвращает TEXT("DXGI_FORMAT_BC1_UNORM_SRGB")
1047   Ветка DXGI_FORMAT_BC2_TYPELESS
1047     Возвращает TEXT("DXGI_FORMAT_BC2_TYPELESS")
1048   Ветка DXGI_FORMAT_BC2_UNORM
1048     Возвращает TEXT("DXGI_FORMAT_BC2_UNORM")
1049   Ветка DXGI_FORMAT_BC2_UNORM_SRGB
1049     Возвращает TEXT("DXGI_FORMAT_BC2_UNORM_SRGB")
1050   Ветка DXGI_FORMAT_BC3_TYPELESS
1050     Возвращает TEXT("DXGI_FORMAT_BC3_TYPELESS")
1051   Ветка DXGI_FORMAT_BC3_UNORM
1051     Возвращает TEXT("DXGI_FORMAT_BC3_UNORM")
1052   Ветка DXGI_FORMAT_BC3_UNORM_SRGB
1052     Возвращает TEXT("DXGI_FORMAT_BC3_UNORM_SRGB")
1053   Ветка DXGI_FORMAT_BC4_TYPELESS
1053     Возвращает TEXT("DXGI_FORMAT_BC4_TYPELESS")
1054   Ветка DXGI_FORMAT_BC4_UNORM
1054     Возвращает TEXT("DXGI_FORMAT_BC4_UNORM")
1055   Ветка DXGI_FORMAT_BC4_SNORM
1055     Возвращает TEXT("DXGI_FORMAT_BC4_SNORM")
1056   Ветка DXGI_FORMAT_BC5_TYPELESS
1056     Возвращает TEXT("DXGI_FORMAT_BC5_TYPELESS")
1057   Ветка DXGI_FORMAT_BC5_UNORM
1057     Возвращает TEXT("DXGI_FORMAT_BC5_UNORM")
1058   Ветка DXGI_FORMAT_BC5_SNORM
1058     Возвращает TEXT("DXGI_FORMAT_BC5_SNORM")
1059   Ветка DXGI_FORMAT_B5G6R5_UNORM
1059     Возвращает TEXT("DXGI_FORMAT_B5G6R5_UNORM")
1060   Ветка DXGI_FORMAT_B5G5R5A1_UNORM
1060     Возвращает TEXT("DXGI_FORMAT_B5G5R5A1_UNORM")
1061   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
1061     Возвращает TEXT("DXGI_FORMAT_B8G8R8A8_UNORM")
1062   Ветка DXGI_FORMAT_B8G8R8X8_UNORM
1062     Возвращает TEXT("DXGI_FORMAT_B8G8R8X8_UNORM")
1063   Ветка DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM
1063     Возвращает TEXT("DXGI_FORMAT_R10G10B10_XR_BIAS_A2_UNORM")
1064   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
1064     Возвращает TEXT("DXGI_FORMAT_B8G8R8A8_TYPELESS")
1065   Ветка DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
1065     Возвращает TEXT("DXGI_FORMAT_B8G8R8A8_UNORM_SRGB")
1066   Ветка DXGI_FORMAT_B8G8R8X8_TYPELESS
1066     Возвращает TEXT("DXGI_FORMAT_B8G8R8X8_TYPELESS")
1067   Ветка DXGI_FORMAT_B8G8R8X8_UNORM_SRGB
1067     Возвращает TEXT("DXGI_FORMAT_B8G8R8X8_UNORM_SRGB")
1068   Ветка DXGI_FORMAT_BC6H_TYPELESS
1068     Возвращает TEXT("DXGI_FORMAT_BC6H_TYPELESS")
1069   Ветка DXGI_FORMAT_BC6H_UF16
1069     Возвращает TEXT("DXGI_FORMAT_BC6H_UF16")
1070   Ветка DXGI_FORMAT_BC6H_SF16
1070     Возвращает TEXT("DXGI_FORMAT_BC6H_SF16")
1071   Ветка DXGI_FORMAT_BC7_TYPELESS
1071     Возвращает TEXT("DXGI_FORMAT_BC7_TYPELESS")
1072   Ветка DXGI_FORMAT_BC7_UNORM
1072     Возвращает TEXT("DXGI_FORMAT_BC7_UNORM")
1073   Ветка DXGI_FORMAT_BC7_UNORM_SRGB
1073     Возвращает TEXT("DXGI_FORMAT_BC7_UNORM_SRGB")
1074   Ветка DXGI_FORMAT_AYUV
1074     Возвращает TEXT("DXGI_FORMAT_AYUV")
1075   Ветка DXGI_FORMAT_Y410
1075     Возвращает TEXT("DXGI_FORMAT_Y410")
1076   Ветка DXGI_FORMAT_Y416
1076     Возвращает TEXT("DXGI_FORMAT_Y416")
1077   Ветка DXGI_FORMAT_NV12
1077     Возвращает TEXT("DXGI_FORMAT_NV12")
1078   Ветка DXGI_FORMAT_P010
1078     Возвращает TEXT("DXGI_FORMAT_P010")
1079   Ветка DXGI_FORMAT_P016
1079     Возвращает TEXT("DXGI_FORMAT_P016")
1080   Ветка DXGI_FORMAT_420_OPAQUE
1080     Возвращает TEXT("DXGI_FORMAT_420_OPAQUE")
1081   Ветка DXGI_FORMAT_YUY2
1081     Возвращает TEXT("DXGI_FORMAT_YUY2")
1082   Ветка DXGI_FORMAT_Y210
1082     Возвращает TEXT("DXGI_FORMAT_Y210")
1083   Ветка DXGI_FORMAT_Y216
1083     Возвращает TEXT("DXGI_FORMAT_Y216")
1084   Ветка DXGI_FORMAT_NV11
1084     Возвращает TEXT("DXGI_FORMAT_NV11")
1085   Ветка DXGI_FORMAT_AI44
1085     Возвращает TEXT("DXGI_FORMAT_AI44")
1086   Ветка DXGI_FORMAT_IA44
1086     Возвращает TEXT("DXGI_FORMAT_IA44")
1087   Ветка DXGI_FORMAT_P8
1087     Возвращает TEXT("DXGI_FORMAT_P8")
1088   Ветка DXGI_FORMAT_A8P8
1088     Возвращает TEXT("DXGI_FORMAT_A8P8")
1089   Ветка DXGI_FORMAT_B4G4R4A4_UNORM
1089     Возвращает TEXT("DXGI_FORMAT_B4G4R4A4_UNORM")
1090   Ветка DXGI_FORMAT_P208
1090     Возвращает TEXT("DXGI_FORMAT_P208")
1091   Ветка DXGI_FORMAT_V208
1091     Возвращает TEXT("DXGI_FORMAT_V208")
1092   Ветка DXGI_FORMAT_V408
1092     Возвращает TEXT("DXGI_FORMAT_V408")
1093   Ветка 189
1093     Возвращает TEXT("DXGI_FORMAT_SAMPLER_FEEDBACK_MIN_MIP_OPAQUE")
1094   Ветка 190
1094     Возвращает TEXT("DXGI_FORMAT_SAMPLER_FEEDBACK_MIP_REGION_USED_OPAQUE")
```

<a id="sym-1267967"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 50 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogD3D12RHI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1267968"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 51 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogD3D12GapRecorder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1267969"></a>

## FD3D12AdapterChild::FD3D12AdapterChild

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 59 · function

```
FD3D12AdapterChild::FD3D12AdapterChild(FD3D12Adapter * InParent=nullptr)
```

AST · строки 59–59

```
59 Инициализирует — : ParentAdapter(InParent)
59 Пустое тело функции.
```

<a id="sym-1267970"></a>

## FD3D12AdapterChild::GetParentAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 61 · function

```
FD3D12Adapter * FD3D12AdapterChild::GetParentAdapter() const
```

AST · строки 61–67

```
65 Вызывает check(ParentAdapter != nullptr)
66 Возвращает ParentAdapter
```

<a id="sym-1267971"></a>

## FD3D12AdapterChild::SetParentAdapter

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 70 · function

```
void FD3D12AdapterChild::SetParentAdapter(FD3D12Adapter * InParent)
```

AST · строки 70–74

```
72 Вызывает check(ParentAdapter == nullptr)
73 Записывает в ParentAdapter значение InParent
```

<a id="sym-1267972"></a>

## FD3D12DeviceChild::FD3D12DeviceChild

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 83 · function

```
FD3D12DeviceChild::FD3D12DeviceChild(FD3D12Device * InParent=nullptr)
```

AST · строки 83–83

```
83 Инициализирует — : Parent(InParent)
83 Пустое тело функции.
```

<a id="sym-1267973"></a>

## FD3D12DeviceChild::GetParentDevice

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 85 · function

```
FD3D12Device * FD3D12DeviceChild::GetParentDevice() const
```

AST · строки 85–91

```
89 Вызывает check(Parent != nullptr)
90 Возвращает Parent
```

<a id="sym-1267974"></a>

## FD3D12DeviceChild::GetParentDevice_Unsafe

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 93 · function

```
FD3D12Device * FD3D12DeviceChild::GetParentDevice_Unsafe() const
```

AST · строки 93–96

```
95 Возвращает Parent
```

<a id="sym-1267975"></a>

## FD3D12GPUObject::FD3D12GPUObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 102 · function

```
FD3D12GPUObject::FD3D12GPUObject(FRHIGPUMask InGPUMask,FRHIGPUMask InVisibiltyMask)
```

Границы Ctags · строки 102–109

```
107 Пустое тело функции.
```

<a id="sym-1267976"></a>

## FD3D12GPUObject::GetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 112 · function

```
FRHIGPUMask FD3D12GPUObject::GetGPUMask() const
```

AST · строки 112–112

```
112 Возвращает GPUMask
```

<a id="sym-1267977"></a>

## FD3D12GPUObject::GetVisibilityMask

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 113 · function

```
FRHIGPUMask FD3D12GPUObject::GetVisibilityMask() const
```

AST · строки 113–113

```
113 Возвращает VisibilityMask
```

<a id="sym-1267978"></a>

## FD3D12GPUObject::GetGPUMask

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 115 · function

```
SGPU_CONSTEXPR FRHIGPUMask FD3D12GPUObject::GetGPUMask() const
```

Возвращает результат FRHIGPUMask::GPU0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FRHIGPUMask::GPU0()
```

<a id="sym-1267979"></a>

## FD3D12GPUObject::GetVisibilityMask

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 116 · function

```
SGPU_CONSTEXPR FRHIGPUMask FD3D12GPUObject::GetVisibilityMask() const
```

Возвращает результат FRHIGPUMask::GPU0 без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает FRHIGPUMask::GPU0()
```

<a id="sym-1267980"></a>

## FD3D12SingleNodeGPUObject::FD3D12SingleNodeGPUObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 130 · function

```
FD3D12SingleNodeGPUObject::FD3D12SingleNodeGPUObject(FRHIGPUMask GPUMask)
```

AST · строки 130–135

```
131 Инициализирует — : FD3D12GPUObject(GPUMask, GPUMask) #if WITH_MGPU , GPUIndex(GPUMask.ToIndex())
135 Пустое тело функции.
```

<a id="sym-1267981"></a>

## FD3D12SingleNodeGPUObject::GetGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 138 · function

```
uint32 FD3D12SingleNodeGPUObject::GetGPUIndex() const
```

AST · строки 138–141

```
140 Возвращает GPUIndex
```

<a id="sym-1267982"></a>

## FD3D12SingleNodeGPUObject::GetGPUIndex

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 143 · function

```
SGPU_CONSTEXPR uint32 FD3D12SingleNodeGPUObject::GetGPUIndex() const
```

AST · строки 143–143

```
143 Возвращает 0
```

<a id="sym-1267983"></a>

## FD3D12MultiNodeGPUObject::FD3D12MultiNodeGPUObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 155 · function

```
FD3D12MultiNodeGPUObject::FD3D12MultiNodeGPUObject(FRHIGPUMask NodeMask,FRHIGPUMask VisibiltyMask)
```

AST · строки 155–159

```
156 Инициализирует — : FD3D12GPUObject(NodeMask, VisibiltyMask)
158 Вызывает check(NodeMask.Intersects(VisibiltyMask))
```

<a id="sym-1267984"></a>

## FD3D12LinkedAdapterObject::~FD3D12LinkedAdapterObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 169 · function

```
FD3D12LinkedAdapterObject::~FD3D12LinkedAdapterObject()
```

AST · строки 169–188

```
171 Если (IsHeadLink())
175   Объявляет — TArray<FLinkedObjectIterator, TInlineAllocator<MAX_NUM_GPUS>> ObjectsToBeReleased;
178   Цикл — for (auto It = ++FLinkedObjectIterator(this); It; ++It)
180     Вызывает ObjectsToBeReleased.Add(It)
182   Перебор — for (auto ObjectToRelease : ObjectsToBeReleased)
184     Вызывает ObjectToRelease->Release()
186   Вызывает ObjectsToBeReleased.Empty()
```

<a id="sym-1267985"></a>

## FD3D12LinkedAdapterObject::IsHeadLink

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 190 · function

```
bool FD3D12LinkedAdapterObject::IsHeadLink() const
```

AST · строки 190–193

```
192 Возвращает GetFirstLinkedObject() == this
```

<a id="sym-1267986"></a>

## FD3D12LinkedAdapterObject::CreateLinkedObjects

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 200 · function

```
ReturnType * FD3D12LinkedAdapterObject::CreateLinkedObjects(FRHIGPUMask GPUMask,const CreationParameterFunction & pfnGetCreationParameter,const CreationCoreFunction & pfnCreationCore)
```

AST · строки 200–237

```
202 Объявляет — ReturnType* ObjectOut = nullptr;
204 Ветка препроцессора — #if WITH_MGPU
205   Перебор — for (uint32 GPUIndex : GPUMask)
207     Объявляет — ReturnType* NewObject = pfnCreationCore(pfnGetCreationParameter(GPUIndex), ObjectOut);
208     Вызывает CA_ASSUME(NewObject != nullptr)
209     Если (ObjectOut == nullptr)
212       Записывает в ObjectOut значение NewObject
214     Иначе
216       Вызывает NewObject->AddRef()
218     Записывает в ObjectOut->LinkedObjects.Objects[GPUIndex] значение NewObject
221   Если (ObjectOut != nullptr)
223     Записывает в ObjectOut->LinkedObjects.GPUMask значение GPUMask
226     Цикл — for (auto GPUIterator = ++FRHIGPUMask::FIterator(GPUMask); GPUIterator; ++GPUIterator)
228       Записывает в ObjectOut->GetLinkedObject(*GPUIterator)->LinkedObjects значение ObjectOut->LinkedObjects
231   Ветка препроцессора — #else
232     Вызывает check(GPUMask == FRHIGPUMask::GPU0())
233     Записывает в ObjectOut значение pfnCreationCore(pfnGetCreationParameter(0), nullptr)
236 Возвращает ObjectOut
```

<a id="sym-1267987"></a>

## FD3D12LinkedAdapterObject::GetLinkedObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 239 · function

```
ObjectType * FD3D12LinkedAdapterObject::GetLinkedObject(uint32 GPUIndex) const
```

AST · строки 239–247

```
241 Ветка препроцессора — #if WITH_MGPU
242   Возвращает LinkedObjects.Objects[GPUIndex]
243   Ветка препроцессора — #else
244     Вызывает checkSlow(GPUIndex == 0)
245     Возвращает GetFirstLinkedObject()
```

<a id="sym-1267988"></a>

## FD3D12LinkedAdapterObject::GetFirstLinkedObject

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 249 · function

```
ObjectType * FD3D12LinkedAdapterObject::GetFirstLinkedObject() const
```

AST · строки 249–256

```
251 Ветка препроцессора — #if WITH_MGPU
252   Возвращает LinkedObjects.Objects[LinkedObjects.GPUMask.GetFirstIndex()]
253   Ветка препроцессора — #else
254     Возвращает static_cast<ObjectType*>(const_cast<FD3D12LinkedAdapterObject*>(this))
```

<a id="sym-1267989"></a>

## FD3D12LinkedAdapterObject::GetLinkedObjectsGPUMask

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 258 · function

```
FRHIGPUMask FD3D12LinkedAdapterObject::GetLinkedObjectsGPUMask() const
```

AST · строки 258–265

```
260 Ветка препроцессора — #if WITH_MGPU
261   Возвращает LinkedObjects.GPUMask
262   Ветка препроцессора — #else
263     Возвращает FRHIGPUMask::GPU0()
```

<a id="sym-1267990"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::FLinkedObjectIterator

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 270 · function

```
FD3D12LinkedAdapterObject::FLinkedObjectIterator::FLinkedObjectIterator(FD3D12LinkedAdapterObject * InObject)
```

AST · строки 270–279

```
271 Инициализирует — : GPUIterator(0) , Object(nullptr)
274 Если (InObject != nullptr)
276   Записывает в GPUIterator значение FRHIGPUMask::FIterator(InObject->GetLinkedObjectsGPUMask())
277   Записывает в Object значение InObject->GetLinkedObject(*GPUIterator)
```

<a id="sym-1267991"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ++

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 281 · function

```
FLinkedObjectIterator & FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ++()
```

Границы Ctags · строки 281–285

```
283 Записывает в Object значение ++GPUIterator ? Object->GetLinkedObject(*GPUIterator) : nullptr
284 Возвращает *this
```

<a id="sym-1267992"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator bool

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 287 · function

```
FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator bool() const
```

Результат определяет оператор != для левого операнда Object и правого операнда nullptr.

Границы Ctags · строки 287–287

```
287 Возвращает Object != nullptr
```

<a id="sym-1267993"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator !

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 288 · function

```
bool FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator !() const
```

Результат определяет оператор == для левого операнда Object и правого операнда nullptr.

AST · строки 288–288

```
288 Возвращает Object == nullptr
```

<a id="sym-1267994"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ==

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 290 · function

```
bool FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ==(FLinkedObjectIterator & Other) const
```

Результат определяет оператор == для левого операнда Object и правого операнда Other.Object.

AST · строки 290–290

```
290 Возвращает Object == Other.Object
```

<a id="sym-1267995"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator !=

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 291 · function

```
bool FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator !=(FLinkedObjectIterator & Other) const
```

Результат определяет оператор != для левого операнда Object и правого операнда Other.Object.

AST · строки 291–291

```
291 Возвращает Object != Other.Object
```

<a id="sym-1267996"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator *

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 293 · function

```
ObjectType & FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator *() const
```

Границы Ctags · строки 293–293

```
293 Возвращает *Object
```

<a id="sym-1267997"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ->

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 294 · function

```
ObjectType * FD3D12LinkedAdapterObject::FLinkedObjectIterator::operator ->() const
```

AST · строки 294–294

```
294 Возвращает Object
```

<a id="sym-1267998"></a>

## FD3D12LinkedAdapterObject::FLinkedObjectIterator::Get

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 295 · function

```
ObjectType * FD3D12LinkedAdapterObject::FLinkedObjectIterator::Get() const
```

AST · строки 295–295

```
295 Возвращает Object
```

<a id="sym-1267999"></a>

## FD3D12LinkedAdapterObject::begin

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 302 · function

```
FLinkedObjectIterator FD3D12LinkedAdapterObject::begin()
```

Возвращает результат FLinkedObjectIterator с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–302

```
302 Возвращает FLinkedObjectIterator(this)
```

<a id="sym-1268000"></a>

## FD3D12LinkedAdapterObject::end

Source/Runtime/D3D12RHI/Private/D3D12RHICommon.h, строка 303 · function

```
FLinkedObjectIterator FD3D12LinkedAdapterObject::end()
```

Возвращает результат FLinkedObjectIterator с аргументами nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–303

```
303 Возвращает FLinkedObjectIterator(nullptr)
```

