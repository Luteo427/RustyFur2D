# Записи 1577001–1578000

[По модулям](README.md) · [Предыдущий том](symbols-1577.md) · [Следующий том](symbols-1579.md)

<a id="sym-1577001"></a>

## StorageServer::FCacheJournalSimple::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 24 · prototype

```
void StorageServer::FCacheJournalSimple::InvalidateAll()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576989)

<a id="sym-1577002"></a>

## StorageServer::FCacheJournalSimple::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 25 · prototype

```
void StorageServer::FCacheJournalSimple::Invalidate(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576990)

<a id="sym-1577003"></a>

## StorageServer::FCacheJournalSimple::SetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 27 · prototype

```
bool StorageServer::FCacheJournalSimple::SetChunkInfo(const FIoChunkId & ChunkId,const TOptional<uint64> & OptModTag,const TOptional<int64> & OptRawSize,const TOptional<int32> & OptRawBlockSize)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576991)

<a id="sym-1577004"></a>

## StorageServer::FCacheJournalSimple::TryGetChunkInfo

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 33 · prototype

```
bool StorageServer::FCacheJournalSimple::TryGetChunkInfo(const FIoChunkId & ChunkId,FCacheChunkInfo & OutChunkInfo)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576992)

<a id="sym-1577005"></a>

## StorageServer::FCacheJournalSimple::AddEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 38 · prototype

```
bool StorageServer::FCacheJournalSimple::AddEntry(const FIoChunkId & ChunkId,const FCacheEntry & Entry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576993)

<a id="sym-1577006"></a>

## StorageServer::FCacheJournalSimple::TryGetEntry

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 42 · prototype

```
bool StorageServer::FCacheJournalSimple::TryGetEntry(const FIoChunkId & ChunkId,const uint64 ChunkOffset,const uint64 ChunkSize,FCacheEntry & OutEntry)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576994)

<a id="sym-1577007"></a>

## StorageServer::FCacheJournalSimple::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 49 · prototype

```
void StorageServer::FCacheJournalSimple::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576995)

<a id="sym-1577008"></a>

## StorageServer::FCacheJournalSimple::IterateCacheEntriesForChunkId

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 52 · prototype

```
void StorageServer::FCacheJournalSimple::IterateCacheEntriesForChunkId(const FIoChunkId & ChunkId,TFunctionRef<void (const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576996)

<a id="sym-1577009"></a>

## StorageServer::FCacheJournalSimple::IterateCacheEntries

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 56 · prototype

```
void StorageServer::FCacheJournalSimple::IterateCacheEntries(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheEntry & Entry)> Callback)
```

[Разбор связанной реализации](symbols-1577.md#sym-1576997)

<a id="sym-1577010"></a>

## StorageServer::FCacheJournalSimple::FlushImmediate

Source/Runtime/StorageServerClient/Private/Cache/CacheJournalSimple.h, строка 72 · prototype

```
void StorageServer::FCacheJournalSimple::FlushImmediate()
```

[Разбор связанной реализации](symbols-1577.md#sym-1576998)

<a id="sym-1577011"></a>

## StorageServer::ICacheStorage::~ICacheStorage

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 20 · prototype

```
StorageServer::ICacheStorage::~ICacheStorage()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577012"></a>

## StorageServer::ICacheStorage::IsNewlyCreatedStorage

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 23 · function

```
bool StorageServer::ICacheStorage::IsNewlyCreatedStorage()
```

AST · строки 23–26

```
25 Возвращает bNewlyCreatedStorage
```

<a id="sym-1577013"></a>

## StorageServer::ICacheStorage::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 28 · prototype

```
void StorageServer::ICacheStorage::Flush()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577014"></a>

## StorageServer::ICacheStorage::GetSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 30 · prototype

```
uint64 StorageServer::ICacheStorage::GetSize() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577015"></a>

## StorageServer::ICacheStorage::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 32 · prototype

```
void StorageServer::ICacheStorage::Invalidate(const uint64 Offset,const uint64 Size)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577016"></a>

## StorageServer::ICacheStorage::Read

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 34 · prototype

```
FIoBuffer StorageServer::ICacheStorage::Read(const uint64 Offset,const uint64 ReadSize,TOptional<FIoBuffer> OptDestination)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577017"></a>

## StorageServer::ICacheStorage::WriteAsync

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 40 · prototype

```
void StorageServer::ICacheStorage::WriteAsync(const uint64 Offset,const void * Buffer,const uint64 WriteSize)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577018"></a>

## StorageServer::ICacheStorage::GetBackingFileNames

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 53 · function

```
TArray<TTuple<FString,uint64>> StorageServer::ICacheStorage::GetBackingFileNames(const TCHAR * FileNamePrefix,const uint64 FileSizeTmp)
```

AST · строки 53–70

```
55 Объявляет — TArray<TTuple<FString, uint64>> BackingFiles;
56 Вызывает BackingFiles.SetNum(FMath::DivideAndRoundUp(FileSizeTmp, MaxCacheFileSize))
58 Объявляет — const uint64 SizeOfLastFile = FileSizeTmp - MaxCacheFileSize * (BackingFiles.Num() - 1);
60 Цикл — for (int32 i = 0; i < BackingFiles.Num(); ++i)
63   Объявляет — const FString FileName = FString::Printf(TEXT("%s%u"), FileNamePrefix, i);
64   Объявляет — const uint64 DesiredFileSize = i == BackingFiles.Num() - 1 ? SizeOfLastFile : MaxCacheFileSize;
66   Записывает в BackingFiles[i] значение { FileName, DesiredFileSize }
69 Возвращает BackingFiles
```

<a id="sym-1577019"></a>

## StorageServer::ICacheStorage::GetBackingIntervals

Source/Runtime/StorageServerClient/Private/Cache/CacheStorage.h, строка 72 · function

```
bool StorageServer::ICacheStorage::GetBackingIntervals(const uint64 Offset,const uint64 Size,uint32 & IndexA,uint64 & OffsetA,uint64 & SizeA,uint32 & IndexB,uint64 & OffsetB,uint64 & SizeB)
```

AST · строки 72–101

```
76 Записывает в IndexA значение FMath::DivideAndRoundDown(Offset, MaxCacheFileSize)
77 Записывает в IndexB значение FMath::DivideAndRoundDown(Offset + Size - 1, MaxCacheFileSize)
80 Если (!ensureAlways(IndexA + 1 >= IndexB))
82   Возвращает false
85 Если (IndexA == IndexB)
87   Записывает в OffsetA значение Offset - IndexA * MaxCacheFileSize
88   Записывает в SizeA значение Size
89   Записывает в OffsetB значение 0
90   Записывает в SizeB значение 0
91   Возвращает true
93 Иначе
95   Записывает в OffsetA значение Offset - IndexA * MaxCacheFileSize
96   Записывает в SizeA значение IndexB * MaxCacheFileSize - Offset
97   Записывает в OffsetB значение 0
98   Записывает в SizeB значение Size - SizeA
99   Возвращает true
```

<a id="sym-1577020"></a>

## StorageServer::FCacheStorageBlocking::FCacheStorageBlocking

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 16 · function

```
StorageServer::FCacheStorageBlocking::FCacheStorageBlocking(const TCHAR * FileNamePrefix,const uint64 FileSizeTmp)
```

AST · строки 16–47

```
18 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
20 Объявляет — const TArray<TTuple<FString, uint64>> BackingFileNames = GetBackingFileNames(FileNamePrefix, FileSizeTmp);
22 Вызывает BackingFiles.SetNum(BackingFileNames.Num())
23 Записывает в FileSize значение 0
25 Цикл — for (int32 i = 0; i < BackingFiles.Num(); ++i)
27   Объявляет — const FString& FileName = BackingFileNames[i].Key;
28   Объявляет — const uint64 DesiredFileSize = BackingFileNames[i].Value;
31   Объявляет — IFileHandle* BackingFile = PlatformFile.OpenWrite(*FileName, true, true);
32   Если (!ensureAlwaysMsgf(BackingFile, TEXT("Can't open storage server backing file '%s'"), *FileName))
34     Завершает вызов без значения
37   Если (BackingFile->Size() != DesiredFileSize)
39     Вызывает BackingFile->Truncate(DesiredFileSize)
40     Записывает в bNewlyCreatedStorage значение true
43   Обновляет FileSize операцией += с BackingFile->Size()
45   Записывает в BackingFiles[i] значение TUniquePtr<IFileHandle>(BackingFile)
```

<a id="sym-1577021"></a>

## StorageServer::FCacheStorageBlocking::~FCacheStorageBlocking

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 49 · function

```
StorageServer::FCacheStorageBlocking::~FCacheStorageBlocking()
```

Передаёт управление FlushTask.Wait без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 49–52

```
51 Вызывает FlushTask.Wait()
```

<a id="sym-1577022"></a>

## StorageServer::FCacheStorageBlocking::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 54 · function

```
void StorageServer::FCacheStorageBlocking::Flush()
```

Передаёт управление Flush с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 54–58

```
57 Вызывает Flush(true)
```

<a id="sym-1577023"></a>

## StorageServer::FCacheStorageBlocking::GetSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 60 · function

```
uint64 StorageServer::FCacheStorageBlocking::GetSize() const
```

AST · строки 60–63

```
62 Возвращает FileSize
```

<a id="sym-1577024"></a>

## StorageServer::FCacheStorageBlocking::Read

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 65 · function

```
FIoBuffer StorageServer::FCacheStorageBlocking::Read(const uint64 Offset,const uint64 ReadSize,TOptional<FIoBuffer> OptDestination)
```

AST · строки 65–72

```
68 Объявляет — FIoBuffer Destination = OptDestination.IsSet() && OptDestination->GetSize() >= ReadSize ? OptDestination.GetValue() : FIoBuffer(ReadSize);
69 Вызывает Destination.SetSize(ReadSize)
70 Вызывает BackingReadAt(Offset, Destination.GetData(), ReadSize)
71 Возвращает Destination
```

<a id="sym-1577025"></a>

## StorageServer::FCacheStorageBlocking::WriteAsync

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 74 · function

```
void StorageServer::FCacheStorageBlocking::WriteAsync(const uint64 Offset,const void * Buffer,const uint64 WriteSize)
```

AST · строки 74–107

```
76 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::WriteAsync)
79 Если (WriteSize >= Buffers.GetBack()->MaxDataSize / 2)
81   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::WriteAsync::SyncWrite)
82   Вызывает BackingWriteAt(Offset, Buffer, WriteSize)
84 Иначе
86   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::WriteAsync::Write)
87   Объявляет — bool bNeedsFlush = false;
88   Цикл с условием — while (true)
90     Если (bNeedsFlush)
93       Вызывает Flush(false)
96     Объявляет — FScopeLock ScopeLock(&BackLock);
97     Если (Buffers.GetBack()->Write(Offset, Buffer, WriteSize))
99       Завершает вызов без значения
101     Иначе
103       Записывает в bNeedsFlush значение true
```

<a id="sym-1577026"></a>

## StorageServer::FCacheStorageBlocking::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 109 · function

```
void StorageServer::FCacheStorageBlocking::Flush(bool bLazy)
```

AST · строки 109–153

```
111 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::Flush)
113 Объявляет — FScopeLock ScopeBackLock(&BackLock);
115 Если (!FlushTask.IsCompleted())
117   Если (bLazy)
119     Завершает вызов без значения
121   Иначе
123     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::Flush::FlushTaskWait)
124     Вызывает FlushTask.Wait()
129 Если (Buffers.GetBack()->Data.Num() == 0)
131   Завершает вызов без значения
134 Вызывает Buffers.Flip()
136 Вызывает TRACE_COUNTER_SET(FrontBuffer, Buffers.GetFront()->Data.Num())
137 Вызывает TRACE_COUNTER_SET(BackBuffer, Buffers.GetBack()->Data.Num())
139 Записывает в FlushTask значение UE::Tasks::Launch(TEXT("CacheStorageFlush"), [this]() { FScopeLock ScopeFrontLock(&FrontLock); FWriteQueue* Front = Buffers.GetFront(); for (const FWriteOp& Operation : Front->Operations) { TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::Flush::Write); BackingWriteAt(Operation.OffsetInFile, Operation.Data, Operation.Size); TRACE_COUNTER_SUBTRACT(FrontBuffer, Operation.Size); } Front->Empty(); }, LowLevelTasks::ETaskPriority::BackgroundNormal)
```

<a id="sym-1577027"></a>

## StorageServer::FCacheStorageBlocking::Flush::__anondb1367020102

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 140 · function

```
StorageServer::FCacheStorageBlocking::Flush::__anondb1367020102()
```

Лямбда AST · строки 140–152

```
139 Захват лямбды — [this]
141 Объявляет — FScopeLock ScopeFrontLock(&FrontLock);
142 Объявляет — FWriteQueue* Front = Buffers.GetFront();
144 Перебор — for (const FWriteOp& Operation : Front->Operations)
146   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FCacheStorageBlocking::Flush::Write)
147   Вызывает BackingWriteAt(Operation.OffsetInFile, Operation.Data, Operation.Size)
148   Вызывает TRACE_COUNTER_SUBTRACT(FrontBuffer, Operation.Size)
151 Вызывает Front->Empty()
```

<a id="sym-1577028"></a>

## StorageServer::FCacheStorageBlocking::BackingReadAt

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 155 · function

```
void StorageServer::FCacheStorageBlocking::BackingReadAt(const uint64 Offset,void * Buffer,const uint64 Size)
```

AST · строки 155–173

```
157 Объявляет — uint32 IndexA, IndexB;
158 Объявляет — uint64 OffsetA, SizeA, OffsetB, SizeB;
159 Если (!GetBackingIntervals(Offset, Size, IndexA, OffsetA, SizeA, IndexB, OffsetB, SizeB))
161   Завершает вызов без значения
164 Если (SizeA > 0)
166   Вызывает BackingFiles[IndexA]->ReadAt(static_cast<uint8*>(Buffer), SizeA, OffsetA)
169 Если (SizeB > 0)
171   Вызывает BackingFiles[IndexB]->ReadAt(static_cast<uint8*>(Buffer) + SizeA, SizeB, OffsetB)
```

<a id="sym-1577029"></a>

## StorageServer::FCacheStorageBlocking::BackingWriteAt

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 175 · function

```
void StorageServer::FCacheStorageBlocking::BackingWriteAt(const uint64 Offset,const void * Buffer,const uint64 Size)
```

AST · строки 175–197

```
177 Объявляет — uint32 IndexA, IndexB;
178 Объявляет — uint64 OffsetA, SizeA, OffsetB, SizeB;
179 Если (!GetBackingIntervals(Offset, Size, IndexA, OffsetA, SizeA, IndexB, OffsetB, SizeB))
181   Завершает вызов без значения
184 Объявляет — FScopeLock ScopeFileWriteLock(&FileWriteLock);
186 Если (SizeA > 0)
188   Вызывает BackingFiles[IndexA]->Seek(OffsetA)
189   Вызывает BackingFiles[IndexA]->Write(static_cast<const uint8*>(Buffer), SizeA)
192 Если (SizeB > 0)
194   Вызывает BackingFiles[IndexB]->Seek(OffsetB)
195   Вызывает BackingFiles[IndexB]->Write(static_cast<const uint8*>(Buffer) + SizeA, SizeB)
```

<a id="sym-1577030"></a>

## StorageServer::FCacheStorageBlocking::FWriteQueue::Write

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.cpp, строка 199 · function

```
bool StorageServer::FCacheStorageBlocking::FWriteQueue::Write(const uint64 OffsetInFile,const void * Buffer,const uint64 Size)
```

Границы Ctags · строки 199–229

```
201 Если (!CanStore(Size))
203   Возвращает false
206 Вызывает TRACE_COUNTER_ADD(BackBuffer, Size)
208 Объявляет — uint8* Ptr = Data.GetData() + Data.Num();
209 Вызывает Data.SetNum(Data.Num() + Size)
210 Вызывает FMemory::Memcpy(Ptr, Buffer, Size)
212 Объявляет — FWriteOp* Last = Operations.Num() > 0 ? &Operations.Last() : nullptr;
216 Если (Last != nullptr && Last->OffsetInFile + Last->Size == OffsetInFile)
218   Обновляет Last->Size операцией += с Size
220 Иначе
222   Объявляет — FWriteOp& New = Operations.AddDefaulted_GetRef();
223   Записывает в New.OffsetInFile значение OffsetInFile
224   Записывает в New.Size значение Size
225   Записывает в New.Data значение Ptr
228 Возвращает true
```

<a id="sym-1577031"></a>

## StorageServer::FCacheStorageBlocking::FCacheStorageBlocking

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 16 · prototype

```
StorageServer::FCacheStorageBlocking::FCacheStorageBlocking(const TCHAR * FileName,const uint64 FileSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577020)

<a id="sym-1577032"></a>

## StorageServer::FCacheStorageBlocking::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 19 · prototype

```
void StorageServer::FCacheStorageBlocking::Flush()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577022)

<a id="sym-1577033"></a>

## StorageServer::FCacheStorageBlocking::GetSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 21 · prototype

```
uint64 StorageServer::FCacheStorageBlocking::GetSize() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577023)

<a id="sym-1577034"></a>

## StorageServer::FCacheStorageBlocking::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 23 · function

```
void StorageServer::FCacheStorageBlocking::Invalidate(const uint64 Offset,const uint64 Size)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1577035"></a>

## StorageServer::FCacheStorageBlocking::Read

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 25 · prototype

```
FIoBuffer StorageServer::FCacheStorageBlocking::Read(const uint64 Offset,const uint64 ReadSize,TOptional<FIoBuffer> OptDestination)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577024)

<a id="sym-1577036"></a>

## StorageServer::FCacheStorageBlocking::WriteAsync

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 31 · prototype

```
void StorageServer::FCacheStorageBlocking::WriteAsync(const uint64 Offset,const void * Buffer,const uint64 WriteSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577025)

<a id="sym-1577037"></a>

## StorageServer::FCacheStorageBlocking::FWriteQueue::CanStore

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 53 · function

```
bool StorageServer::FCacheStorageBlocking::FWriteQueue::CanStore(const uint64 Size) const
```

AST · строки 53–56

```
55 Возвращает Data.Num() + Size <= MaxDataSize
```

<a id="sym-1577038"></a>

## StorageServer::FCacheStorageBlocking::FWriteQueue::Write

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 57 · prototype

```
bool StorageServer::FCacheStorageBlocking::FWriteQueue::Write(const uint64 OffsetInFile,const void * Buffer,const uint64 Size)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577030)

<a id="sym-1577039"></a>

## StorageServer::FCacheStorageBlocking::FWriteQueue::Empty

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 58 · function

```
void StorageServer::FCacheStorageBlocking::FWriteQueue::Empty()
```

AST · строки 58–62

```
60 Вызывает Operations.Empty()
61 Вызывает Data.Empty()
```

<a id="sym-1577040"></a>

## StorageServer::FCacheStorageBlocking::FDoubleBuffer::FDoubleBuffer

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 68 · function

```
StorageServer::FCacheStorageBlocking::FDoubleBuffer::FDoubleBuffer()
```

AST · строки 68–71

```
69 Инициализирует — : Front(&Queue1) , Back(&Queue2)
71 Пустое тело функции.
```

<a id="sym-1577041"></a>

## StorageServer::FCacheStorageBlocking::FDoubleBuffer::GetFront

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 73 · function

```
FWriteQueue * StorageServer::FCacheStorageBlocking::FDoubleBuffer::GetFront() const
```

AST · строки 73–73

```
73 Возвращает Front
```

<a id="sym-1577042"></a>

## StorageServer::FCacheStorageBlocking::FDoubleBuffer::GetBack

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 74 · function

```
FWriteQueue * StorageServer::FCacheStorageBlocking::FDoubleBuffer::GetBack() const
```

AST · строки 74–74

```
74 Возвращает Back
```

<a id="sym-1577043"></a>

## StorageServer::FCacheStorageBlocking::FDoubleBuffer::Flip

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 76 · function

```
void StorageServer::FCacheStorageBlocking::FDoubleBuffer::Flip()
```

AST · строки 76–88

```
78 Если (Front == &Queue1)
80   Записывает в Front значение &Queue2
81   Записывает в Back значение &Queue1
83 Иначе
85   Записывает в Front значение &Queue1
86   Записывает в Back значение &Queue2
```

<a id="sym-1577044"></a>

## StorageServer::FCacheStorageBlocking::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 103 · prototype

```
void StorageServer::FCacheStorageBlocking::Flush(bool bLazy)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577026)

<a id="sym-1577045"></a>

## StorageServer::FCacheStorageBlocking::BackingReadAt

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 104 · prototype

```
void StorageServer::FCacheStorageBlocking::BackingReadAt(const uint64 Offset,void * Buffer,const uint64 Size)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577028)

<a id="sym-1577046"></a>

## StorageServer::FCacheStorageBlocking::BackingWriteAt

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageBlocking.h, строка 105 · prototype

```
void StorageServer::FCacheStorageBlocking::BackingWriteAt(const uint64 Offset,const void * Buffer,const uint64 Size)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577029)

<a id="sym-1577047"></a>

## StorageServer::FCacheStorageMmap::FCacheStorageMmap

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 12 · function

```
StorageServer::FCacheStorageMmap::FCacheStorageMmap(const TCHAR * FileNamePrefix,const uint64 FileSizeTmp)
```

AST · строки 12–63

```
14 Если (!FPlatformProperties::SupportsMemoryMappedFiles())
16   Вызывает ensure(FPlatformProperties::SupportsMemoryMappedFiles())
18 Иначе
20   Объявляет — const TArray<TTuple<FString, uint64>> BackingFileNames = GetBackingFileNames(FileNamePrefix, FileSizeTmp);
22   Вызывает BackingFiles.SetNum(BackingFileNames.Num())
23   Записывает в TotalSize значение 0
25   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
27   Цикл — for (int32 i = 0; i < BackingFiles.Num(); ++i)
29     Объявляет — const FString& FileName = BackingFileNames[i].Key;
30     Объявляет — const uint64 DesiredFileSize = BackingFileNames[i].Value;
31     Объявляет — FBackingFile& BackingFile = BackingFiles[i];
33     Объявляет — IFileHandle* PlainFileHandle = PlatformFile.OpenWrite(*FileName, true, true);
34     Если (!ensureAlwaysMsgf(PlainFileHandle, TEXT("FCacheStorageMmap failed to open cache storage file '%s'"), *FileName))
36       Завершает вызов без значения
39     Если (PlainFileHandle->Size() != DesiredFileSize)
42       Вызывает PlainFileHandle->Truncate(DesiredFileSize)
43       Записывает в bNewlyCreatedStorage значение true
46     Объявляет — const uint64 ActualFileSize = PlainFileHandle->Size();
47     Операция — delete PlainFileHandle
49     Объявляет — FOpenMappedResult Result = PlatformFile.OpenMappedEx(*FileName, IPlatformFile::EOpenReadFlags::AllowWrite);
50     Если (!ensureAlwaysMsgf(!Result.HasError(), TEXT("FCacheStorageMmap OpenMappedEx failed to open '%s' due to '%s'"), *FileName, *Result.GetError().GetMessage()))
52       Завершает вызов без значения
55     Записывает в BackingFile.FileHandle значение Result.StealValue()
56     Записывает в BackingFile.FileRegion значение TUniquePtr<IMappedFileRegion>(BackingFile.FileHandle->MapRegion(0, ActualFileSize, EMappedFileFlags::EFileWritable))
57     Записывает в BackingFile.MapPtr значение (uint8*)BackingFile.FileRegion->GetMappedPtr()
58     Записывает в BackingFile.MapSize значение BackingFile.FileRegion->GetMappedSize()
60     Обновляет TotalSize операцией += с BackingFile.MapSize
```

<a id="sym-1577048"></a>

## StorageServer::FCacheStorageMmap::~FCacheStorageMmap

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 65 · function

```
StorageServer::FCacheStorageMmap::~FCacheStorageMmap()
```

AST · строки 65–69

```
67 Вызывает BackingFiles.Reset()
68 Записывает в TotalSize значение 0
```

<a id="sym-1577049"></a>

## StorageServer::FCacheStorageMmap::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 71 · function

```
void StorageServer::FCacheStorageMmap::Flush()
```

AST · строки 71–73

```
72 Пустое тело функции.
```

<a id="sym-1577050"></a>

## StorageServer::FCacheStorageMmap::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 75 · function

```
void StorageServer::FCacheStorageMmap::Invalidate(const uint64 Offset,const uint64 Size)
```

AST · строки 75–77

```
76 Пустое тело функции.
```

<a id="sym-1577051"></a>

## StorageServer::FCacheStorageMmap::Read

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 79 · function

```
FIoBuffer StorageServer::FCacheStorageMmap::Read(const uint64 Offset,const uint64 ReadSize,TOptional<FIoBuffer> OptDestination)
```

AST · строки 79–117

```
81 Если (!IsValidRange(Offset, ReadSize))
83   Возвращает FIoBuffer()
86 Объявляет — uint32 IndexA, IndexB;
87 Объявляет — uint64 OffsetA, SizeA, OffsetB, SizeB;
88 Если (!GetBackingIntervals(Offset, ReadSize, IndexA, OffsetA, SizeA, IndexB, OffsetB, SizeB))
90   Возвращает FIoBuffer()
93 Если (SizeA > 0 && SizeB == 0)
95   Если (OptDestination.IsSet() && OptDestination->GetSize() >= SizeA)
97     Вызывает OptDestination->SetSize(SizeA)
98     Вызывает FMemory::Memcpy(OptDestination->GetData(), BackingFiles[IndexA].MapPtr + OffsetA, SizeA)
99     Возвращает OptDestination.GetValue()
101   Иначе
103     Возвращает FIoBuffer(FIoBuffer::Wrap, BackingFiles[IndexA].MapPtr + OffsetA, SizeA)
107 Если (SizeA > 0 && SizeB > 0)
109   Объявляет — FIoBuffer Result = (OptDestination.IsSet() && OptDestination->GetSize() >= SizeA + SizeB) ? OptDestination.GetValue() : FIoBuffer(SizeA + SizeB);
110   Вызывает Result.SetSize(SizeA + SizeB)
111   Вызывает FMemory::Memcpy(Result.GetData(), BackingFiles[IndexA].MapPtr + OffsetA, SizeA)
112   Вызывает FMemory::Memcpy(Result.GetData() + SizeA, BackingFiles[IndexB].MapPtr + OffsetB, SizeB)
113   Возвращает Result
116 Возвращает FIoBuffer()
```

<a id="sym-1577052"></a>

## StorageServer::FCacheStorageMmap::WriteAsync

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.cpp, строка 119 · function

```
void StorageServer::FCacheStorageMmap::WriteAsync(const uint64 Offset,const void * Buffer,const uint64 WriteSize)
```

AST · строки 119–143

```
121 Если (!IsValidRange(Offset, WriteSize))
123   Завершает вызов без значения
126 Объявляет — uint32 IndexA, IndexB;
127 Объявляет — uint64 OffsetA, SizeA, OffsetB, SizeB;
128 Если (!GetBackingIntervals(Offset, WriteSize, IndexA, OffsetA, SizeA, IndexB, OffsetB, SizeB))
130   Завершает вызов без значения
133 Если (SizeA > 0 && SizeB == 0)
135   Вызывает FMemory::Memcpy(BackingFiles[IndexA].MapPtr + OffsetA, Buffer, SizeA)
138 Если (SizeA > 0 && SizeB > 0)
140   Вызывает FMemory::Memcpy(BackingFiles[IndexA].MapPtr + OffsetA, Buffer, SizeA)
141   Вызывает FMemory::Memcpy(BackingFiles[IndexB].MapPtr + OffsetB, (const uint8*)Buffer + SizeA, SizeB)
```

<a id="sym-1577053"></a>

## StorageServer::FCacheStorageMmap::FCacheStorageMmap

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 17 · prototype

```
StorageServer::FCacheStorageMmap::FCacheStorageMmap(const TCHAR * FileNamePrefix,const uint64 FileSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577047)

<a id="sym-1577054"></a>

## StorageServer::FCacheStorageMmap::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 20 · prototype

```
void StorageServer::FCacheStorageMmap::Flush()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577049)

<a id="sym-1577055"></a>

## StorageServer::FCacheStorageMmap::GetSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 22 · function

```
uint64 StorageServer::FCacheStorageMmap::GetSize() const
```

AST · строки 22–22

```
22 Возвращает TotalSize
```

<a id="sym-1577056"></a>

## StorageServer::FCacheStorageMmap::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 24 · prototype

```
void StorageServer::FCacheStorageMmap::Invalidate(const uint64 Offset,const uint64 Size)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577050)

<a id="sym-1577057"></a>

## StorageServer::FCacheStorageMmap::Read

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 26 · prototype

```
FIoBuffer StorageServer::FCacheStorageMmap::Read(const uint64 Offset,const uint64 ReadSize,TOptional<FIoBuffer> OptDestination)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577051)

<a id="sym-1577058"></a>

## StorageServer::FCacheStorageMmap::WriteAsync

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 32 · prototype

```
void StorageServer::FCacheStorageMmap::WriteAsync(const uint64 Offset,const void * Buffer,const uint64 WriteSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577052)

<a id="sym-1577059"></a>

## StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 46 · prototype

```
StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577060"></a>

## StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 47 · prototype

```
StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile(FBackingFile &&)
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577061"></a>

## StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 48 · prototype

```
StorageServer::FCacheStorageMmap::FBackingFile::FBackingFile(const FBackingFile &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1577062"></a>

## StorageServer::FCacheStorageMmap::FBackingFile::operator =

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 49 · prototype

```
FBackingFile & StorageServer::FCacheStorageMmap::FBackingFile::operator =(const FBackingFile &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1577063"></a>

## StorageServer::FCacheStorageMmap::FBackingFile::~FBackingFile

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 50 · function

```
StorageServer::FCacheStorageMmap::FBackingFile::~FBackingFile()
```

AST · строки 50–57

```
53 Вызывает FileRegion.Reset()
54 Вызывает FileHandle.Reset()
55 Записывает в MapPtr значение nullptr
56 Записывает в MapSize значение 0
```

<a id="sym-1577064"></a>

## StorageServer::FCacheStorageMmap::IsValidRange

Source/Runtime/StorageServerClient/Private/Cache/CacheStorageMmap.h, строка 63 · function

```
bool StorageServer::FCacheStorageMmap::IsValidRange(const uint64 Offset,const uint64 Size) const
```

AST · строки 63–66

```
65 Возвращает Offset + Size <= TotalSize
```

<a id="sym-1577065"></a>

## StorageServer::ICacheStrategy::ICacheStrategy

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 17 · function

```
StorageServer::ICacheStrategy::ICacheStrategy(TUniquePtr<ICacheJournal> && InJournal,TUniquePtr<ICacheStorage> && InStorage,const float FlushInterval)
```

AST · строки 17–32

```
18 Инициализирует — : Journal(MoveTemp(InJournal)) , Storage(MoveTemp(InStorage))
21 Вызывает ensure(Journal.IsValid())
22 Вызывает ensure(Storage.IsValid())
24 Если (FlushInterval > 0.0f)
26   Записывает в FlushTicker значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &ICacheStrategy::FlushTick), FlushInterval)
28 Иначе
30   Вызывает FlushTicker.Reset()
```

<a id="sym-1577066"></a>

## StorageServer::ICacheStrategy::~ICacheStrategy

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 34 · function

```
StorageServer::ICacheStrategy::~ICacheStrategy()
```

AST · строки 34–41

```
36 Если (FlushTicker.IsValid())
38   Вызывает FTSTicker::RemoveTicker(FlushTicker)
39   Вызывает FlushTicker.Reset()
```

<a id="sym-1577067"></a>

## StorageServer::ICacheStrategy::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 43 · prototype

```
void StorageServer::ICacheStrategy::Invalidate(const FIoChunkId & ChunkId)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577068"></a>

## StorageServer::ICacheStrategy::CacheChunkSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 45 · function

```
void StorageServer::ICacheStrategy::CacheChunkSize(const FIoChunkId & ChunkId,const int64 RawSize)
```

AST · строки 45–48

```
47 Вызывает Journal->SetChunkInfo(ChunkId, TOptional<uint64>(), RawSize, TOptional<int32>())
```

<a id="sym-1577069"></a>

## StorageServer::ICacheStrategy::TryGetChunkSize

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 50 · function

```
bool StorageServer::ICacheStrategy::TryGetChunkSize(const FIoChunkId & ChunkId,int64 & OutRawSize)
```

AST · строки 50–69

```
52 Объявляет — FCacheChunkInfo ChunkInfo;
53 Если (Journal->TryGetChunkInfo(ChunkId, ChunkInfo))
55   Если (ChunkInfo.RawSize.IsSet())
57     Записывает в OutRawSize значение *ChunkInfo.RawSize
58     Возвращает true
60   Иначе
62     Возвращает false
65 Иначе
67   Возвращает false
```

<a id="sym-1577070"></a>

## StorageServer::ICacheStrategy::ReadChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 71 · prototype

```
bool StorageServer::ICacheStrategy::ReadChunk(const FIoChunkId & RequestChunkId,const uint64 RequestOffset,const uint64 RequestSize,TOptional<FIoBuffer> OptDestination,FIoBuffer & OutBuffer,EStorageServerContentType & OutContentType)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577071"></a>

## StorageServer::ICacheStrategy::CacheChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 86 · prototype

```
void StorageServer::ICacheStrategy::CacheChunk(const FIoChunkId & RequestChunkId,const uint64 RequestRawOffset,const uint64 RequestRawSize,const FIoBuffer & ResultBuffer,const EStorageServerContentType ResultContentType,const uint64 ResultModTag)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577072"></a>

## StorageServer::ICacheStrategy::Flush

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 95 · function

```
void StorageServer::ICacheStrategy::Flush()
```

AST · строки 95–99

```
97 Вызывает Journal->Flush(false)
98 Вызывает Storage->Flush()
```

<a id="sym-1577073"></a>

## StorageServer::ICacheStrategy::IterateChunkIds

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 101 · function

```
void StorageServer::ICacheStrategy::IterateChunkIds(TFunctionRef<void (const FIoChunkId & ChunkId,const FCacheChunkInfo & ChunkInfo)> Callback)
```

Передаёт управление Journal->IterateChunkIds с аргументами Callback. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает Journal->IterateChunkIds(Callback)
```

<a id="sym-1577074"></a>

## StorageServer::ICacheStrategy::FlushTick

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategy.h, строка 111 · function

```
bool StorageServer::ICacheStrategy::FlushTick(float DeltaTime)
```

AST · строки 111–115

```
113 Вызывает Flush()
114 Возвращает true
```

<a id="sym-1577075"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCacheStrategyLinear,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1577076"></a>

## StorageServer::FCacheStrategyLinear::FCacheStrategyLinear

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 22 · function

```
StorageServer::FCacheStrategyLinear::FCacheStrategyLinear(TUniquePtr<ICacheJournal> && InJournal,TUniquePtr<ICacheStorage> && InStorage,const uint64 InAbandonAtInvalidSize,const float FlushInterval,const bool bInvalidate)
```

AST · строки 22–48

```
23 Инициализирует — : ICacheStrategy(MoveTemp(InJournal), MoveTemp(InStorage), FlushInterval)
25 Объявляет — uint64 NextFreeOffset = 0;
26 Объявляет — uint64 TotalStoredSize = 0;
27 Вызывает Journal->IterateCacheEntries([&NextFreeOffset, &TotalStoredSize](const FIoChunkId&, const FCacheEntry& CacheEntry) { TotalStoredSize += CacheEntry.StorageSize; NextFreeOffset = FMath::Max(NextFreeOffset, CacheEntry.StorageOffset + CacheEntry.StorageSize); })
33 Записывает в CurrentSize значение NextFreeOffset
34 Записывает в CurrentInvalidSize значение NextFreeOffset - TotalStoredSize
35 Записывает в AbandonAtInvalidSize значение InAbandonAtInvalidSize
36 Вызывает SetCounters()
38 Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
39   Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "Zen linear cache %llu / %llu / %llu", CurrentSize.load(), CurrentInvalidSize, AbandonAtInvalidSize)
42 Если (bInvalidate || Storage->IsNewlyCreatedStorage() || CurrentInvalidSize >= AbandonAtInvalidSize)
46   Вызывает InvalidateAll()
```

<a id="sym-1577077"></a>

## StorageServer::FCacheStrategyLinear::FCacheStrategyLinear::__anonff0b91520102

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 28 · function

```
StorageServer::FCacheStrategyLinear::FCacheStrategyLinear::__anonff0b91520102(const FIoChunkId&, const FCacheEntry& CacheEntry)
```

Лямбда AST · строки 28–31

```
27 Захват лямбды — [&NextFreeOffset, &TotalStoredSize]
29 Обновляет TotalStoredSize операцией += с CacheEntry.StorageSize
30 Записывает в NextFreeOffset значение FMath::Max(NextFreeOffset, CacheEntry.StorageOffset + CacheEntry.StorageSize)
```

<a id="sym-1577078"></a>

## StorageServer::FCacheStrategyLinear::~FCacheStrategyLinear

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 50 · function

```
StorageServer::FCacheStrategyLinear::~FCacheStrategyLinear()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1577079"></a>

## StorageServer::FCacheStrategyLinear::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 54 · function

```
void StorageServer::FCacheStrategyLinear::InvalidateAll()
```

AST · строки 54–66

```
56 Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
57   Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "Abandoning zen linear cache")
60 Объявляет — FScopeLock ScopeLock(&JournalLock);
62 Вызывает Journal->InvalidateAll()
63 Записывает в CurrentSize значение 0
64 Записывает в CurrentInvalidSize значение 0
65 Вызывает SetCounters()
```

<a id="sym-1577080"></a>

## StorageServer::FCacheStrategyLinear::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 68 · function

```
void StorageServer::FCacheStrategyLinear::Invalidate(const FIoChunkId & ChunkId,bool bShouldLockJournal)
```

AST · строки 68–100

```
70 Объявляет — UE::TConditionalScopeLock Lock(JournalLock, bShouldLockJournal);
72 Если (CurrentSize == 0)
74   Завершает вызов без значения
77 Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
78   Объявляет — FCacheChunkInfo ChunkInfo = {};
79   Вызывает Journal->TryGetChunkInfo(ChunkId, ChunkInfo)
80   Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CachePut Invalidate2 %ls was %llx", *LexToString(ChunkId), ChunkInfo.ModTag.Get(0))
85 Вызывает Journal->IterateCacheEntriesForChunkId(ChunkId, [this](const FCacheEntry& CacheEntry) { CurrentInvalidSize += CacheEntry.StorageSize; })
90 Вызывает SetCounters()
92 Если (CurrentInvalidSize >= AbandonAtInvalidSize)
94   Вызывает InvalidateAll()
96 Иначе
98   Вызывает Journal->Invalidate(ChunkId)
```

<a id="sym-1577081"></a>

## StorageServer::FCacheStrategyLinear::Invalidate::__anonff0b91520202

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 86 · function

```
StorageServer::FCacheStrategyLinear::Invalidate::__anonff0b91520202(const FCacheEntry& CacheEntry)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [this]
87 Обновляет CurrentInvalidSize операцией += с CacheEntry.StorageSize
```

<a id="sym-1577082"></a>

## StorageServer::FCacheStrategyLinear::ReadChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 102 · function

```
bool StorageServer::FCacheStrategyLinear::ReadChunk(const FIoChunkId & RequestChunkId,const uint64 RequestOffset,const uint64 RequestSize,TOptional<FIoBuffer> OptDestination,FIoBuffer & OutBuffer,EStorageServerContentType & OutContentType)
```

AST · строки 102–160

```
104 Объявляет — FCacheEntry Entry = {};
105 Если (!Journal->TryGetEntry(RequestChunkId, RequestOffset, RequestSize, Entry))
107   Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
108     Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CacheMiss Key %ls %llu:%llu", *LexToString(RequestChunkId), RequestOffset, RequestSize)
113   Возвращает false
116 Объявляет — FIoBuffer Buffer = Storage->Read(Entry.StorageOffset, Entry.StorageSize, OptDestination);
117 Если (Buffer.GetSize() != Entry.StorageSize)
119   Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
120     Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CacheMiss Key %ls %llu:%llu failed read", *LexToString(RequestChunkId), RequestOffset, RequestSize)
125   Возвращает false
129 Объявляет — const FIoHash StorageHash = FIoHash::HashBuffer(Buffer.GetData(), Buffer.GetSize());
130 Если (Entry.StorageHash != StorageHash)
132   Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
133     Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CacheMiss Hash %ls %llu:%llu->%llu:%llu %ls != %ls", *LexToString(RequestChunkId), RequestOffset, RequestSize, Entry.StorageOffset, Entry.StorageSize, *LexToString(Entry.StorageHash), *LexToString(StorageHash) )
143   Возвращает false
146 Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
147   Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CacheHit %ls %llu:%llu->%llu:%llu %ls", *LexToString(RequestChunkId), RequestOffset, RequestSize, Entry.StorageOffset, Entry.StorageSize, *LexToString(Entry.StorageHash) )
157 Записывает в OutBuffer значение Buffer
158 Записывает в OutContentType значение Entry.StorageContentType
159 Возвращает true
```

<a id="sym-1577083"></a>

## StorageServer::FCacheStrategyLinear::CacheChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 162 · function

```
void StorageServer::FCacheStrategyLinear::CacheChunk(const FIoChunkId & RequestChunkId,const uint64 RequestOffset,const uint64 RequestSize,const FIoBuffer & Buffer,const EStorageServerContentType ContentType,const uint64 ResultModTag)
```

AST · строки 162–233

```
166 Объявляет — bool bCommitToStorage = false;
167 Объявляет — FCacheEntry Entry = {};
170 Объявляет — FScopeLock ScopeLock(&JournalLock);
171 Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
172   Объявляет — FCacheChunkInfo ChunkInfoBefore = {};
173   Вызывает Journal->TryGetChunkInfo(RequestChunkId, ChunkInfoBefore)
176 Если (!UNLIKELY(Journal->SetChunkInfo(RequestChunkId, ResultModTag, TOptional<int64>(), TOptional<int32>())))
179   Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
180     Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CachePut Invalidate %ls %llu:%llu was %llx become %llx", *LexToString(RequestChunkId), RequestOffset, RequestSize, ChunkInfoBefore.ModTag.Get(0), ResultModTag )
189   Вызывает Invalidate(RequestChunkId, false)
192   Объявляет — const bool ModTagValid = Journal->SetChunkInfo(RequestChunkId, ResultModTag, TOptional<int64>(), TOptional<int32>());
193   Вызывает ensure(ModTagValid)
196 Если (CurrentSize.load() + Buffer.GetSize() >= Storage->GetSize())
199   Завершает вызов без значения
202 Записывает в Entry.ChunkOffset значение RequestOffset
203 Записывает в Entry.ChunkSize значение RequestSize
204 Записывает в Entry.StorageOffset значение CurrentSize.load()
205 Записывает в Entry.StorageSize значение Buffer.GetSize()
206 Записывает в Entry.StorageHash значение FIoHash::HashBuffer(Buffer.GetData(), Buffer.GetSize())
207 Записывает в Entry.StorageContentType значение ContentType
209 Если (Journal->AddEntry(RequestChunkId, Entry))
211   Обновляет CurrentSize операцией += с Buffer.GetSize()
212   Записывает в bCommitToStorage значение true
213   Вызывает SetCounters()
215   Ветка препроцессора — #if ZEN_CACHE_VERBOSE_LOG
216     Вызывает UE_LOGF(LogCacheStrategyLinear, Display, "CachePut %ls %llu:%llu->%llu:%llu %ls:%llx", *LexToString(RequestChunkId), RequestOffset, RequestSize, Entry.StorageOffset, Entry.StorageSize, *LexToString(Entry.StorageHash), ResultModTag )
229 Если (bCommitToStorage)
231   Вызывает Storage->WriteAsync(Entry.StorageOffset, Buffer.GetData(), Buffer.GetSize())
```

<a id="sym-1577084"></a>

## StorageServer::FCacheStrategyLinear::SetCounters

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.cpp, строка 235 · function

```
void StorageServer::FCacheStrategyLinear::SetCounters()
```

AST · строки 235–239

```
237 Вызывает TRACE_COUNTER_SET(ZenLinearStrategyCacheCurrentSize, CurrentSize.load())
238 Вызывает TRACE_COUNTER_SET(ZenLinearStrategyCacheInvalidSize, CurrentInvalidSize)
```

<a id="sym-1577085"></a>

## StorageServer::FCacheStrategyLinear::FCacheStrategyLinear

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 16 · prototype

```
StorageServer::FCacheStrategyLinear::FCacheStrategyLinear(TUniquePtr<ICacheJournal> && InJournal,TUniquePtr<ICacheStorage> && InStorage,const uint64 AbandonAtInvalidSize,const float FlushInterval,const bool bInvalidate)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577076)

<a id="sym-1577086"></a>

## StorageServer::FCacheStrategyLinear::InvalidateAll

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 19 · prototype

```
void StorageServer::FCacheStrategyLinear::InvalidateAll()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577079)

<a id="sym-1577087"></a>

## StorageServer::FCacheStrategyLinear::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 20 · function

```
void StorageServer::FCacheStrategyLinear::Invalidate(const FIoChunkId & ChunkId)
```

Передаёт управление Invalidate с аргументами ChunkId, true. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Invalidate(ChunkId, true)
```

<a id="sym-1577088"></a>

## StorageServer::FCacheStrategyLinear::ReadChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 25 · prototype

```
bool StorageServer::FCacheStrategyLinear::ReadChunk(const FIoChunkId & RequestChunkId,const uint64 RequestOffset,const uint64 RequestSize,TOptional<FIoBuffer> OptDestination,FIoBuffer & OutBuffer,EStorageServerContentType & ContentType)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577082)

<a id="sym-1577089"></a>

## StorageServer::FCacheStrategyLinear::CacheChunk

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 27 · prototype

```
void StorageServer::FCacheStrategyLinear::CacheChunk(const FIoChunkId & RequestChunkId,const uint64 RequestOffset,const uint64 RequestSize,const FIoBuffer & Buffer,const EStorageServerContentType ContentType,const uint64 ResultModTag)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577083)

<a id="sym-1577090"></a>

## StorageServer::FCacheStrategyLinear::Invalidate

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 36 · prototype

```
void StorageServer::FCacheStrategyLinear::Invalidate(const FIoChunkId & ChunkId,bool bShouldLockJournal)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577080)

<a id="sym-1577091"></a>

## StorageServer::FCacheStrategyLinear::SetCounters

Source/Runtime/StorageServerClient/Private/Cache/CacheStrategyLinear.h, строка 37 · prototype

```
void StorageServer::FCacheStrategyLinear::SetCounters()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577084)

<a id="sym-1577092"></a>

## FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 14 · function

```
FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend(UE::Cook::ICookOnTheFlyServerConnection & InCookOnTheFlyServerConnection)
```

AST · строки 14–28

```
15 Инициализирует — : CookOnTheFlyServerConnection(InCookOnTheFlyServerConnection)
18 Вызывает PackageEntries.Add()
19 Вызывает CookOnTheFlyServerConnection.OnMessage().AddRaw(this, &FCookOnTheFlyPackageStoreBackend::OnCookOnTheFlyMessage)
21 Вызывает GetCookedPackagesFromServer()
22 Вызывает GetAllAvailablePackagesFromServer()
24 Вызывает FPackageName::DoesPackageExistOverride().BindLambda([this](FName PackageName) { return DoesPackageExist(FPackageId::FromName(PackageName)); })
```

<a id="sym-1577093"></a>

## FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend::__anon1e3ec57b0102

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 25 · function

```
FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend::__anon1e3ec57b0102(FName PackageName)
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Возвращает DoesPackageExist(FPackageId::FromName(PackageName))
```

<a id="sym-1577094"></a>

## FCookOnTheFlyPackageStoreBackend::GetCookedPackagesFromServer

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 30 · function

```
void FCookOnTheFlyPackageStoreBackend::GetCookedPackagesFromServer()
```

AST · строки 30–53

```
32 Объявляет — using namespace UE::Cook;
33 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
35 Объявляет — FCookOnTheFlyRequest Request(ECookOnTheFlyMessage::GetCookedPackages);
36 Объявляет — FCookOnTheFlyResponse Response = CookOnTheFlyServerConnection.SendRequest(Request).Get();
37 Если (Response.IsOk())
39   Объявляет — FCompletedPackages GetCookedPackagesResponse = Response.GetBodyAs<FCompletedPackages>();
41   Вызывает UE_LOGF(LogCookOnTheFly, Log, "Got '%d' cooked and '%d' failed packages from server", GetCookedPackagesResponse.CookedPackages.Num(), GetCookedPackagesResponse.FailedPackages.Num())
44   Вызывает AddPackages(MoveTemp(GetCookedPackagesResponse.CookedPackages), MoveTemp(GetCookedPackagesResponse.FailedPackages), TArray<TPair<FPackageId, FName>>())
47   Записывает в LastServerActivtyTime значение FPlatformTime::Seconds()
49 Иначе
51   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send 'GetCookedPackages' request")
```

<a id="sym-1577095"></a>

## FCookOnTheFlyPackageStoreBackend::GetAllAvailablePackagesFromServer

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 55 · function

```
void FCookOnTheFlyPackageStoreBackend::GetAllAvailablePackagesFromServer()
```

AST · строки 55–73

```
57 Объявляет — using namespace UE::Cook;
58 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
60 Объявляет — FCookOnTheFlyRequest Request(ECookOnTheFlyMessage::GetAllOnDiskPackages);
61 Объявляет — FCookOnTheFlyResponse Response = CookOnTheFlyServerConnection.SendRequest(Request).Get();
62 Если (Response.IsOk())
64   Объявляет — FGetAllOnDiskPackagesRequest GetAllOnDiskPackagesResponse = Response.GetBodyAs<FGetAllOnDiskPackagesRequest>();
65   Вызывает UE_LOGF(LogCookOnTheFly, Display, "Received list of %d total on-disk packages from server", GetAllOnDiskPackagesResponse.PackageIds.Num())
67   Вызывает AddOnDiskPackages(GetAllOnDiskPackagesResponse.PackageIds)
69 Иначе
71   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send 'GetAllOnDiskPackages' request")
```

<a id="sym-1577096"></a>

## FCookOnTheFlyPackageStoreBackend::BeginRead

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 75 · function

```
void FCookOnTheFlyPackageStoreBackend::BeginRead()
```

Передаёт управление EntriesLock.ReadLock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 75–78

```
77 Вызывает EntriesLock.ReadLock()
```

<a id="sym-1577097"></a>

## FCookOnTheFlyPackageStoreBackend::EndRead

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 80 · function

```
void FCookOnTheFlyPackageStoreBackend::EndRead()
```

AST · строки 80–89

```
82 Объявляет — TArray<TPair<FPackageId, FName>> PackageIds = MoveTemp(RequestedPackageIds);
83 Вызывает EntriesLock.ReadUnlock()
85 Если (PackageIds.Num() > 0)
87   Вызывает SendCookRequest(MoveTemp(PackageIds))
```

<a id="sym-1577098"></a>

## FCookOnTheFlyPackageStoreBackend::DoesPackageExist

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 91 · function

```
bool FCookOnTheFlyPackageStoreBackend::DoesPackageExist(FPackageId PackageId)
```

AST · строки 91–104

```
93 Объявляет — FReadScopeLock ReadLock(EntriesLock);
94 Объявляет — const FEntryInfo* EntryInfo = PackageIdToEntryInfo.Find(PackageId);
95 Если (EntryInfo == nullptr)
98   Возвращает AllServerOnDiskPackages.Find(PackageId) != nullptr
100 Иначе
102   Возвращает EntryInfo->Status != EPackageStoreEntryStatus::Missing
```

<a id="sym-1577099"></a>

## FCookOnTheFlyPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 106 · function

```
EPackageStoreEntryStatus FCookOnTheFlyPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 106–123

```
109 Объявляет — FEntryInfo& EntryInfo = PackageIdToEntryInfo.FindOrAdd(PackageId, FEntryInfo());
111 Если (EntryInfo.Status == EPackageStoreEntryStatus::Ok)
113   Вызывает check(EntryInfo.EntryIndex != INDEX_NONE)
114   Возвращает CreatePackageStoreEntry(EntryInfo, OutPackageStoreEntry)
116 Иначе
116   Если (EntryInfo.Status == EPackageStoreEntryStatus::None)
118     Записывает в EntryInfo.Status значение EPackageStoreEntryStatus::Pending
119     Вызывает RequestedPackageIds.Add(TPair<FPackageId, FName>(PackageId, PackageName))
122 Возвращает EntryInfo.Status
```

<a id="sym-1577100"></a>

## FCookOnTheFlyPackageStoreBackend::SendCookRequest

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 125 · function

```
void FCookOnTheFlyPackageStoreBackend::SendCookRequest(TArray<TPair<FPackageId,FName>> PackageIdsAndNames)
```

AST · строки 125–164

```
127 Объявляет — using namespace UE::Cook;
128 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
130 Записывает в LastClientActivtyTime значение FPlatformTime::Seconds()
132 Объявляет — TArray<FPackageId> PackageIds;
133 Вызывает PackageIds.Reserve(PackageIdsAndNames.Num())
134 Перебор — for (const TPair<FPackageId, FName>& Pair : PackageIdsAndNames)
136   Вызывает PackageIds.Add(Pair.Key)
138 Объявляет — FCookOnTheFlyRequest Request(ECookOnTheFlyMessage::CookPackage);
139 Вызывает Request.SetBodyTo(FCookPackageRequest { PackageIds })
141 Объявляет — FCookOnTheFlyResponse Response = CookOnTheFlyServerConnection.SendRequest(Request).Get();
142 Объявляет — FCookPackageResponse CookResponse = Response.GetBodyAs<FCookPackageResponse>();
144 Если (Response.IsOk())
146   Вызывает AddPackages(MoveTemp(CookResponse.CookedPackages), MoveTemp(CookResponse.FailedPackages), MoveTemp(PackageIdsAndNames))
149 Иначе
151   Вызывает UE_LOGF(LogCookOnTheFly, Warning, "Failed to send cook package(s) request")
153   Объявляет — FWriteScopeLock WriteLock(EntriesLock);
155   Перебор — for (const FPackageId& PackageId : PackageIds)
157     Объявляет — FEntryInfo& EntryInfo = PackageIdToEntryInfo.FindChecked(PackageId);
158     Если (EntryInfo.Status == EPackageStoreEntryStatus::Pending)
160       Записывает в EntryInfo.Status значение EPackageStoreEntryStatus::Missing
```

<a id="sym-1577101"></a>

## FCookOnTheFlyPackageStoreBackend::CreatePackageStoreEntry

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 166 · function

```
EPackageStoreEntryStatus FCookOnTheFlyPackageStoreBackend::CreatePackageStoreEntry(const FEntryInfo & EntryInfo,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 166–178

```
168 Если (EntryInfo.Status == EPackageStoreEntryStatus::Ok)
170   Объявляет — const FPackageStoreEntryResource& Entry = PackageEntries[EntryInfo.EntryIndex];
171   Записывает в OutPackageStoreEntry.ImportedPackageIds значение Entry.ImportedPackageIds
172   Возвращает EPackageStoreEntryStatus::Ok
174 Иначе
176   Возвращает EntryInfo.Status
```

<a id="sym-1577102"></a>

## FCookOnTheFlyPackageStoreBackend::AddPackages

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 180 · function

```
void FCookOnTheFlyPackageStoreBackend::AddPackages(TArray<FPackageStoreEntryResource> Entries,TArray<FPackageId> FailedPackageIds,TArray<TPair<FPackageId,FName>> PackageIdsAndNames)
```

AST · строки 180–225

```
183 Объявляет — FWriteScopeLock WriteLock(EntriesLock);
185 Перебор — for (FPackageId FailedPackageId : FailedPackageIds)
187   Объявляет — FEntryInfo& EntryInfo = PackageIdToEntryInfo.FindOrAdd(FailedPackageId, FEntryInfo());
188   Если (EntryInfo.Status != EPackageStoreEntryStatus::Missing)
190     Объявляет — TPair<FPackageId, FName>* FailedPair = PackageIdsAndNames.FindByPredicate( [FailedPackageId](TPair<FPackageId, FName>& Pair) { return Pair.Key == FailedPackageId; });
192     Объявляет — FName FailedName;
193     Если (FailedPair)
195       Записывает в FailedName значение FailedPair->Value
197     Иначе
199       Записывает в FailedName значение FName("<Unknown>")
202     Вызывает UE_LOGF(LogCookOnTheFly, Warning, "0x%ls [Failed]. Failed to cook package %ls.", *LexToString(FailedPackageId), *FailedName.ToString())
205   Записывает в EntryInfo.Status значение EPackageStoreEntryStatus::Missing
206   Операция — PackageStats.Failed++
209 Перебор — for (FPackageStoreEntryResource& Entry : Entries)
211   Объявляет — const FPackageId PackageId = Entry.GetPackageId();
212   Объявляет — FEntryInfo& EntryInfo = PackageIdToEntryInfo.FindOrAdd(PackageId, FEntryInfo());
214   Записывает в EntryInfo.Status значение EPackageStoreEntryStatus::Ok
215   Если (EntryInfo.EntryIndex == INDEX_NONE)
217     Записывает в EntryInfo.EntryIndex значение PackageEntries.Add()
219   Записывает в PackageEntries[EntryInfo.EntryIndex] значение MoveTemp(Entry)
220   Операция — PackageStats.Cooked++
222   Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "0x%ls '%ls' [OK] (Cooked/Failed='%d/%d')", *LexToString(PackageId), *PackageEntries[EntryInfo.EntryIndex].PackageName.ToString(), PackageStats.Cooked.Load(), PackageStats.Failed.Load())
```

<a id="sym-1577103"></a>

## FCookOnTheFlyPackageStoreBackend::AddPackages::__anon1e3ec57b0202

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 191 · function

```
FCookOnTheFlyPackageStoreBackend::AddPackages::__anon1e3ec57b0202(TPair<FPackageId, FName>& Pair)
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [FailedPackageId]
191 Возвращает Pair.Key == FailedPackageId
```

<a id="sym-1577104"></a>

## FCookOnTheFlyPackageStoreBackend::AddOnDiskPackages

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 227 · function

```
void FCookOnTheFlyPackageStoreBackend::AddOnDiskPackages(const TArray<FPackageId> & Packages)
```

AST · строки 227–235

```
229 Объявляет — FWriteScopeLock WriteLock(EntriesLock);
230 Вызывает AllServerOnDiskPackages.Reserve(Packages.Num())
231 Перебор — for (const FPackageId& PackageID : Packages)
233   Вызывает AllServerOnDiskPackages.Emplace(PackageID)
```

<a id="sym-1577105"></a>

## FCookOnTheFlyPackageStoreBackend::OnCookOnTheFlyMessage

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 237 · function

```
void FCookOnTheFlyPackageStoreBackend::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

AST · строки 237–267

```
239 Объявляет — using namespace UE::ZenCookOnTheFly::Messaging;
241 Выбор ветви — switch (Message.GetHeader().MessageType)
243   Ветка UE::Cook::ECookOnTheFlyMessage::PackagesCooked
245     Объявляет — FCompletedPackages PackagesCookedMessage = Message.GetBodyAs<FCompletedPackages>();
247     Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Received 'PackagesCooked' message, Cooked='%d', Failed='%d'", PackagesCookedMessage.CookedPackages.Num(), PackagesCookedMessage.FailedPackages.Num())
251     Вызывает AddPackages(MoveTemp(PackagesCookedMessage.CookedPackages), MoveTemp(PackagesCookedMessage.FailedPackages), TArray<TPair<FPackageId, FName>>())
254     Если (Context)
256       Вызывает Context->PendingEntriesAdded.Broadcast()
259     Выходит из ближайшего цикла или switch — break;
262   Ветка default
263     Выходит из ближайшего цикла или switch — break;
266 Записывает в LastServerActivtyTime значение FPlatformTime::Seconds()
```

<a id="sym-1577106"></a>

## FCookOnTheFlyPackageStoreBackend::CheckActivity

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.cpp, строка 269 · function

```
void FCookOnTheFlyPackageStoreBackend::CheckActivity()
```

AST · строки 269–296

```
271 Объявляет — const double TimeSinceLastClientActivity = FPlatformTime::Seconds() - LastClientActivtyTime;
272 Объявляет — const double TimeSinceLastServerActivity = FPlatformTime::Seconds() - LastServerActivtyTime;
273 Объявляет — const double TimeSinceLastWarning = FPlatformTime::Seconds() - LastWarningTime;
275 Если (TimeSinceLastClientActivity > MaxInactivityTime && TimeSinceLastServerActivity > MaxInactivityTime && TimeSinceLastWarning > TimeBetweenWarning)
279   Записывает в LastWarningTime значение FPlatformTime::Seconds()
281   Вызывает UE_LOGF(LogCookOnTheFly, Log, "No server response in '%.2lf' seconds", TimeSinceLastServerActivity)
283   Вызывает UE_LOGF(LogCookOnTheFly, Log, "=== Pending Packages ===")
285   Объявляет — FReadScopeLock ReadLock(EntriesLock);
286   Перебор — for (const auto& KeyValue : PackageIdToEntryInfo)
288     Объявляет — const FEntryInfo& EntryInfo = KeyValue.Value;
289     Если (EntryInfo.Status == EPackageStoreEntryStatus::Pending)
291       Вызывает UE_LOGF(LogCookOnTheFly, Log, "0x%ls", *LexToString(KeyValue.Key))
```

<a id="sym-1577107"></a>

## FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 30 · prototype

```
FCookOnTheFlyPackageStoreBackend::FCookOnTheFlyPackageStoreBackend(UE::Cook::ICookOnTheFlyServerConnection & InCookOnTheFlyServerConnection)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577092)

<a id="sym-1577108"></a>

## FCookOnTheFlyPackageStoreBackend::OnMounted

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 32 · function

```
void FCookOnTheFlyPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> InContext)
```

Выполняет присваивание Context из InContext. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в Context значение InContext
```

<a id="sym-1577109"></a>

## FCookOnTheFlyPackageStoreBackend::BeginRead

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 37 · prototype

```
void FCookOnTheFlyPackageStoreBackend::BeginRead()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577096)

<a id="sym-1577110"></a>

## FCookOnTheFlyPackageStoreBackend::EndRead

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 39 · prototype

```
void FCookOnTheFlyPackageStoreBackend::EndRead()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577097)

<a id="sym-1577111"></a>

## FCookOnTheFlyPackageStoreBackend::DoesPackageExist

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 45 · prototype

```
bool FCookOnTheFlyPackageStoreBackend::DoesPackageExist(FPackageId PackageId)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577098)

Комментарий исходника

```
Returns true if a cooked or uncooked package exists on-disk on the COTF server
Note this may not be accurate for generated packages
```

<a id="sym-1577112"></a>

## FCookOnTheFlyPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 46 · prototype

```
EPackageStoreEntryStatus FCookOnTheFlyPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577099)

<a id="sym-1577113"></a>

## FCookOnTheFlyPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 49 · function

```
bool FCookOnTheFlyPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 49–52

```
51 Возвращает false
```

<a id="sym-1577114"></a>

## FCookOnTheFlyPackageStoreBackend::GetCookedPackagesFromServer

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 55 · prototype

```
void FCookOnTheFlyPackageStoreBackend::GetCookedPackagesFromServer()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577094)

<a id="sym-1577115"></a>

## FCookOnTheFlyPackageStoreBackend::GetAllAvailablePackagesFromServer

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 56 · prototype

```
void FCookOnTheFlyPackageStoreBackend::GetAllAvailablePackagesFromServer()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577095)

<a id="sym-1577116"></a>

## FCookOnTheFlyPackageStoreBackend::SendCookRequest

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 57 · prototype

```
void FCookOnTheFlyPackageStoreBackend::SendCookRequest(TArray<TPair<FPackageId,FName>> PackageIds)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577100)

<a id="sym-1577117"></a>

## FCookOnTheFlyPackageStoreBackend::CreatePackageStoreEntry

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 58 · prototype

```
EPackageStoreEntryStatus FCookOnTheFlyPackageStoreBackend::CreatePackageStoreEntry(const FEntryInfo & EntryInfo,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577101)

<a id="sym-1577118"></a>

## FCookOnTheFlyPackageStoreBackend::AddPackages

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 59 · prototype

```
void FCookOnTheFlyPackageStoreBackend::AddPackages(TArray<FPackageStoreEntryResource> Entries,TArray<FPackageId> FailedPackageIds,TArray<TPair<FPackageId,FName>> PackageIdsAndNames)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577102)

<a id="sym-1577119"></a>

## FCookOnTheFlyPackageStoreBackend::AddOnDiskPackages

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 61 · prototype

```
void FCookOnTheFlyPackageStoreBackend::AddOnDiskPackages(const TArray<FPackageId> & Packages)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577104)

<a id="sym-1577120"></a>

## FCookOnTheFlyPackageStoreBackend::OnCookOnTheFlyMessage

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 62 · prototype

```
void FCookOnTheFlyPackageStoreBackend::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577105)

<a id="sym-1577121"></a>

## FCookOnTheFlyPackageStoreBackend::CheckActivity

Source/Runtime/StorageServerClient/Private/CookOnTheFlyPackageStore.h, строка 63 · prototype

```
void FCookOnTheFlyPackageStoreBackend::CheckActivity()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577106)

<a id="sym-1577122"></a>

## FStorageServerClientModule::FStorageServerClientModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 14 · prototype

```
FStorageServerClientModule::FStorageServerClientModule()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577123"></a>

## FStorageServerClientModule::~FStorageServerClientModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 15 · prototype

```
FStorageServerClientModule::~FStorageServerClientModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577124"></a>

## FStorageServerClientModule::StartupModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 18 · prototype

```
void FStorageServerClientModule::StartupModule()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577129)

Комментарий исходника

```
~Begin IModuleInterface
```

<a id="sym-1577125"></a>

## FStorageServerClientModule::ShutdownModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 19 · prototype

```
void FStorageServerClientModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577130)

<a id="sym-1577126"></a>

## FStorageServerClientModule::GetPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 23 · prototype

```
IPlatformFile * FStorageServerClientModule::GetPlatformFile()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577131)

Комментарий исходника

```
~Begin IPlatformFileModule
```

<a id="sym-1577127"></a>

## FStorageServerClientModule::TryCreateCustomPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 27 · prototype

```
IStorageServerPlatformFile * FStorageServerClientModule::TryCreateCustomPlatformFile(FStringView StoreDirectory,IPlatformFile * Inner)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577132)

Комментарий исходника

```
~Begin IStorageServerClientModule
```

<a id="sym-1577128"></a>

## FStorageServerClientModule::CreateDetachedPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 28 · prototype

```
bool FStorageServerClientModule::CreateDetachedPlatformFile(FString Host,uint16 Port,FString Project,FString Platform,FDetachedPlatformFileResult & OutResult)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577133)

<a id="sym-1577129"></a>

## FStorageServerClientModule::StartupModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 34 · function

```
void FStorageServerClientModule::StartupModule()
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1577130"></a>

## FStorageServerClientModule::ShutdownModule

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 38 · function

```
void FStorageServerClientModule::ShutdownModule()
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1577131"></a>

## FStorageServerClientModule::GetPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 42 · function

```
IPlatformFile * FStorageServerClientModule::GetPlatformFile()
```

AST · строки 42–50

```
44 Объявляет — static TUniquePtr<IPlatformFile> DefaultPlatformFileInstance = MakeUnique<FStorageServerPlatformFile>();
45 Если (!CachedDefaultPlatformFileInstance)
47   Записывает в CachedDefaultPlatformFileInstance значение DefaultPlatformFileInstance.Get()
49 Возвращает DefaultPlatformFileInstance.Get()
```

<a id="sym-1577132"></a>

## FStorageServerClientModule::TryCreateCustomPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 52 · function

```
IStorageServerPlatformFile * FStorageServerClientModule::TryCreateCustomPlatformFile(FStringView StoreDirectory,IPlatformFile * Inner)
```

AST · строки 52–68

```
54 Объявляет — TUniquePtr<FStorageServerPlatformFile> StorageServerPlatformFile = MakeUnique<FStorageServerPlatformFile>();
55 Вызывает StorageServerPlatformFile->SetCustomProjectStorePath(StoreDirectory)
56 Вызывает StorageServerPlatformFile->SetAllowPackageIo(false)
57 Вызывает StorageServerPlatformFile->SetAbortOnConnectionFailure(false)
58 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
59 Если (StorageServerPlatformFile->ShouldBeUsed(Inner, CmdLine) && StorageServerPlatformFile->Initialize(Inner, CmdLine))
61   Если (FPaths::IsProjectFilePathSet())
63     Вызывает StorageServerPlatformFile->InitializeAfterProjectFilePath()
65   Возвращает StorageServerPlatformFile.Release()
67 Возвращает nullptr
```

<a id="sym-1577133"></a>

## FStorageServerClientModule::CreateDetachedPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerClientModule.cpp, строка 70 · function

```
bool FStorageServerClientModule::CreateDetachedPlatformFile(FString Host,uint16 Port,FString Project,FString Platform,FDetachedPlatformFileResult & OutResult)
```

AST · строки 70–101

```
72 Записывает в OutResult значение {}
74 Объявляет — TUniquePtr<FStorageServerPlatformFile> StorageServerPlatformFile = MakeUnique<FStorageServerPlatformFile>();
75 Вызывает StorageServerPlatformFile->SetAllowPackageIo(false)
76 Вызывает StorageServerPlatformFile->SetAbortOnConnectionFailure(false)
78 Объявляет — TStringBuilder<1024> CmdLine;
79 Вызывает CmdLine.Appendf(TEXT("-ZenStoreProject=%s "), *Project)
80 Вызывает CmdLine.Appendf(TEXT("-ZenStorePlatform=%s "), *Platform)
81 Вызывает CmdLine.Appendf(TEXT("-ZenStoreHost=%s "), *Host)
82 Вызывает CmdLine.Appendf(TEXT("-ZenStorePort=%u "), Port)
83 Вызывает CmdLine.Appendf(TEXT("-ZenDisableCache"))
85 Объявляет — const TCHAR* CmdLineStr = CmdLine.ToString();
87 Если (StorageServerPlatformFile->ShouldBeUsed(nullptr, CmdLineStr) && StorageServerPlatformFile->Initialize(nullptr, CmdLineStr))
89   Вызывает StorageServerPlatformFile->InitializeAfterProjectFilePath()
91   Если (StorageServerPlatformFile->IsConnectionValid())
93     Записывает в OutResult.PackageStoreBackend значение StorageServerPlatformFile->CreatePackageStoreBackend()
94     Записывает в OutResult.IoDispatcherBackend значение StorageServerPlatformFile->CreateIoDispatcherBackend()
95     Записывает в OutResult.PlatformFile значение MoveTemp(StorageServerPlatformFile)
96     Возвращает true
100 Возвращает false
```

<a id="sym-1577134"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 48 · prototype

```
DEFINE_LOG_CATEGORY(LogStorageServerConnection)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1577135"></a>

## SetZenCacheRatio

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 59 · function

```
void SetZenCacheRatio()
```

AST · строки 59–65

```
61 Объявляет — const int64 HitCount = TRACE_COUNTER_GET(ZenCacheHit);
62 Объявляет — const int64 MissCount = TRACE_COUNTER_GET(ZenCacheMiss);
63 Объявляет — const float Ratio = (HitCount + MissCount > 0) ? ((float)HitCount / (HitCount + MissCount)) : 0.0f;
64 Вызывает TRACE_COUNTER_SET(ZenCacheRatio, Ratio * 100.0f)
```

<a id="sym-1577136"></a>

## ZenCacheHit

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 67 · function

```
void ZenCacheHit(const uint64 Bytes)
```

AST · строки 67–72

```
69 Вызывает TRACE_COUNTER_ADD(ZenCacheHit, 1)
70 Вызывает TRACE_COUNTER_ADD(ZenCacheHitBytes, Bytes)
71 Вызывает SetZenCacheRatio()
```

<a id="sym-1577137"></a>

## ZenCacheMiss

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 74 · function

```
void ZenCacheMiss(const uint64 Bytes)
```

AST · строки 74–79

```
76 Вызывает TRACE_COUNTER_ADD(ZenCacheMiss, 1)
77 Вызывает TRACE_COUNTER_ADD(ZenCacheMissBytes, Bytes)
78 Вызывает SetZenCacheRatio()
```

<a id="sym-1577138"></a>

## ProcessResponse

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 81 · function

```
FCbObject ProcessResponse(FIoBuffer IoBuffer,EStorageServerContentType ContentType)
```

AST · строки 81–101

```
83 Объявляет — FCbObject ResponseObj;
84 Если (ContentType == EStorageServerContentType::CbObject)
86   Объявляет — FMemoryReaderView Reader(IoBuffer.GetView());
87   Записывает в ResponseObj значение LoadCompactBinary(Reader).AsObject()
89 Иначе
89   Если (ContentType == EStorageServerContentType::CompressedBinary)
91     Объявляет — FCompressedBuffer Compressed = FCompressedBuffer::FromCompressed(FSharedBuffer::MakeView(IoBuffer.GetData(), IoBuffer.GetSize()));
92     Объявляет — FIoBuffer Decompressed(Compressed.GetRawSize());
93     Если (FCompressedBufferReader(Compressed).TryDecompressTo(Decompressed.GetMutableView(), 0))
95       Объявляет — FBufferReader DecompressedAr(Decompressed.GetData(), Decompressed.GetSize(), false);
96       Записывает в ResponseObj значение LoadCompactBinary(DecompressedAr).AsObject()
100 Возвращает ResponseObj
```

<a id="sym-1577139"></a>

## FStorageServerConnection::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 103 · function

```
bool FStorageServerConnection::Initialize(TArrayView<const FString> HostAddresses,const int32 Port,const FAnsiStringView & InBaseURI,TArrayView<const FAnsiString> InPersistentHeaders)
```

AST · строки 103–129

```
105 Записывает в BaseURI значение InBaseURI
106 Записывает в PersistentHeaders значение InPersistentHeaders
108 Объявляет — TArray<FString> SortedHostAddresses = SortHostAddressesByLocalSubnet(HostAddresses, Port);
109 Если (BaseURI.StartsWith("/ws/"))
111   Записывает в bIsUsingZenWorkspace значение true
114 Перебор — for (const FString& HostAddress : SortedHostAddresses)
116   Записывает в HttpClient значение CreateHttpClient(HostAddress, Port)
117   Вызывает HttpClient->SetPersistentHeaders(PersistentHeaders)
118   Записывает в CurrentHostAddr значение HostAddress
119   Если (HandshakeRequest())
121     Вызывает UE_LOGF(LogStorageServerConnection, Display, "Zen store connection established to %ls:%i.", *CurrentHostAddr, Port)
122     Вызывает SetupCacheStrategy()
123     Возвращает true
127 Вызывает HttpClient.Reset()
128 Возвращает false
```

<a id="sym-1577140"></a>

## FStorageServerConnection::GetWorkspaces

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 131 · function

```
TIoStatusOr<FStorageServerConnection::Workspaces> FStorageServerConnection::GetWorkspaces()
```

AST · строки 131–176

```
133 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(BaseURI, EStorageServerContentType::CbObject);
134 Объявляет — TIoStatusOr<FIoBuffer> RequestResult = ResultTuple.IoStatus;
135 Если (RequestResult.IsOk())
137   Объявляет — FMemoryReaderView Reader(RequestResult.ValueOrDie().GetView());
138   Объявляет — FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject();
140   Объявляет — Workspaces Result;
141   Объявляет — FCbArrayView WorkspacesArray = ResponseObj["workspaces"].AsArrayView();
142   Перебор — for (FCbFieldView WorkspaceField : WorkspacesArray)
144     Объявляет — FCbObjectView WorkspaceObject = WorkspaceField.AsObjectView();
146     Объявляет — Workspaces::Workspace Workspace = { .Id = *WriteToString<64>(WorkspaceObject["id"].AsObjectId()), .Root = FString(WorkspaceObject["root_path"].AsString()), .AllowShareCreationFromHttp = WorkspaceObject["allow_share_creation_from_http"].AsBool() };
152     Если (!Workspace.Id.IsEmpty())
154       Объявляет — FCbArrayView SharesArray = WorkspaceObject["shares"].AsArrayView();
155       Перебор — for (FCbFieldView ShareField : SharesArray)
157         Объявляет — FCbObjectView ShareObject = ShareField.AsObjectView();
159         Объявляет — Workspaces::Share Share = { .Id = *WriteToString<64>(ShareObject["id"].AsObjectId()), .Path = FString(ShareObject["share_path"].AsString()), .Alias = FString(ShareObject["alias"].AsString()) };
165         Если (!Share.Id.IsEmpty())
167           Вызывает Workspace.Shares.Add(Share)
170       Вызывает Result.Workspaces.Add(Workspace)
173   Возвращает Result
175 Возвращает RequestResult.Status()
```

<a id="sym-1577141"></a>

## PercentEncodeString

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 178 · function

```
void PercentEncodeString(FAnsiStringBuilderBase & EncodedBuilder,const FString & String)
```

AST · строки 178–208

```
180 Перебор — for (FString::ElementType C : String)
182   Выбор ветви — switch (C)
184     Ветка '!'
185     Ветка '#'
186     Ветка '$'
187     Ветка '&'
188     Ветка '\''
189     Ветка '('
190     Ветка ')'
191     Ветка '*'
192     Ветка '+'
193     Ветка ','
194     Ветка '/'
195     Ветка ':'
196     Ветка ';'
197     Ветка '='
198     Ветка '?'
199     Ветка '@'
200     Ветка '['
201     Ветка ']'
202       Вызывает EncodedBuilder.Append("%02X", C)
203       Выходит из ближайшего цикла или switch — break;
204     Ветка default
205       Вызывает EncodedBuilder.Appendf("%c", C)
```

<a id="sym-1577142"></a>

## FStorageServerConnection::CreateShare

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 210 · function

```
TIoStatusOr<FString> FStorageServerConnection::CreateShare(const FString & WorkspaceId,const FString & SharePath,const FString & Alias)
```

AST · строки 210–233

```
212 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
213 Вызывает ResourceBuilder.Append(BaseURI)
214 Вызывает ResourceBuilder.Append("/")
215 Вызывает ResourceBuilder.Append(WorkspaceId)
216 Вызывает ResourceBuilder.Append("/")
217 Вызывает ResourceBuilder.Append("000000000000000000000000")
218 Вызывает ResourceBuilder.Append("?share_path=")
219 Вызывает PercentEncodeString(ResourceBuilder, SharePath)
220 Если (!Alias.IsEmpty())
222   Вызывает ResourceBuilder.Append("&alias=")
223   Вызывает PercentEncodeString(ResourceBuilder, Alias)
225 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(*ResourceBuilder, EStorageServerContentType::Unknown, "PUT");
226 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
227 Если (Result.IsOk())
229   Объявляет — FMemoryView TextView(Result.ValueOrDie().GetView());
230   Возвращает FString::ConstructFromPtrSize(reinterpret_cast<const ANSICHAR*>(TextView.GetData()), TextView.GetSize())
232 Возвращает Result.Status()
```

<a id="sym-1577143"></a>

## FStorageServerConnection::PackageStoreRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 235 · function

```
void FStorageServerConnection::PackageStoreRequest(TFunctionRef<void (FPackageStoreEntryResource &&)> Callback)
```

AST · строки 235–260

```
237 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
238 Вызывает ResourceBuilder.Append(BaseURI).Append("/entries?fieldfilter=packagestoreentry")
240 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(*ResourceBuilder, EStorageServerContentType::CompressedBinary);
241 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
242 Если (Result.IsOk())
244   Объявляет — EStorageServerContentType ContentType = ResultTuple.ContentType;
245   Объявляет — FCbObject ResponseObj = ProcessResponse(Result.ValueOrDie(), ContentType);
247   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPackageStoreRequestParseEntries)
248   Перебор — for (FCbField& OplogEntry : ResponseObj["entries"].AsArray())
250     Объявляет — FCbObject OplogObj = OplogEntry.AsObject();
251     Объявляет — FPackageStoreEntryResource Entry = FPackageStoreEntryResource::FromCbObject(OplogObj["packagestoreentry"].AsObject());
252     Вызывает Callback(MoveTemp(Entry))
256 Иначе
258   Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Failed to read oplog from storage server. '%ls'", *Result.Status().ToString())
```

<a id="sym-1577144"></a>

## FStorageServerConnection::FileManifestRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 262 · function

```
void FStorageServerConnection::FileManifestRequest(TFunctionRef<void (FIoChunkId Id,FStringView Path,int64 RawSize)> Callback)
```

AST · строки 262–294

```
264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::FileManifestRequest)
266 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
267 Вызывает ResourceBuilder.Append(BaseURI).Append("/files?refresh=true&fieldnames=id,clientpath,rawsize")
269 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(*ResourceBuilder, EStorageServerContentType::CompressedBinary);
270 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
271 Если (Result.IsOk())
273   Объявляет — EStorageServerContentType ContentType = ResultTuple.ContentType;
274   Объявляет — FCbObject ResponseObj = ProcessResponse(Result.ValueOrDie(), ContentType);
275   Перебор — for (FCbField& FileArrayEntry : ResponseObj["files"].AsArray())
277     Объявляет — FCbObject Entry = FileArrayEntry.AsObject();
278     Объявляет — FCbObjectId Id = Entry["id"].AsObjectId();
279     Объявляет — int64 ResponseRawSize = Entry["rawsize"].AsInt64(-1);
281     Объявляет — TStringBuilder<128> WidePath;
282     Вызывает WidePath.Append(FUTF8ToTCHAR(Entry["clientpath"].AsString()))
284     Объявляет — FIoChunkId ChunkId;
285     Вызывает ChunkId.Set(Id.GetView())
287     Вызывает Callback(ChunkId, WidePath, ResponseRawSize)
290 Иначе
292   Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Failed to read file manifest from storage server. '%ls'", *Result.Status().ToString())
```

<a id="sym-1577145"></a>

## FStorageServerConnection::ChunkInfosRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 296 · function

```
void FStorageServerConnection::ChunkInfosRequest(TFunctionRef<void (FIoChunkId Id,FIoHash RawHash,int64 RawSize)> Callback)
```

AST · строки 296–326

```
298 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ChunkInfosRequest)
300 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
301 Вызывает ResourceBuilder.Append(BaseURI).Append("/chunkinfos?fieldnames=id,rawhash,rawsize")
303 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(*ResourceBuilder, EStorageServerContentType::CbObject);
304 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
305 Если (Result.IsOk())
307   Объявляет — FMemoryReaderView Reader(Result.ValueOrDie().GetView());
308   Объявляет — FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject();
309   Перебор — for (FCbField& FileArrayEntry : ResponseObj["chunkinfos"].AsArray())
311     Объявляет — FCbObject Entry = FileArrayEntry.AsObject();
312     Объявляет — FCbObjectId Id = Entry["id"].AsObjectId();
313     Объявляет — FIoHash RawHash = Entry["rawhash"].AsHash();
314     Объявляет — int64 ResponseRawSize = Entry["rawsize"].AsInt64(-1);
316     Объявляет — FIoChunkId ChunkId;
317     Вызывает ChunkId.Set(Id.GetView())
319     Вызывает Callback(ChunkId, RawHash, ResponseRawSize)
322 Иначе
324   Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Failed to read file manifest from storage server. '%ls'", *Result.Status().ToString())
```

<a id="sym-1577146"></a>

## FStorageServerConnection::ChunkSizeRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 328 · function

```
int64 FStorageServerConnection::ChunkSizeRequest(const FIoChunkId & ChunkId)
```

AST · строки 328–371

```
330 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ChunkSizeRequest)
332 Объявляет — bool bCacheAvailable = FinalizeSetupCacheStrategy();
334 Объявляет — int64 ChunkSize = 0;
335 Если (bCacheAvailable && CacheStrategy.IsValid() && CacheStrategy->TryGetChunkSize(ChunkId, ChunkSize))
337   Возвращает ChunkSize
340 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ChunkSizeRequest::Http)
342 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
343 Вызывает ResourceBuilder.Append(BaseURI)
344 Операция — ResourceBuilder << "/" << ChunkId << "/info"
346 Объявляет — const double StartTime = FPlatformTime::Seconds();
347 Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync(*ResourceBuilder, EStorageServerContentType::CbObject);
348 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
349 Если (Result.IsOk())
351   Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
352   Вызывает AddTimingInstance(Duration, Result.ValueOrDie().GetSize())
354   Объявляет — FMemoryReaderView Reader(Result.ValueOrDie().GetView());
355   Объявляет — FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject();
356   Записывает в ChunkSize значение ResponseObj["size"].AsInt64(0)
358   Если (CacheStrategy.IsValid())
360     Вызывает CacheStrategy->CacheChunkSize(ChunkId, ChunkSize)
363   Возвращает ChunkSize
365 Иначе
365   Если (Result.Status().GetErrorCode() != EIoErrorCode::NotFound)
367     Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Failed to get chunk size from storage server. '%ls'", *Result.Status().ToString())
370 Возвращает -1
```

<a id="sym-1577147"></a>

## FStorageServerConnection::ReadChunkRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 373 · function

```
TIoStatusOr<FIoBuffer> FStorageServerConnection::ReadChunkRequest(const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer)
```

AST · строки 373–470

```
382 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequest)
384 Объявляет — bool bCacheAvailable = FinalizeSetupCacheStrategy();
386 Объявляет — const double StartTime = FPlatformTime::Seconds();
388 Объявляет — IStorageServerHttpClient::FResult ResultTuple;
389 Объявляет — uint64 ResultModTag = 0;
391 Объявляет — bool bWasCached = false;
392 Объявляет — FIoBuffer CacheChunkBuffer;
393 Объявляет — EStorageServerContentType CacheContentType;
395 Если (bCacheAvailable && CacheStrategy.IsValid() && CacheStrategy->ReadChunk(ChunkId, Offset, Size, TOptional<FIoBuffer>(), CacheChunkBuffer, CacheContentType))
397   Записывает в bWasCached значение true
398   Вызывает ZenCacheHit(CacheChunkBuffer.GetSize())
399   Записывает в ResultTuple значение IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(CacheChunkBuffer), .ContentType = CacheContentType, .HttpStatusCode = 200 }
405 Иначе
407   Ветка препроцессора — #if HAS_STORAGE_SERVER_RPC_GETCHUNKS_API
408     Если (bIsUsingZenWorkspace)
410       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequest::Http)
412       Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
413       Вызывает BuildReadChunkRequestUrl(ResourceBuilder, ChunkId, Offset, Size)
415       Записывает в ResultTuple значение HttpClient->RequestSync(*ResourceBuilder)
416       Записывает в ResultModTag значение 0
418     Иначе
420       Объявляет — TArray<FChunkBatchRequestEntry> ChunkBatchRequests;
421       Вызывает ChunkBatchRequests.Add(FChunkBatchRequestEntry::DataRequest(ChunkId, Offset, Size))
423       Объявляет — FIoStatus ResultStatus = ReadChunkBatchRequest(ChunkBatchRequests, [&](FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag) { ensure(ChunkId == Id); Data.MakeOwned(); ResultTuple = IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(Data), .ContentType = MimeType, .HttpStatusCode = 200 }; ResultModTag = ModTag.GetValue(); // ModTag must be present for cache invalidation to work });
435       Если (!ResultStatus.IsOk())
437         Записывает в ResultTuple значение IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(ResultStatus), .ContentType = EStorageServerContentType::Unknown, .HttpStatusCode = 0 }
444     Ветка препроцессора — #else
445       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequest::Http)
447       Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
448       Вызывает BuildReadChunkRequestUrl(ResourceBuilder, ChunkId, Offset, Size)
450       Записывает в ResultTuple значение HttpClient->RequestSync(*ResourceBuilder)
451       Записывает в ResultModTag значение 0
455 Объявляет — TIoStatusOr<FIoBuffer> ResultBuffer = ReadChunkRequestProcessHttpResult(ResultTuple, Offset, Size, OptDestination, bHardwareTargetBuffer);
457 Если (ResultBuffer.IsOk())
459   Если (!bWasCached && CacheStrategy.IsValid())
461     Вызывает ZenCacheMiss(ResultTuple.IoStatus.ValueOrDie().GetSize())
462     Вызывает CacheStrategy->CacheChunk(ChunkId, Offset, Size, ResultTuple.IoStatus.ValueOrDie(), ResultTuple.ContentType, ResultModTag)
465   Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
466   Вызывает AddTimingInstance(Duration, ResultBuffer.ValueOrDie().GetSize())
469 Возвращает ResultBuffer
```

<a id="sym-1577148"></a>

## FStorageServerConnection::ReadChunkRequest::__anon00666d690102

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 424 · function

```
FStorageServerConnection::ReadChunkRequest::__anon00666d690102(FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag)
```

Лямбда AST · строки 424–433

```
423 Захват лямбды — [&]
425 Вызывает ensure(ChunkId == Id)
426 Вызывает Data.MakeOwned()
427 Записывает в ResultTuple значение IStorageServerHttpClient::FResult{ .IoStatus = TIoStatusOr<FIoBuffer>(Data), .ContentType = MimeType, .HttpStatusCode = 200 }
432 Записывает в ResultModTag значение ModTag.GetValue()
```

<a id="sym-1577149"></a>

## FOptionalCbField::AsHash

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 474 · function

```
TOptional<FIoHash> FOptionalCbField::AsHash(FCbFieldView FieldView)
```

AST · строки 474–477

```
476 Возвращает FieldView.IsHash() ? FieldView.AsHash() : TOptional<FIoHash>()
```

<a id="sym-1577150"></a>

## FOptionalCbField::AsUInt64

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 479 · function

```
TOptional<uint64> FOptionalCbField::AsUInt64(FCbFieldView FieldView)
```

AST · строки 479–482

```
481 Возвращает FieldView.IsInteger() ? FieldView.AsUInt64() : TOptional<uint64>()
```

<a id="sym-1577151"></a>

## FStorageServerConnection::ReadChunkBatchRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 486 · function

```
FIoStatus FStorageServerConnection::ReadChunkBatchRequest(const TArray<FChunkBatchRequestEntry> & Chunks,TFunctionRef<void (FIoChunkId Id,EStorageServerContentType MimeType,FIoBuffer Data,const TOptional<uint64> & ModTag)> OnResponse,bool bSkipData)
```

AST · строки 486–679

```
488 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkBatchRequest)
490 Если (Chunks.Num() == 0)
492   Возвращает FIoStatus::Ok
494 Иначе
494   Если (Chunks.Num() > 1)
498     Объявляет — TSet<FIoChunkId> RequestedChunkIds;
499     Перебор — for (const FChunkBatchRequestEntry& Chunk: Chunks)
501       Если (RequestedChunkIds.Contains(Chunk.ChunkId))
503         Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Multiple requests to the same chunkid are not supported (%ls is already present)", *LexToString(Chunk.ChunkId))
504         Возвращает FIoStatus::Unknown
507       Вызывает RequestedChunkIds.Add(Chunk.ChunkId)
511 Объявляет — const double StartTime = FPlatformTime::Seconds();
513 Объявляет — FCbWriter Writer;
514 Вызывает Writer.BeginObject()
515 Операция — Writer << "method" << "getchunks"
517 Вызывает Writer.BeginObject("Request")
518 Если (bSkipData)
520   Операция — Writer << "SkipData" << bSkipData
522 Вызывает Writer.BeginArray("Chunks")
524 Перебор — for (const FChunkBatchRequestEntry& Chunk : Chunks)
526   Вызывает Writer.BeginObject()
527   Если (!bSkipData)
529     Операция — Writer << "Offset" << Chunk.Offset
530     Операция — Writer << "Size" << Chunk.Size
532   Операция — Writer << "Oid" << Chunk.ChunkId
533   Если (Chunk.ModTag.IsSet())
535     Операция — Writer << "ModTag" << *Chunk.ModTag
537   Вызывает Writer.EndObject()
540 Вызывает Writer.EndArray()
541 Вызывает Writer.EndObject()
542 Вызывает Writer.EndObject()
544 Объявляет — TAnsiStringBuilder<256> Uri;
545 Вызывает Uri.Append(BaseURI).Append("/rpc")
547 Объявляет — FIoBuffer PostPayload(Writer.GetSaveSize());
548 Вызывает Writer.Save(PostPayload.GetMutableView())
550 Объявляет — IStorageServerHttpClient::FResult HttpResult = HttpClient->RequestSync( *Uri, EStorageServerContentType::CompressedBinary, "POST", PostPayload, EStorageServerContentType::CbObject );
558 Объявляет — TIoStatusOr<FIoBuffer> Result = HttpResult.IoStatus;
560 Если (!Result.IsOk())
562   Возвращает Result.Status()
565 Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
566 Вызывает AddTimingInstance(Duration, Result.ValueOrDie().GetSize())
570 Объявляет — struct ResponseHeader { uint32 Magic; uint32 AttachmentCount; uint32 Reserved[2]; } Header;
577 Объявляет — FMemoryReaderView View(Result.ValueOrDie().GetView());
578 Вызывает View.Serialize(&Header, sizeof(Header))
580 Операция — struct AttachmentInfo { uint64 PayloadSize; uint32 Flags; FIoHash Hash; enum { IsCompressed = (1u << 0), IsObject = (1u << 1), }; }
593 Если (Header.Magic != 0xaa77aacc)
595   Вызывает UE_LOGF(LogStorageServerConnection, Fatal, "Read incorrect header magic from server response - expected %x, got %x", 0xaa77aacc, Header.Magic)
596   Возвращает FIoStatus::Unknown
599 Объявляет — TArray<AttachmentInfo> Info;
600 Вызывает Info.AddUninitialized(Header.AttachmentCount + 1)
602 Объявляет — TMap<FIoHash, int32> AttachmentHashToIndex;
604 Цикл — for (int32 i = 0; i < Info.Num(); ++i)
606   Вызывает View.Serialize(&Info[i], sizeof(Info[i]))
608   Вызывает AttachmentHashToIndex.Add(Info[i].Hash, i)
611 Объявляет — FCbObjectView Root(Result.ValueOrDie().GetData() + View.Tell());
613 Объявляет — TArray<uint64> InfoOffsets;
614 Вызывает InfoOffsets.AddUninitialized(Header.AttachmentCount + 1)
615 Цикл — for (int32 i = 0; i < Info.Num(); ++i)
617   Записывает в InfoOffsets[i] значение (i == 0) ? View.Tell() : InfoOffsets[i - 1] + Info[i - 1].PayloadSize
620 Объявляет — FCbArrayView ResponseChunks = Root["Chunks"].AsArrayView();
622 Объявляет — uint64 ResponseCount = 0;
623 Перебор — for (FCbFieldView Field : ResponseChunks)
625   Объявляет — const FCbObjectView Chunk = Field.AsObjectView();
626   Объявляет — const FCbObjectId Id = Chunk["Id"].AsObjectId();
627   Объявляет — const FIoHash RawHash = Chunk["RawHash"].AsHash();
628   Объявляет — const FIoHash FragmentHash = Chunk["FragmentHash"].AsHash();
629   Объявляет — const FIoHash Hash = Chunk["Hash"].AsHash();
630   Объявляет — const TOptional<uint64> ModTag = FOptionalCbField::AsUInt64(Chunk["ModTag"]);
632   Объявляет — FIoChunkId ChunkId;
633   Вызывает ChunkId.Set(Id.GetView())
635   Если (bSkipData)
637     Вызывает OnResponse(ChunkId, EStorageServerContentType::Unknown, FIoBuffer(), ModTag)
639   Иначе
641     Если (!ensureMsgf(RawHash != FIoHash() || FragmentHash != FIoHash() || Hash != FIoHash(), TEXT("Failed to find hash in chunk info returned from server")))
643       Переходит к следующей итерации — continue;
646     Объявляет — const FIoHash& AttachmentHash = (Hash != FIoHash() ? Hash : (RawHash != FIoHash() ? RawHash : FragmentHash));
648     Объявляет — int32* InfoIndex = AttachmentHashToIndex.Find(AttachmentHash);
649     Если (!ensureMsgf(InfoIndex, TEXT("Failed to find hash in attachments returned from server")))
651       Переходит к следующей итерации — continue;
654     Объявляет — const AttachmentInfo& Attachment = Info[*InfoIndex];
655     Вызывает ensureAlways(Attachment.Hash == AttachmentHash)
657     Объявляет — EStorageServerContentType MimeType = EStorageServerContentType::CompressedBinary;
658     Если (Attachment.Flags & AttachmentInfo::IsCompressed)
660       Записывает в MimeType значение EStorageServerContentType::CompressedBinary
662     Иначе
662       Если (Attachment.Flags & AttachmentInfo::IsObject)
664         Записывает в MimeType значение EStorageServerContentType::CbObject
666       Иначе
668         Записывает в MimeType значение EStorageServerContentType::Binary
671     Объявляет — FIoBuffer Data(FIoBuffer::Wrap, Result.ValueOrDie().GetData() + InfoOffsets[*InfoIndex], Attachment.PayloadSize);
672     Вызывает OnResponse(ChunkId, MimeType, Data, ModTag)
675   Операция — ResponseCount++
678 Возвращает ResponseCount ? FIoStatus::Ok : EIoErrorCode::NotFound
```

<a id="sym-1577152"></a>

## FStorageServerConnection::ReadChunkRequestAsync

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 682 · function

```
void FStorageServerConnection::ReadChunkRequestAsync(const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer,TFunctionRef<void (TIoStatusOr<FIoBuffer> Data)> OnResponse)
```

AST · строки 682–712

```
691 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequestAsync)
693 Объявляет — const double StartTime = FPlatformTime::Seconds();
695 Объявляет — TAnsiStringBuilder<256> ResourceBuilder;
696 Вызывает BuildReadChunkRequestUrl(ResourceBuilder, ChunkId, Offset, Size)
700 Вызывает HttpClient->RequestAsync([this, Offset, Size, OptDestination, bHardwareTargetBuffer, OnResponse, StartTime](IStorageServerHttpClient::FResult HttpResultTuple) { TIoStatusOr<FIoBuffer> ResultBuffer = ReadChunkRequestProcessHttpResult(HttpResultTuple, Offset, Size, OptDestination, bHardwareTargetBuffer); if (ResultBuffer.IsOk()) { const double Duration = FPlatformTime::Seconds() - StartTime; AddTimingInstance(Duration, ResultBuffer.ValueOrDie().GetSize()); } OnResponse(ResultBuffer); }, *ResourceBuilder)
```

<a id="sym-1577153"></a>

## FStorageServerConnection::ReadChunkRequestAsync::__anon00666d690302

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 701 · function

```
FStorageServerConnection::ReadChunkRequestAsync::__anon00666d690302(IStorageServerHttpClient::FResult HttpResultTuple)
```

Лямбда AST · строки 701–711

```
700 Захват лямбды — [this, Offset, Size, OptDestination, bHardwareTargetBuffer, OnResponse, StartTime]
702 Объявляет — TIoStatusOr<FIoBuffer> ResultBuffer = ReadChunkRequestProcessHttpResult(HttpResultTuple, Offset, Size, OptDestination, bHardwareTargetBuffer);
704 Если (ResultBuffer.IsOk())
706   Объявляет — const double Duration = FPlatformTime::Seconds() - StartTime;
707   Вызывает AddTimingInstance(Duration, ResultBuffer.ValueOrDie().GetSize())
710 Вызывает OnResponse(ResultBuffer)
```

<a id="sym-1577154"></a>

## FStorageServerConnection::GetAndResetStats

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 714 · function

```
void FStorageServerConnection::GetAndResetStats(IStorageServerPlatformFile::FConnectionStats & OutStats)
```

AST · строки 714–720

```
716 Записывает в OutStats.AccumulatedBytes значение AccumulatedBytes.exchange(0, std::memory_order_relaxed)
717 Записывает в OutStats.RequestCount значение RequestCount.exchange(0, std::memory_order_relaxed)
718 Записывает в OutStats.MinRequestThroughput значение MinRequestThroughput.exchange(DBL_MAX, std::memory_order_relaxed)
719 Записывает в OutStats.MaxRequestThroughput значение MaxRequestThroughput.exchange(-DBL_MAX, std::memory_order_relaxed)
```

<a id="sym-1577155"></a>

## FStorageServerConnection::SortHostAddressesByLocalSubnet

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 722 · function

```
TArray<FString> FStorageServerConnection::SortHostAddressesByLocalSubnet(TArrayView<const FString> HostAddresses,const int32 Port)
```

AST · строки 722–844

```
724 Объявляет — bool bAllArePlatformSocketAddresses = true;
725 Перебор — for (const FString& HostAddress : HostAddresses)
727   Если (!IsPlatformSocketAddress(HostAddress))
729     Записывает в bAllArePlatformSocketAddresses значение false
730     Выходит из ближайшего цикла или switch — break;
735 Если (HostAddresses.Num() <= 1 || bAllArePlatformSocketAddresses)
737   Возвращает TArray<FString>(HostAddresses)
740 Объявляет — TArray<FString> Result;
741 Объявляет — ISocketSubsystem& SocketSubsystem = *ISocketSubsystem::Get();
749 Объявляет — bool bCanBindAll = false;
750 Объявляет — bool bAppendPort = false;
751 Объявляет — TSharedPtr<FInternetAddr> localAddr = SocketSubsystem.GetLocalHostAddr(*GLog, bCanBindAll);
752 Объявляет — FString localAddrStringSubnet = localAddr->ToString(bAppendPort);
754 Объявляет — int32 localLastDotPos = INDEX_NONE;
755 Если (localAddrStringSubnet.FindLastChar(TEXT('.'), localLastDotPos))
757   Записывает в localAddrStringSubnet значение localAddrStringSubnet.LeftChop(localAddrStringSubnet.Len() - localLastDotPos)
760 Объявляет — TArray<FString> PlatformSocketAddresses;
761 Объявляет — TArray<FString> IPV6Loopback;
762 Объявляет — TArray<FString> IPV4Loopback;
763 Объявляет — TArray<FString> RegularAddresses;
764 Объявляет — TArray<FString> HostnameAddresses;
766 Перебор — for (const FString& HostAddress : HostAddresses)
768   Если (IsPlatformSocketAddress(HostAddress))
770     Вызывает PlatformSocketAddresses.Push(HostAddress)
771     Переходит к следующей итерации — continue;
774   Если (IsHostnameAddress(HostAddress))
776     Вызывает HostnameAddresses.Push(HostAddress)
777     Переходит к следующей итерации — continue;
780   Объявляет — TSharedPtr<FInternetAddr> Addr = StringToInternetAddr(HostAddress, Port);
782   Если (!Addr)
784     Переходит к следующей итерации — continue;
787   Объявляет — FString tempAddrStringSubnet = Addr->ToString(bAppendPort);
789   Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_ANDROID
790     Если (Addr->GetProtocolType() == FNetworkProtocolTypes::IPv6)
792       Если (tempAddrStringSubnet.EndsWith(":1"))
794         Вызывает IPV6Loopback.Push(HostAddress)
795         Переходит к следующей итерации — continue;
798     Иначе
800       Если (tempAddrStringSubnet.StartsWith("127.0.0."))
802         Вызывает IPV4Loopback.Push(HostAddress)
803         Переходит к следующей итерации — continue;
806     Ветка препроцессора — #elif PLATFORM_IOS
807       Если (Addr->GetProtocolType() == FNetworkProtocolTypes::IPv4)
813         Если (tempAddrStringSubnet.StartsWith("169.254."))
815           Вызывает IPV4Loopback.Push(HostAddress)
816           Переходит к следующей итерации — continue;
821   Объявляет — int32 LastDotPos = INDEX_NONE;
822   Если (tempAddrStringSubnet.FindLastChar(TEXT('.'), LastDotPos))
824     Записывает в tempAddrStringSubnet значение tempAddrStringSubnet.LeftChop(tempAddrStringSubnet.Len() - LastDotPos)
827   Если (localAddrStringSubnet.Equals(tempAddrStringSubnet))
829     Вызывает RegularAddresses.Insert(HostAddress, 0)
831   Иначе
833     Вызывает RegularAddresses.Push(HostAddress)
837 Вызывает Result.Append(PlatformSocketAddresses)
838 Вызывает Result.Append(IPV6Loopback)
839 Вызывает Result.Append(IPV4Loopback)
840 Вызывает Result.Append(RegularAddresses)
841 Вызывает Result.Append(HostnameAddresses)
843 Возвращает Result
```

<a id="sym-1577156"></a>

## FStorageServerConnection::IsPlatformSocketAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 846 · function

```
bool FStorageServerConnection::IsPlatformSocketAddress(const FString Address)
```

AST · строки 846–849

```
848 Возвращает Address.StartsWith(TEXT("platform://"))
```

<a id="sym-1577157"></a>

## FStorageServerConnection::IsHostnameAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 851 · function

```
bool FStorageServerConnection::IsHostnameAddress(const FString Address)
```

AST · строки 851–854

```
853 Возвращает Address.StartsWith(TEXT("hostname://"))
```

<a id="sym-1577158"></a>

## FStorageServerConnection::IsUDSSocketAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 856 · function

```
bool FStorageServerConnection::IsUDSSocketAddress(const FString Address)
```

AST · строки 856–859

```
858 Возвращает Address.EndsWith(TEXT(".sock"))
```

<a id="sym-1577159"></a>

## FStorageServerConnection::CreateHttpClient

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 861 · function

```
TUniquePtr<IStorageServerHttpClient> FStorageServerConnection::CreateHttpClient(const FString Address,const int32 Port)
```

AST с фрагментами · строки 861–891

```
863 Объявляет — TSharedPtr<FInternetAddr> Addr = StringToInternetAddr(Address, Port);
866 Объявляет — FString HostName = Addr.IsValid() ? Addr->ToString(false) : Address;
868 Вызывает UE_LOGF(LogStorageServerConnection, Display, "Creating zen store connection to %ls:%i (\"%ls\").", *Address, Port, *HostName)
870 Объявляет — TUniquePtr<IBuiltInHttpClientSocketPool> SocketPool;
871 Если (IsPlatformSocketAddress(Address))
873   Записывает в SocketPool значение MakeUnique<FBuiltInHttpClientPlatformSocketPool>(Address)
875 Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKET_FEATURE_WINSOCKETS
876   Вложенное определение — else if (IsUDSSocketAddress(Address))
885 Операция — else { SocketPool = MakeUnique<FBuiltInHttpClientFSocketPool>(Addr, *ISocketSubsystem::Get())
```

<a id="sym-1577160"></a>

## FStorageServerConnection::StringToInternetAddr

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 893 · function

```
TSharedPtr<FInternetAddr> FStorageServerConnection::StringToInternetAddr(const FString HostAddr,const int32 Port)
```

AST · строки 893–957

```
895 Объявляет — TSharedPtr<FInternetAddr> Result = TSharedPtr<FInternetAddr>();
897 Объявляет — ISocketSubsystem& SocketSubsystem = *ISocketSubsystem::Get();
899 Если (IsPlatformSocketAddress(HostAddr))
901   Возвращает Result
903 Иначе
903   Если (IsUDSSocketAddress(HostAddr))
905     Возвращает Result
909 Объявляет — FString ModifiedHostAddr;
910 Объявляет — const FString* EffectiveHostAddr = &HostAddr;
911 Объявляет — bool bIsHostname = false;
912 Если (IsHostnameAddress(HostAddr))
914   Записывает в ModifiedHostAddr значение FStringView(HostAddr).RightChop(11)
915   Записывает в EffectiveHostAddr значение &ModifiedHostAddr
916   Записывает в bIsHostname значение true
918 Иначе
918   Если (!HostAddr.IsEmpty() && HostAddr[0] == TEXT('[') && HostAddr[HostAddr.Len() - 1] == TEXT(']'))
920     Ветка препроцессора — #if PLATFORM_HAS_BSD_SOCKETS && !PLATFORM_HAS_BSD_IPV6_SOCKETS
922       Если (HostAddr == TEXT("[::1]"))
925         Записывает в ModifiedHostAddr значение TEXT("127.0.0.1")
927       Иначе
929         Вызывает UE_LOGF(LogStorageServerConnection, Warning, "Ignoring storage server host IPV6 address on platform that doesn't support IPV6: %ls", *HostAddr)
930         Возвращает TSharedPtr<FInternetAddr>()
932       Ветка препроцессора — #else
933         Записывает в ModifiedHostAddr значение FStringView(HostAddr).Mid(1, HostAddr.Len() - 2)
935     Записывает в EffectiveHostAddr значение &ModifiedHostAddr
938 Если (!bIsHostname)
940   Записывает в Result значение SocketSubsystem.GetAddressFromString(*EffectiveHostAddr)
942 Если (!Result.IsValid() || !Result->IsValid())
944   Объявляет — FAddressInfoResult GAIRequest = SocketSubsystem.GetAddressInfo(**EffectiveHostAddr, nullptr, EAddressInfoFlags::Default, NAME_None);
945   Если (GAIRequest.ReturnCode == SE_NO_ERROR && GAIRequest.Results.Num() > 0)
947     Записывает в Result значение GAIRequest.Results[0].Address
951 Если (Result.IsValid() && Result->IsValid())
953   Вызывает Result->SetPort(Port)
956 Возвращает Result
```

<a id="sym-1577161"></a>

## FStorageServerConnection::ShouldRetryRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 959 · function

```
bool FStorageServerConnection::ShouldRetryRequest(const IStorageServerHttpClient::FResult & Result)
```

AST · строки 959–979

```
962 Если (Result.IoStatus.IsOk())
964   Возвращает false
970 Если (Result.HttpStatusCode >= 400 && Result.HttpStatusCode < 500)
972   Возвращает false
978 Возвращает true
```

<a id="sym-1577162"></a>

## FStorageServerConnection::HandshakeRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 981 · function

```
bool FStorageServerConnection::HandshakeRequest()
```

AST · строки 981–1033

```
987 Объявляет — const float ConnectionTimeoutSeconds = 2.0f;
988 Объявляет — constexpr uint32 MaxAttempts = 10;
990 Цикл — for (uint32 Attempt = 0; Attempt < MaxAttempts; Attempt++)
992   Если (Attempt > 0)
996     Объявляет — const int32 Shift = FMath::Min<int32>((int32)Attempt - 1, 4);
997     Объявляет — const float BackoffSeconds = FMath::Min(0.5f, 0.05f * (float)(1 << Shift));
998     Вызывает FPlatformProcess::Sleep(BackoffSeconds)
1001   Объявляет — IStorageServerHttpClient::FResult ResultTuple = HttpClient->RequestSync( BaseURI, EStorageServerContentType::Unknown, "GET", TOptional<FIoBuffer>(), EStorageServerContentType::Unknown, TOptional<FIoBuffer>(), ConnectionTimeoutSeconds, false );
1011   Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
1012   Если (Result.IsOk())
1014     Объявляет — FMemoryReaderView Reader(Result.ValueOrDie().GetView());
1015     Объявляет — FCbObject ResponseObj = LoadCompactBinary(Reader).AsObject();
1020     Возвращает true
1026   Если (!ShouldRetryRequest(ResultTuple))
1028     Выходит из ближайшего цикла или switch — break;
1032 Возвращает false
```

<a id="sym-1577163"></a>

## FStorageServerConnection::GetDefaultCacheConfiguration

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1035 · function

```
void FStorageServerConnection::GetDefaultCacheConfiguration(FCacheConfiguration & OutConfiguration)
```

AST · строки 1035–1076

```
1037 Объявляет — const TCHAR* CmdLine = FCommandLine::Get();
1039 Объявляет — const bool bPlatformSupportsCaching = PLATFORM_SUPPORTS_STORAGE_SERVER_CACHE;
1040 Объявляет — const bool bPlatformEnablesCachingByDefault = PLATFORM_ENABLES_STORAGE_SERVER_CACHE_BY_DEFAULT;
1042 Записывает в OutConfiguration.bEnable значение bPlatformSupportsCaching && bPlatformEnablesCachingByDefault
1045 Если ((FCString::Strstr(CmdLine, TEXT("-ZenDisableCache")) != nullptr) || UE::IsUsingZenPakFileStreaming())
1047   Записывает в OutConfiguration.bEnable значение false
1049 Иначе
1049   Если (bPlatformSupportsCaching && (FCString::Strstr(CmdLine, TEXT("-ZenEnableCache")) != nullptr))
1051     Записывает в OutConfiguration.bEnable значение true
1054 Если (!OutConfiguration.bEnable)
1056   Завершает вызов без значения
1059 Записывает в OutConfiguration.bForceInvalidate значение FCString::Strstr(CmdLine, TEXT("-ZenInvalidateCache")) != nullptr
1060 Если (!FParse::Value(CmdLine, TEXT("-ZenCacheSizeKB="), OutConfiguration.CacheSizeKB))
1062   Записывает в OutConfiguration.CacheSizeKB значение STORAGE_SERVER_PLATFORM_CACHE_SIZE_KB
1064 Если (!FParse::Value(CmdLine, TEXT("-ZenCacheAbandonSizeKB="), OutConfiguration.AbandonSizeKB))
1066   Записывает в OutConfiguration.AbandonSizeKB значение STORAGE_SERVER_PLATFORM_CACHE_ABANDON_SIZE_KB
1068 Записывает в OutConfiguration.FlushInterval значение 10.0f
1069 Записывает в OutConfiguration.FlushEveryNEntries значение 0
1072 Записывает в OutConfiguration.bUseSectionedJournal значение FCString::Strstr(CmdLine, TEXT("-ZenUseSimpleJournal")) == nullptr
1075 Записывает в OutConfiguration.bUseMemoryMappedStorage значение FPlatformProperties::SupportsMemoryMappedFiles() && (FCString::Strstr(CmdLine, TEXT("-ZenNoMmappedStorage")) == nullptr)
```

<a id="sym-1577164"></a>

## FStorageServerConnection::SetupCacheStrategy

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1080 · function

```
void FStorageServerConnection::SetupCacheStrategy()
```

AST · строки 1080–1130

```
1082 Объявляет — FCacheConfiguration Configuration = {};
1083 Вызывает GetDefaultCacheConfiguration(Configuration)
1085 Если (!Configuration.bEnable)
1087   Вызывает CacheStrategy.Reset()
1088   Завершает вызов без значения
1091 Объявляет — FString DevStoragePath;
1092 Ветка препроцессора — #if defined(STORAGE_SERVER_PLATFORM_CACHE_ROOT_DIR)
1093   Записывает в DevStoragePath значение STORAGE_SERVER_PLATFORM_CACHE_ROOT_DIR
1094   Ветка препроцессора — #elif PLATFORM_ANDROID
1095     Записывает в DevStoragePath значение FPlatformMisc::GamePersistentDownloadDir()
1096     Ветка препроцессора — #elif PLATFORM_IOS
1097       Записывает в DevStoragePath значение FPlatformMisc::GetDiscardableCacheDir()
1100 Объявляет — const uint64 Size = ((uint64)Configuration.CacheSizeKB) * 1024;
1101 Объявляет — const float FlushInterval = Configuration.FlushInterval;
1102 Объявляет — const uint64 FlushEveryNEntries = Configuration.FlushEveryNEntries;
1103 Объявляет — const uint64 AbandonSize = ((uint64)Configuration.AbandonSizeKB) * 1024;
1104 Объявляет — const bool bShouldInvalidate = Configuration.bForceInvalidate;
1106 Объявляет — TUniquePtr<StorageServer::ICacheJournal> Journal;
1107 Если (Configuration.bUseSectionedJournal)
1109   Записывает в Journal значение MakeUnique<StorageServer::FCacheJournalSectioned>(*(DevStoragePath / TEXT("ZenCacheJournalSectioned.db")))
1111 Иначе
1113   Записывает в Journal значение MakeUnique<StorageServer::FCacheJournalSimple>(*(DevStoragePath / TEXT("ZenCache.db")), FlushEveryNEntries)
1116 Объявляет — TUniquePtr<StorageServer::ICacheStorage> Storage;
1118 Если (Configuration.bUseMemoryMappedStorage)
1120   Записывает в Storage значение MakeUnique<StorageServer::FCacheStorageMmap>(*(DevStoragePath / TEXT("ZenCache.storage")), Size)
1122 Иначе
1124   Записывает в Storage значение MakeUnique<StorageServer::FCacheStorageBlocking>(*(DevStoragePath / TEXT("ZenCache.storage")), Size)
1127 Записывает в CacheStrategy значение MakeUnique<StorageServer::FCacheStrategyLinear>(MoveTemp(Journal), MoveTemp(Storage), AbandonSize, FlushInterval, bShouldInvalidate)
1129 Записывает в AsyncQueryLatestServerChunkInfo значение MakeShared<FAsyncQueryLatestServerChunkInfo>(*this)
```

<a id="sym-1577165"></a>

## FStorageServerConnection::FinalizeSetupCacheStrategy

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1133 · function

```
bool FStorageServerConnection::FinalizeSetupCacheStrategy()
```

AST · строки 1133–1158

```
1135 Если (!CacheStrategy.IsValid())
1137   Возвращает false
1141 Если (!AsyncQueryLatestServerChunkInfo.IsValid())
1143   Возвращает true
1149 Если (!AsyncQueryLatestServerChunkInfo->IsFinished())
1151   Возвращает false
1156 Вызывает AsyncQueryLatestServerChunkInfo.Reset()
1157 Возвращает true
```

<a id="sym-1577166"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::FAsyncQueryLatestServerChunkInfo

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1160 · function

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::FAsyncQueryLatestServerChunkInfo(FStorageServerConnection & InOwner)
```

Границы Ctags · строки 1160–1168

```
1164 Если (FRunnableThread::Create( this, TEXT("StorageServerCacheEntriesInit"), 0, EThreadPriority::TPri_Normal) == nullptr)
1166   Вызывает IsCompleted->Trigger()
```

<a id="sym-1577167"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::~FAsyncQueryLatestServerChunkInfo

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1170 · function

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::~FAsyncQueryLatestServerChunkInfo()
```

Границы Ctags · строки 1170–1174

```
1172 Вызывает IsCompleted->Wait()
1173 Вызывает FPlatformProcess::ReturnSynchEventToPool(IsCompleted)
```

<a id="sym-1577168"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::IsFinished

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1176 · function

```
bool FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::IsFinished() const
```

Возвращает результат IsCompleted->Wait с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 1176–1179

```
1178 Возвращает IsCompleted->Wait(0)
```

<a id="sym-1577169"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Wait

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1181 · function

```
void FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Wait()
```

Передаёт управление IsCompleted->Wait без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1181–1184

```
1183 Вызывает IsCompleted->Wait()
```

<a id="sym-1577170"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1186 · function

```
uint32 FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run()
```

Границы Ctags · строки 1186–1229

```
1188 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerRefreshCacheEntries)
1190 Ветка препроцессора — #if HAS_STORAGE_SERVER_RPC_GETCHUNKS_API
1191   Объявляет — TArray<FChunkBatchRequestEntry> ChunkBatchRequests;
1192   Вызывает Owner.CacheStrategy->IterateChunkIds([&](const FIoChunkId& ChunkId, const StorageServer::FCacheChunkInfo& ChunkInfo) { // Force a default ModTag value so we invalidate the chunk if we don't have modtag for some reason const uint64 ModTag = ChunkInfo.ModTag.Get(0); ChunkBatchRequests.Emplace(FChunkBatchRequestEntry::VerifyModTagRequest(ChunkId, ModTag)); })
1200   Объявляет — TSet<FIoChunkId> ValidChunkIds;
1201   Вызывает ValidChunkIds.Reserve(ChunkBatchRequests.Num())
1202   Вызывает Owner.ReadChunkBatchRequest(ChunkBatchRequests, [&](FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag) { if (ModTag.IsSet()) { // Chunks rpc endpoint indicate invalid chunks by presence of ModTag in result. TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerRefreshCacheEntries::Invalidate); Owner.CacheStrategy->Invalidate(Id); } else { ValidChunkIds.Add(Id); } }, true)
1216   Перебор — for (const FChunkBatchRequestEntry& Request: ChunkBatchRequests)
1218     Если (!ValidChunkIds.Contains(Request.ChunkId))
1221       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerRefreshCacheEntries::Invalidate)
1222       Вызывает Owner.CacheStrategy->Invalidate(Request.ChunkId)
1227 Вызывает IsCompleted->Trigger()
1228 Возвращает 0
```

<a id="sym-1577171"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run::__anon00666d690402

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1193 · function

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run::__anon00666d690402(const FIoChunkId& ChunkId, const StorageServer::FCacheChunkInfo& ChunkInfo)
```

Лямбда AST · строки 1193–1198

```
1192 Захват лямбды — [&]
1195 Объявляет — const uint64 ModTag = ChunkInfo.ModTag.Get(0);
1197 Вызывает ChunkBatchRequests.Emplace(FChunkBatchRequestEntry::VerifyModTagRequest(ChunkId, ModTag))
```

<a id="sym-1577172"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run::__anon00666d690502

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1203 · function

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run::__anon00666d690502(FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag)
```

Лямбда AST · строки 1203–1214

```
1202 Захват лямбды — [&]
1204 Если (ModTag.IsSet())
1207   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerRefreshCacheEntries::Invalidate)
1208   Вызывает Owner.CacheStrategy->Invalidate(Id)
1210 Иначе
1212   Вызывает ValidChunkIds.Add(Id)
```

<a id="sym-1577173"></a>

## FStorageServerConnection::BuildReadChunkRequestUrl

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1231 · function

```
void FStorageServerConnection::BuildReadChunkRequestUrl(FAnsiStringBuilderBase & Builder,const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size)
```

AST с фрагментами · строки 1231–1257

```
1233 Операция — Builder.Append(BaseURI) << "/" << ChunkId
1234 Объявляет — bool HaveQuery = false;
1235 Объявляет — auto AppendQueryDelimiter = [&] { if (HaveQuery) { Builder.Append(ANSITEXTVIEW("&")); } else { Builder.Append(ANSITEXTVIEW("?")); HaveQuery = true; } };
1247 Если (Offset)
1249   Вызывает AppendQueryDelimiter()
1250   Вызывает Builder.Appendf("offset=%" UINT64_FMT, Offset)
1252 Если (Size != ~uint64(0))
1254   Вызывает AppendQueryDelimiter()
1255   Вызывает Builder.Appendf("size=%" UINT64_FMT, Size)
```

<a id="sym-1577174"></a>

## FStorageServerConnection::BuildReadChunkRequestUrl::__anon00666d690602

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1236 · function

```
FStorageServerConnection::BuildReadChunkRequestUrl::__anon00666d690602
```

Лямбда AST · строки 1236–1246

```
1235 Захват лямбды — [&]
1237 Если (HaveQuery)
1239   Вызывает Builder.Append(ANSITEXTVIEW("&"))
1241 Иначе
1243   Вызывает Builder.Append(ANSITEXTVIEW("?"))
1244   Записывает в HaveQuery значение true
```

<a id="sym-1577175"></a>

## FStorageServerConnection::ReadChunkRequestProcessHttpResult

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1259 · function

```
TIoStatusOr<FIoBuffer> FStorageServerConnection::ReadChunkRequestProcessHttpResult(IStorageServerHttpClient::FResult ResultTuple,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer)
```

AST с фрагментами · строки 1259–1324

```
1267 Объявляет — TIoStatusOr<FIoBuffer> Result = ResultTuple.IoStatus;
1268 Объявляет — EStorageServerContentType MimeType = ResultTuple.ContentType;
1269 Если (!Result.IsOk())
1271   Вызывает UE_LOG(LogStorageServerConnection, Warning, TEXT("Failed read chunk from storage server. '%s'  Offset:%" UINT64_FMT "  Size:%" UINT64_FMT), *Result.Status().ToString(), Offset, Size)
1272   Возвращает Result.Status()
1275 Объявляет — FIoBuffer Buffer = Result.ValueOrDie();
1276 Вызывает TRACE_COUNTER_ADD(ZenHttpClientSerializedBytes, Buffer.GetSize())
1278 Если (MimeType == EStorageServerContentType::Binary)
1280   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequest::Binary)
1282   Если (OptDestination.IsSet())
1284     Вызывает ensure(OptDestination->GetSize() >= Buffer.GetSize())
1286     Объявляет — FIoBuffer Destination = OptDestination.GetValue();
1287     Вызывает FMemory::Memcpy(Destination.GetData(), Buffer.GetData(), Buffer.GetSize())
1288     Вызывает Destination.SetSize(Buffer.GetSize())
1289     Возвращает Destination
1291   Иначе
1293     Вызывает Buffer.MakeOwned()
1294     Возвращает Buffer
1297 Иначе
1297   Если (MimeType == EStorageServerContentType::CompressedBinary)
1299     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerConnection::ReadChunkRequest::CompressedBinary)
1301     Объявляет — FMemoryReaderView Reader(Buffer.GetView());
1302     Объявляет — FCompressedBuffer CompressedBuffer = FCompressedBuffer::FromCompressed(FSharedBuffer::MakeView(Buffer.GetData(), Buffer.GetSize()));
1303     Объявляет — FCompressedBufferReader CompressedBufferReader(CompressedBuffer);
1304     Объявляет — const uint64 RawSize = CompressedBufferReader.GetRawSize();
1305     Если (RawSize > 0)
1307       Объявляет — const uint64 CompressedOffset = GetCompressedOffset(CompressedBuffer, Offset);
1308       Объявляет — const uint64 BytesToReadNonTrimmed = Size > 0 ? FMath::Min(Size, RawSize) : RawSize;
1309       Объявляет — const uint64 BytesToRead = FMath::Min(BytesToReadNonTrimmed, RawSize - CompressedOffset);
1311       Вызывает ensure(!OptDestination.IsSet() || OptDestination->GetSize() >= BytesToRead)
1313       Объявляет — FIoBuffer OutChunk = OptDestination.IsSet() ? OptDestination.GetValue() : FIoBuffer(BytesToRead);
1314       Вызывает OutChunk.SetSize(BytesToRead)
1316       Если (CompressedBufferReader.TryDecompressTo(OutChunk.GetMutableView(), CompressedOffset, bHardwareTargetBuffer ? ECompressedBufferDecompressFlags::IntermediateBuffer : ECompressedBufferDecompressFlags::None))
1318         Возвращает OutChunk
1323 Возвращает FIoStatus(EIoErrorCode::Unknown)
```

<a id="sym-1577176"></a>

## FStorageServerConnection::GetCompressedOffset

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1326 · function

```
uint64 FStorageServerConnection::GetCompressedOffset(const FCompressedBuffer & Buffer,uint64 RawOffset)
```

AST · строки 1326–1340

```
1328 Если (RawOffset > 0)
1330   Объявляет — uint64 BlockSize = 0;
1331   Объявляет — ECompressedBufferCompressor Compressor;
1332   Объявляет — ECompressedBufferCompressionLevel CompressionLevel;
1333   Объявляет — const bool bOk = Buffer.TryGetCompressParameters(Compressor, CompressionLevel, BlockSize);
1334   Вызывает check(bOk)
1336   Возвращает BlockSize > 0 ? RawOffset % BlockSize : 0
1339 Возвращает 0
```

<a id="sym-1577177"></a>

## FStorageServerConnection::AddTimingInstance

Source/Runtime/StorageServerClient/Private/StorageServerConnection.cpp, строка 1342 · function

```
void FStorageServerConnection::AddTimingInstance(const double Duration,const uint64 Bytes)
```

AST · строки 1342–1365

```
1344 Если ((Duration >= 0.0))
1346   Объявляет — double tr = ((double)(Bytes * 8) / Duration) / 1000000.0;
1348   Вызывает AccumulatedBytes.fetch_add(Bytes, std::memory_order_relaxed)
1349   Вызывает RequestCount.fetch_add(1, std::memory_order_relaxed)
1351   Объявляет — double MinTemp = MinRequestThroughput.load(std::memory_order_relaxed);
1352   Цикл с условием — while (!MinRequestThroughput.compare_exchange_weak(MinTemp, FMath::Min(MinTemp, tr), std::memory_order_relaxed))
1354     Записывает в MinTemp значение MinRequestThroughput.load(std::memory_order_relaxed)
1357   Объявляет — double MaxTemp = MaxRequestThroughput.load(std::memory_order_relaxed);
1358   Цикл с условием — while (!MaxRequestThroughput.compare_exchange_weak(MaxTemp, FMath::Max(MaxTemp, tr), std::memory_order_relaxed))
1360     Записывает в MaxTemp значение MaxRequestThroughput.load(std::memory_order_relaxed)
1364 Вызывает TRACE_COUNTER_ADD(ZenHttpClientThroughputBytes, Bytes)
```

<a id="sym-1577178"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 42 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStorageServerConnection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1577179"></a>

## FStorageServerConnection::FStorageServerConnection

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 49 · prototype

```
FStorageServerConnection::FStorageServerConnection()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577180"></a>

## FStorageServerConnection::~FStorageServerConnection

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 50 · prototype

```
FStorageServerConnection::~FStorageServerConnection()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577181"></a>

## FStorageServerConnection::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 52 · prototype

```
bool FStorageServerConnection::Initialize(TArrayView<const FString> HostAddresses,const int32 Port,const FAnsiStringView & InBaseURI,TArrayView<const FAnsiString> InPersistentHeaders={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577139)

<a id="sym-1577182"></a>

## FStorageServerConnection::GetWorkspaces

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 74 · prototype

```
TIoStatusOr<Workspaces> FStorageServerConnection::GetWorkspaces()
```

Реализация для этой записи пока не установлена.

<a id="sym-1577183"></a>

## FStorageServerConnection::CreateShare

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 75 · prototype

```
TIoStatusOr<FString> FStorageServerConnection::CreateShare(const FString & WorkspaceId,const FString & SharePath,const FString & Alias)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577142)

<a id="sym-1577184"></a>

## FStorageServerConnection::IsConnectedToWorkspace

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 76 · function

```
bool FStorageServerConnection::IsConnectedToWorkspace() const
```

AST · строки 76–79

```
78 Возвращает bIsUsingZenWorkspace
```

<a id="sym-1577185"></a>

## FStorageServerConnection::PackageStoreRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 81 · prototype

```
void FStorageServerConnection::PackageStoreRequest(TFunctionRef<void (FPackageStoreEntryResource &&)> Callback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577143)

<a id="sym-1577186"></a>

## FStorageServerConnection::FileManifestRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 82 · prototype

```
void FStorageServerConnection::FileManifestRequest(TFunctionRef<void (FIoChunkId Id,FStringView Path,int64 RawSize)> Callback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577144)

<a id="sym-1577187"></a>

## FStorageServerConnection::ChunkInfosRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 83 · prototype

```
void FStorageServerConnection::ChunkInfosRequest(TFunctionRef<void (FIoChunkId Id,FIoHash RawHash,int64 RawSize)> Callback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577145)

<a id="sym-1577188"></a>

## FStorageServerConnection::ChunkSizeRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 84 · prototype

```
int64 FStorageServerConnection::ChunkSizeRequest(const FIoChunkId & ChunkId)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577146)

<a id="sym-1577189"></a>

## FStorageServerConnection::ReadChunkRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 85 · prototype

```
TIoStatusOr<FIoBuffer> FStorageServerConnection::ReadChunkRequest(const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577147)

<a id="sym-1577190"></a>

## FStorageServerConnection::ReadChunkRequestAsync

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 93 · prototype

```
void FStorageServerConnection::ReadChunkRequestAsync(const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer,TFunctionRef<void (TIoStatusOr<FIoBuffer> Data)> OnResponse)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577152)

<a id="sym-1577191"></a>

## FStorageServerConnection::FChunkBatchRequestEntry::DataRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 110 · function

```
FChunkBatchRequestEntry FStorageServerConnection::FChunkBatchRequestEntry::DataRequest(const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size)
```

AST · строки 110–114

```
112 Объявляет — TOptional<uint64> EmptyModTag;
113 Возвращает FChunkBatchRequestEntry {ChunkId, Offset, Size, EmptyModTag}
```

<a id="sym-1577192"></a>

## FStorageServerConnection::FChunkBatchRequestEntry::VerifyModTagRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 116 · function

```
FChunkBatchRequestEntry FStorageServerConnection::FChunkBatchRequestEntry::VerifyModTagRequest(const FIoChunkId & ChunkId,const uint64 ModTag)
```

AST · строки 116–119

```
118 Возвращает FChunkBatchRequestEntry {ChunkId, 0, (uint64)-1, ModTag}
```

<a id="sym-1577193"></a>

## FStorageServerConnection::ReadChunkBatchRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 122 · prototype

```
FIoStatus FStorageServerConnection::ReadChunkBatchRequest(const TArray<FChunkBatchRequestEntry> & Chunks,TFunctionRef<void (FIoChunkId Id,EStorageServerContentType MimeType,FIoBuffer Data,const TOptional<uint64> & ModTag)> OnResponse,bool bSkipData=false)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577151)

<a id="sym-1577194"></a>

## FStorageServerConnection::GetHostAddr

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 129 · function

```
FStringView FStorageServerConnection::GetHostAddr() const
```

AST · строки 129–132

```
131 Возвращает CurrentHostAddr
```

<a id="sym-1577195"></a>

## FStorageServerConnection::GetAndResetStats

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 134 · prototype

```
void FStorageServerConnection::GetAndResetStats(IStorageServerPlatformFile::FConnectionStats & OutStats)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577154)

<a id="sym-1577196"></a>

## FStorageServerConnection::SortHostAddressesByLocalSubnet

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 150 · prototype

```
TArray<FString> FStorageServerConnection::SortHostAddressesByLocalSubnet(TArrayView<const FString> HostAddresses,const int32 Port)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577155)

<a id="sym-1577197"></a>

## FStorageServerConnection::IsPlatformSocketAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 151 · prototype

```
bool FStorageServerConnection::IsPlatformSocketAddress(const FString Address)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577156)

<a id="sym-1577198"></a>

## FStorageServerConnection::IsUDSSocketAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 152 · prototype

```
bool FStorageServerConnection::IsUDSSocketAddress(const FString Address)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577158)

<a id="sym-1577199"></a>

## FStorageServerConnection::IsHostnameAddress

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 153 · prototype

```
bool FStorageServerConnection::IsHostnameAddress(const FString Address)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577157)

<a id="sym-1577200"></a>

## FStorageServerConnection::CreateHttpClient

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 154 · prototype

```
TUniquePtr<IStorageServerHttpClient> FStorageServerConnection::CreateHttpClient(const FString Address,const int32 Port)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577159)

<a id="sym-1577201"></a>

## FStorageServerConnection::StringToInternetAddr

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 155 · prototype

```
TSharedPtr<FInternetAddr> FStorageServerConnection::StringToInternetAddr(const FString Address,const int32 Port)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577160)

<a id="sym-1577202"></a>

## FStorageServerConnection::HandshakeRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 156 · prototype

```
bool FStorageServerConnection::HandshakeRequest()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577162)

<a id="sym-1577203"></a>

## FStorageServerConnection::ShouldRetryRequest

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 173 · prototype

```
bool FStorageServerConnection::ShouldRetryRequest(const IStorageServerHttpClient::FResult & Result)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577161)

Комментарий исходника

```
Returns true if the given request result represents a transient failure that is
worth retrying. The intent is to retry transport-level failures and 5xx server
responses while leaving 4xx alone (they encode deterministic client-side errors
like "Not Found" or "Bad Request" that an identical retry would only repeat).
```

<a id="sym-1577204"></a>

## FStorageServerConnection::GetDefaultCacheConfiguration

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 175 · prototype

```
void FStorageServerConnection::GetDefaultCacheConfiguration(FCacheConfiguration & OutConfiguration)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577163)

<a id="sym-1577205"></a>

## FStorageServerConnection::SetupCacheStrategy

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 176 · prototype

```
void FStorageServerConnection::SetupCacheStrategy()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577164)

<a id="sym-1577206"></a>

## FStorageServerConnection::FinalizeSetupCacheStrategy

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 177 · prototype

```
bool FStorageServerConnection::FinalizeSetupCacheStrategy()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577165)

<a id="sym-1577207"></a>

## FStorageServerConnection::BuildReadChunkRequestUrl

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 178 · prototype

```
void FStorageServerConnection::BuildReadChunkRequestUrl(FAnsiStringBuilderBase & Builder,const FIoChunkId & ChunkId,const uint64 Offset,const uint64 Size)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577173)

<a id="sym-1577208"></a>

## FStorageServerConnection::ReadChunkRequestProcessHttpResult

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 179 · prototype

```
TIoStatusOr<FIoBuffer> FStorageServerConnection::ReadChunkRequestProcessHttpResult(IStorageServerHttpClient::FResult ResultTuple,const uint64 Offset,const uint64 Size,const TOptional<FIoBuffer> OptDestination,const bool bHardwareTargetBuffer)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577175)

<a id="sym-1577209"></a>

## FStorageServerConnection::GetCompressedOffset

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 186 · prototype

```
uint64 FStorageServerConnection::GetCompressedOffset(const FCompressedBuffer & Buffer,uint64 RawOffset)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577176)

<a id="sym-1577210"></a>

## FStorageServerConnection::AddTimingInstance

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 187 · prototype

```
void FStorageServerConnection::AddTimingInstance(const double Duration,const uint64 Bytes)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577177)

<a id="sym-1577211"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::FAsyncQueryLatestServerChunkInfo

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 192 · prototype

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::FAsyncQueryLatestServerChunkInfo(FStorageServerConnection & InOwner)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577166)

<a id="sym-1577212"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::~FAsyncQueryLatestServerChunkInfo

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 193 · prototype

```
FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::~FAsyncQueryLatestServerChunkInfo()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577167)

<a id="sym-1577213"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::IsFinished

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 195 · prototype

```
bool FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::IsFinished() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577168)

<a id="sym-1577214"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Wait

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 196 · prototype

```
void FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Wait()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577169)

<a id="sym-1577215"></a>

## FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run

Source/Runtime/StorageServerClient/Private/StorageServerConnection.h, строка 198 · prototype

```
uint32 FStorageServerConnection::FAsyncQueryLatestServerChunkInfo::Run()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577170)

<a id="sym-1577216"></a>

## IStorageServerHttpClient::~IStorageServerHttpClient

Source/Runtime/StorageServerClient/Private/StorageServerHttpClient.h, строка 43 · prototype

```
IStorageServerHttpClient::~IStorageServerHttpClient()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577217"></a>

## IStorageServerHttpClient::SetPersistentHeaders

Source/Runtime/StorageServerClient/Private/StorageServerHttpClient.h, строка 46 · prototype

```
void IStorageServerHttpClient::SetPersistentHeaders(TArrayView<const FAnsiString> InHeaders)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577218"></a>

## IStorageServerHttpClient::RequestSync

Source/Runtime/StorageServerClient/Private/StorageServerHttpClient.h, строка 48 · prototype

```
FResult IStorageServerHttpClient::RequestSync(FAnsiStringView Url,EStorageServerContentType Accept=EStorageServerContentType::Unknown,FAnsiStringView Verb="GET",TOptional<FIoBuffer> OptPayload=TOptional<FIoBuffer> (),EStorageServerContentType PayloadContentType=EStorageServerContentType::Unknown,TOptional<FIoBuffer> OptDestination=TOptional<FIoBuffer> (),float TimeoutSeconds=-1.f,const bool bReportErrors=true)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577219"></a>

## IStorageServerHttpClient::RequestAsync

Source/Runtime/StorageServerClient/Private/StorageServerHttpClient.h, строка 59 · prototype

```
void IStorageServerHttpClient::RequestAsync(FResultCallback && Callback,FAnsiStringView Url,EStorageServerContentType Accept=EStorageServerContentType::Unknown,FAnsiStringView Verb="GET",TOptional<FIoBuffer> OptPayload=TOptional<FIoBuffer> (),EStorageServerContentType PayloadContentType=EStorageServerContentType::Unknown,TOptional<FIoBuffer> OptDestination=TOptional<FIoBuffer> (),float TimeoutSeconds=-1.f,const bool bReportErrors=true)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1577220"></a>

## FStorageServerIoDispatcherBackend::FStorageServerIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 27 · function

```
FStorageServerIoDispatcherBackend::FStorageServerIoDispatcherBackend(FStorageServerConnection & InConnection)
```

AST · строки 27–32

```
28 Инициализирует — : Connection(InConnection) , NewRequestEvent(FPlatformProcess::GetSynchEventFromPool(false)) , BatchCompletedEvent(FPlatformProcess::GetSynchEventFromPool(false))
31 Пустое тело функции.
```

<a id="sym-1577221"></a>

## FStorageServerIoDispatcherBackend::~FStorageServerIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 34 · function

```
FStorageServerIoDispatcherBackend::~FStorageServerIoDispatcherBackend()
```

AST · строки 34–39

```
36 Вызывает Shutdown()
37 Вызывает FPlatformProcess::ReturnSynchEventToPool(NewRequestEvent)
38 Вызывает FPlatformProcess::ReturnSynchEventToPool(BatchCompletedEvent)
```

<a id="sym-1577222"></a>

## FStorageServerIoDispatcherBackend::Shutdown

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 41 · function

```
void FStorageServerIoDispatcherBackend::Shutdown()
```

AST · строки 41–48

```
43 Если (Thread)
45   Операция — delete Thread
46   Записывает в Thread значение nullptr
```

<a id="sym-1577223"></a>

## FStorageServerIoDispatcherBackend::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 50 · function

```
void FStorageServerIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> InContext)
```

AST · строки 50–54

```
52 Записывает в BackendContext значение InContext
53 Записывает в Thread значение FRunnableThread::Create(this, TEXT("IoService"), 0, TPri_AboveNormal)
```

<a id="sym-1577224"></a>

## FStorageServerIoDispatcherBackend::Stop

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 56 · function

```
void FStorageServerIoDispatcherBackend::Stop()
```

AST · строки 56–60

```
58 Записывает в bStopRequested значение true
59 Вызывает NewRequestEvent->Trigger()
```

<a id="sym-1577225"></a>

## FStorageServerIoDispatcherBackend::Run

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 62 · function

```
uint32 FStorageServerIoDispatcherBackend::Run()
```

AST · строки 62–139

```
64 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/StorageServer"))
65 Объявляет — const int32 BatchCount = GStorageServerIoDispatcherMaxActiveBatchCount;
66 Цикл — for (int32 BatchIndex = 0; BatchIndex < BatchCount; ++BatchIndex)
68   Объявляет — FBatch* Batch = new FBatch(*this);
69   Записывает в Batch->Next значение FirstAvailableBatch
70   Записывает в FirstAvailableBatch значение Batch
73 Объявляет — FBatch* CurrentBatch = nullptr;
74 Цикл с условием — while (!bStopRequested)
76   Цикл — for (;;)
78     Если (!CurrentBatch)
80       Записывает в CurrentBatch значение FirstAvailableBatch
81       Если (!CurrentBatch)
83         Вызывает WaitForBatchToComplete()
84         Записывает в CurrentBatch значение FirstAvailableBatch
85         Вызывает check(CurrentBatch)
87       Записывает в FirstAvailableBatch значение CurrentBatch->Next
88       Записывает в CurrentBatch->Next значение nullptr
91     Объявляет — FIoRequestImpl* Request = RequestQueue.Pop();
92     Если (!Request)
94       Выходит из ближайшего цикла или switch — break;
97     Вызывает check(!Request->NextRequest)
98     Если (CurrentBatch->RequestsTail)
100       Записывает в CurrentBatch->RequestsTail->NextRequest значение Request
102     Иначе
104       Записывает в CurrentBatch->RequestsHead значение Request
106     Записывает в CurrentBatch->RequestsTail значение Request
107     Операция — ++CurrentBatch->RequestsCount
109     Если (CurrentBatch->RequestsCount == GStorageServerIoDispatcherBatchSize)
111       Вызывает SubmitBatch(CurrentBatch)
112       Записывает в CurrentBatch значение nullptr
115   Если (CurrentBatch && CurrentBatch->RequestsCount > 0)
117     Вызывает SubmitBatch(CurrentBatch)
118     Записывает в CurrentBatch значение nullptr
120   Вызывает NewRequestEvent->Wait()
123 Цикл — for (int32 BatchIndex = 0; BatchIndex < BatchCount; ++BatchIndex)
125   Если (!FirstAvailableBatch)
127     Если (!WaitForBatchToComplete(10000))
129       Вызывает UE_LOGF(LogIoDispatcher, Warning, "Outstanding requests when shutting down storage server backend")
130       Возвращает 0
133   Вызывает check(FirstAvailableBatch)
134   Объявляет — FBatch* Batch = FirstAvailableBatch;
135   Записывает в FirstAvailableBatch значение FirstAvailableBatch->Next
136   Операция — delete Batch
138 Возвращает 0
```

<a id="sym-1577226"></a>

## FStorageServerIoDispatcherBackend::Resolve

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 141 · function

```
bool FStorageServerIoDispatcherBackend::Resolve(FIoRequestImpl * Request)
```

AST · строки 141–177

```
143 Вызывает check(Request)
144 Если (BackendContext->bIsMultiThreaded)
146   Вызывает RequestQueue.Push(*Request)
147   Вызывает NewRequestEvent->Trigger()
149 Иначе
151   Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, this)
152   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerIoDispatcherReadChunk)
153   Объявляет — const TOptional<FIoBuffer> OptDestination = Request->Options.GetTargetVa() ? FIoBuffer(FIoBuffer::Wrap, Request->Options.GetTargetVa(), Request->Options.GetSize()) : TOptional<FIoBuffer>();
154   Объявляет — const bool bHardwareTargetBuffer = EnumHasAnyFlags(Request->Options.GetFlags(), EIoReadOptionsFlags::HardwareTargetBuffer);
155   Объявляет — TIoStatusOr<FIoBuffer> Result = Connection.ReadChunkRequest(Request->ChunkId, Request->Options.GetOffset(), Request->Options.GetSize(), OptDestination, bHardwareTargetBuffer);
156   Если (Result.IsOk())
158     Вызывает Request->SetResult(Result.ValueOrDie())
159     Вызывает TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Result.ValueOrDie().GetSize())
161   Иначе
163     Вызывает Request->SetFailed()
164     Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request)
166   Если (CompletedRequestsTail)
168     Записывает в CompletedRequestsTail->NextRequest значение Request
170   Иначе
172     Записывает в CompletedRequestsHead значение Request
174   Записывает в CompletedRequestsTail значение Request
176 Возвращает true
```

<a id="sym-1577227"></a>

## FStorageServerIoDispatcherBackend::ResolveIoRequests

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 179 · function

```
void FStorageServerIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

AST · строки 179–188

```
181 Цикл с условием — while (FIoRequestImpl* Request = Requests.PopHead())
183   Если (Resolve(Request) == false)
185     Вызывает OutUnresolved.AddTail(Request)
```

<a id="sym-1577228"></a>

## FStorageServerIoDispatcherBackend::DoesChunkExist

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 190 · function

```
bool FStorageServerIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

AST · строки 190–193

```
192 Возвращает GetSizeForChunk(ChunkId).IsOk()
```

<a id="sym-1577229"></a>

## FStorageServerIoDispatcherBackend::GetSizeForChunk

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 195 · function

```
TIoStatusOr<uint64> FStorageServerIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

AST · строки 195–207

```
197 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerIoDispatcherGetSizeForChunk)
198 Объявляет — int64 ChunkSize = Connection.ChunkSizeRequest(ChunkId);
199 Если (ChunkSize >= 0)
201   Возвращает ChunkSize
203 Иначе
205   Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1577230"></a>

## FStorageServerIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 209 · function

```
FIoRequestImpl * FStorageServerIoDispatcherBackend::GetCompletedIoRequests()
```

AST · строки 209–215

```
211 Объявляет — FScopeLock Lock(&CompletedRequestsCritical);
212 Объявляет — FIoRequestImpl* Result = CompletedRequestsHead;
213 Записывает в CompletedRequestsHead значение CompletedRequestsTail = nullptr
214 Возвращает Result
```

<a id="sym-1577231"></a>

## FStorageServerIoDispatcherBackend::GetName

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 217 · function

```
const TCHAR * FStorageServerIoDispatcherBackend::GetName() const
```

Возвращает результат TEXT с аргументами "StorageServer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 217–220

```
219 Возвращает TEXT("StorageServer")
```

<a id="sym-1577232"></a>

## FStorageServerIoDispatcherBackend::SubmitBatch

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 222 · function

```
void FStorageServerIoDispatcherBackend::SubmitBatch(FBatch * Batch)
```

AST · строки 222–226

```
224 Вызывает GIOThreadPool->AddQueuedWork(Batch)
225 Операция — ++SubmittedBatchesCount
```

<a id="sym-1577233"></a>

## FStorageServerIoDispatcherBackend::WaitForBatchToComplete

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 228 · function

```
bool FStorageServerIoDispatcherBackend::WaitForBatchToComplete(uint32 WaitTime)
```

AST · строки 228–256

```
230 Объявляет — bool bAtLeastOneCompleted = false;
231 Цикл с условием — while (!bAtLeastOneCompleted)
233   Если (!BatchCompletedEvent->Wait(WaitTime))
235     Возвращает false
238   Объявляет — FBatch* LocalCompletedBatches;
240   Объявляет — FScopeLock _(&CompletedBatchesCritical);
241   Записывает в LocalCompletedBatches значение FirstCompletedBatch
242   Записывает в FirstCompletedBatch значение nullptr
244   Цикл с условием — while (LocalCompletedBatches)
246     Вызывает check(SubmittedBatchesCount > 0)
247     Операция — --SubmittedBatchesCount
248     Объявляет — FBatch* CompletedBatch = LocalCompletedBatches;
249     Записывает в LocalCompletedBatches значение LocalCompletedBatches->Next
250     Записывает в CompletedBatch->Next значение FirstAvailableBatch
251     Записывает в FirstAvailableBatch значение CompletedBatch
252     Записывает в bAtLeastOneCompleted значение true
255 Возвращает true
```

<a id="sym-1577234"></a>

## FStorageServerIoDispatcherBackend::OnBatchCompleted

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 258 · function

```
void FStorageServerIoDispatcherBackend::OnBatchCompleted(FBatch * Batch)
```

AST · строки 258–282

```
261 Объявляет — FScopeLock Lock(&CompletedRequestsCritical);
262 Если (CompletedRequestsTail)
264   Записывает в CompletedRequestsTail->NextRequest значение Batch->RequestsHead
266 Иначе
268   Записывает в CompletedRequestsHead значение Batch->RequestsHead
270 Записывает в CompletedRequestsTail значение Batch->RequestsTail
272 Вызывает BackendContext->WakeUpDispatcherThreadDelegate.Execute()
274 Записывает в Batch->RequestsHead значение Batch->RequestsTail = nullptr
275 Записывает в Batch->RequestsCount значение 0
277 Объявляет — FScopeLock _(&CompletedBatchesCritical);
278 Записывает в Batch->Next значение FirstCompletedBatch
279 Записывает в FirstCompletedBatch значение Batch
281 Вызывает BatchCompletedEvent->Trigger()
```

<a id="sym-1577235"></a>

## FStorageServerIoDispatcherBackend::FBatch::FBatch

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 284 · function

```
FStorageServerIoDispatcherBackend::FBatch::FBatch(FStorageServerIoDispatcherBackend & InOwner)
```

Границы Ctags · строки 284–288

```
286 Пустое тело функции.
```

<a id="sym-1577236"></a>

## FStorageServerIoDispatcherBackend::FBatch::DoThreadedWork

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 290 · function

```
void FStorageServerIoDispatcherBackend::FBatch::DoThreadedWork()
```

Границы Ctags · строки 290–366

```
292 Вызывает LLM_SCOPE_BYNAME(TEXT("FileSystem/StorageServer"))
293 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerIoDispatcherProcessBatch)
294 Объявляет — FIoRequestImpl* Request = RequestsHead;
295 Ветка препроцессора — #if 0
296   Объявляет — TArray<FIoRequestImpl*, TInlineAllocator<64>> RequestsArray;
297   Объявляет — FStorageServerChunkBatchRequest ChunkBatchRequest = Owner.Connection.NewChunkBatchRequest();
298   Цикл с условием — while (Request)
300     Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, &Owner)
301     Вызывает ChunkBatchRequest.AddChunk(Request->ChunkId, Request->Options.GetOffset(), Request->Options.GetSize())
302     Вызывает RequestsArray.Add(Request)
303     Записывает в Request значение Request->NextRequest
306   Объявляет — bool bSuccess = ChunkBatchRequest.Issue([&RequestsArray](uint32 ChunkCount, uint32* ChunkIndices, uint64* ChunkSizes, FStorageServerResponse& ChunkDataStream) { check(ChunkCount == RequestsArray.Num()); for (uint32 ChunkIndex = 0; ChunkIndex < ChunkCount; ++ChunkIndex) { uint32 RequestIndex = ChunkIndices[ChunkIndex]; FIoRequestImpl* Request = RequestsArray[RequestIndex]; uint64 RequestSize = ChunkSizes[ChunkIndex]; if (RequestSize == uint64(-1)) { Request->SetFailed(); TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request); continue; } if (void* TargetVa = Request->Options.GetTargetVa()) { Request->IoBuffer = FIoBuffer(FIoBuffer::Wrap, TargetVa, RequestSize); } else { TRACE_CPUPROFILER_EVENT_SCOPE(AllocMemoryForRequest); Request->IoBuffer = FIoBuffer(RequestSize); } TRACE_CPUPROFILER_EVENT_SCOPE(SerializeResponse); ChunkDataStream.Serialize(Request->IoBuffer.Data(), RequestSize); TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, RequestSize); } });
334   Если (!bSuccess)
336     Перебор — for (FIoRequestImpl* FailedRequest : RequestsArray)
338       Вызывает FailedRequest->SetFailed()
339       Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(FailedRequest)
342   Ветка препроцессора — #else
343     Цикл с условием — while (Request)
345       Объявляет — FIoRequestImpl* NextRequest = Request->NextRequest;
347       Вызывает TRACE_IOSTORE_BACKEND_REQUEST_STARTED(Request, &Owner)
348       Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerIoDispatcherReadChunk)
349       Объявляет — const TOptional<FIoBuffer> OptDestination = Request->Options.GetTargetVa() ? FIoBuffer(FIoBuffer::Wrap, Request->Options.GetTargetVa(), Request->Options.GetSize()) : TOptional<FIoBuffer>();
350       Объявляет — const bool bHardwareTargetBuffer = EnumHasAnyFlags(Request->Options.GetFlags(), EIoReadOptionsFlags::HardwareTargetBuffer);
351       Объявляет — TIoStatusOr<FIoBuffer> Result = Owner.Connection.ReadChunkRequest(Request->ChunkId, Request->Options.GetOffset(), Request->Options.GetSize(), OptDestination, bHardwareTargetBuffer);
352       Если (Result.IsOk())
354         Вызывает Request->SetResult(Result.ValueOrDie())
355         Вызывает TRACE_IOSTORE_BACKEND_REQUEST_COMPLETED(Request, Result.ValueOrDie().GetSize())
357       Иначе
359         Вызывает Request->SetFailed()
360         Вызывает TRACE_IOSTORE_BACKEND_REQUEST_FAILED(Request)
362       Записывает в Request значение NextRequest
365 Вызывает Owner.OnBatchCompleted(this)
```

<a id="sym-1577237"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::Pop

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 368 · function

```
FIoRequestImpl * FStorageServerIoDispatcherBackend::FRequestQueue::Pop()
```

Границы Ctags · строки 368–378

```
370 Объявляет — FScopeLock _(&CriticalSection);
371 Если (Heap.Num() == 0)
373   Возвращает nullptr
375 Объявляет — FIoRequestImpl* Result;
376 Вызывает Heap.HeapPop(Result, QueueSortFunc, EAllowShrinking::No)
377 Возвращает Result
```

<a id="sym-1577238"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::Push

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 380 · function

```
void FStorageServerIoDispatcherBackend::FRequestQueue::Push(FIoRequestImpl & Request)
```

Границы Ctags · строки 380–384

```
382 Объявляет — FScopeLock _(&CriticalSection);
383 Вызывает Heap.HeapPush(&Request, QueueSortFunc)
```

<a id="sym-1577239"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::UpdateOrder

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.cpp, строка 386 · function

```
void FStorageServerIoDispatcherBackend::FRequestQueue::UpdateOrder()
```

Границы Ctags · строки 386–390

```
388 Объявляет — FScopeLock _(&CriticalSection);
389 Вызывает Heap.Heapify(QueueSortFunc)
```

<a id="sym-1577240"></a>

## FStorageServerIoDispatcherBackend::FStorageServerIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 19 · prototype

```
FStorageServerIoDispatcherBackend::FStorageServerIoDispatcherBackend(FStorageServerConnection & Connection)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577220)

<a id="sym-1577241"></a>

## FStorageServerIoDispatcherBackend::~FStorageServerIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 20 · prototype

```
FStorageServerIoDispatcherBackend::~FStorageServerIoDispatcherBackend()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577221)

<a id="sym-1577242"></a>

## FStorageServerIoDispatcherBackend::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 22 · prototype

```
void FStorageServerIoDispatcherBackend::Initialize(TSharedRef<const FIoDispatcherBackendContext> Context)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577223)

<a id="sym-1577243"></a>

## FStorageServerIoDispatcherBackend::Shutdown

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 23 · prototype

```
void FStorageServerIoDispatcherBackend::Shutdown()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577222)

<a id="sym-1577244"></a>

## FStorageServerIoDispatcherBackend::ResolveIoRequests

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 24 · prototype

```
void FStorageServerIoDispatcherBackend::ResolveIoRequests(FIoRequestList Requests,FIoRequestList & OutUnresolved)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577227)

<a id="sym-1577245"></a>

## FStorageServerIoDispatcherBackend::CancelIoRequest

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 25 · function

```
void FStorageServerIoDispatcherBackend::CancelIoRequest(FIoRequestImpl * Request)
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1577246"></a>

## FStorageServerIoDispatcherBackend::UpdatePriorityForIoRequest

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 26 · function

```
void FStorageServerIoDispatcherBackend::UpdatePriorityForIoRequest(FIoRequestImpl * Request)
```

Границы Ctags · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1577247"></a>

## FStorageServerIoDispatcherBackend::DoesChunkExist

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 27 · prototype

```
bool FStorageServerIoDispatcherBackend::DoesChunkExist(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577228)

<a id="sym-1577248"></a>

## FStorageServerIoDispatcherBackend::GetSizeForChunk

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 28 · prototype

```
TIoStatusOr<uint64> FStorageServerIoDispatcherBackend::GetSizeForChunk(const FIoChunkId & ChunkId) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577229)

<a id="sym-1577249"></a>

## FStorageServerIoDispatcherBackend::GetCompletedIoRequests

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 29 · prototype

```
FIoRequestImpl * FStorageServerIoDispatcherBackend::GetCompletedIoRequests()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577230)

<a id="sym-1577250"></a>

## FStorageServerIoDispatcherBackend::OpenMapped

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 30 · function

```
TIoStatusOr<FIoMappedRegion> FStorageServerIoDispatcherBackend::OpenMapped(const FIoChunkId & ChunkId,const FIoReadOptions & Options)
```

Возвращает результат FIoStatus с аргументами EIoErrorCode::NotFound. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает FIoStatus(EIoErrorCode::NotFound)
```

<a id="sym-1577251"></a>

## FStorageServerIoDispatcherBackend::GetName

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 34 · prototype

```
const TCHAR * FStorageServerIoDispatcherBackend::GetName() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577231)

<a id="sym-1577252"></a>

## FStorageServerIoDispatcherBackend::Init

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 36 · function

```
bool FStorageServerIoDispatcherBackend::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–39

```
38 Возвращает true
```

<a id="sym-1577253"></a>

## FStorageServerIoDispatcherBackend::Run

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 40 · prototype

```
uint32 FStorageServerIoDispatcherBackend::Run()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577225)

<a id="sym-1577254"></a>

## FStorageServerIoDispatcherBackend::Stop

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 41 · prototype

```
void FStorageServerIoDispatcherBackend::Stop()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577224)

<a id="sym-1577255"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::Pop

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 47 · prototype

```
FIoRequestImpl * FStorageServerIoDispatcherBackend::FRequestQueue::Pop()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577237)

<a id="sym-1577256"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::Push

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 48 · prototype

```
void FStorageServerIoDispatcherBackend::FRequestQueue::Push(FIoRequestImpl & Request)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577238)

<a id="sym-1577257"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::UpdateOrder

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 49 · prototype

```
void FStorageServerIoDispatcherBackend::FRequestQueue::UpdateOrder()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577239)

<a id="sym-1577258"></a>

## FStorageServerIoDispatcherBackend::FRequestQueue::QueueSortFunc

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 52 · function

```
bool FStorageServerIoDispatcherBackend::FRequestQueue::QueueSortFunc(const FIoRequestImpl & A,const FIoRequestImpl & B)
```

AST · строки 52–61

```
54 Объявляет — uintptr_t ASequence = reinterpret_cast<uintptr_t>(A.BackendData);
55 Объявляет — uintptr_t BSequence = reinterpret_cast<uintptr_t>(B.BackendData);
56 Если (A.Priority == B.Priority)
58   Возвращает ASequence < BSequence
60 Возвращает A.Priority > B.Priority
```

<a id="sym-1577259"></a>

## FStorageServerIoDispatcherBackend::FBatch::FBatch

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 70 · prototype

```
FStorageServerIoDispatcherBackend::FBatch::FBatch(FStorageServerIoDispatcherBackend & InOwner)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577235)

<a id="sym-1577260"></a>

## FStorageServerIoDispatcherBackend::FBatch::DoThreadedWork

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 72 · prototype

```
void FStorageServerIoDispatcherBackend::FBatch::DoThreadedWork()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577236)

<a id="sym-1577261"></a>

## FStorageServerIoDispatcherBackend::FBatch::Abandon

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 73 · function

```
void FStorageServerIoDispatcherBackend::FBatch::Abandon()
```

Границы Ctags · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1577262"></a>

## FStorageServerIoDispatcherBackend::Resolve

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 82 · prototype

```
bool FStorageServerIoDispatcherBackend::Resolve(FIoRequestImpl * Request)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577226)

<a id="sym-1577263"></a>

## FStorageServerIoDispatcherBackend::SubmitBatch

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 83 · prototype

```
void FStorageServerIoDispatcherBackend::SubmitBatch(FBatch * Batch)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577232)

<a id="sym-1577264"></a>

## FStorageServerIoDispatcherBackend::OnBatchCompleted

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 84 · prototype

```
void FStorageServerIoDispatcherBackend::OnBatchCompleted(FBatch * Batch)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577234)

<a id="sym-1577265"></a>

## FStorageServerIoDispatcherBackend::WaitForBatchToComplete

Source/Runtime/StorageServerClient/Private/StorageServerIoDispatcherBackend.h, строка 85 · prototype

```
bool FStorageServerIoDispatcherBackend::WaitForBatchToComplete(uint32 WaitTime=MAX_uint32)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577233)

<a id="sym-1577266"></a>

## FStorageServerPackageStoreBackend::FStorageServerPackageStoreBackend

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 13 · function

```
FStorageServerPackageStoreBackend::FStorageServerPackageStoreBackend(FStorageServerConnection & Connection)
```

AST · строки 13–16

```
15 Записывает в AsyncInit значение MakeShared<FAsyncInitRunnable>(*this, Connection)
```

<a id="sym-1577267"></a>

## FStorageServerPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 18 · function

```
EPackageStoreEntryStatus FStorageServerPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageId,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

AST · строки 18–76

```
22 Если (AsyncInit.IsValid())
24   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPackageStoreWaitForInit)
25   Вызывает AsyncInit->WaitForCompletion()
26   Вызывает AsyncInit.Reset()
29 Объявляет — const FStoreEntry* FindEntry = StoreEntriesMap.Find(PackageId);
31 Ветка препроцессора — #if WITH_EDITOR
33   Если (IsRunningHybridCookedEditor())
37     Если ((FindEntry && !!(FindEntry->Flags & EPackageStoreEntryFlags::LoadUncooked)))
39       Возвращает EPackageStoreEntryStatus::Missing
44 Если (FindEntry)
46   Записывает в OutPackageStoreEntry.ShaderMapHashes значение FindEntry->ShaderMapHashes
47   Ветка препроцессора — #if WITH_EDITOR
51     Если (EnumHasAnyFlags(FindEntry->Flags, EPackageStoreEntryFlags::AutoOptional))
53       Записывает в OutPackageStoreEntry.ImportedPackageIds значение FindEntry->OptionalSegmentImportedPackageIds
54       Записывает в OutPackageStoreEntry.bReplaceChunkWithOptional значение true
57     Иначе
59       Записывает в OutPackageStoreEntry.ImportedPackageIds значение FindEntry->ImportedPackages
60       Если (FindEntry->OptionalSegmentImportedPackageIds.Num() > 0)
62         Записывает в OutPackageStoreEntry.OptionalSegmentImportedPackageIds значение FindEntry->OptionalSegmentImportedPackageIds
63         Записывает в OutPackageStoreEntry.bHasOptionalSegment значение true
66     Ветка препроцессора — #else
67       Записывает в OutPackageStoreEntry.ImportedPackageIds значение FindEntry->ImportedPackages
70   Возвращает EPackageStoreEntryStatus::Ok
72 Иначе
74   Возвращает EPackageStoreEntryStatus::Missing
```

<a id="sym-1577268"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::FAsyncInitRunnable

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 81 · function

```
FStorageServerPackageStoreBackend::FAsyncInitRunnable::FAsyncInitRunnable(FStorageServerPackageStoreBackend & InOwner,FStorageServerConnection & InConnection)
```

Границы Ctags · строки 81–90

```
86 Если (FRunnableThread::Create( this, TEXT("StorageServerPackageStoreInit"), 0, EThreadPriority::TPri_Normal) == nullptr)
88   Вызывает Run()
```

<a id="sym-1577269"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::~FAsyncInitRunnable

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 92 · function

```
FStorageServerPackageStoreBackend::FAsyncInitRunnable::~FAsyncInitRunnable()
```

Границы Ctags · строки 92–96

```
94 Вызывает IsCompleted->Wait()
95 Вызывает FPlatformProcess::ReturnSynchEventToPool(IsCompleted)
```

<a id="sym-1577270"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::WaitForCompletion

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 98 · function

```
void FStorageServerPackageStoreBackend::FAsyncInitRunnable::WaitForCompletion() const
```

Передаёт управление IsCompleted->Wait без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 98–101

```
100 Вызывает IsCompleted->Wait()
```

<a id="sym-1577271"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 103 · function

```
uint32 FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run()
```

Границы Ctags · строки 103–124

```
105 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPackageStoreRequest)
106 Вызывает Connection.PackageStoreRequest([this](FPackageStoreEntryResource&& PackageStoreEntryResource) { // if there's no package data, we do not want to report that this package is in the PackageStore - these entries // can exist in the ZenStore for incremental cooking purposes, but are not real usable packages in the store if (!!(PackageStoreEntryResource.Flags & EPackageStoreEntryFlags::HasPackageData)) { FStoreEntry& LocalEntry = Owner.StoreEntriesMap.FindOrAdd(PackageStoreEntryResource.GetPackageId()); LocalEntry.ImportedPackages = MoveTemp(PackageStoreEntryResource.ImportedPackageIds); #if WITH_EDITOR LocalEntry.OptionalSegmentImportedPackageIds = MoveTemp(PackageStoreEntryResource.OptionalSegmentImportedPackageIds); LocalEntry.Flags = PackageStoreEntryResource.Flags; #endif LocalEntry.ShaderMapHashes = MoveTemp(PackageStoreEntryResource.ShaderMapHashes); } })
122 Вызывает IsCompleted->Trigger()
123 Возвращает 0
```

<a id="sym-1577272"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run::__anon85d9f1120102

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.cpp, строка 107 · function

```
FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run::__anon85d9f1120102(FPackageStoreEntryResource&& PackageStoreEntryResource)
```

Лямбда AST · строки 107–120

```
106 Захват лямбды — [this]
110 Если (!!(PackageStoreEntryResource.Flags & EPackageStoreEntryFlags::HasPackageData))
112   Объявляет — FStoreEntry& LocalEntry = Owner.StoreEntriesMap.FindOrAdd(PackageStoreEntryResource.GetPackageId());
113   Записывает в LocalEntry.ImportedPackages значение MoveTemp(PackageStoreEntryResource.ImportedPackageIds)
114   Ветка препроцессора — #if WITH_EDITOR
115     Записывает в LocalEntry.OptionalSegmentImportedPackageIds значение MoveTemp(PackageStoreEntryResource.OptionalSegmentImportedPackageIds)
116     Записывает в LocalEntry.Flags значение PackageStoreEntryResource.Flags
118   Записывает в LocalEntry.ShaderMapHashes значение MoveTemp(PackageStoreEntryResource.ShaderMapHashes)
```

<a id="sym-1577273"></a>

## FStorageServerPackageStoreBackend::FStorageServerPackageStoreBackend

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 18 · prototype

```
FStorageServerPackageStoreBackend::FStorageServerPackageStoreBackend(FStorageServerConnection & Connection)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577266)

<a id="sym-1577274"></a>

## FStorageServerPackageStoreBackend::~FStorageServerPackageStoreBackend

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 19 · prototype

```
FStorageServerPackageStoreBackend::~FStorageServerPackageStoreBackend()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1577275"></a>

## FStorageServerPackageStoreBackend::OnMounted

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 21 · function

```
void FStorageServerPackageStoreBackend::OnMounted(TSharedRef<const FPackageStoreBackendContext> Context)
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1577276"></a>

## FStorageServerPackageStoreBackend::BeginRead

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 25 · function

```
void FStorageServerPackageStoreBackend::BeginRead()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1577277"></a>

## FStorageServerPackageStoreBackend::EndRead

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 29 · function

```
void FStorageServerPackageStoreBackend::EndRead()
```

AST · строки 29–31

```
30 Пустое тело функции.
```

<a id="sym-1577278"></a>

## FStorageServerPackageStoreBackend::GetPackageStoreEntry

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 33 · prototype

```
EPackageStoreEntryStatus FStorageServerPackageStoreBackend::GetPackageStoreEntry(FPackageId PackageIde,FName PackageName,FPackageStoreEntry & OutPackageStoreEntry)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577267)

<a id="sym-1577279"></a>

## FStorageServerPackageStoreBackend::GetPackageRedirectInfo

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 36 · function

```
bool FStorageServerPackageStoreBackend::GetPackageRedirectInfo(FPackageId PackageId,FName & OutSourcePackageName,FPackageId & OutRedirectedToPackageId)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–39

```
38 Возвращает false
```

<a id="sym-1577280"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::FAsyncInitRunnable

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 56 · prototype

```
FStorageServerPackageStoreBackend::FAsyncInitRunnable::FAsyncInitRunnable(FStorageServerPackageStoreBackend & InOwner,FStorageServerConnection & InConnection)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577268)

<a id="sym-1577281"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::~FAsyncInitRunnable

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 57 · prototype

```
FStorageServerPackageStoreBackend::FAsyncInitRunnable::~FAsyncInitRunnable()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577269)

<a id="sym-1577282"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::WaitForCompletion

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 58 · prototype

```
void FStorageServerPackageStoreBackend::FAsyncInitRunnable::WaitForCompletion() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577270)

<a id="sym-1577283"></a>

## FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run

Source/Runtime/StorageServerClient/Private/StorageServerPackageStore.h, строка 61 · prototype

```
uint32 FStorageServerPackageStoreBackend::FAsyncInitRunnable::Run()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577271)

<a id="sym-1577284"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 41 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogStorageServerPlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1577285"></a>

## CreateCompressedPlatformFileHandle

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 60 · prototype

```
IWrappedFileHandle * CreateCompressedPlatformFileHandle(IFileHandle * InLowerLevelHandle)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577286)

<a id="sym-1577286"></a>

## CreateCompressedPlatformFileHandle

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 62 · function

```
IWrappedFileHandle * CreateCompressedPlatformFileHandle(IFileHandle * InLowerLevelHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 62–65

```
64 Возвращает nullptr
```

<a id="sym-1577287"></a>

## IsFileInDynamicPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 79 · function

```
bool IsFileInDynamicPath(const FString InFilename)
```

AST · строки 79–93

```
81 Возвращает FPaths::IsUnderDirectory(InFilename, FPaths::ProjectSavedDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::EngineSavedDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::GeneratedConfigDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::GameAgnosticSavedDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::EngineVersionAgnosticUserDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::EngineUserDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::ProjectUserDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::EngineIntermediateDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::ProjectIntermediateDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::CloudDir()) || FPaths::IsUnderDirectory(InFilename, FPaths::GameDevelopersDir()) || (FPaths::HasProjectPersistentDownloadDir() && FPaths::IsUnderDirectory(InFilename, FPaths::ProjectPersistentDownloadDir()))
```

<a id="sym-1577288"></a>

## FStorageServerFileSystemTOC::~FStorageServerFileSystemTOC

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 96 · function

```
FStorageServerFileSystemTOC::~FStorageServerFileSystemTOC()
```

AST · строки 96–103

```
98 Объявляет — FWriteScopeLock _(TocLock);
99 Перебор — for (auto& KV : Directories)
101   Операция — delete KV.Value
```

<a id="sym-1577289"></a>

## FStorageServerFileSystemTOC::AddDirectoriesRecursive

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 105 · function

```
FStorageServerFileSystemTOC::FDirectory * FStorageServerFileSystemTOC::AddDirectoriesRecursive(const FString & DirectoryPath)
```

AST · строки 105–125

```
107 Объявляет — FDirectory* Directory = new FDirectory();
108 Вызывает Directories.Add(DirectoryPath, Directory)
109 Объявляет — FString ParentDirectoryPath = FPaths::GetPath(DirectoryPath);
110 Объявляет — FDirectory* ParentDirectory;
111 Если (ParentDirectoryPath.IsEmpty())
113   Записывает в ParentDirectory значение &Root
115 Иначе
117   Записывает в ParentDirectory значение Directories.FindRef(ParentDirectoryPath)
118   Если (!ParentDirectory)
120     Записывает в ParentDirectory значение AddDirectoriesRecursive(ParentDirectoryPath)
123 Вызывает ParentDirectory->Directories.Add(DirectoryPath)
124 Возвращает Directory
```

<a id="sym-1577290"></a>

## FStorageServerFileSystemTOC::Clear

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 127 · function

```
void FStorageServerFileSystemTOC::Clear()
```

AST · строки 127–140

```
129 Объявляет — FWriteScopeLock _(TocLock);
130 Перебор — for (auto& KV : Directories)
132   Операция — delete KV.Value
135 Вызывает Root.Directories.Empty()
136 Вызывает Root.Files.Empty()
137 Вызывает Files.Empty()
138 Вызывает Directories.Empty()
139 Вызывает FilePathToIndexMap.Empty()
```

<a id="sym-1577291"></a>

## FStorageServerFileSystemTOC::AddFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 142 · function

```
void FStorageServerFileSystemTOC::AddFile(const FIoChunkId & FileChunkId,FStringView PathView,int64 RawSize)
```

AST · строки 142–162

```
144 Объявляет — FWriteScopeLock _(TocLock);
146 Объявляет — const int32 FileIndex = Files.Num();
148 Объявляет — FFile& NewFile = Files.AddDefaulted_GetRef();
149 Записывает в NewFile.FileChunkId значение FileChunkId
150 Записывает в NewFile.FilePath значение PathView
151 Записывает в NewFile.RawSize значение RawSize
153 Вызывает FilePathToIndexMap.Add(NewFile.FilePath, FileIndex)
155 Объявляет — FString DirectoryPath = FPaths::GetPath(NewFile.FilePath);
156 Объявляет — FDirectory* Directory = Directories.FindRef(DirectoryPath);
157 Если (!Directory)
159   Записывает в Directory значение AddDirectoriesRecursive(DirectoryPath)
161 Вызывает Directory->Files.Add(FileIndex)
```

<a id="sym-1577292"></a>

## FStorageServerFileSystemTOC::FileExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 164 · function

```
bool FStorageServerFileSystemTOC::FileExists(const FString & Path)
```

AST · строки 164–168

```
166 Объявляет — FReadScopeLock _(TocLock);
167 Возвращает FilePathToIndexMap.Contains(Path)
```

<a id="sym-1577293"></a>

## FStorageServerFileSystemTOC::DirectoryExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 170 · function

```
bool FStorageServerFileSystemTOC::DirectoryExists(const FString & Path)
```

AST · строки 170–174

```
172 Объявляет — FReadScopeLock _(TocLock);
173 Возвращает Directories.Contains(Path)
```

<a id="sym-1577294"></a>

## FStorageServerFileSystemTOC::GetFileChunkId

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 176 · function

```
const FIoChunkId * FStorageServerFileSystemTOC::GetFileChunkId(const FString & Path)
```

AST · строки 176–184

```
178 Объявляет — FReadScopeLock _(TocLock);
179 Если (const int32* FileIndex = FilePathToIndexMap.Find(Path))
181   Возвращает &Files[*FileIndex].FileChunkId
183 Возвращает nullptr
```

<a id="sym-1577295"></a>

## FStorageServerFileSystemTOC::GetFileSize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 186 · function

```
int64 FStorageServerFileSystemTOC::GetFileSize(const FString & Path)
```

AST · строки 186–194

```
188 Объявляет — FReadScopeLock _(TocLock);
189 Если (const int32* FileIndex = FilePathToIndexMap.Find(Path))
191   Возвращает Files[*FileIndex].RawSize
193 Возвращает STORAGE_SERVER_FILE_UNKOWN_SIZE
```

<a id="sym-1577296"></a>

## FStorageServerFileSystemTOC::GetFileData

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 196 · function

```
bool FStorageServerFileSystemTOC::GetFileData(const FString & Path,FIoChunkId & OutChunkId,int64 & OutRawSize)
```

AST · строки 196–207

```
198 Объявляет — FReadScopeLock _(TocLock);
199 Если (const int32* FileIndex = FilePathToIndexMap.Find(Path))
201   Объявляет — const FFile& File = Files[*FileIndex];
202   Записывает в OutChunkId значение File.FileChunkId
203   Записывает в OutRawSize значение File.RawSize
204   Возвращает true
206 Возвращает false
```

<a id="sym-1577297"></a>

## FStorageServerFileSystemTOC::IterateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 209 · function

```
bool FStorageServerFileSystemTOC::IterateDirectory(const FString & Path,TFunctionRef<bool (const FIoChunkId &,const TCHAR *,int64 RawSize)> Callback)
```

AST · строки 209–236

```
211 Вызывает UE_LOGF(LogStorageServerPlatformFile, Verbose, "IterateDirectory '%ls'", *Path)
213 Объявляет — FReadScopeLock _(TocLock);
215 Объявляет — FDirectory* Directory = Directories.FindRef(Path);
216 Если (!Directory)
218   Возвращает false
220 Перебор — for (int32 FileIndex : Directory->Files)
222   Объявляет — const FFile& File = Files[FileIndex];
223   Если (!Callback(File.FileChunkId, *File.FilePath, File.RawSize))
225     Возвращает false
228 Перебор — for (const FString& ChildDirectoryPath : Directory->Directories)
230   Если (!Callback(FIoChunkId(), *ChildDirectoryPath, 0))
232     Возвращает false
235 Возвращает true
```

<a id="sym-1577298"></a>

## FStorageServerFileSystemTOC::IterateDirectoryRecursively

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 238 · function

```
bool FStorageServerFileSystemTOC::IterateDirectoryRecursively(const FString & Path,TFunctionRef<bool (const FIoChunkId &,const TCHAR *,int64)> Callback)
```

AST · строки 238–263

```
240 Вызывает UE_LOGF(LogStorageServerPlatformFile, Verbose, "IterateDirectoryRecursively '%ls'", *Path)
242 Объявляет — FReadScopeLock _(TocLock);
243 Объявляет — FDirectory* Directory = Directories.FindRef(Path);
244 Если (!Directory)
246   Возвращает false
248 Перебор — for (int32 FileIndex : Directory->Files)
250   Объявляет — const FFile& File = Files[FileIndex];
251   Если (!Callback(File.FileChunkId, *File.FilePath, File.RawSize))
253     Возвращает false
256 Объявляет — bool bFail = false;
257 Перебор — for (const FString& ChildDirectoryPath : Directory->Directories)
259   Обновляет bFail операцией |= с !IterateDirectoryRecursively(ChildDirectoryPath, Callback)
262 Возвращает !bFail
```

<a id="sym-1577299"></a>

## FStorageServerEngineStartupPrecache::FStorageServerEngineStartupPrecache

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 284 · function

```
FStorageServerEngineStartupPrecache::FStorageServerEngineStartupPrecache(FStorageServerConnection & InConnection)
```

AST · строки 284–300

```
285 Инициализирует — : Connection(InConnection) , CacheSize(0) , bExitWhenComplete(false) , bExitImmediately(false) , bUseBatchedRequests(false)
291 Если (FRunnableThread::Create( this, TEXT("StorageServerPrecache"), 0, EThreadPriority::TPri_Normal) == nullptr)
293   Вызывает IsCompleted.Notify()
296 Если (Connection.IsConnectedToWorkspace())
298   Записывает в bUseBatchedRequests значение false
```

<a id="sym-1577300"></a>

## FStorageServerEngineStartupPrecache::~FStorageServerEngineStartupPrecache

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 302 · function

```
FStorageServerEngineStartupPrecache::~FStorageServerEngineStartupPrecache()
```

AST · строки 302–313

```
305 Записывает в bExitImmediately значение true
306 Вызывает HasWork.Notify()
307 Вызывает IsCompleted.Wait()
308 Вызывает IsCompleted.Reset()
310 Ветка препроцессора — #if STORAGE_SERVER_START_CACHE_REPORT
311   Вызывает UE_CLOGF(Cache.Num() > 0, LogStorageServerPlatformFile, Log, "Engine startup precache size was %llu bytes, %d items. %d items actually retrieved (%d%%). %d cache misses (%d%%)", CacheSize.load(), Cache.Num(), AccessedChunks.Num(), (AccessedChunks.Num()*100) / Cache.Num(), UncachedChunks.Num(), (UncachedChunks.Num()*100) / (AccessedChunks.Num()+UncachedChunks.Num()) )
```

<a id="sym-1577301"></a>

## FStorageServerEngineStartupPrecache::AddPrecachedFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 315 · function

```
void FStorageServerEngineStartupPrecache::AddPrecachedFile(const FIoChunkId & Id,uint32 Size,bool bHighPriority)
```

AST · строки 315–326

```
317 Если (bHighPriority)
319   Вызывает HighPriorityPrecacheFileRequests.Enqueue( TTuple<FIoChunkId,int32>(Id, Size) )
321 Иначе
323   Вызывает PrecacheFileRequests.Enqueue( TTuple<FIoChunkId,int32>(Id, Size) )
325 Вызывает HasWork.Notify()
```

<a id="sym-1577302"></a>

## FStorageServerEngineStartupPrecache::Finalize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 328 · function

```
void FStorageServerEngineStartupPrecache::Finalize()
```

AST · строки 328–333

```
331 Записывает в bExitWhenComplete значение true
332 Вызывает HasWork.Notify()
```

<a id="sym-1577303"></a>

## FStorageServerEngineStartupPrecache::GetPrecachedFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 335 · function

```
bool FStorageServerEngineStartupPrecache::GetPrecachedFile(const FIoChunkId & Id,int64 Offset,int64 Size,uint8 * Destination,int64 & BytesRead)
```

AST · строки 335–365

```
337 Объявляет — bool bSuccess = false;
339 Объявляет — FReadScopeLock Lock(CacheLock);
340 Если (const TArray<uint8>* BufferPtr = Cache.Find(Id))
342   Если (ensure(Offset < BufferPtr->Num()))
344     Записывает в BytesRead значение FMath::Min(BufferPtr->Num() - Offset, Size)
345     Вызывает FMemory::Memcpy(Destination, BufferPtr->GetData() + Offset, BytesRead)
346     Записывает в bSuccess значение true
351 Ветка препроцессора — #if STORAGE_SERVER_START_CACHE_REPORT
352   Если (bSuccess)
354     Объявляет — FWriteScopeLock Lock(CacheLock);
355     Вызывает AccessedChunks.Add(Id)
357   Иначе
359     Объявляет — FWriteScopeLock Lock(CacheLock);
360     Вызывает UncachedChunks.Add(Id)
364 Возвращает bSuccess
```

<a id="sym-1577304"></a>

## FStorageServerEngineStartupPrecache::Run

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 368 · function

```
uint32 FStorageServerEngineStartupPrecache::Run()
```

AST · строки 368–396

```
370 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPlatformEngineStartupPrecache)
372 Цикл с условием — while (!bExitImmediately)
374   Вызывает HasWork.Wait()
375   Вызывает HasWork.Reset()
376   Если (bExitImmediately)
378     Выходит из ближайшего цикла или switch — break;
381   Ветка препроцессора — #if HAS_STORAGE_SERVER_RPC_GETCHUNKS_API
382     Вызывает PrecacheItems()
383     Если (bExitWhenComplete && !bExitImmediately)
388       Вызывает PrecacheItems()
389       Выходит из ближайшего цикла или switch — break;
394 Вызывает IsCompleted.Notify()
395 Возвращает 0
```

<a id="sym-1577305"></a>

## FStorageServerEngineStartupPrecache::HandleChunkBatchResponse

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 398 · function

```
void FStorageServerEngineStartupPrecache::HandleChunkBatchResponse(FIoChunkId ChunkId,EStorageServerContentType MimeType,FIoBuffer Data,const TOptional<uint64> & ModTag)
```

AST · строки 398–426

```
400 Объявляет — TArray<uint8> DecompressedData;
403 Если (MimeType == EStorageServerContentType::CompressedBinary)
405   Объявляет — FCompressedBuffer Buffer = FCompressedBuffer::FromCompressed(FSharedBuffer::MakeView(Data.GetView()));
406   Объявляет — FCompressedBufferReader Reader(Buffer);
408   Вызывает DecompressedData.AddUninitialized(Reader.GetRawSize())
410   Если (!ensureMsgf(Reader.TryDecompressTo(FMutableMemoryView(DecompressedData.GetData(), DecompressedData.Num())), TEXT("Failed to decompress data from server response")))
412     Завершает вызов без значения
415 Иначе
417   Вызывает DecompressedData.Append(Data.GetData(), Data.GetSize())
420 Если (CacheSize + DecompressedData.Num() <= MaxCacheSize)
422   Объявляет — FWriteScopeLock Lock(CacheLock);
423   Обновляет CacheSize операцией += с DecompressedData.Num()
424   Вызывает Cache.Add(ChunkId, DecompressedData)
```

<a id="sym-1577306"></a>

## FStorageServerEngineStartupPrecache::PrecacheItems

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 429 · function

```
void FStorageServerEngineStartupPrecache::PrecacheItems()
```

AST · строки 429–489

```
431 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerEngineStartupPrecache::PrecacheItems)
433 Объявляет — TTuple<FIoChunkId,int32> Item;
434 Объявляет — uint32 CorrelationId = 0;
436 Объявляет — TArray<FStorageServerConnection::FChunkBatchRequestEntry> Items;
438 Цикл с условием — while (HighPriorityPrecacheFileRequests.Dequeue(Item) || PrecacheFileRequests.Dequeue(Item))
440   Объявляет — const FIoChunkId& Id = Item.Key;
441   Объявляет — const int32& Size = Item.Value;
443   Если (bExitImmediately)
445     Завершает вызов без значения
449   Если (CacheSize + Size > MaxCacheSize)
451     Выходит из ближайшего цикла или switch — break;
454   Если (bUseBatchedRequests)
456     Вызывает Items.Add(FStorageServerConnection::FChunkBatchRequestEntry{Id, 0, uint64(Size)})
458   Иначе
460     Объявляет — TArray<uint8> TempBuffer;
461     Вызывает TempBuffer.AddUninitialized(Size)
462     Объявляет — TIoStatusOr<FIoBuffer> Result = Connection.ReadChunkRequest(Id, 0, Size, FIoBuffer(FIoBuffer::Wrap, TempBuffer.GetData(), Size), false);
463     Если (Result.IsOk())
465       Вызывает TempBuffer.SetNum(Result.ValueOrDie().GetSize())
466       Обновляет CacheSize операцией += с TempBuffer.Num()
468       Объявляет — FWriteScopeLock Lock(CacheLock);
469       Вызывает Cache.Add(Id, MoveTemp(TempBuffer))
475 Если (Items.IsEmpty())
477   Завершает вызов без значения
480 Объявляет — FIoStatus ResponseStatus = Connection.ReadChunkBatchRequest(Items, [&](FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag) { HandleChunkBatchResponse(Id, MimeType, Data, ModTag); });
485 Если (!ensureMsgf(ResponseStatus.IsOk(), TEXT("Failed to read chunk batch request from Zen server")))
487   Завершает вызов без значения
```

<a id="sym-1577307"></a>

## FStorageServerEngineStartupPrecache::PrecacheItems::__anonb6e53f9e0102

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 481 · function

```
FStorageServerEngineStartupPrecache::PrecacheItems::__anonb6e53f9e0102(FIoChunkId Id, EStorageServerContentType MimeType, FIoBuffer Data, const TOptional<uint64>& ModTag)
```

Лямбда AST · строки 481–483

```
480 Захват лямбды — [&]
482 Вызывает HandleChunkBatchResponse(Id, MimeType, Data, ModTag)
```

<a id="sym-1577308"></a>

## FStorageServerFileCache::CacheEntry::End

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 572 · function

```
int64 FStorageServerFileCache::CacheEntry::End()
```

AST · строки 572–575

```
574 Возвращает Start + Buffer.Num()
```

<a id="sym-1577309"></a>

## FStorageServerFileCache::CacheEntry::TryReadFromCache

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 577 · function

```
bool FStorageServerFileCache::CacheEntry::TryReadFromCache(int64 & FilePos,uint8 * & Destination,int64 & BytesToRead,int64 & BytesRead)
```

AST · строки 577–592

```
579 Если (FilePos >= Start && FilePos < End())
581   Записывает в BytesRead значение FMath::Min(End() - FilePos, BytesToRead)
582   Вызывает FMemory::Memcpy(Destination, Buffer.GetData() + FilePos - Start, BytesRead)
583   Обновляет FilePos операцией += с BytesRead
584   Обновляет Destination операцией += с BytesRead
585   Обновляет BytesToRead операцией -= с BytesRead
586   Возвращает true
588 Иначе
590   Возвращает false
```

<a id="sym-1577310"></a>

## FStorageServerFileCache::BlockOffset

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 595 · function

```
int64 FStorageServerFileCache::BlockOffset(int64 Position)
```

AST · строки 595–598

```
597 Возвращает (Position / BlockSize) * BlockSize
```

<a id="sym-1577311"></a>

## FStorageServerFileCache::Get

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 600 · function

```
FStorageServerFileCache & FStorageServerFileCache::Get()
```

Границы Ctags · строки 600–604

```
602 Объявляет — static FStorageServerFileCache Instance;
603 Возвращает Instance
```

<a id="sym-1577312"></a>

## FStorageServerFileCache::Lock

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 606 · function

```
void FStorageServerFileCache::Lock()
```

Передаёт управление CriticalSection.Lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 606–609

```
608 Вызывает CriticalSection.Lock()
```

<a id="sym-1577313"></a>

## FStorageServerFileCache::Unlock

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 611 · function

```
void FStorageServerFileCache::Unlock()
```

Передаёт управление CriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 611–614

```
613 Вызывает CriticalSection.Unlock()
```

<a id="sym-1577314"></a>

## FStorageServerFileCache::FindOrAdd

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 616 · function

```
CacheEntry & FStorageServerFileCache::FindOrAdd(FIoChunkId FileChunkId)
```

Границы Ctags · строки 616–631

```
618 Объявляет — CacheKey Key = FileChunkId;
619 Если (const CacheEntry* ExistingEntry = Cache.FindAndTouch(Key))
621   Возвращает *const_cast<CacheEntry*>(ExistingEntry)
623 Иначе
625   Объявляет — CacheEntry& Entry = Cache.AddUninitialized_GetRef(Key);
626   Записывает в Entry.Start значение -1
627   Вызывает Entry.Buffer.Empty()
629   Возвращает Entry
```

<a id="sym-1577315"></a>

## FStorageServerFileCache::ReadCached

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 633 · function

```
void FStorageServerFileCache::ReadCached(FStorageServerConnection * Connection,FIoChunkId FileChunkId,int64 & FilePos,uint8 * & Destination,int64 & BytesToRead)
```

AST · строки 633–731

```
635 Если (BytesToRead == 0)
637   Завершает вызов без значения
640 Ветка препроцессора — #if WITH_STORAGE_SERVER_STARTUP_FILE_CACHE
642   Если ( FStorageServerEngineStartupPrecache* Precache = GStorageServerEngineStartupPrecache.Get() )
644     Объявляет — int64 BytesRead;
645     Если (Precache->GetPrecachedFile( FileChunkId, FilePos, BytesToRead, Destination, BytesRead ))
647       Вызывает STORAGESERVER_CACHEHIT(BytesRead)
648       Обновляет BytesToRead операцией -= с BytesRead
649       Обновляет FilePos операцией += с BytesRead
650       Обновляет Destination операцией += с BytesRead
651       Завершает вызов без значения
659 Объявляет — UE::TScopeLock Lock(*this);
661 Объявляет — CacheEntry& Entry = FindOrAdd(FileChunkId);
662 Объявляет — int64 BytesRead = 0;
663 Если (Entry.TryReadFromCache(FilePos, Destination, BytesToRead, BytesRead))
665   Вызывает STORAGESERVER_CACHEHIT(BytesRead)
668 Если (BytesToRead == 0)
670   Завершает вызов без значения
676 Если (BlockOffset(FilePos) < BlockOffset(FilePos + BytesToRead))
678   Объявляет — const int64 BytesToReadRequested = BlockOffset(BytesToRead + FilePos) - FilePos;
679   Объявляет — const int64 BytesRead = SendReadMessage(Connection, Destination, FileChunkId, FilePos, BytesToReadRequested);
680   Вызывает STORAGESERVER_CACHEMISS(BytesRead)
681   Обновляет FilePos операцией += с BytesRead
682   Обновляет Destination операцией += с BytesRead
683   Обновляет BytesToRead операцией -= с BytesRead
686 Если (BytesToRead == 0)
688   Завершает вызов без значения
693 Объявляет — UE::TScopeLock Lock(*this);
695 Объявляет — CacheEntry& Entry = FindOrAdd(FileChunkId);
696 Объявляет — int64 BytesRead = 0;
697 Если (Entry.TryReadFromCache(FilePos, Destination, BytesToRead, BytesRead))
699   Вызывает STORAGESERVER_CACHEHIT(BytesRead)
700   Если (ensure(BytesToRead == 0))
702     Завершает вызов без значения
711 Объявляет — TArray<uint8> TempBuffer;
712 Вызывает TempBuffer.AddUninitialized(BlockSize)
713 Объявляет — int64 TempStart = BlockOffset(FilePos);
715 Объявляет — int64 BytesRead = SendReadMessage(Connection, TempBuffer.GetData(), FileChunkId, TempStart, TempBuffer.Num());
716 Вызывает STORAGESERVER_CACHEMISS(BytesRead)
719 Объявляет — UE::TScopeLock Lock(*this);
721 Объявляет — CacheEntry& Entry = FindOrAdd(FileChunkId);
722 Записывает в Entry.Start значение TempStart
723 Вызывает Entry.Buffer.SetNum(BytesRead)
724 Вызывает FMemory::Memcpy(Entry.Buffer.GetData(), TempBuffer.GetData(), BytesRead)
726 Вызывает ensure(Entry.TryReadFromCache(FilePos, Destination, BytesToRead, BytesRead))
730 Вызывает check(BytesToRead == 0)
```

<a id="sym-1577316"></a>

## FStorageServerFileCache::FStorageServerFileCache

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 734 · function

```
FStorageServerFileCache::FStorageServerFileCache()
```

AST · строки 734–737

```
735 Инициализирует — : Cache(MaxCacheElements)
736 Пустое тело функции.
```

<a id="sym-1577317"></a>

## FStorageServerFileCache::SendReadMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 739 · function

```
int64 FStorageServerFileCache::SendReadMessage(FStorageServerConnection * Connection,uint8 * Destination,const FIoChunkId & FileChunkId,int64 Offset,int64 BytesToRead)
```

AST · строки 739–746

```
741 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStorageServerFileCache::SendReadMessage)
742 Объявляет — int64 BytesRead = 0;
743 Объявляет — TIoStatusOr<FIoBuffer> Result = Connection->ReadChunkRequest(FileChunkId, Offset, BytesToRead, FIoBuffer(FIoBuffer::Wrap, Destination, BytesToRead), false);
744 Записывает в BytesRead значение Result.IsOk() ? Result.ValueOrDie().GetSize() : 0
745 Возвращает BytesRead
```

<a id="sym-1577318"></a>

## FStorageServerFileHandle::FStorageServerFileHandle

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 770 · function

```
FStorageServerFileHandle::FStorageServerFileHandle(FStorageServerPlatformFile & InOwner,FIoChunkId InFileChunkId,int64 InFileSize,const TCHAR * InFilename)
```

AST · строки 770–778

```
771 Инициализирует — : Owner(InOwner) , FileChunkId(InFileChunkId) , Filename(InFilename) , FileSize(InFileSize)
776 Вызывает TRACE_PLATFORMFILE_BEGIN_OPEN(*FString::Printf(TEXT("zen:%s"), InFilename))
777 Вызывает TRACE_PLATFORMFILE_END_OPEN(this)
```

<a id="sym-1577319"></a>

## FStorageServerFileHandle::~FStorageServerFileHandle

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 780 · function

```
FStorageServerFileHandle::~FStorageServerFileHandle()
```

AST · строки 780–784

```
782 Вызывает TRACE_PLATFORMFILE_BEGIN_CLOSE(this)
783 Вызывает TRACE_PLATFORMFILE_END_CLOSE(this)
```

<a id="sym-1577320"></a>

## FStorageServerFileHandle::Size

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 786 · function

```
int64 FStorageServerFileHandle::Size()
```

AST · строки 786–802

```
788 Если (FileSize < 0)
790   Объявляет — const FFileStatData FileStatData = Owner.SendGetStatDataMessage(FileChunkId);
791   Если (FileStatData.bIsValid)
793     Записывает в FileSize значение FileStatData.FileSize
795   Иначе
797     Вызывает UE_LOGF(LogStorageServerPlatformFile, Warning, "Failed to obtain size of file '%ls'", *Filename)
798     Записывает в FileSize значение 0
801 Возвращает FileSize
```

<a id="sym-1577321"></a>

## FStorageServerFileHandle::Tell

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 804 · function

```
int64 FStorageServerFileHandle::Tell()
```

AST · строки 804–807

```
806 Возвращает FilePos
```

<a id="sym-1577322"></a>

## FStorageServerFileHandle::Seek

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 809 · function

```
bool FStorageServerFileHandle::Seek(int64 NewPosition)
```

AST · строки 809–813

```
811 Записывает в FilePos значение NewPosition
812 Возвращает true
```

<a id="sym-1577323"></a>

## FStorageServerFileHandle::SeekFromEnd

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 815 · function

```
bool FStorageServerFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

AST · строки 815–818

```
817 Возвращает Seek(Size() + NewPositionRelativeToEnd)
```

<a id="sym-1577324"></a>

## FStorageServerFileHandle::Read

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 820 · function

```
bool FStorageServerFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 820–839

```
822 Вызывает TRACE_PLATFORMFILE_BEGIN_READ(Destination, this, FilePos, BytesToRead)
823 Если (BytesToRead == 0)
825   Вызывает TRACE_PLATFORMFILE_END_READ(Destination, 0)
826   Возвращает true
829 Объявляет — FStorageServerFileCache& Cache = FStorageServerFileCache::Get();
831 Объявляет — uint8* DestinationPtr = Destination;
832 Объявляет — int64 BytesRemaining = BytesToRead;
833 Вызывает Cache.ReadCached(Owner.Connection.Get(), FileChunkId, /*out*/FilePos, /*out*/DestinationPtr, /*out*/BytesRemaining)
834 Объявляет — int64 BytesRead = (BytesToRead - BytesRemaining);
836 Вызывает TRACE_PLATFORMFILE_END_READ(Destination, BytesRead)
838 Возвращает BytesRemaining == 0
```

<a id="sym-1577325"></a>

## FStorageServerFileHandle::ReadAt

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 841 · function

```
bool FStorageServerFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 841–893

```
843 Если (BytesToRead == 0)
845   Возвращает true
848 Если (BytesToRead > BufferSize)
850   Объявляет — const int64 BytesRead = Owner.SendReadMessage(Destination, FileChunkId, Offset, BytesToRead);
851   Если (BytesRead == BytesToRead)
853     Вызывает STORAGESERVER_CACHEMISS(BytesRead)
854     Возвращает true
856   Возвращает false
860 Объявляет — FScopeLock BufferLock(&BufferCS);
862 Объявляет — int64 BytesReadFromBuffer = 0;
863 Если (Offset >= BufferStart && Offset < BufferEnd)
865   Объявляет — const int64 BufferOffset = Offset - BufferStart;
866   Вызывает check(BufferOffset < BufferSize)
867   Записывает в BytesReadFromBuffer значение FMath::Min(BufferSize - BufferOffset, BytesToRead)
868   Вызывает FMemory::Memcpy(Destination, Buffer + BufferOffset, BytesReadFromBuffer)
869   Вызывает STORAGESERVER_CACHEHIT(BytesReadFromBuffer)
870   Если (BytesReadFromBuffer == BytesToRead)
872     Обновляет Offset операцией += с BytesReadFromBuffer
873     Возвращает true
877 Объявляет — const int64 BytesRead = Owner.SendReadMessage(Buffer, FileChunkId, Offset + BytesReadFromBuffer, BufferSize);
878 Записывает в BufferStart значение Offset + BytesReadFromBuffer
879 Записывает в BufferEnd значение BufferStart + BytesRead
881 Объявляет — const int64 BytesToReadFromBuffer = FMath::Min(BytesRead, BytesToRead - BytesReadFromBuffer);
882 Вызывает FMemory::Memcpy(Destination + BytesReadFromBuffer, Buffer, BytesToReadFromBuffer)
883 Обновляет BytesReadFromBuffer операцией += с BytesToReadFromBuffer
884 Если (BytesReadFromBuffer == BytesToRead)
886   Обновляет Offset операцией += с BytesReadFromBuffer
887   Вызывает STORAGESERVER_CACHEMISS(BytesReadFromBuffer)
888   Возвращает true
891 Возвращает false
```

<a id="sym-1577326"></a>

## FStorageServerFileHandle::Write

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 895 · function

```
bool FStorageServerFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 895–899

```
897 Вызывает check(false)
898 Возвращает false
```

<a id="sym-1577327"></a>

## FStorageServerFileHandle::Flush

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 901 · function

```
bool FStorageServerFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 901–904

```
903 Возвращает false
```

<a id="sym-1577328"></a>

## FStorageServerFileHandle::Truncate

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 906 · function

```
bool FStorageServerFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 906–909

```
908 Возвращает false
```

<a id="sym-1577329"></a>

## FStorageServerPlatformFile::FStorageServerPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 912 · function

```
FStorageServerPlatformFile::FStorageServerPlatformFile()
```

AST с фрагментами · строки 912–919

```
914 Если (UE::IsUsingZenPakFileStreaming())
916   Записывает в ServerEngineDirView значение FStringView(TEXT("Engine/"))
917   Записывает в ServerProjectDirView значение FStringView(TEXT(UE_STRINGIZE(UE_PROJECT_NAME)) TEXT("/"))
```

<a id="sym-1577330"></a>

## FStorageServerPlatformFile::~FStorageServerPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 921 · function

```
FStorageServerPlatformFile::~FStorageServerPlatformFile()
```

AST · строки 921–923

```
922 Пустое тело функции.
```

<a id="sym-1577331"></a>

## GetCookedPlatformName

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 925 · function

```
FString GetCookedPlatformName()
```

AST · строки 925–954

```
927 Объявляет — FString PlatformName;
928 Если (IsRunningHybridCookedEditor())
930   Ветка препроцессора — #if UE_SERVER
931     Объявляет — const TCHAR* Key = TEXT("RuntimeServerPlatform");
932     Ветка препроцессора — #else
933       Объявляет — const TCHAR* Key = FParse::Param(FCommandLine::Get(), TEXT("server")) ? TEXT("RuntimeServerPlatform") : TEXT("RuntimeTargetPlatform");
937   Объявляет — FConfigFile Default;
938   Вызывает Default.Read(*(FPaths::ProjectConfigDir() / TEXT("DefaultEngine.ini")))
939   Если (!Default.GetString(TEXT("HybridCookedEditor"), Key, PlatformName))
941     Объявляет — FConfigFile Base;
942     Вызывает Base.Read(*(FPaths::EngineConfigDir() / TEXT("BaseEngine.ini")))
944     Вызывает verify(Base.GetString(TEXT("HybridCookedEditor"), Key, PlatformName))
946   Вызывает PlatformName.ReplaceInline(TEXT("{Platform}"), ANSI_TO_TCHAR(FPlatformProperties::IniPlatformName()))
948 Иначе
950   Записывает в PlatformName значение FPlatformProperties::PlatformName()
953 Возвращает PlatformName
```

<a id="sym-1577332"></a>

## FStorageServerPlatformFile::TryFindProjectStoreMarkerFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 956 · function

```
TUniquePtr<FArchive> FStorageServerPlatformFile::TryFindProjectStoreMarkerFile(IPlatformFile * Inner) const
```

AST · строки 956–990

```
958 Если (Inner == nullptr)
960   Возвращает nullptr
963 Объявляет — TArray<FString> PotentialProjectStorePaths;
964 Если (CustomProjectStorePath.IsEmpty())
966   Объявляет — FString RelativeStagedPath = "../../../";
967   Объявляет — FString RootPath = FPaths::RootDir();
968   Объявляет — FString PlatformName = GetCookedPlatformName();
969   Объявляет — FString CookedOutputPath = FPaths::Combine(FPaths::ProjectDir(), TEXT("Saved"), TEXT("Cooked"), PlatformName);
971   Вызывает PotentialProjectStorePaths.Add(RelativeStagedPath)
972   Вызывает PotentialProjectStorePaths.Add(CookedOutputPath)
973   Вызывает PotentialProjectStorePaths.Add(RootPath)
975 Иначе
977   Вызывает PotentialProjectStorePaths.Add(CustomProjectStorePath)
980 Перебор — for (const FString& ProjectStorePath : PotentialProjectStorePaths)
982   Объявляет — FString ProjectMarkerPath = ProjectStorePath / TEXT("ue.projectstore");
983   Если (IFileHandle* ProjectStoreMarkerHandle = Inner->OpenRead(*ProjectMarkerPath); ProjectStoreMarkerHandle != nullptr)
985     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Found '%ls'", *ProjectMarkerPath)
986     Возвращает TUniquePtr<FArchive>(new FArchiveFileReaderGeneric(ProjectStoreMarkerHandle, *ProjectMarkerPath, ProjectStoreMarkerHandle->Size()))
989 Возвращает nullptr
```

<a id="sym-1577333"></a>

## FindWorkspaceSharePath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 992 · function

```
FAnsiString FindWorkspaceSharePath(const FString & WorkspaceSharePath,const FStorageServerConnection::Workspaces & Workspaces)
```

AST · строки 992–1018

```
994 Объявляет — const bool IsRelative = FPaths::IsRelative(WorkspaceSharePath);
995 Перебор — for (const auto& Workspace : Workspaces.Workspaces)
997   Если (!Workspace.Root.IsEmpty())
999     Объявляет — FString WorkspaceRoot = Workspace.Root;
1000     Вызывает FPaths::NormalizeDirectoryName(WorkspaceRoot)
1001     Перебор — for (const auto& Share : Workspace.Shares)
1003       Объявляет — FString SharePath(Share.Path);
1004       Вызывает FPaths::NormalizeDirectoryName(SharePath)
1005       Если (FPaths::IsSamePath(IsRelative ? SharePath : FPaths::Combine(WorkspaceRoot, SharePath), WorkspaceSharePath))
1007         Объявляет — TAnsiStringBuilder<256> SharePathBuilder;
1008         Вызывает SharePathBuilder.Append("/ws/")
1009         Вызывает SharePathBuilder.Append(Workspace.Id)
1010         Вызывает SharePathBuilder.Append("/")
1011         Вызывает SharePathBuilder.Append(Share.Id)
1012         Возвращает SharePathBuilder.ToString()
1017 Возвращает {}
```

<a id="sym-1577334"></a>

## GetAsSubPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1020 · function

```
FString GetAsSubPath(const FString & WorkspaceRootPath,const FString & WorkspaceSharePath)
```

AST · строки 1020–1032

```
1022 Объявляет — FString TestRoot = FPaths::GetPath(WorkspaceSharePath);
1023 Цикл с условием — while (TestRoot.Len() >= WorkspaceRootPath.Len())
1025   Если (FPaths::IsSamePath(TestRoot, WorkspaceRootPath))
1027     Возвращает WorkspaceSharePath.Mid(TestRoot.Len() + 1)
1029   Записывает в TestRoot значение FPaths::GetPath(TestRoot)
1031 Возвращает {}
```

<a id="sym-1577335"></a>

## CreateWorkspaceShare

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1034 · function

```
FAnsiString CreateWorkspaceShare(FStorageServerConnection & QueryConnection,const FString & WorkspaceSharePath,const FStorageServerConnection::Workspaces & Workspaces)
```

AST · строки 1034–1064

```
1036 Объявляет — const bool IsRelative = FPaths::IsRelative(WorkspaceSharePath);
1037 Перебор — for (const auto& Workspace : Workspaces.Workspaces)
1039   Если (Workspace.AllowShareCreationFromHttp)
1041     Объявляет — FString WorkspaceRoot = Workspace.Root;
1042     Вызывает FPaths::NormalizeDirectoryName(WorkspaceRoot)
1043     Если (!Workspace.Root.IsEmpty())
1045       Объявляет — FString SharePath = IsRelative ? WorkspaceSharePath : GetAsSubPath(WorkspaceRoot, WorkspaceSharePath);
1046       Вызывает FPaths::NormalizeDirectoryName(SharePath)
1047       Если (!SharePath.IsEmpty())
1049         Объявляет — TIoStatusOr<FString> CreateResult = QueryConnection.CreateShare(Workspace.Id, SharePath, "");
1050         Если (CreateResult.IsOk())
1052           Объявляет — TAnsiStringBuilder<256> SharePathBuilder;
1053           Вызывает SharePathBuilder.Append("/ws/")
1054           Вызывает SharePathBuilder.Append(Workspace.Id)
1055           Вызывает SharePathBuilder.Append("/")
1056           Вызывает SharePathBuilder.Append(CreateResult.ValueOrDie())
1057           Возвращает SharePathBuilder.ToString()
1063 Возвращает {}
```

<a id="sym-1577336"></a>

## FStorageServerPlatformFile::MakeBaseURI

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1066 · function

```
FAnsiString FStorageServerPlatformFile::MakeBaseURI()
```

AST · строки 1066–1129

```
1068 Объявляет — TAnsiStringBuilder<256> BaseURIBuilder;
1069 Если (UE::IsUsingZenPakFileStreaming() && !WorkspaceSharePath.IsEmpty())
1071   Вызывает FPaths::NormalizeDirectoryName(WorkspaceSharePath)
1072   Объявляет — FStorageServerConnection QueryConnection;
1073   Если (QueryConnection.Initialize(HostAddrs, HostPort, "/ws"))
1075     Объявляет — TIoStatusOr<FStorageServerConnection::Workspaces> WorkspacesResponse = QueryConnection.GetWorkspaces();
1076     Если (WorkspacesResponse.IsOk())
1078       Объявляет — const FStorageServerConnection::Workspaces& Workspaces = WorkspacesResponse.ValueOrDie();
1080       Если (FAnsiString ExistingShareURI = FindWorkspaceSharePath(WorkspaceSharePath, Workspaces); !ExistingShareURI.IsEmpty())
1082         Возвращает ExistingShareURI
1084       Если (FAnsiString NewShareURI = CreateWorkspaceShare(QueryConnection, WorkspaceSharePath, Workspaces); !NewShareURI.IsEmpty())
1086         Возвращает NewShareURI
1088       Вызывает UE_LOGF(LogStorageServerPlatformFile, Error, "Failed to to resolve or create workspace share path '%ls' from %ls", *WorkspaceSharePath, *FString(QueryConnection.GetHostAddr()))
1090     Иначе
1092       Вызывает UE_LOGF(LogStorageServerPlatformFile, Error, "Failed to get list of workspaces from %ls. Status: %ls", *FString(QueryConnection.GetHostAddr()), *WorkspacesResponse.Status().ToString())
1095   Иначе
1097     Вызывает UE_LOGF(LogStorageServerPlatformFile, Error, "Failed to connect to %ls to get list of workspace shares", *FString(QueryConnection.GetHostAddr()))
1100 Если (!BaseURI.IsEmpty())
1102   Вызывает BaseURIBuilder.Append(BaseURI)
1104 Иначе
1106   Вызывает BaseURIBuilder.Append("/prj/")
1107   Если (ServerProject.IsEmpty())
1109     Вызывает BaseURIBuilder.Append(TCHAR_TO_ANSI(*FApp::GetZenStoreProjectId()))
1111   Иначе
1113     Вызывает BaseURIBuilder.Append(ServerProject)
1115   Вызывает BaseURIBuilder.Append("/oplog/")
1116   Если (ServerPlatform.IsEmpty())
1118     Объявляет — TArray<FString> TargetPlatformNames;
1119     Вызывает FPlatformMisc::GetValidTargetPlatforms(TargetPlatformNames)
1120     Вызывает check(TargetPlatformNames.Num() > 0)
1121     Вызывает BaseURIBuilder.Append(TCHAR_TO_ANSI(*TargetPlatformNames[0]))
1123   Иначе
1125     Вызывает BaseURIBuilder.Append(ServerPlatform)
1128 Возвращает BaseURIBuilder.ToString()
```

<a id="sym-1577337"></a>

## FStorageServerPlatformFile::ShouldBeUsed

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1132 · function

```
bool FStorageServerPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST с фрагментами · строки 1132–1246

```
1134 Если (FParse::Param(FCommandLine::Get(), TEXT("SkipZenStore")))
1135   Возвращает false
1137 Объявляет — bool bPreferFileSystem = false;
1138 Объявляет — TArray<FString> HostNames;
1140 Ветка препроцессора — #if WITH_COTF
1141   Объявляет — UE::Cook::ICookOnTheFlyModule& CookOnTheFlyModule = FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyModule>(TEXT("CookOnTheFly"));
1142   Объявляет — TSharedPtr<UE::Cook::ICookOnTheFlyServerConnection> DefaultConnection = CookOnTheFlyModule.GetDefaultServerConnection();
1143   Если (DefaultConnection.IsValid() && !DefaultConnection->GetZenProjectName().IsEmpty())
1145     Вызывает HostAddrs.Append(DefaultConnection->GetZenHostNames())
1146     Записывает в HostPort значение DefaultConnection->GetZenHostPort()
1147     Возвращает true
1150 Объявляет — TUniquePtr<FArchive> ProjectStoreMarkerReader = TryFindProjectStoreMarkerFile(Inner);
1151 Если (ProjectStoreMarkerReader != nullptr)
1153   Объявляет — TSharedPtr<FJsonObject> ProjectStoreObject;
1154   Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> Reader = TJsonReaderFactory<UTF8CHAR>::Create(ProjectStoreMarkerReader.Get());
1155   Если (FJsonSerializer::Deserialize(Reader, ProjectStoreObject) && ProjectStoreObject.IsValid())
1157     Объявляет — const TSharedPtr<FJsonObject>* ZenServerObjectPtr = nullptr;
1158     Если (ProjectStoreObject->TryGetObjectField(TEXT("zenserver"), ZenServerObjectPtr) && (ZenServerObjectPtr != nullptr))
1160       Объявляет — const TSharedPtr<FJsonObject>& ZenServerObject = *ZenServerObjectPtr;
1162       Объявляет — FString FilesystemOperatingMode;
1163       Если (ZenServerObject->TryGetStringField(TEXT("operatingmode"), FilesystemOperatingMode) && (FilesystemOperatingMode == "Filesystem"))
1165         Записывает в bPreferFileSystem значение true
1168       Ветка препроцессора — #if PLATFORM_DESKTOP || PLATFORM_ANDROID
1169         Объявляет — FString HostName;
1170         Если (ZenServerObject->TryGetStringField(TEXT("hostname"), HostName) && !HostName.IsEmpty())
1172           Вызывает HostAddrs.Add(HostName)
1175       Объявляет — const TArray<TSharedPtr<FJsonValue>>* RemoteHostNamesArrayPtr = nullptr;
1176       Если (ZenServerObject->TryGetArrayField(TEXT("remotehostnames"), RemoteHostNamesArrayPtr) && (RemoteHostNamesArrayPtr != nullptr))
1178         Перебор — for (TSharedPtr<FJsonValue> RemoteHostName : *RemoteHostNamesArrayPtr)
1180           Если (FString RemoteHostNameStr = RemoteHostName->AsString(); !RemoteHostNameStr.IsEmpty())
1182             Ветка препроцессора — #if PLATFORM_IOS
1183               Если (RemoteHostNameStr.StartsWith("macserver://"))
1185                 Объявляет — FString MacHostName = RemoteHostNameStr.RightChop(12);
1186                 Если (!MacHostName.IsEmpty())
1190                   Вызывает HostAddrs.Insert(MacHostName + TEXT(".local"), 0)
1193                   Вызывает HostAddrs.Add(MacHostName)
1196               Фрагмент с неоднозначным синтаксисом — else
1198             Если (RemoteHostNameStr.StartsWith("hostname://"))
1200               Вызывает HostNames.Add(RemoteHostNameStr)
1202             Иначе
1204               Вызывает HostAddrs.Add(RemoteHostNameStr)
1210       Объявляет — uint16 SerializedHostPort = 0;
1211       Если (ZenServerObject->TryGetNumberField(TEXT("hostport"), SerializedHostPort) && (SerializedHostPort != 0))
1213         Записывает в HostPort значение SerializedHostPort
1215       Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using connection settings from ue.projectstore: HostAddrs='%ls' and HostPort='%d'", *FString::Join(HostAddrs, TEXT("+")), HostPort)
1218   Иначе
1220     Вызывает UE_LOGF(LogStorageServerPlatformFile, Error, "Failed to Deserialize ue.projectstore!'")
1224 Объявляет — FString Host;
1225 Если (FParse::Value(CmdLine, TEXT("-ZenStoreHost="), Host))
1227   Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Adding connection settings from command line: -ZenStoreHost='%ls'", *Host)
1228   Если (!Host.ParseIntoArray(HostAddrs, TEXT("+"), true))
1230     Вызывает HostAddrs.Add(Host)
1233 Если (FParse::Value(CmdLine, TEXT("-ZenStorePort="), HostPort))
1235   Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using connection settings from command line: -ZenStorePort='%d'", HostPort)
1238 Вызывает HostAddrs.Append(HostNames)
1240 Если (!bPreferFileSystem || UE::IsUsingZenPakFileStreaming())
1242   Возвращает HostAddrs.Num() > 0
1245 Возвращает false
```

<a id="sym-1577338"></a>

## FStorageServerPlatformFile::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1248 · function

```
bool FStorageServerPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 1248–1368

```
1251 Если (IsRunningHybridCookedEditor())
1253   Записывает в GPreferLocalForNonAssets значение 1
1256 Записывает в LowerLevel значение Inner
1257 Если (HostAddrs.Num() > 0)
1259   Ветка препроцессора — #if EXCLUDE_NONSERVER_UE_EXTENSIONS && !WITH_EDITOR
1261     Вызывает ExcludedNonServerExtensions.Add(TEXT("uasset"))
1262     Вызывает ExcludedNonServerExtensions.Add(TEXT("umap"))
1263     Вызывает ExcludedNonServerExtensions.Add(TEXT("ubulk"))
1264     Вызывает ExcludedNonServerExtensions.Add(TEXT("uexp"))
1265     Вызывает ExcludedNonServerExtensions.Add(TEXT("uptnl"))
1266     Вызывает ExcludedNonServerExtensions.Add(TEXT("ushaderbytecode"))
1267     Вызывает ExcludedNonServerExtensions.Add(TEXT("ini"))
1270   Ветка препроцессора — #if !WITH_EDITOR
1272     Вызывает AssumedImmutableTimeStampExtensions.Add(TEXT("uplugin"))
1275     Вызывает EngineStartupPrecacheExtensions.Add(TEXT("uplugin"))
1276     Вызывает EngineStartupPrecacheExtensions.Add(TEXT("uproject"))
1277     Вызывает EngineStartupPrecacheExtensions.Add(TEXT("ini"))
1282   Объявляет — TUniquePtr<FArchive> ProjectStoreMarkerReader = TryFindProjectStoreMarkerFile(Inner);
1283   Если (ProjectStoreMarkerReader != nullptr)
1285     Объявляет — TSharedPtr<FJsonObject> ProjectStoreObject;
1286     Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> Reader = TJsonReaderFactory<UTF8CHAR>::Create(ProjectStoreMarkerReader.Get());
1287     Если (FJsonSerializer::Deserialize(Reader, ProjectStoreObject) && ProjectStoreObject.IsValid())
1289       Объявляет — const TSharedPtr<FJsonObject>* ZenServerObjectPtr = nullptr;
1290       Если (ProjectStoreObject->TryGetObjectField(TEXT("zenserver"), ZenServerObjectPtr) && (ZenServerObjectPtr != nullptr))
1292         Объявляет — const TSharedPtr<FJsonObject>& ZenServerObject = *ZenServerObjectPtr;
1293         Записывает в ServerProject значение ZenServerObject->GetStringField(TEXT("projectid"))
1294         Записывает в ServerPlatform значение ZenServerObject->GetStringField(TEXT("oplogid"))
1295         Если (!ZenServerObject->TryGetStringField(TEXT("baseuri"), BaseURI))
1297           Вызывает BaseURI.Empty()
1299         Если (!ZenServerObject->TryGetStringField(TEXT("workspacesharepath"), WorkspaceSharePath))
1301           Вызывает WorkspaceSharePath.Empty()
1304         Объявляет — const TSharedPtr<FJsonObject>* HostAuthObjectPtr = nullptr;
1305         Если (ZenServerObject->TryGetObjectField(TEXT("hostauth"), HostAuthObjectPtr) && HostAuthObjectPtr != nullptr)
1307           Объявляет — const TSharedPtr<FJsonObject>& HostAuthObject = *HostAuthObjectPtr;
1308           Объявляет — FString AuthType;
1309           Если (HostAuthObject->TryGetStringField(TEXT("type"), AuthType))
1311             Если (AuthType == TEXT("password"))
1313               Объявляет — FString Username;
1314               Объявляет — FString Password;
1315               Вызывает HostAuthObject->TryGetStringField(TEXT("username"), Username)
1316               Вызывает HostAuthObject->TryGetStringField(TEXT("password"), Password)
1317               Объявляет — FString Credentials = FString::Printf(TEXT("%s:%s"), *Username, *Password);
1318               Объявляет — FString Encoded = FBase64::Encode(Credentials);
1319               Вызывает AuthHeaders.Add(FAnsiString::Printf("Authorization: Basic %s", TCHAR_TO_ANSI(*Encoded)))
1320               Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using password authentication from ue.projectstore")
1325         Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using settings from ue.projectstore: ServerProject='%ls' and ServerPlatform='%ls'", *ServerProject, *ServerPlatform)
1328       Объявляет — const TArray<TSharedPtr<FJsonValue>>* RemapDirectoriesArrayPtr = nullptr;
1329       Если ( ProjectStoreObject->TryGetArrayField(TEXT("remapDirectories"), RemapDirectoriesArrayPtr) )
1331         Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : *RemapDirectoriesArrayPtr)
1333           Объявляет — const TSharedPtr<FJsonObject>& RemapObject = JsonValue->AsObject();
1334           Объявляет — const FString RemapFrom = RemapObject->GetStringField(TEXT("from"));
1335           Объявляет — const FString RemapTo = RemapObject->GetStringField(TEXT("to"));
1336           Записывает в RemapDirectoriesTree.FindOrAdd(RemapFrom) значение RemapTo
1338         Вызывает RemapDirectoriesTree.Shrink()
1343   Если (FParse::Value(CmdLine, TEXT("-ZenStoreProject="), ServerProject))
1345     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using settings from command line: -ZenStoreProject='%ls'", *ServerProject)
1347   Если (FParse::Value(CmdLine, TEXT("-ZenStorePlatform="), ServerPlatform))
1349     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using settings from command line: -ZenStorePlatform='%ls'", *ServerPlatform)
1351   Если (FParse::Value(CmdLine, TEXT("-ZenStoreBaseURI="), BaseURI))
1353     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using settings from command line: -ZenStoreBaseURI='%ls'", *BaseURI)
1355   Если (FParse::Value(CmdLine, TEXT("-ZenWorkspaceSharePath="), WorkspaceSharePath))
1357     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Using settings from command line: -ZenWorkspaceSharePath='%ls'", *WorkspaceSharePath)
1360   Если (UE::IsUsingZenPakFileStreaming())
1362     Вызывает InitializeConnection()
1365   Возвращает true
1367 Возвращает false
```

<a id="sym-1577339"></a>

## FStorageServerPlatformFile::InitializeAfterProjectFilePath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1370 · function

```
void FStorageServerPlatformFile::InitializeAfterProjectFilePath()
```

AST · строки 1370–1382

```
1372 Записывает в AbsEngineDir значение FPaths::ConvertRelativePathToFull(FPlatformMisc::EngineDir())
1373 Записывает в AbsProjectDir значение FPaths::ConvertRelativePathToFull(FPlatformMisc::ProjectDir())
1375 Вызывает InitializeConnection()
1378 Если (FModuleManager::Get().ModuleExists(TEXT("StorageServerClientDebug")))
1380   Вызывает FModuleManager::Get().LoadModule("StorageServerClientDebug")
```

<a id="sym-1577340"></a>

## FStorageServerPlatformFile::InitializeConnection

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1384 · function

```
void FStorageServerPlatformFile::InitializeConnection()
```

AST с фрагментами · строки 1384–1467

```
1386 Если (Connection)
1388   Завершает вызов без значения
1391 Ветка препроцессора — #if WITH_COTF
1392   Объявляет — UE::Cook::ICookOnTheFlyModule& CookOnTheFlyModule = FModuleManager::LoadModuleChecked<UE::Cook::ICookOnTheFlyModule>(TEXT("CookOnTheFly"));
1393   Записывает в CookOnTheFlyServerConnection значение CookOnTheFlyModule.GetDefaultServerConnection()
1394   Если (CookOnTheFlyServerConnection)
1396     Вызывает CookOnTheFlyServerConnection->OnMessage().AddRaw(this, &FStorageServerPlatformFile::OnCookOnTheFlyMessage)
1397     Записывает в ServerProject значение CookOnTheFlyServerConnection->GetZenProjectName()
1398     Записывает в ServerPlatform значение CookOnTheFlyServerConnection->GetPlatformName()
1401 Вызывает Connection.Reset(new FStorageServerConnection())
1402 Если (Connection->Initialize(HostAddrs, HostPort, MakeBaseURI(), AuthHeaders))
1404   Ветка препроцессора — #if WITH_STORAGE_SERVER_STARTUP_FILE_CACHE
1405     Вызывает GStorageServerEngineStartupPrecache.Reset( new FStorageServerEngineStartupPrecache(*Connection.Get()) )
1406     Вызывает FCoreDelegates::OnFEngineLoopInitComplete.AddLambda( []() { GStorageServerEngineStartupPrecache.Reset(); })
1412   Если (SendGetFileListMessage())
1414     Если (bAllowPackageIo)
1416       Объявляет — FIoDispatcher& IoDispatcher = FIoDispatcher::Get();
1417       Объявляет — TSharedRef<FStorageServerIoDispatcherBackend> IoDispatcherBackend = MakeShared<FStorageServerIoDispatcherBackend>(*Connection.Get());
1418       Вызывает IoDispatcher.Mount(IoDispatcherBackend)
1419       Ветка препроцессора — #if WITH_COTF
1420         Если (CookOnTheFlyServerConnection)
1422           Вызывает FPackageStore::Get().Mount(MakeShared<FCookOnTheFlyPackageStoreBackend>(*CookOnTheFlyServerConnection.Get()))
1424         Фрагмент с неоднозначным синтаксисом — else
1427       Вызывает FPackageStore::Get().Mount(MakeShared<FStorageServerPackageStoreBackend>(*Connection.Get()))
1431   Иначе
1433     Объявляет — FStringView HostAddr = Connection->GetHostAddr();
1434     Вызывает UE_LOGF(LogStorageServerPlatformFile, Fatal, "Failed to get file list from Zen at '%.*ls'", HostAddr.Len(), HostAddr.GetData())
1437 Иначе
1437   Если (bAbortOnConnectionFailure)
1439     Если (!FApp::IsUnattended())
1441       Объявляет — FString FailedConnectionTitle = "Failed to connect";
1442       Объявляет — FString FailedConnectionText = FString::Printf(TEXT( "Network data streaming failed to connect to any of the following data sources:\n\n%s\n\n" "This can be due to the sources being offline, the Unreal Zen Storage process not currently running, " "invalid addresses, firewall blocking, or the sources being on a different network from this device.\n" "Please verify that your Unreal Zen Storage process is running using the ZenDashboard utility, " "and ue.projectstore file in the staged folder contains the valid IP address of the host PC in the \"remotehostnames\" section.\n" "If these issues can't be addressed, you can use an installed build without network data streaming by " "building with the '-pak' argument. This process will now exit."), *FString::Join(HostAddrs, TEXT("\n")));
1451       Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *FailedConnectionText, *FailedConnectionTitle)
1454     Вызывает UE_LOGF(LogStorageServerPlatformFile, Error, "Failed to initialize connection to any of [ %ls ]", *FString::Join(HostAddrs, TEXT(", ")))
1456     Вызывает Connection.Reset()
1457     Вызывает FPlatformMisc::RequestExit(true)
1459   Иначе
1463     Вызывает UE_LOGF(LogStorageServerPlatformFile, Display, "Failed to initialize connection to any of [ %ls ]", *FString::Join(HostAddrs, TEXT(", ")))
1465     Вызывает Connection.Reset()
```

<a id="sym-1577341"></a>

## FStorageServerPlatformFile::InitializeConnection::__anonb6e53f9e0402

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1407 · function

```
FStorageServerPlatformFile::InitializeConnection::__anonb6e53f9e0402()
```

Лямбда AST · строки 1407–1409

```
1406 Захват лямбды — []
1408 Вызывает GStorageServerEngineStartupPrecache.Reset()
```

<a id="sym-1577342"></a>

## FStorageServerPlatformFile::UpdateFileList

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1469 · function

```
void FStorageServerPlatformFile::UpdateFileList()
```

AST · строки 1469–1482

```
1471 Если (!Connection)
1473   Завершает вызов без значения
1476 Вызывает ServerToc.Clear()
1477 Если (!SendGetFileListMessage())
1479   Объявляет — FStringView HostAddr = Connection->GetHostAddr();
1480   Вызывает UE_LOGF(LogStorageServerPlatformFile, Fatal, "Failed to get file list from Zen at '%.*ls'", HostAddr.Len(), HostAddr.GetData())
```

<a id="sym-1577343"></a>

## FStorageServerPlatformFile::CreatePackageStoreBackend

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1484 · function

```
TSharedPtr<IPackageStoreBackend> FStorageServerPlatformFile::CreatePackageStoreBackend() const
```

AST с фрагментами · строки 1484–1496

```
1486 Ветка препроцессора — #if WITH_COTF
1487   Если (CookOnTheFlyServerConnection)
1489     Возвращает MakeShared<FCookOnTheFlyPackageStoreBackend>(*CookOnTheFlyServerConnection.Get())
1491   Фрагмент с неоднозначным синтаксисом — else
1494 Возвращает MakeShared<FStorageServerPackageStoreBackend>(*Connection.Get())
```

<a id="sym-1577344"></a>

## FStorageServerPlatformFile::CreateIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1498 · function

```
TSharedPtr<IIoDispatcherBackend> FStorageServerPlatformFile::CreateIoDispatcherBackend() const
```

AST · строки 1498–1501

```
1500 Возвращает MakeShared<FStorageServerIoDispatcherBackend>(*Connection.Get())
```

<a id="sym-1577345"></a>

## FStorageServerPlatformFile::FileExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1503 · function

```
bool FStorageServerPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 1503–1512

```
1505 Объявляет — TStringBuilder<1024> StorageServerFilename;
1506 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1508   Возвращает true
1511 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->FileExists(Filename) : false
```

<a id="sym-1577346"></a>

## FStorageServerPlatformFile::GetTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1514 · function

```
FDateTime FStorageServerPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 1514–1525

```
1516 Объявляет — TStringBuilder<1024> StorageServerFilename;
1517 Если (MakeStorageServerPath(Filename, StorageServerFilename))
1519   Если (ServerToc.FileExists(*StorageServerFilename))
1521     Возвращает IsAssumedImmutableTimeStampFilename(*StorageServerFilename) ? GAssumedImmutableTimeStamp : FDateTime::Now()
1524 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->GetTimeStamp(Filename) : FDateTime::MinValue()
```

<a id="sym-1577347"></a>

## FStorageServerPlatformFile::GetAccessTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1527 · function

```
FDateTime FStorageServerPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 1527–1538

```
1529 Объявляет — TStringBuilder<1024> StorageServerFilename;
1530 Если (MakeStorageServerPath(Filename, StorageServerFilename))
1532   Если (ServerToc.FileExists(*StorageServerFilename))
1534     Возвращает IsAssumedImmutableTimeStampFilename(*StorageServerFilename) ? GAssumedImmutableTimeStamp : FDateTime::Now()
1537 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->GetAccessTimeStamp(Filename) : FDateTime::MinValue()
```

<a id="sym-1577348"></a>

## FStorageServerPlatformFile::FileSize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1540 · function

```
int64 FStorageServerPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 1540–1552

```
1542 Объявляет — TStringBuilder<1024> StorageServerFilename;
1543 Если (MakeStorageServerPath(Filename, StorageServerFilename))
1545   Объявляет — int64 FileSize = ServerToc.GetFileSize(*StorageServerFilename);
1546   Если (FileSize > STORAGE_SERVER_FILE_UNKOWN_SIZE)
1548     Возвращает FileSize
1551 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->FileSize(Filename) : STORAGE_SERVER_FILE_UNKOWN_SIZE
```

<a id="sym-1577349"></a>

## FStorageServerPlatformFile::IsReadOnly

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1554 · function

```
bool FStorageServerPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 1554–1562

```
1556 Объявляет — TStringBuilder<1024> StorageServerFilename;
1557 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1559   Возвращает true
1561 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->IsReadOnly(Filename) : false
```

<a id="sym-1577350"></a>

## FStorageServerPlatformFile::GetStatData

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1564 · function

```
FFileStatData FStorageServerPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 1564–1597

```
1566 Объявляет — TStringBuilder<1024> StorageServerFilenameOrDirectory;
1567 Если (MakeStorageServerPath(FilenameOrDirectory, StorageServerFilenameOrDirectory))
1569   Объявляет — int64 FileSize = ServerToc.GetFileSize(*StorageServerFilenameOrDirectory);
1570   Если (FileSize > STORAGE_SERVER_FILE_UNKOWN_SIZE)
1572     Возвращает FFileStatData( FDateTime::Now(), FDateTime::Now(), FDateTime::Now(), FileSize, false, true)
1580   Иначе
1580     Если (ServerToc.DirectoryExists(*StorageServerFilenameOrDirectory))
1582       Возвращает FFileStatData( FDateTime::MinValue(), FDateTime::MinValue(), FDateTime::MinValue(), 0, true, true)
1591 Объявляет — FFileStatData FileStatData;
1592 Если (LowerLevel && IsNonServerFilenameAllowed(FilenameOrDirectory))
1594   Записывает в FileStatData значение LowerLevel->GetStatData(FilenameOrDirectory)
1596 Возвращает FileStatData
```

<a id="sym-1577351"></a>

## FStorageServerPlatformFile::InternalOpenFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1599 · function

```
IFileHandle * FStorageServerPlatformFile::InternalOpenFile(const FIoChunkId & FileChunkId,int64 RawSize,const TCHAR * LocalFilename)
```

AST · строки 1599–1605

```
1601 Объявляет — IFileHandle* FileHandle = new FStorageServerFileHandle(*this, FileChunkId, RawSize, LocalFilename);
1602 Объявляет — IWrappedFileHandle* FileDecompressor = CreateCompressedPlatformFileHandle(FileHandle);
1604 Возвращает FileDecompressor ? FileDecompressor : FileHandle
```

<a id="sym-1577352"></a>

## FStorageServerPlatformFile::OpenRead

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1607 · function

```
IFileHandle * FStorageServerPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 1607–1632

```
1609 Объявляет — TStringBuilder<1024> StorageServerFilename;
1612 Если (GPreferLocalForNonAssets && LowerLevel && IsNonServerFilenameAllowed(Filename))
1614   Объявляет — IFileHandle* Handle = LowerLevel->OpenRead(Filename, bAllowWrite);
1615   Если (Handle != nullptr)
1617     Возвращает Handle
1621 Если (MakeStorageServerPath(Filename, StorageServerFilename))
1623   Объявляет — FIoChunkId FileChunkId;
1624   Объявляет — int64 RawSize = STORAGE_SERVER_FILE_UNKOWN_SIZE;
1625   Если (ServerToc.GetFileData(*StorageServerFilename, FileChunkId, RawSize))
1627     Возвращает InternalOpenFile(FileChunkId, RawSize, Filename)
1631 Возвращает (!GPreferLocalForNonAssets && LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->OpenRead(Filename, bAllowWrite) : nullptr
```

<a id="sym-1577353"></a>

## FUniqueDirectoryStatVisitor::FUniqueDirectoryStatVisitor

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1649 · function

```
FUniqueDirectoryStatVisitor::FUniqueDirectoryStatVisitor(FStorageServerPlatformFile * InPlatformFile,ParentVisitorClass & InVisitor)
```

AST · строки 1649–1654

```
1650 Инициализирует — : RealVisitor(InVisitor) , LowerLevel(InPlatformFile->GetLowerLevel()) , ServerPlatformFile(*InPlatformFile)
1653 Пустое тело функции.
```

<a id="sym-1577354"></a>

## FUniqueDirectoryStatVisitor::ShouldVisitLeafPathname

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1656 · function

```
bool FUniqueDirectoryStatVisitor::ShouldVisitLeafPathname(FStringView LeafPathname)
```

Возвращает результат RealVisitor.ShouldVisitLeafPathname с аргументами LeafPathname. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1656–1659

```
1658 Возвращает RealVisitor.ShouldVisitLeafPathname(LeafPathname)
```

<a id="sym-1577355"></a>

## FUniqueDirectoryStatVisitor::Visit

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1661 · function

```
bool FUniqueDirectoryStatVisitor::Visit(const TCHAR * FilenameOrDirectory,DataType StatData)
```

AST · строки 1661–1678

```
1666 Если (GPreferLocalForNonAssets)
1668   Объявляет — FString FileStr = FPaths::ConvertRelativePathToFull(FilenameOrDirectory);
1670   Если (AlreadyVisited.Contains(FileStr))
1672     Возвращает true
1674   Вызывает AlreadyVisited.Add(FileStr)
1676 Записывает в bKeepIterating значение bKeepIterating && RealVisitor.Visit(FilenameOrDirectory, StatData)
1677 Возвращает bKeepIterating
```

<a id="sym-1577356"></a>

## FUniqueDirectoryStatVisitor::PerformMergedIteration

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1680 · function

```
bool FUniqueDirectoryStatVisitor::PerformMergedIteration(const TCHAR * Directory,TFunctionRef<bool (const TCHAR * Directory,ParentVisitorClass & Visitor)> LowLevelOperation,TFunctionRef<bool (const TCHAR * Directory,ParentVisitorClass & Visitor)> RemoteOperation)
```

AST · строки 1680–1724

```
1686 Объявляет — bool bLocalDirectoryExists = false;
1687 Объявляет — bool bRemoteDirectoryExists = false;
1688 Если (GPreferLocalForNonAssets)
1690   Объявляет — bool bExistsAndKeepIterating = LowLevelOperation(Directory, *this);
1691   Если (!bKeepIterating)
1693     Возвращает false
1695   Записывает в bLocalDirectoryExists значение bExistsAndKeepIterating
1699 Объявляет — TStringBuilder<1024> StorageServerDirectory;
1700 Объявляет — bool bShouldContinue = true;
1701 Объявляет — bool bIterateOnServer = ServerPlatformFile.MakeStorageServerPath(Directory, StorageServerDirectory) && ServerPlatformFile.ServerToc.DirectoryExists(*StorageServerDirectory);
1702 Если (bIterateOnServer)
1704   Объявляет — bool bExistsAndKeepIterating = RemoteOperation(*StorageServerDirectory, *this);
1705   Если (!bKeepIterating)
1707     Возвращает false
1709   Записывает в bRemoteDirectoryExists значение bExistsAndKeepIterating
1713 Если (!GPreferLocalForNonAssets)
1715   Объявляет — bool bExistsAndKeepIterating = LowLevelOperation(Directory, *this);
1716   Если (!bKeepIterating)
1718     Возвращает false
1720   Записывает в bLocalDirectoryExists значение bExistsAndKeepIterating
1723 Возвращает bKeepIterating && (bLocalDirectoryExists || bRemoteDirectoryExists)
```

<a id="sym-1577357"></a>

## FStorageServerPlatformFile::IterateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1729 · function

```
bool FStorageServerPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 1729–1751

```
1731 Объявляет — FUniqueDirectoryStatVisitor<FDirectoryVisitor, bool> MergedVisitor(this, Visitor);
1733 Возвращает MergedVisitor.PerformMergedIteration(Directory, [this](const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor) { return LowerLevel ? LowerLevel->IterateDirectory(Directory, InMergedVisitor) : false; }, [this](const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor) { return ServerToc.IterateDirectory(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath); check(bConverted); const bool bDirectory = !FileChunkId.IsValid(); return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory); }); } )
```

<a id="sym-1577358"></a>

## FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0502

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1735 · function

```
FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0502(const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor)
```

Лямбда AST · строки 1735–1737

```
1734 Захват лямбды — [this]
1736 Возвращает LowerLevel ? LowerLevel->IterateDirectory(Directory, InMergedVisitor) : false
```

<a id="sym-1577359"></a>

## FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0602

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1739 · function

```
FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0602(const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor)
```

Лямбда AST · строки 1739–1749

```
1738 Захват лямбды — [this]
1740 Возвращает ServerToc.IterateDirectory(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath); check(bConverted); const bool bDirectory = !FileChunkId.IsValid(); return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory); })
```

<a id="sym-1577360"></a>

## FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0602::__anonb6e53f9e0702

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1742 · function

```
FStorageServerPlatformFile::IterateDirectory::__anonb6e53f9e0602::__anonb6e53f9e0702(const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize)
```

Лямбда AST · строки 1742–1748

```
1740 Захват лямбды — [this, &InMergedVisitor]
1743 Объявляет — TStringBuilder<1024> LocalPath;
1744 Объявляет — bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath);
1745 Вызывает check(bConverted)
1746 Объявляет — const bool bDirectory = !FileChunkId.IsValid();
1747 Возвращает InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory)
```

<a id="sym-1577361"></a>

## FStorageServerPlatformFile::IterateDirectoryRecursively

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1753 · function

```
bool FStorageServerPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 1753–1775

```
1755 Объявляет — FUniqueDirectoryStatVisitor<FDirectoryVisitor, bool> MergedVisitor(this, Visitor);
1757 Возвращает MergedVisitor.PerformMergedIteration(Directory, [this](const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor) { return LowerLevel ? LowerLevel->IterateDirectoryRecursively(Directory, InMergedVisitor) : false; }, [this](const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor) { return ServerToc.IterateDirectoryRecursively(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath); check(bConverted); const bool bDirectory = !FileChunkId.IsValid(); return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory); }); } )
```

<a id="sym-1577362"></a>

## FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0802

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1759 · function

```
FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0802(const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor)
```

Лямбда AST · строки 1759–1761

```
1758 Захват лямбды — [this]
1760 Возвращает LowerLevel ? LowerLevel->IterateDirectoryRecursively(Directory, InMergedVisitor) : false
```

<a id="sym-1577363"></a>

## FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0902

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1763 · function

```
FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0902(const TCHAR* Directory, FDirectoryVisitor& InMergedVisitor)
```

Лямбда AST · строки 1763–1773

```
1762 Захват лямбды — [this]
1764 Возвращает ServerToc.IterateDirectoryRecursively(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath); check(bConverted); const bool bDirectory = !FileChunkId.IsValid(); return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory); })
```

<a id="sym-1577364"></a>

## FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0902::__anonb6e53f9e0a02

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1766 · function

```
FStorageServerPlatformFile::IterateDirectoryRecursively::__anonb6e53f9e0902::__anonb6e53f9e0a02(const FIoChunkId& FileChunkId, const TCHAR* FilenameOrDirectory, int64 RawSize)
```

Лямбда AST · строки 1766–1772

```
1764 Захват лямбды — [this, &InMergedVisitor]
1767 Объявляет — TStringBuilder<1024> LocalPath;
1768 Объявляет — bool bConverted = MakeLocalPath(FilenameOrDirectory, LocalPath);
1769 Вызывает check(bConverted)
1770 Объявляет — const bool bDirectory = !FileChunkId.IsValid();
1771 Возвращает InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, bDirectory)
```

<a id="sym-1577365"></a>

## FStorageServerPlatformFile::IterateDirectoryStat

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1777 · function

```
bool FStorageServerPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

AST · строки 1777–1820

```
1779 Объявляет — FUniqueDirectoryStatVisitor<FDirectoryStatVisitor, const FFileStatData&> MergedVisitor(this, Visitor);
1781 Возвращает MergedVisitor.PerformMergedIteration(Directory, [this](const TCHAR* Directory, FDirectoryStatVisitor& InMergedVisitor) { return LowerLevel ? LowerLevel->IterateDirectoryStat(Directory, InMergedVisitor) : false; }, [this](const TCHAR* Directory, FDirectoryStatVisitor& InMergedVisitor) { return ServerToc.IterateDirectory(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* ServerFilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(ServerFilenameOrDirectory, LocalPath); check(bConverted); FFileStatData FileStatData; if (FileChunkId.IsValid()) { FileStatData = FFileStatData( FDateTime::Now(), FDateTime::Now(), FDateTime::Now(), RawSize, false, true); check(FileStatData.bIsValid); } else { FileStatData = FFileStatData( FDateTime::MinValue(), FDateTime::MinValue(), FDateTime::MinValue(), 0, true, true); } return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, FileStatData); }); } )
```

<a id="sym-1577366"></a>

## FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0b02

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1783 · function

```
FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0b02(const TCHAR* Directory, FDirectoryStatVisitor& InMergedVisitor)
```

Лямбда AST · строки 1783–1785

```
1782 Захват лямбды — [this]
1784 Возвращает LowerLevel ? LowerLevel->IterateDirectoryStat(Directory, InMergedVisitor) : false
```

<a id="sym-1577367"></a>

## FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0c02

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1787 · function

```
FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0c02(const TCHAR* Directory, FDirectoryStatVisitor& InMergedVisitor)
```

Лямбда AST · строки 1787–1818

```
1786 Захват лямбды — [this]
1788 Возвращает ServerToc.IterateDirectory(Directory, [this, &InMergedVisitor] (const FIoChunkId& FileChunkId, const TCHAR* ServerFilenameOrDirectory, int64 RawSize) { TStringBuilder<1024> LocalPath; bool bConverted = MakeLocalPath(ServerFilenameOrDirectory, LocalPath); check(bConverted); FFileStatData FileStatData; if (FileChunkId.IsValid()) { FileStatData = FFileStatData( FDateTime::Now(), FDateTime::Now(), FDateTime::Now(), RawSize, false, true); check(FileStatData.bIsValid); } else { FileStatData = FFileStatData( FDateTime::MinValue(), FDateTime::MinValue(), FDateTime::MinValue(), 0, true, true); } return InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, FileStatData); })
```

<a id="sym-1577368"></a>

## FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0c02::__anonb6e53f9e0d02

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1790 · function

```
FStorageServerPlatformFile::IterateDirectoryStat::__anonb6e53f9e0c02::__anonb6e53f9e0d02(const FIoChunkId& FileChunkId, const TCHAR* ServerFilenameOrDirectory, int64 RawSize)
```

Лямбда AST · строки 1790–1817

```
1788 Захват лямбды — [this, &InMergedVisitor]
1791 Объявляет — TStringBuilder<1024> LocalPath;
1792 Объявляет — bool bConverted = MakeLocalPath(ServerFilenameOrDirectory, LocalPath);
1793 Вызывает check(bConverted)
1794 Объявляет — FFileStatData FileStatData;
1795 Если (FileChunkId.IsValid())
1797   Записывает в FileStatData значение FFileStatData( FDateTime::Now(), FDateTime::Now(), FDateTime::Now(), RawSize, false, true)
1804   Вызывает check(FileStatData.bIsValid)
1806 Иначе
1808   Записывает в FileStatData значение FFileStatData( FDateTime::MinValue(), FDateTime::MinValue(), FDateTime::MinValue(), 0, true, true)
1816 Возвращает InMergedVisitor.CallShouldVisitAndVisit(*LocalPath, FileStatData)
```

<a id="sym-1577369"></a>

## FStorageServerPlatformFile::OpenMappedEx

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1822 · function

```
FOpenMappedResult FStorageServerPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1822–1829

```
1824 Если (LowerLevel && IsNonServerFilenameAllowed(Filename))
1826   Возвращает LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize)
1828 Возвращает MakeError(FString::Printf(TEXT("Can't open mapped file '%s'"), Filename))
```

<a id="sym-1577370"></a>

## FStorageServerPlatformFile::OpenMappedEx2

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1831 · function

```
FOpenMappedResult FStorageServerPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1831–1838

```
1833 Если (LowerLevel && IsNonServerFilenameAllowed(Filename))
1835   Возвращает LowerLevel->OpenMappedEx2(Filename, OpenOptions, MaximumSize)
1837 Возвращает MakeError(FString::Printf(TEXT("Can't open mapped file '%s'"), Filename))
```

<a id="sym-1577371"></a>

## FStorageServerPlatformFile::DirectoryExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1840 · function

```
bool FStorageServerPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 1840–1848

```
1842 Объявляет — TStringBuilder<1024> StorageServerDirectory;
1843 Если (MakeStorageServerPath(Directory, StorageServerDirectory) && ServerToc.DirectoryExists(*StorageServerDirectory))
1845   Возвращает true
1847 Возвращает LowerLevel && LowerLevel->DirectoryExists(Directory)
```

<a id="sym-1577372"></a>

## FStorageServerPlatformFile::GetFilenameOnDisk

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1850 · function

```
FString FStorageServerPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 1850–1859

```
1852 Объявляет — TStringBuilder<1024> StorageServerFilename;
1853 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1855   Вызывает UE_LOGF(LogStorageServerPlatformFile, Warning, "Attempting to get disk filename of remote file '%ls'", Filename)
1856   Возвращает Filename
1858 Возвращает (LowerLevel && IsNonServerFilenameAllowed(Filename)) ? LowerLevel->GetFilenameOnDisk(Filename) : Filename
```

<a id="sym-1577373"></a>

## FStorageServerPlatformFile::DeleteFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1861 · function

```
bool FStorageServerPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 1861–1875

```
1864 Если (GPreferLocalForNonAssets && LowerLevel && LowerLevel->DeleteFile(Filename))
1866   Возвращает true
1869 Объявляет — TStringBuilder<1024> StorageServerFilename;
1870 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1872   Возвращает false
1874 Возвращает LowerLevel && LowerLevel->DeleteFile(Filename)
```

<a id="sym-1577374"></a>

## FStorageServerPlatformFile::MoveFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1877 · function

```
bool FStorageServerPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 1877–1933

```
1879 Если (!LowerLevel)
1881   Возвращает false
1884 Если (GPreferLocalForNonAssets && LowerLevel->MoveFile(To, From))
1886   Возвращает true
1889 Объявляет — TStringBuilder<1024> StorageServerTo;
1890 Если (MakeStorageServerPath(To, StorageServerTo) && ServerToc.FileExists(*StorageServerTo))
1892   Возвращает false
1894 Объявляет — TStringBuilder<1024> StorageServerFrom;
1895 Если (MakeStorageServerPath(From, StorageServerFrom))
1897   Объявляет — FIoChunkId FromFileChunkId;
1898   Объявляет — int64 FromFileRawSize = STORAGE_SERVER_FILE_UNKOWN_SIZE;
1899   Если (ServerToc.GetFileData(*StorageServerFrom, FromFileChunkId, FromFileRawSize))
1901     Объявляет — TUniquePtr<IFileHandle> ToFile(LowerLevel->OpenWrite(To, false, false));
1902     Если (!ToFile)
1904       Возвращает false
1907     Объявляет — TUniquePtr<IFileHandle> FromFile(InternalOpenFile(FromFileChunkId, FromFileRawSize, *StorageServerFrom));
1908     Если (!FromFile)
1910       Возвращает false
1912     Объявляет — const int64 BufferSize = 64 << 10;
1913     Объявляет — TArray<uint8> Buffer;
1914     Вызывает Buffer.SetNum(BufferSize)
1915     Объявляет — int64 BytesLeft = FromFile->Size();
1916     Цикл с условием — while (BytesLeft)
1918       Объявляет — int64 BytesToWrite = FMath::Min(BufferSize, BytesLeft);
1919       Если (!FromFile->Read(Buffer.GetData(), BytesToWrite))
1921         Возвращает false
1923       Если (!ToFile->Write(Buffer.GetData(), BytesToWrite))
1925         Возвращает false
1927       Обновляет BytesLeft операцией -= с BytesToWrite
1929     Возвращает true
1932 Возвращает LowerLevel->MoveFile(To, From)
```

<a id="sym-1577375"></a>

## FStorageServerPlatformFile::SetReadOnly

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1935 · function

```
bool FStorageServerPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 1935–1943

```
1937 Объявляет — TStringBuilder<1024> StorageServerFilename;
1938 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1940   Возвращает bNewReadOnlyValue
1942 Возвращает LowerLevel && LowerLevel->SetReadOnly(Filename, bNewReadOnlyValue)
```

<a id="sym-1577376"></a>

## FStorageServerPlatformFile::SetTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1945 · function

```
void FStorageServerPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 1945–1956

```
1947 Объявляет — TStringBuilder<1024> StorageServerFilename;
1948 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1950   Завершает вызов без значения
1952 Если (LowerLevel)
1954   Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1577377"></a>

## FStorageServerPlatformFile::OpenWrite

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1958 · function

```
IFileHandle * FStorageServerPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 1958–1970

```
1960 Объявляет — TStringBuilder<1024> StorageServerFilename;
1961 Если (MakeStorageServerPath(Filename, StorageServerFilename) && ServerToc.FileExists(*StorageServerFilename))
1963   Возвращает nullptr
1965 Если (LowerLevel)
1967   Возвращает LowerLevel->OpenWrite(Filename, bAppend, bAllowRead)
1969 Возвращает nullptr
```

<a id="sym-1577378"></a>

## FStorageServerPlatformFile::CreateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1972 · function

```
bool FStorageServerPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 1972–1980

```
1974 Объявляет — TStringBuilder<1024> StorageServerDirectory;
1975 Если (MakeStorageServerPath(Directory, StorageServerDirectory) && ServerToc.DirectoryExists(*StorageServerDirectory))
1977   Возвращает true
1979 Возвращает LowerLevel && LowerLevel->CreateDirectory(Directory)
```

<a id="sym-1577379"></a>

## FStorageServerPlatformFile::DeleteDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1982 · function

```
bool FStorageServerPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 1982–1990

```
1984 Объявляет — TStringBuilder<1024> StorageServerDirectory;
1985 Если (MakeStorageServerPath(Directory, StorageServerDirectory) && ServerToc.DirectoryExists(*StorageServerDirectory))
1987   Возвращает false
1989 Возвращает LowerLevel && LowerLevel->DeleteDirectory(Directory)
```

<a id="sym-1577380"></a>

## FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 1992 · function

```
FString FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 1992–2041

```
1994 Ветка препроцессора — #if PLATFORM_DESKTOP && (UE_GAME || UE_SERVER)
1995   Объявляет — TStringBuilder<1024> Result;
2005   Объявляет — static FString* CookedDir = nullptr;
2006   Если (CookedDir == nullptr)
2008     Объявляет — static FString Inner;
2009     Записывает в CookedDir значение &Inner
2011     Операция — Result << *FPaths::ProjectDir()
2012     Операция — Result << TEXT("Saved/Cooked/")
2013     Операция — Result << FPlatformProperties::PlatformName()
2014     Операция — Result << TEXT("/")
2015     Записывает в Inner значение Result.ToString()
2017   Иначе
2019     Операция — Result << *(*CookedDir)
2022   Объявляет — const TCHAR* DotSlashSkip = Filename;
2023   Цикл — for (; *DotSlashSkip == '.' || *DotSlashSkip == '/'; ++DotSlashSkip)
2023     Операция — ;
2025   Если (PTRINT(DotSlashSkip - Filename) == 9)
2027     Операция — Result << DotSlashSkip
2028     Если (LowerLevel && LowerLevel->FileExists(Result.ToString()))
2030       Возвращает FString::ConstructFromPtrSize(Result.GetData(), Result.Len())
2035 Если (LowerLevel)
2037   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForRead(Filename)
2040 Возвращает IStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForRead(Filename)
```

<a id="sym-1577381"></a>

## FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2043 · function

```
FString FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 2043–2051

```
2045 Если (LowerLevel)
2047   Возвращает LowerLevel->ConvertToAbsolutePathForExternalAppForWrite(Filename)
2050 Возвращает IStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(Filename)
```

<a id="sym-1577382"></a>

## FStorageServerPlatformFile::IsNonServerFilenameAllowed

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2053 · function

```
bool FStorageServerPlatformFile::IsNonServerFilenameAllowed(FStringView InFilename)
```

AST с фрагментами · строки 2053–2085

```
2055 Объявляет — bool bAllowed = true;
2057 Ветка препроцессора — #if EXCLUDE_NONSERVER_UE_EXTENSIONS
2058   Если (!HostAddrs.IsEmpty() && (LowerLevel == &IPlatformFile::GetPlatformPhysical()))
2060     Объявляет — bool bRelative = FPathViews::IsRelativePath(InFilename);
2062     Если (bRelative)
2064       Объявляет — FName Ext = FName(FPathViews::GetExtension(InFilename));
2065       Записывает в bAllowed значение !ExcludedNonServerExtensions.Contains(Ext)
2066       Если (!bAllowed)
2071         Если (IsFileInDynamicPath(FString(InFilename)))
2073           Записывает в bAllowed значение true
2077       Вызывает UE_CLOGF(!bAllowed, LogStorageServerPlatformFile, VeryVerbose, "Access to file '%.*ls' is limited to server contents due to file extension being listed in ExcludedNonServerExtensions.", InFilename.Len(), InFilename.GetData())
2084 Возвращает bAllowed
```

<a id="sym-1577383"></a>

## FStorageServerPlatformFile::IsAssumedImmutableTimeStampFilename

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2087 · function

```
bool FStorageServerPlatformFile::IsAssumedImmutableTimeStampFilename(FStringView InFilename) const
```

AST · строки 2087–2091

```
2089 Объявляет — FName Ext = FName(FPathViews::GetExtension(InFilename));
2090 Возвращает AssumedImmutableTimeStampExtensions.Contains(Ext)
```

<a id="sym-1577384"></a>

## FStorageServerPlatformFile::IsEngineStartupPrecachableFilename

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2093 · function

```
bool FStorageServerPlatformFile::IsEngineStartupPrecachableFilename(FStringView InFilename) const
```

AST · строки 2093–2097

```
2095 Объявляет — FName Ext = FName(FPathViews::GetExtension(InFilename));
2096 Возвращает EngineStartupPrecacheExtensions.Contains(Ext)
```

<a id="sym-1577385"></a>

## FStorageServerPlatformFile::MakeStorageServerPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2099 · function

```
bool FStorageServerPlatformFile::MakeStorageServerPath(const TCHAR * LocalFilenameOrDirectory,FStringBuilderBase & OutPath) const
```

AST · строки 2099–2144

```
2101 Объявляет — FStringView LocalEngineDirView(FPlatformMisc::EngineDir());
2102 Объявляет — FStringView LocalProjectDirView(FPlatformMisc::ProjectDir());
2103 Объявляет — FStringView LocalFilenameOrDirectoryView(LocalFilenameOrDirectory);
2104 Объявляет — bool bValid = false;
2106 Если (LocalFilenameOrDirectoryView.StartsWith(LocalEngineDirView, ESearchCase::IgnoreCase))
2108   Вызывает OutPath.Append(ServerEngineDirView)
2109   Вызывает OutPath.Append(LocalFilenameOrDirectoryView.RightChop(LocalEngineDirView.Len()))
2110   Записывает в bValid значение true
2112 Иначе
2112   Если (LocalFilenameOrDirectoryView.StartsWith(LocalProjectDirView, ESearchCase::IgnoreCase))
2114     Вызывает OutPath.Append(ServerProjectDirView)
2115     Вызывает OutPath.Append(LocalFilenameOrDirectoryView.RightChop(LocalProjectDirView.Len()))
2116     Записывает в bValid значение true
2118   Иначе
2120     Объявляет — TStringBuilder<128> AbsPathBuilder;
2121     Вызывает FPathViews::ToAbsolutePath(LocalFilenameOrDirectoryView, AbsPathBuilder)
2122     Объявляет — FStringView RelativePath;
2123     Если (FPathViews::TryMakeChildPathRelativeTo(AbsPathBuilder, AbsProjectDir, RelativePath))
2125       Вызывает OutPath.Append(ServerProjectDirView)
2126       Вызывает OutPath.Append(RelativePath)
2127       Записывает в bValid значение true
2129     Иначе
2129       Если (FPathViews::TryMakeChildPathRelativeTo(AbsPathBuilder, AbsEngineDir, RelativePath))
2131         Вызывает OutPath.Append(ServerEngineDirView)
2132         Вызывает OutPath.Append(RelativePath)
2133         Записывает в bValid значение true
2137 Если (bValid)
2139   Вызывает Algo::Replace(MakeArrayView(OutPath), '\\', '/')
2140   Вызывает OutPath.RemoveSuffix(LocalFilenameOrDirectoryView.EndsWith('/') ? 1 : 0)
2143 Возвращает bValid
```

<a id="sym-1577386"></a>

## FStorageServerPlatformFile::MakeLocalPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2146 · function

```
bool FStorageServerPlatformFile::MakeLocalPath(const TCHAR * ServerFilenameOrDirectory,FStringBuilderBase & OutPath) const
```

AST · строки 2146–2162

```
2148 Объявляет — FStringView ServerFilenameOrDirectoryView(ServerFilenameOrDirectory);
2149 Если (ServerFilenameOrDirectoryView.StartsWith(ServerEngineDirView, ESearchCase::IgnoreCase))
2151   Вызывает OutPath.Append(FPlatformMisc::EngineDir())
2152   Вызывает OutPath.Append(ServerFilenameOrDirectoryView.RightChop(ServerEngineDirView.Len()))
2153   Возвращает true
2155 Иначе
2155   Если (ServerFilenameOrDirectoryView.StartsWith(ServerProjectDirView, ESearchCase::IgnoreCase))
2157     Вызывает OutPath.Append(FPlatformMisc::ProjectDir())
2158     Вызывает OutPath.Append(ServerFilenameOrDirectoryView.RightChop(ServerProjectDirView.Len()))
2159     Возвращает true
2161 Возвращает false
```

<a id="sym-1577387"></a>

## FStorageServerPlatformFile::SendGetFileListMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2164 · function

```
bool FStorageServerPlatformFile::SendGetFileListMessage()
```

AST · строки 2164–2198

```
2166 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPlatformFileGetFileList)
2168 Вызывает Connection->FileManifestRequest([&](FIoChunkId Id, FStringView Path, int64 RawSize) { FString RemapPathFrom; FString* RemapPathToPtr = nullptr; TStringBuilder<1024> RemappedPath; if (RemapDirectoriesTree.TryFindClosestPath(Path, RemapPathFrom, &RemapPathToPtr)) { bool bTrimExtraSeparator = RemapPathFrom[RemapPathFrom.Len()-1] == TEXT('/'); RemappedPath.Append(*RemapPathToPtr); RemappedPath.Append(Path.RightChop(RemapPathFrom.Len() + (bTrimExtraSeparator ? 0 : 1))); Path = RemappedPath; } ServerToc.AddFile(Id, Path, RawSize); #if WITH_STORAGE_SERVER_STARTUP_FILE_CACHE if (RawSize > 0 && RawSize < FStorageServerEngineStartupPrecache::MaxFileSize && IsEngineStartupPrecachableFilename(Path) ) { const bool bHighPriority = Path.EndsWith(TEXT(".uproject")) || Path.EndsWith(TEXT("DataDrivenPlatformInfo.ini")); // special case: we know the .uproject and DDPI will be needed immediately after this GStorageServerEngineStartupPrecache->AddPrecachedFile(Id, RawSize, bHighPriority); } #endif })
2193 Ветка препроцессора — #if WITH_STORAGE_SERVER_STARTUP_FILE_CACHE
2194   Вызывает GStorageServerEngineStartupPrecache->Finalize()
2197 Возвращает true
```

<a id="sym-1577388"></a>

## FStorageServerPlatformFile::SendGetFileListMessage::__anonb6e53f9e0e02

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2169 · function

```
FStorageServerPlatformFile::SendGetFileListMessage::__anonb6e53f9e0e02(FIoChunkId Id, FStringView Path, int64 RawSize)
```

Лямбда AST · строки 2169–2191

```
2168 Захват лямбды — [&]
2170 Объявляет — FString RemapPathFrom;
2171 Объявляет — FString* RemapPathToPtr = nullptr;
2172 Объявляет — TStringBuilder<1024> RemappedPath;
2173 Если (RemapDirectoriesTree.TryFindClosestPath(Path, RemapPathFrom, &RemapPathToPtr))
2175   Объявляет — bool bTrimExtraSeparator = RemapPathFrom[RemapPathFrom.Len()-1] == TEXT('/');
2177   Вызывает RemappedPath.Append(*RemapPathToPtr)
2178   Вызывает RemappedPath.Append(Path.RightChop(RemapPathFrom.Len() + (bTrimExtraSeparator ? 0 : 1)))
2179   Записывает в Path значение RemappedPath
2182 Вызывает ServerToc.AddFile(Id, Path, RawSize)
2184 Ветка препроцессора — #if WITH_STORAGE_SERVER_STARTUP_FILE_CACHE
2185   Если (RawSize > 0 && RawSize < FStorageServerEngineStartupPrecache::MaxFileSize && IsEngineStartupPrecachableFilename(Path) )
2187     Объявляет — const bool bHighPriority = Path.EndsWith(TEXT(".uproject")) || Path.EndsWith(TEXT("DataDrivenPlatformInfo.ini"));
2188     Вызывает GStorageServerEngineStartupPrecache->AddPrecachedFile(Id, RawSize, bHighPriority)
```

<a id="sym-1577389"></a>

## FStorageServerPlatformFile::SendGetStatDataMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2200 · function

```
FFileStatData FStorageServerPlatformFile::SendGetStatDataMessage(const FIoChunkId & FileChunkId)
```

AST · строки 2200–2214

```
2202 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPlatformFileGetStatData)
2203 Объявляет — const int64 FileSize = Connection->ChunkSizeRequest(FileChunkId);
2204 Если (FileSize < 0)
2206   Возвращает FFileStatData()
2209 Объявляет — FDateTime CreationTime = FDateTime::Now();
2210 Объявляет — FDateTime AccessTime = FDateTime::Now();
2211 Объявляет — FDateTime ModificationTime = FDateTime::Now();
2213 Возвращает FFileStatData(CreationTime, AccessTime, ModificationTime, FileSize, false, true)
```

<a id="sym-1577390"></a>

## FStorageServerPlatformFile::SendReadMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2216 · function

```
int64 FStorageServerPlatformFile::SendReadMessage(uint8 * Destination,const FIoChunkId & FileChunkId,int64 Offset,int64 BytesToRead)
```

AST · строки 2216–2221

```
2218 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(StorageServerPlatformFileRead)
2219 Объявляет — TIoStatusOr<FIoBuffer> Result = Connection->ReadChunkRequest(FileChunkId, Offset, BytesToRead, FIoBuffer(FIoBuffer::Wrap, Destination, BytesToRead), false);
2220 Возвращает Result.IsOk() ? Result.ValueOrDie().GetSize() : 0
```

<a id="sym-1577391"></a>

## FStorageServerPlatformFile::SendMessageToServer

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2223 · function

```
bool FStorageServerPlatformFile::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

AST · строки 2223–2249

```
2225 Ветка препроцессора — #if WITH_COTF
2226   Если (!CookOnTheFlyServerConnection->IsConnected())
2228     Возвращает false
2230   Если (FCString::Stricmp(Message, TEXT("RecompileShaders")) == 0)
2232     Объявляет — UE::Cook::FCookOnTheFlyRequest Request(UE::Cook::ECookOnTheFlyMessage::RecompileShaders);
2234     Объявляет — TUniquePtr<FArchive> Ar = Request.WriteBody();
2235     Вызывает Handler->FillPayload(*Ar)
2238     Объявляет — UE::Cook::FCookOnTheFlyResponse Response = CookOnTheFlyServerConnection->SendRequest(Request).Get();
2239     Если (Response.IsOk())
2241       Объявляет — TUniquePtr<FArchive> Ar = Response.ReadBody();
2242       Вызывает Handler->ProcessResponse(*Ar)
2245     Возвращает Response.IsOk()
2248 Возвращает false
```

<a id="sym-1577392"></a>

## FStorageServerPlatformFile::GetHostAddr

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2251 · function

```
FStringView FStorageServerPlatformFile::GetHostAddr() const
```

Возвращает результат Connection->GetHostAddr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2251–2254

```
2253 Возвращает Connection->GetHostAddr()
```

<a id="sym-1577393"></a>

## FStorageServerPlatformFile::GetAndResetConnectionStats

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2256 · function

```
void FStorageServerPlatformFile::GetAndResetConnectionStats(FConnectionStats & OutStats)
```

Возвращает результат Connection->GetAndResetStats с аргументами OutStats. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2256–2259

```
2258 Возвращает Connection->GetAndResetStats(OutStats)
```

<a id="sym-1577394"></a>

## FStorageServerPlatformFile::OnCookOnTheFlyMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.cpp, строка 2262 · function

```
void FStorageServerPlatformFile::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

AST · строки 2262–2290

```
2264 Выбор ветви — switch (Message.GetHeader().MessageType)
2266   Ветка UE::Cook::ECookOnTheFlyMessage::FilesAdded
2268     Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Received '%ls' message", LexToString(Message.GetHeader().MessageType))
2270     Объявляет — TArray<FString> Filenames;
2271     Объявляет — TArray<FIoChunkId> ChunkIds;
2274     Объявляет — TUniquePtr<FArchive> Ar = Message.ReadBody();
2275     Операция — *Ar << Filenames
2276     Операция — *Ar << ChunkIds
2279     Вызывает check(Filenames.Num() == ChunkIds.Num())
2281     Цикл — for (int32 Idx = 0, Num = Filenames.Num(); Idx < Num; ++Idx)
2283       Вызывает UE_LOGF(LogCookOnTheFly, Verbose, "Adding file '%ls'", *Filenames[Idx])
2284       Вызывает ServerToc.AddFile(ChunkIds[Idx], Filenames[Idx], STORAGE_SERVER_FILE_UNKOWN_SIZE)
2287     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1577395"></a>

## FStorageServerFileSystemTOC::~FStorageServerFileSystemTOC

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 34 · prototype

```
FStorageServerFileSystemTOC::~FStorageServerFileSystemTOC()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577288)

<a id="sym-1577396"></a>

## FStorageServerFileSystemTOC::AddFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 35 · prototype

```
void FStorageServerFileSystemTOC::AddFile(const FIoChunkId & FileChunkId,FStringView Path,int64 RawSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577291)

<a id="sym-1577397"></a>

## FStorageServerFileSystemTOC::Clear

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 36 · prototype

```
void FStorageServerFileSystemTOC::Clear()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577290)

<a id="sym-1577398"></a>

## FStorageServerFileSystemTOC::FileExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 37 · prototype

```
bool FStorageServerFileSystemTOC::FileExists(const FString & Path)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577292)

<a id="sym-1577399"></a>

## FStorageServerFileSystemTOC::DirectoryExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 38 · prototype

```
bool FStorageServerFileSystemTOC::DirectoryExists(const FString & Path)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577293)

<a id="sym-1577400"></a>

## FStorageServerFileSystemTOC::GetFileChunkId

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 39 · prototype

```
const FIoChunkId * FStorageServerFileSystemTOC::GetFileChunkId(const FString & Path)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577294)

<a id="sym-1577401"></a>

## FStorageServerFileSystemTOC::GetFileSize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 40 · prototype

```
int64 FStorageServerFileSystemTOC::GetFileSize(const FString & Path)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577295)

<a id="sym-1577402"></a>

## FStorageServerFileSystemTOC::GetFileData

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 41 · prototype

```
bool FStorageServerFileSystemTOC::GetFileData(const FString & Path,FIoChunkId & OutChunkId,int64 & OutRawSize)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577296)

<a id="sym-1577403"></a>

## FStorageServerFileSystemTOC::IterateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 42 · prototype

```
bool FStorageServerFileSystemTOC::IterateDirectory(const FString & Path,TFunctionRef<bool (const FIoChunkId &,const TCHAR *,int64)> Callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577404"></a>

## FStorageServerFileSystemTOC::IterateDirectoryRecursively

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 43 · prototype

```
bool FStorageServerFileSystemTOC::IterateDirectoryRecursively(const FString & Path,TFunctionRef<bool (const FIoChunkId &,const TCHAR *,int64)> Callback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577298)

<a id="sym-1577405"></a>

## FStorageServerFileSystemTOC::AddDirectoriesRecursive

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 59 · prototype

```
FDirectory * FStorageServerFileSystemTOC::AddDirectoriesRecursive(const FString & DirectoryPath)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577289)

<a id="sym-1577406"></a>

## FStorageServerPlatformFile::FStorageServerPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 72 · prototype

```
FStorageServerPlatformFile::FStorageServerPlatformFile()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577329)

<a id="sym-1577407"></a>

## FStorageServerPlatformFile::~FStorageServerPlatformFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 73 · prototype

```
FStorageServerPlatformFile::~FStorageServerPlatformFile()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577330)

<a id="sym-1577408"></a>

## FStorageServerPlatformFile::ShouldBeUsed

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 74 · prototype

```
bool FStorageServerPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577337)

<a id="sym-1577409"></a>

## FStorageServerPlatformFile::Initialize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 75 · prototype

```
bool FStorageServerPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577338)

<a id="sym-1577410"></a>

## FStorageServerPlatformFile::InitializeAfterProjectFilePath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 76 · prototype

```
void FStorageServerPlatformFile::InitializeAfterProjectFilePath()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577339)

<a id="sym-1577411"></a>

## FStorageServerPlatformFile::GetLowerLevel

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 78 · function

```
IPlatformFile * FStorageServerPlatformFile::GetLowerLevel()
```

AST · строки 78–81

```
80 Возвращает LowerLevel
```

<a id="sym-1577412"></a>

## FStorageServerPlatformFile::SetLowerLevel

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 83 · function

```
void FStorageServerPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1577413"></a>

## FStorageServerPlatformFile::GetName

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 88 · function

```
const TCHAR * FStorageServerPlatformFile::GetName() const
```

Возвращает результат TEXT с аргументами "StorageServer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает TEXT("StorageServer")
```

<a id="sym-1577414"></a>

## FStorageServerPlatformFile::FileExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 93 · prototype

```
bool FStorageServerPlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577345)

<a id="sym-1577415"></a>

## FStorageServerPlatformFile::FileSize

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 94 · prototype

```
int64 FStorageServerPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577348)

<a id="sym-1577416"></a>

## FStorageServerPlatformFile::IsReadOnly

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 95 · prototype

```
bool FStorageServerPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577349)

<a id="sym-1577417"></a>

## FStorageServerPlatformFile::GetTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 96 · prototype

```
FDateTime FStorageServerPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577346)

<a id="sym-1577418"></a>

## FStorageServerPlatformFile::GetAccessTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 97 · prototype

```
FDateTime FStorageServerPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577347)

<a id="sym-1577419"></a>

## FStorageServerPlatformFile::OpenRead

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 98 · prototype

```
IFileHandle * FStorageServerPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577352)

<a id="sym-1577420"></a>

## FStorageServerPlatformFile::DirectoryExists

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 99 · prototype

```
bool FStorageServerPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577371)

<a id="sym-1577421"></a>

## FStorageServerPlatformFile::GetStatData

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 100 · prototype

```
FFileStatData FStorageServerPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577350)

<a id="sym-1577422"></a>

## FStorageServerPlatformFile::IterateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 101 · prototype

```
bool FStorageServerPlatformFile::IterateDirectory(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577423"></a>

## FStorageServerPlatformFile::IterateDirectoryRecursively

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 102 · prototype

```
bool FStorageServerPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,FDirectoryVisitor & Visitor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577424"></a>

## FStorageServerPlatformFile::IterateDirectoryStat

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 103 · prototype

```
bool FStorageServerPlatformFile::IterateDirectoryStat(const TCHAR * Directory,FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577365)

<a id="sym-1577425"></a>

## FStorageServerPlatformFile::OpenMappedEx

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 104 · prototype

```
FOpenMappedResult FStorageServerPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577369)

<a id="sym-1577426"></a>

## FStorageServerPlatformFile::OpenMappedEx2

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 105 · prototype

```
FOpenMappedResult FStorageServerPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577370)

<a id="sym-1577427"></a>

## FStorageServerPlatformFile::GetFilenameOnDisk

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 106 · prototype

```
FString FStorageServerPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577372)

<a id="sym-1577428"></a>

## FStorageServerPlatformFile::DeleteFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 107 · prototype

```
bool FStorageServerPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577373)

<a id="sym-1577429"></a>

## FStorageServerPlatformFile::MoveFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 108 · prototype

```
bool FStorageServerPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577374)

<a id="sym-1577430"></a>

## FStorageServerPlatformFile::SetReadOnly

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 109 · prototype

```
bool FStorageServerPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577375)

<a id="sym-1577431"></a>

## FStorageServerPlatformFile::SetTimeStamp

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 110 · prototype

```
void FStorageServerPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577376)

<a id="sym-1577432"></a>

## FStorageServerPlatformFile::OpenWrite

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 111 · prototype

```
IFileHandle * FStorageServerPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577377)

<a id="sym-1577433"></a>

## FStorageServerPlatformFile::CreateDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 112 · prototype

```
bool FStorageServerPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577378)

<a id="sym-1577434"></a>

## FStorageServerPlatformFile::DeleteDirectory

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 113 · prototype

```
bool FStorageServerPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577379)

<a id="sym-1577435"></a>

## FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 114 · prototype

```
FString FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577380)

<a id="sym-1577436"></a>

## FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 115 · prototype

```
FString FStorageServerPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577381)

<a id="sym-1577437"></a>

## FStorageServerPlatformFile::SendMessageToServer

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 116 · prototype

```
bool FStorageServerPlatformFile::SendMessageToServer(const TCHAR * Message,IPlatformFile::IFileServerMessageHandler * Handler)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577391)

<a id="sym-1577438"></a>

## FStorageServerPlatformFile::GetHostAddr

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 118 · prototype

```
FStringView FStorageServerPlatformFile::GetHostAddr() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577392)

<a id="sym-1577439"></a>

## FStorageServerPlatformFile::GetAndResetConnectionStats

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 119 · prototype

```
void FStorageServerPlatformFile::GetAndResetConnectionStats(FConnectionStats & OutStats)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577393)

<a id="sym-1577440"></a>

## FStorageServerPlatformFile::SetAllowPackageIo

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 121 · function

```
void FStorageServerPlatformFile::SetAllowPackageIo(bool bInAllowPackageIo)
```

Выполняет присваивание bAllowPackageIo из bInAllowPackageIo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 121–124

```
123 Записывает в bAllowPackageIo значение bInAllowPackageIo
```

<a id="sym-1577441"></a>

## FStorageServerPlatformFile::SetAbortOnConnectionFailure

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 125 · function

```
void FStorageServerPlatformFile::SetAbortOnConnectionFailure(bool bInAbortOnConnectionFailure)
```

Выполняет присваивание bAbortOnConnectionFailure из bInAbortOnConnectionFailure. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в bAbortOnConnectionFailure значение bInAbortOnConnectionFailure
```

<a id="sym-1577442"></a>

## FStorageServerPlatformFile::SetCustomProjectStorePath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 129 · function

```
void FStorageServerPlatformFile::SetCustomProjectStorePath(FStringView InProjectStorePath)
```

Выполняет присваивание CustomProjectStorePath из InProjectStorePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 129–132

```
131 Записывает в CustomProjectStorePath значение InProjectStorePath
```

<a id="sym-1577443"></a>

## FStorageServerPlatformFile::UpdateFileList

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 134 · prototype

```
void FStorageServerPlatformFile::UpdateFileList()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577342)

<a id="sym-1577444"></a>

## FStorageServerPlatformFile::IsConnectionValid

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 136 · function

```
bool FStorageServerPlatformFile::IsConnectionValid() const
```

Возвращает результат Connection.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает Connection.IsValid()
```

<a id="sym-1577445"></a>

## FStorageServerPlatformFile::CreatePackageStoreBackend

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 141 · prototype

```
TSharedPtr<IPackageStoreBackend> FStorageServerPlatformFile::CreatePackageStoreBackend() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577343)

<a id="sym-1577446"></a>

## FStorageServerPlatformFile::CreateIoDispatcherBackend

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 142 · prototype

```
TSharedPtr<IIoDispatcherBackend> FStorageServerPlatformFile::CreateIoDispatcherBackend() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577344)

<a id="sym-1577447"></a>

## FStorageServerPlatformFile::InitializeConnection

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 149 · prototype

```
void FStorageServerPlatformFile::InitializeConnection()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577340)

<a id="sym-1577448"></a>

## FStorageServerPlatformFile::IsNonServerFilenameAllowed

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 150 · prototype

```
bool FStorageServerPlatformFile::IsNonServerFilenameAllowed(FStringView InFilename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577382)

<a id="sym-1577449"></a>

## FStorageServerPlatformFile::IsAssumedImmutableTimeStampFilename

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 151 · prototype

```
bool FStorageServerPlatformFile::IsAssumedImmutableTimeStampFilename(FStringView InFilename) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577383)

<a id="sym-1577450"></a>

## FStorageServerPlatformFile::IsEngineStartupPrecachableFilename

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 152 · prototype

```
bool FStorageServerPlatformFile::IsEngineStartupPrecachableFilename(FStringView InFilename) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577384)

<a id="sym-1577451"></a>

## FStorageServerPlatformFile::MakeStorageServerPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 153 · prototype

```
bool FStorageServerPlatformFile::MakeStorageServerPath(const TCHAR * LocalFilenameOrDirectory,FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577385)

<a id="sym-1577452"></a>

## FStorageServerPlatformFile::MakeLocalPath

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 154 · prototype

```
bool FStorageServerPlatformFile::MakeLocalPath(const TCHAR * ServerFilenameOrDirectory,FStringBuilderBase & OutPath) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577386)

<a id="sym-1577453"></a>

## FStorageServerPlatformFile::InternalOpenFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 155 · prototype

```
IFileHandle * FStorageServerPlatformFile::InternalOpenFile(const FIoChunkId & FileChunkId,int64 RawSize,const TCHAR * LocalFilename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577351)

<a id="sym-1577454"></a>

## FStorageServerPlatformFile::SendGetFileListMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 156 · prototype

```
bool FStorageServerPlatformFile::SendGetFileListMessage()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577387)

<a id="sym-1577455"></a>

## FStorageServerPlatformFile::SendGetStatDataMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 157 · prototype

```
FFileStatData FStorageServerPlatformFile::SendGetStatDataMessage(const FIoChunkId & FileChunkId)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577389)

<a id="sym-1577456"></a>

## FStorageServerPlatformFile::SendReadMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 158 · prototype

```
int64 FStorageServerPlatformFile::SendReadMessage(uint8 * Destination,const FIoChunkId & FileChunkId,int64 Offset,int64 BytesToRead)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577390)

<a id="sym-1577457"></a>

## FStorageServerPlatformFile::OnCookOnTheFlyMessage

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 160 · prototype

```
void FStorageServerPlatformFile::OnCookOnTheFlyMessage(const UE::Cook::FCookOnTheFlyMessage & Message)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577394)

<a id="sym-1577458"></a>

## FStorageServerPlatformFile::TryFindProjectStoreMarkerFile

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 162 · prototype

```
TUniquePtr<FArchive> FStorageServerPlatformFile::TryFindProjectStoreMarkerFile(IPlatformFile * Inner) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577332)

<a id="sym-1577459"></a>

## FStorageServerPlatformFile::MakeBaseURI

Source/Runtime/StorageServerClient/Private/StorageServerPlatformFile.h, строка 163 · prototype

```
FAnsiString FStorageServerPlatformFile::MakeBaseURI()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577336)

<a id="sym-1577460"></a>

## CSV_DEFINE_CATEGORY

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 25 · prototype

```
CSV_DEFINE_CATEGORY(ZenServerStats,true)
```

[Одноимённые определения макроса](macros.md#macro-200)

<a id="sym-1577461"></a>

## CSV_DEFINE_STAT

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 27 · prototype

```
CSV_DEFINE_STAT(ZenServerStats,ThroughputMbps)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1577462"></a>

## CSV_DEFINE_STAT

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 28 · prototype

```
CSV_DEFINE_STAT(ZenServerStats,MaxReqThroughputMbps)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1577463"></a>

## CSV_DEFINE_STAT

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 29 · prototype

```
CSV_DEFINE_STAT(ZenServerStats,MinReqThroughputMbps)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1577464"></a>

## CSV_DEFINE_STAT

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 30 · prototype

```
CSV_DEFINE_STAT(ZenServerStats,RequestCountPerSec)
```

[Одноимённые определения макроса](macros.md#macro-201)

<a id="sym-1577465"></a>

## FStorageServerConnectionDebug::OnTick

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 114 · function

```
bool FStorageServerConnectionDebug::OnTick(float)
```

AST · строки 114–171

```
116 Объявляет — FScopeLock Lock(&CS);
118 Объявляет — static constexpr double FrameSeconds = 1.0;
120 Объявляет — double StatsTimeNow = FPlatformTime::Seconds();
121 Объявляет — double Duration = StatsTimeNow - UpdateStatsTime;
122 Обновляет IndicatorElapsedTime операцией += с StatsTimeNow - IndicatorLastTime
123 Записывает в IndicatorLastTime значение StatsTimeNow
126 Если (Duration > UpdateStatsTimer)
128   Записывает в UpdateStatsTime значение StatsTimeNow
130   Объявляет — IStorageServerPlatformFile::FConnectionStats Stats;
131   Вызывает StorageServerPlatformFile->GetAndResetConnectionStats(Stats)
132   Если (Stats.MaxRequestThroughput > Stats.MinRequestThroughput)
134     Записывает в MaxReqThroughput значение Stats.MaxRequestThroughput
135     Записывает в MinReqThroughput значение Stats.MinRequestThroughput
137     Записывает в Throughput значение ((double)(Stats.AccumulatedBytes * 8) / Duration) / 1000000.0
138     Записывает в ReqCount значение ceil((double)Stats.RequestCount / Duration)
141   Если (GZenShowDebugMessage && GEngine)
143     Объявляет — FString ZenConnectionDebugMsg;
144     Записывает в ZenConnectionDebugMsg значение FString::Printf(TEXT("ZenServer %s from %s [%.2fMbps]"), UE::IsUsingZenPakFileStreaming() ? TEXT("pak streaming") : TEXT("streaming"), * HostAddress, Throughput)
145     Вызывает GEngine->AddOnScreenDebugMessage((uint64)this, UpdateStatsTimer, FColor::White, ZenConnectionDebugMsg, false)
148   Вызывает History.push_back({ StatsTimeNow, MaxReqThroughput, MinReqThroughput, Throughput, ReqCount })
150   Вызывает TRACE_COUNTER_SET(ZenClient_ThroughputMbps, Throughput)
151   Вызывает TRACE_COUNTER_SET(ZenClient_MaxReqThroughputMbps, MaxReqThroughput)
152   Вызывает TRACE_COUNTER_SET(ZenClient_MinReqThroughputMbps, MinReqThroughput)
153   Вызывает TRACE_COUNTER_SET(ZenClient_RequestCountPerSec, ReqCount)
156 Цикл с условием — while (!History.empty() && StatsTimeNow - History.front().Time > WidthSeconds)
158   Вызывает History.erase(History.begin())
162 Если (IsInGameThread())
164   Вызывает CSV_CUSTOM_STAT_DEFINED(ThroughputMbps, Throughput, ECsvCustomStatOp::Set)
165   Вызывает CSV_CUSTOM_STAT_DEFINED(MaxReqThroughputMbps, MaxReqThroughput, ECsvCustomStatOp::Set)
166   Вызывает CSV_CUSTOM_STAT_DEFINED(MinReqThroughputMbps, MinReqThroughput, ECsvCustomStatOp::Set)
167   Вызывает CSV_CUSTOM_STAT_DEFINED(RequestCountPerSec, (int32)ReqCount, ECsvCustomStatOp::Set)
170 Возвращает true
```

<a id="sym-1577466"></a>

## FStorageServerConnectionDebug::OnDraw

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 175 · function

```
void FStorageServerConnectionDebug::OnDraw(UCanvas * Canvas,APlayerController *)
```

AST · строки 175–301

```
177 Объявляет — FScopeLock Lock(&CS);
179 Объявляет — static constexpr float ViewXRel = 0.2f;
180 Объявляет — static constexpr float ViewYRel = 0.12f;
181 Объявляет — static constexpr float ViewWidthRel = 0.4f;
182 Объявляет — static constexpr float ViewHeightRel = 0.18f;
183 Объявляет — static constexpr double TextHeight = 16.0;
184 Объявляет — static constexpr double MaxHeightScaleThroughput = 6000;
185 Объявляет — static constexpr double MaxHeightScaleRequest = 5000;
186 Объявляет — static constexpr int LineThickness = 3;
187 Объявляет — static double HeightScaleThroughput = MaxHeightScaleThroughput;
188 Объявляет — static double HeightScaleRequest = MaxHeightScaleRequest;
190 Если (GZenShowGraphs)
192   Объявляет — double StatsTimeNow = FPlatformTime::Seconds();
194   Объявляет — int ViewX = (int)(ViewXRel * Canvas->ClipX);
195   Объявляет — int ViewY = (int)(ViewYRel * Canvas->ClipY);
196   Объявляет — int ViewWidth = (int)(ViewWidthRel * Canvas->ClipX);
196   Операция — ;
197   Объявляет — int ViewHeight = (int)(ViewHeightRel * Canvas->ClipY);
197   Операция — ;
198   Объявляет — double PixelsPerSecond = ViewWidth / WidthSeconds;
200   Объявляет — auto DrawLine = [Canvas](double X0, double Y0, double X1, double Y1, const FLinearColor& Color, double Thickness) { FCanvasLineItem Line{ FVector2D{X0, Y0}, FVector2D{X1, Y1} }; Line.SetColor(Color); Line.LineThickness = Thickness; Canvas->DrawItem(Line); };
209   Объявляет — auto DrawString = [Canvas](const FString& Str, int X, int Y, bool bCentre = true) { FCanvasTextItem Text{ FVector2D(X, Y), FText::FromString(Str), GEngine->GetTinyFont(), FLinearColor::Yellow }; Text.EnableShadow(FLinearColor::Black); Text.bCentreX = bCentre; Text.bCentreY = bCentre; Canvas->DrawItem(Text); };
219   Объявляет — double MaxValueInHistory = 0.0;
221   Если (History.size())
223     Обновляет ViewY операцией += с TextHeight
224     Вызывает DrawString(FString::Printf(TEXT("Request Throughput MIN/MAX: [%.2f] / [%.2f] Mbps"), History[History.size()-1].MinRequestThroughput, History[History.size()-1].MaxRequestThroughput), ViewX, ViewY, false)
225     Обновляет ViewY операцией += с TextHeight
229   Записывает в MaxValueInHistory значение 0.0
230   Объявляет — double HeightScale = HeightScaleThroughput;
231   Обновляет ViewY операцией += с TextHeight
233   Объявляет — const FLinearColor Color = FLinearColor::White;
234   Вызывает DrawLine(ViewX, ViewY + ViewHeight, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
235   Вызывает DrawLine(ViewX, ViewY, ViewX, ViewY + ViewHeight, Color, 1)
236   Вызывает DrawLine(ViewX + ViewWidth, ViewY, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
237   Вызывает DrawString(TEXT("ZenServer Throughput Mbps"), ViewX, ViewY + ViewHeight + 10, false)
240   Цикл — for (int I = History.size() - 1; I >= 0; --I)
242     Объявляет — const auto& Item = History[I];
243     Объявляет — const double X = ViewX + ViewWidth - PixelsPerSecond * (StatsTimeNow - Item.Time);
244     Объявляет — const double H = FMath::Min(ViewHeight, ViewHeight * (Item.Throughput / HeightScale));
245     Объявляет — const double Y = ViewY + ViewHeight - H;
246     Объявляет — const FLinearColor Color = FLinearColor::Yellow;
248     Вызывает DrawLine(X, ViewY + ViewHeight - 1, X, Y, Color, LineThickness)
249     Вызывает DrawString(FString::Printf(TEXT("%.2f"), Item.Throughput), X, Y - 11)
251     Если (Item.Throughput > MaxValueInHistory)
252       Записывает в MaxValueInHistory значение Item.Throughput
254   Записывает в HeightScaleThroughput значение FMath::Min(MaxHeightScaleThroughput, FMath::Max(MaxValueInHistory, 1.0))
257   Записывает в MaxValueInHistory значение 0.0
258   Обновляет ViewY операцией += с ViewHeight + (TextHeight * 2)
259   Записывает в HeightScale значение HeightScaleRequest
262   Объявляет — const FLinearColor Color = FLinearColor::White;
263   Вызывает DrawLine(ViewX, ViewY + ViewHeight, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
264   Вызывает DrawLine(ViewX, ViewY, ViewX, ViewY + ViewHeight, Color, 1)
265   Вызывает DrawLine(ViewX + ViewWidth, ViewY, ViewX + ViewWidth, ViewY + ViewHeight, Color, 1)
266   Вызывает DrawString(TEXT("ZenServer Request/Sec Count"), ViewX, ViewY + ViewHeight + 10, false)
269   Цикл — for (int I = History.size() - 1; I >= 0; --I)
271     Объявляет — const auto& Item = History[I];
272     Объявляет — const double X = ViewX + ViewWidth - PixelsPerSecond * (StatsTimeNow - Item.Time);
273     Объявляет — const double H = FMath::Min(ViewHeight, ViewHeight * (Item.RequestCount / HeightScale));
274     Объявляет — const double Y = ViewY + ViewHeight - H;
275     Объявляет — const FLinearColor Color = FLinearColor::Gray;
277     Вызывает DrawLine(X, ViewY + ViewHeight - 1, X, Y, Color, LineThickness)
278     Вызывает DrawString(FString::Printf(TEXT("%.d"), Item.RequestCount), X, Y - 11)
280     Если (Item.RequestCount > MaxValueInHistory)
281       Записывает в MaxValueInHistory значение Item.RequestCount
283   Записывает в HeightScaleRequest значение FMath::Min(MaxHeightScaleRequest, FMath::Max(MaxValueInHistory, 1.0))
286 Если (GZenShowIndicator)
288   Объявляет — static bool SettingsLoaded = false;
289   Если (SettingsLoaded == false)
291     Вызывает LoadZenStreamingSettings()
292     Записывает в SettingsLoaded значение true
295   Вызывает DrawZenIndicator(Canvas)
297 Иначе
297   Если (bDestroyZenIcon)
299     Вызывает DestroyZenIcon()
```

<a id="sym-1577467"></a>

## FStorageServerConnectionDebug::OnDraw::__anone26edf770202

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 202 · function

```
FStorageServerConnectionDebug::OnDraw::__anone26edf770202(double X0, double Y0, double X1, double Y1, const FLinearColor& Color, double Thickness)
```

Лямбда AST · строки 202–207

```
201 Захват лямбды — [Canvas]
203 Объявляет — FCanvasLineItem Line{ FVector2D{X0, Y0}, FVector2D{X1, Y1} };
204 Вызывает Line.SetColor(Color)
205 Записывает в Line.LineThickness значение Thickness
206 Вызывает Canvas->DrawItem(Line)
```

<a id="sym-1577468"></a>

## FStorageServerConnectionDebug::OnDraw::__anone26edf770302

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 211 · function

```
FStorageServerConnectionDebug::OnDraw::__anone26edf770302(const FString& Str, int X, int Y, bool bCentre = true)
```

Лямбда AST · строки 211–217

```
210 Захват лямбды — [Canvas]
212 Объявляет — FCanvasTextItem Text{ FVector2D(X, Y), FText::FromString(Str), GEngine->GetTinyFont(), FLinearColor::Yellow };
213 Вызывает Text.EnableShadow(FLinearColor::Black)
214 Записывает в Text.bCentreX значение bCentre
215 Записывает в Text.bCentreY значение bCentre
216 Вызывает Canvas->DrawItem(Text)
```

<a id="sym-1577469"></a>

## FStorageServerConnectionDebug::LoadZenStreamingSettings

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 303 · function

```
void FStorageServerConnectionDebug::LoadZenStreamingSettings()
```

AST · строки 303–352

```
305 Объявляет — float Val = 0.f;
306 Объявляет — bool bShowIndicator = true;
307 Записывает в bShowIndicator значение GConfig->GetBoolOrDefault(TEXT("/Script/StorageServerClient.ZenStreamingSettings"), TEXT("zen.indicator.show"), GZenShowIndicator, GGameIni)
308 Если (bShowIndicator != GZenShowIndicator)
310   Вызывает CVarShowZenIndicator->Set(bShowIndicator, ECVF_SetByGameSetting)
313 Записывает в Val значение GConfig->GetFloatOrDefault(TEXT("/Script/StorageServerClient.ZenStreamingSettings"), TEXT("zen.indicator.x"), GZenIndicatorPosX, GGameIni)
314 Если (Val != GZenIndicatorPosX)
316   Вызывает CVarZenIndicatorPosX->Set(Val, ECVF_SetByGameSetting)
319 Записывает в Val значение GConfig->GetFloatOrDefault(TEXT("/Script/StorageServerClient.ZenStreamingSettings"), TEXT("zen.indicator.y"), GZenIndicatorPosY, GGameIni)
320 Если (Val != GZenIndicatorPosY)
322   Вызывает CVarZenIndicatorPosY->Set(Val, ECVF_SetByGameSetting)
325 Записывает в Val значение GConfig->GetFloatOrDefault(TEXT("/Script/StorageServerClient.ZenStreamingSettings"), TEXT("zen.indicator.fadetime"), GZenIndicatorFadeTime, GGameIni)
326 Если (Val != GZenIndicatorFadeTime)
328   Вызывает CVarZenIndicatorFadeTime->Set(Val, ECVF_SetByGameSetting)
331 Записывает в Val значение GConfig->GetFloatOrDefault(TEXT("/Script/StorageServerClient.ZenStreamingSettings"), TEXT("zen.indicator.alpha"), GZenIndicatorAlpha, GGameIni)
332 Если (Val != GZenIndicatorAlpha)
334   Вызывает CVarZenIndicatorAlpha->Set(Val, ECVF_SetByGameSetting)
337 Вызывает CVarShowZenIndicator->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Var) { IndicatorElapsedTime = 0.f; if (!Var->GetBool() && ZenIcon != nullptr) { bDestroyZenIcon = true; } } ))
347 Вызывает CVarZenIndicatorFadeTime->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Var) { IndicatorElapsedTime = 0.f; } ))
```

<a id="sym-1577470"></a>

## FStorageServerConnectionDebug::LoadZenStreamingSettings::__anone26edf770402

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 338 · function

```
FStorageServerConnectionDebug::LoadZenStreamingSettings::__anone26edf770402(IConsoleVariable* Var)
```

Лямбда AST · строки 338–344

```
337 Захват лямбды — [this]
339 Записывает в IndicatorElapsedTime значение 0.f
340 Если (!Var->GetBool() && ZenIcon != nullptr)
342   Записывает в bDestroyZenIcon значение true
```

<a id="sym-1577471"></a>

## FStorageServerConnectionDebug::LoadZenStreamingSettings::__anone26edf770502

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 348 · function

```
FStorageServerConnectionDebug::LoadZenStreamingSettings::__anone26edf770502(IConsoleVariable* Var)
```

Лямбда AST · строки 348–350

```
347 Захват лямбды — [this]
349 Записывает в IndicatorElapsedTime значение 0.f
```

<a id="sym-1577472"></a>

## FStorageServerConnectionDebug::DrawZenIndicator

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 354 · function

```
void FStorageServerConnectionDebug::DrawZenIndicator(UCanvas * Canvas)
```

AST · строки 354–416

```
356 Если (ZenIcon == nullptr)
358   Вызывает CreateZenIcon()
361 Если (ZenIcon)
363   Объявляет — FCanvasIcon CanvasIcon = UCanvas::MakeIcon(ZenIcon);
364   Объявляет — UFont* StringFont = GEngine->GetSmallFont();
366   Объявляет — float Alpha = FMath::Clamp(GZenIndicatorAlpha, 0.0f, 1.0f);
367   Объявляет — const float DeltaTime = FMath::Clamp(IndicatorElapsedTime - GZenIndicatorFadeTime, 0.f, IndicatorFadeSpeed);
368   Объявляет — const float AlphaDelta = GZenIndicatorAlpha / IndicatorFadeSpeed;
369   Если (GZenIndicatorFadeTime > 0 && DeltaTime > 0)
371     Записывает в Alpha значение GZenIndicatorAlpha - DeltaTime * AlphaDelta
374   Объявляет — const float IconPosX = (Canvas->ClipX - ZenIcon->GetSurfaceWidth()) * GZenIndicatorPosX;
375   Объявляет — const float IconPosY = (Canvas->ClipY - ZenIcon->GetSurfaceHeight()) * GZenIndicatorPosY;
376   Объявляет — const float BackgroundPosX = IconPosX - ZenIconPadding;
377   Объявляет — const float BackgroundPosY = IconPosY - ZenIconPadding;
378   Объявляет — const float BackgroundSizeX = ZenIcon->GetSurfaceWidth() + 2 * ZenIconPadding + ZenIndicatorTextWidth;
379   Объявляет — const float BackgroundSizeY = ZenIcon->GetSurfaceHeight() + 2 * ZenIconPadding;
380   Объявляет — const float IconScreenPosX = IconPosX / Canvas->ClipX;
381   Объявляет — const float IconScreenPosY = IconPosY / Canvas->ClipY;
382   Объявляет — const float TextPosX = IconPosX + ZenIcon->GetSurfaceWidth() + 2 * ZenIconPadding;
383   Объявляет — const float TextPosY = IconPosY + ZenIconPadding;
385   Объявляет — const FLinearColor BackgroundColor(0.0f, 0.0f, 0.0f, Alpha);
386   Объявляет — const FLinearColor TextBackgroundColor(0.7f, 0.7f, 0.7f, Alpha);
387   Объявляет — const FLinearColor DebugBackgroundColor(1.f, 0.f, 0.f, Alpha);
389   Объявляет — FCanvasTileItem BackgroundTileItem( FVector2D(BackgroundPosX, BackgroundPosY), FVector2D(BackgroundSizeX, BackgroundSizeY), BackgroundColor);
394   Объявляет — FCanvasTileItem DebugBackgroundTile( FVector2D(IconPosX, IconPosY), FVector2D(ZenIcon->GetSurfaceWidth(), ZenIcon->GetSurfaceHeight()), DebugBackgroundColor);
399   Записывает в DebugBackgroundTile.BlendMode значение SE_BLEND_AlphaBlend
400   Записывает в BackgroundTileItem.BlendMode значение SE_BLEND_AlphaBlend
402   Вызывает Canvas->DrawItem(BackgroundTileItem)
403   Вызывает Canvas->SetDrawColor(255, 255, 255, (uint8)(Alpha * 255.f))
404   Вызывает Canvas->DrawIcon(CanvasIcon, IconPosX, IconPosY, 1.f)
405   Объявляет — FString ZenStreamingString = FString::Printf(TEXT("Zen %s from: %s"), UE::IsUsingZenPakFileStreaming() ? TEXT("pak streaming") : TEXT("streaming"), * HostAddress);
406   Вызывает Canvas->Canvas->DrawShadowedString(TextPosX, TextPosY, *ZenStreamingString, StringFont, TextBackgroundColor)
407   Объявляет — FString ZenBandwidthString = FString::Printf(TEXT("Bandwidth: %.2f Mbps"), Throughput);
408   Вызывает Canvas->Canvas->DrawShadowedString(TextPosX, TextPosY + StringFont->GetMaxCharHeight() + 8, *ZenBandwidthString, StringFont, TextBackgroundColor)
410   Если (Alpha == 0.f)
412     Записывает в bDestroyZenIcon значение true
413     Записывает в GZenShowIndicator значение false
```

<a id="sym-1577473"></a>

## FStorageServerConnectionDebug::CreateZenIcon

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 418 · function

```
void FStorageServerConnectionDebug::CreateZenIcon()
```

AST · строки 418–428

```
420 Если (ZenIcon == nullptr && GEngine->DefaultZenStreamingTextureName.IsValid())
422   Записывает в ZenIcon значение Cast<UTexture2D>(GEngine->DefaultZenStreamingTextureName.TryLoad())
423   Если (ZenIcon != nullptr)
425     Вызывает ZenIcon->AddToRoot()
```

<a id="sym-1577474"></a>

## FStorageServerConnectionDebug::DestroyZenIcon

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 430 · function

```
void FStorageServerConnectionDebug::DestroyZenIcon()
```

AST · строки 430–438

```
432 Если (ZenIcon != nullptr)
434   Вызывает ZenIcon->RemoveFromRoot()
435   Записывает в ZenIcon значение nullptr
436   Записывает в bDestroyZenIcon значение false
```

<a id="sym-1577475"></a>

## FStorageServerClientDebugModule::StartupModule

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 445 · function

```
void FStorageServerClientDebugModule::StartupModule()
```

AST · строки 445–468

```
447 Если (IStorageServerPlatformFile* StorageServerPlatformFile = IStorageServerClientModule::FindStorageServerPlatformFile())
449   Вызывает ConnectionDebug.Reset( new FStorageServerConnectionDebug(StorageServerPlatformFile) )
450   Записывает в OnDrawDebugHandle значение UDebugDrawService::Register(TEXT("Game"), FDebugDrawDelegate::CreateRaw(ConnectionDebug.Get(), &FStorageServerConnectionDebug::OnDraw) )
453   Вызывает StartThread()
456   Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this] { StopThread(); StartTick(); })
463   Если (FModuleManager::Get().ModuleExists(TEXT("LowLevelNetTrace")))
465     Вызывает FModuleManager::Get().LoadModule(TEXT("LowLevelNetTrace"))
```

<a id="sym-1577476"></a>

## FStorageServerClientDebugModule::StartupModule::__anone26edf770602

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 457 · function

```
FStorageServerClientDebugModule::StartupModule::__anone26edf770602
```

Лямбда AST · строки 457–460

```
456 Захват лямбды — [this]
458 Вызывает StopThread()
459 Вызывает StartTick()
```

<a id="sym-1577477"></a>

## FStorageServerClientDebugModule::ShutdownModule

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 470 · function

```
void FStorageServerClientDebugModule::ShutdownModule()
```

AST · строки 470–479

```
472 Если (ConnectionDebug.IsValid())
474   Вызывает StopThread()
475   Вызывает StopTick()
476   Вызывает UDebugDrawService::Unregister(OnDrawDebugHandle)
477   Вызывает ConnectionDebug.Reset()
```

<a id="sym-1577478"></a>

## FStorageServerClientDebugModule::StartThread

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 481 · function

```
void FStorageServerClientDebugModule::StartThread()
```

AST · строки 481–486

```
483 Вызывает check(!Thread.IsValid())
484 Записывает в ThreadStopEvent значение FPlatformProcess::GetSynchEventFromPool(true)
485 Вызывает Thread.Reset( FRunnableThread::Create(this, TEXT("StorageServerStartupDebug"), 0, TPri_Lowest) )
```

<a id="sym-1577479"></a>

## FStorageServerClientDebugModule::StopThread

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 488 · function

```
void FStorageServerClientDebugModule::StopThread()
```

AST · строки 488–496

```
490 Если (Thread.IsValid())
492   Вызывает Thread.Reset()
493   Вызывает FPlatformProcess::ReturnSynchEventToPool(ThreadStopEvent)
494   Записывает в ThreadStopEvent значение nullptr
```

<a id="sym-1577480"></a>

## FStorageServerClientDebugModule::StartTick

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 498 · function

```
void FStorageServerClientDebugModule::StartTick()
```

AST · строки 498–502

```
500 Вызывает check(!TickHandle.IsValid())
501 Записывает в TickHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(ConnectionDebug.Get(), &FStorageServerConnectionDebug::OnTick))
```

<a id="sym-1577481"></a>

## FStorageServerClientDebugModule::StopTick

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 504 · function

```
void FStorageServerClientDebugModule::StopTick()
```

AST · строки 504–511

```
506 Если (TickHandle.IsValid())
508   Вызывает FTSTicker::RemoveTicker(TickHandle)
509   Вызывает TickHandle.Reset()
```

<a id="sym-1577482"></a>

## FStorageServerClientDebugModule::Run

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 514 · function

```
uint32 FStorageServerClientDebugModule::Run()
```

AST · строки 514–521

```
516 Цикл с условием — while(!ThreadStopEvent->Wait(10))
518   Вызывает ConnectionDebug->OnTick(0)
520 Возвращает 0
```

<a id="sym-1577483"></a>

## FStorageServerClientDebugModule::Stop

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 523 · function

```
void FStorageServerClientDebugModule::Stop()
```

Передаёт управление ThreadStopEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 523–526

```
525 Вызывает ThreadStopEvent->Trigger()
```

<a id="sym-1577484"></a>

## IMPLEMENT_MODULE

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 540 · prototype

```
IMPLEMENT_MODULE(FStorageServerClientDebugModule,StorageServerClientDebug)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1577485"></a>

## IMPLEMENT_MODULE

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.cpp, строка 545 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,StorageServerClientDebug)
```

[Одноимённые определения макроса](macros.md#macro-656)

Комментарий исходника

```
shipping stub
```

<a id="sym-1577486"></a>

## FStorageServerConnectionDebug::FStorageServerConnectionDebug

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 15 · function

```
FStorageServerConnectionDebug::FStorageServerConnectionDebug(IStorageServerPlatformFile * InStorageServerPlatformFile)
```

AST · строки 15–20

```
16 Инициализирует — : StorageServerPlatformFile(InStorageServerPlatformFile) , HostAddress(InStorageServerPlatformFile->GetHostAddr())
19 Записывает в IndicatorLastTime значение FPlatformTime::Seconds()
```

<a id="sym-1577487"></a>

## FStorageServerConnectionDebug::OnTick

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 22 · prototype

```
bool FStorageServerConnectionDebug::OnTick(float)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577465)

<a id="sym-1577488"></a>

## FStorageServerConnectionDebug::OnDraw

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 23 · prototype

```
void FStorageServerConnectionDebug::OnDraw(UCanvas *,APlayerController *)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577466)

<a id="sym-1577489"></a>

## FStorageServerConnectionDebug::LoadZenStreamingSettings

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 26 · prototype

```
void FStorageServerConnectionDebug::LoadZenStreamingSettings()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577469)

<a id="sym-1577490"></a>

## FStorageServerConnectionDebug::DrawZenIndicator

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 28 · prototype

```
void FStorageServerConnectionDebug::DrawZenIndicator(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577472)

<a id="sym-1577491"></a>

## FStorageServerConnectionDebug::CreateZenIcon

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 29 · prototype

```
void FStorageServerConnectionDebug::CreateZenIcon()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577473)

<a id="sym-1577492"></a>

## FStorageServerConnectionDebug::DestroyZenIcon

Source/Runtime/StorageServerClientDebug/Private/StorageServerConnectionDebug.h, строка 30 · prototype

```
void FStorageServerConnectionDebug::DestroyZenIcon()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577474)

<a id="sym-1577493"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogStreamingPlatformFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1577494"></a>

## FStreamingNetworkFileArchive::FStreamingNetworkFileArchive

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 21 · function

```
FStreamingNetworkFileArchive::FStreamingNetworkFileArchive(uint32 Command)
```

AST · строки 21–25

```
24 Операция — *this << Command
```

<a id="sym-1577495"></a>

## operator <<

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 28 · function

```
FStreamingNetworkFileArchive & operator <<(FStreamingNetworkFileArchive & Ar,const TCHAR * & Str)
```

Границы Ctags · строки 28–33

```
30 Объявляет — FString Temp(Str);
31 Операция — Ar << Temp
32 Возвращает Ar
```

<a id="sym-1577496"></a>

## FStreamingNetworkFileHandle::FStreamingNetworkFileHandle

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 58 · function

```
FStreamingNetworkFileHandle::FStreamingNetworkFileHandle(FStreamingNetworkPlatformFile & InNetwork,const TCHAR * InFilename,uint64 InHandleId,int64 InFileSize,bool bWriting)
```

AST · строки 58–71

```
59 Инициализирует — : Network(InNetwork) , Filename(InFilename) , HandleId(InHandleId) , FilePos(0) , FileSize(InFileSize) , bWritable(bWriting) , bReadable(!bWriting) , LazySeek(false) ,CurrentCache(0)
69 Записывает в CacheStart[0] значение CacheStart[1] = -1
70 Записывает в CacheEnd[0] значение CacheEnd[1] = -1
```

<a id="sym-1577497"></a>

## FStreamingNetworkFileHandle::~FStreamingNetworkFileHandle

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 73 · function

```
FStreamingNetworkFileHandle::~FStreamingNetworkFileHandle()
```

Передаёт управление Network.SendCloseMessage с аргументами HandleId. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Network.SendCloseMessage(HandleId)
```

<a id="sym-1577498"></a>

## FStreamingNetworkFileHandle::Size

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 78 · function

```
int64 FStreamingNetworkFileHandle::Size()
```

AST · строки 78–81

```
80 Возвращает FileSize
```

<a id="sym-1577499"></a>

## FStreamingNetworkFileHandle::Tell

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 83 · function

```
int64 FStreamingNetworkFileHandle::Tell()
```

AST · строки 83–86

```
85 Возвращает FilePos
```

<a id="sym-1577500"></a>

## FStreamingNetworkFileHandle::Seek

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 88 · function

```
bool FStreamingNetworkFileHandle::Seek(int64 NewPosition)
```

AST · строки 88–147

```
90 Если ( bWritable )
92   Если ( NewPosition == FilePos )
94     Возвращает true
97   Если (NewPosition >= 0 && NewPosition <= FileSize)
99     Если (Network.SendSeekMessage(HandleId, NewPosition))
101       Записывает в FilePos значение NewPosition
103       Возвращает true
107 Иначе
107   Если ( bReadable )
109     Если (NewPosition >= 0 && NewPosition <= FileSize)
111       Если (NewPosition < CacheStart[0] || NewPosition >= CacheEnd[0] || CacheStart[0] == -1)
113         Если (NewPosition < CacheStart[1] || NewPosition >= CacheEnd[1] || CacheStart[1] == -1)
115           Записывает в LazySeek значение true
116           Записывает в FilePos значение NewPosition
117           Если (CacheStart[CurrentCache] != -1)
119             Операция — CurrentCache++
120             Обновляет CurrentCache операцией %= с 2
121             Записывает в CacheStart[CurrentCache] значение -1
124           Возвращает true
126         Иначе
128           Записывает в LazySeek значение false
129           Записывает в FilePos значение NewPosition
130           Записывает в CurrentCache значение 1
132           Возвращает true
135       Иначе
137         Записывает в LazySeek значение false
138         Записывает в FilePos значение NewPosition
139         Записывает в CurrentCache значение 0
141         Возвращает true
146 Возвращает false
```

<a id="sym-1577501"></a>

## FStreamingNetworkFileHandle::SeekFromEnd

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 149 · function

```
bool FStreamingNetworkFileHandle::SeekFromEnd(int64 NewPositionRelativeToEnd=0)
```

Возвращает результат Seek с аргументами FileSize + NewPositionRelativeToEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает Seek(FileSize + NewPositionRelativeToEnd)
```

<a id="sym-1577502"></a>

## FStreamingNetworkFileHandle::Read

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 154 · function

```
bool FStreamingNetworkFileHandle::Read(uint8 * Destination,int64 BytesToRead)
```

AST · строки 154–252

```
156 Объявляет — bool Result = false;
157 Если (bReadable && BytesToRead >= 0 && BytesToRead + FilePos <= FileSize)
159   Если (BytesToRead == 0)
161     Записывает в Result значение true
163   Иначе
165     Если (BytesToRead > GBufferCacheSize)
168       Если (CacheStart[CurrentCache] != -1 && FilePos >= CacheStart[CurrentCache] && FilePos < CacheEnd[CurrentCache])
170         Объявляет — int64 CopyBytes = CacheEnd[CurrentCache]-FilePos;
171         Вызывает FMemory::Memcpy(Destination, BufferCache[CurrentCache]+(FilePos-CacheStart[CurrentCache]), CopyBytes)
172         Обновляет FilePos операцией += с CopyBytes
173         Обновляет BytesToRead операцией -= с CopyBytes
174         Обновляет Destination операцией += с CopyBytes
177       Если (Network.SendSeekMessage(HandleId, FilePos))
179         Записывает в Result значение Network.SendReadMessage(HandleId, Destination, BytesToRead)
181       Если (Result)
183         Обновляет FilePos операцией += с BytesToRead
184         Операция — CurrentCache++
185         Обновляет CurrentCache операцией %= с 2
186         Записывает в CacheStart[CurrentCache] значение -1
189     Иначе
191       Записывает в Result значение true
194       Если (CacheStart[CurrentCache] == -1 && FileSize < GBufferCacheSize)
196         Записывает в Result значение Network.SendReadMessage(HandleId, BufferCache[CurrentCache], FileSize)
197         Если (Result)
199           Записывает в CacheStart[CurrentCache] значение 0
200           Записывает в CacheEnd[CurrentCache] значение FileSize
203       Иначе
203         Если (FilePos + BytesToRead > CacheEnd[CurrentCache] || CacheStart[CurrentCache] == -1 || FilePos < CacheStart[CurrentCache])
206           Если (CacheStart[CurrentCache] != -1 && FilePos >= CacheStart[CurrentCache] && FilePos < CacheEnd[CurrentCache])
208             Объявляет — int64 CopyBytes = CacheEnd[CurrentCache]-FilePos;
209             Вызывает FMemory::Memcpy(Destination, BufferCache[CurrentCache]+(FilePos-CacheStart[CurrentCache]), CopyBytes)
210             Обновляет FilePos операцией += с CopyBytes
211             Обновляет BytesToRead операцией -= с CopyBytes
212             Обновляет Destination операцией += с CopyBytes
216           Если (CacheStart[CurrentCache] != -1)
218             Операция — CurrentCache++
219             Обновляет CurrentCache операцией %= с 2
222           Объявляет — int64 SizeToRead = GBufferCacheSize;
224           Если (FilePos + SizeToRead > FileSize)
226             Записывает в SizeToRead значение FileSize-FilePos
229           Если (Network.SendSeekMessage(HandleId, FilePos))
231             Записывает в Result значение Network.SendReadMessage(HandleId, BufferCache[CurrentCache], SizeToRead)
234           Если (Result)
236             Записывает в CacheStart[CurrentCache] значение FilePos
237             Записывает в CacheEnd[CurrentCache] значение FilePos + SizeToRead
242       Если (Result)
244         Вызывает FMemory::Memcpy(Destination, BufferCache[CurrentCache]+(FilePos-CacheStart[CurrentCache]), BytesToRead)
245         Обновляет FilePos операцией += с BytesToRead
251 Возвращает Result
```

<a id="sym-1577503"></a>

## FStreamingNetworkFileHandle::ReadAt

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 254 · function

```
bool FStreamingNetworkFileHandle::ReadAt(uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 254–267

```
256 Если (!bReadable || BytesToRead < 0 || Offset < 0 || (BytesToRead + Offset) > Size())
258   Возвращает false
261 Если (BytesToRead == 0)
263   Возвращает true
266 Возвращает Network.SendReadMessage(HandleId, Destination, BytesToRead, Offset)
```

<a id="sym-1577504"></a>

## FStreamingNetworkFileHandle::Write

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 269 · function

```
bool FStreamingNetworkFileHandle::Write(const uint8 * Source,int64 BytesToWrite)
```

AST · строки 269–292

```
271 Объявляет — bool Result = false;
273 Если (bWritable && BytesToWrite >= 0)
275   Если (BytesToWrite == 0)
277     Записывает в Result значение true
279   Иначе
281     Записывает в Result значение Network.SendWriteMessage(HandleId, Source, BytesToWrite)
283     Если (Result)
285       Обновляет FilePos операцией += с BytesToWrite
286       Записывает в FileSize значение FMath::Max<int64>(FilePos, FileSize)
291 Возвращает Result
```

<a id="sym-1577505"></a>

## FStreamingNetworkFileHandle::Flush

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 294 · function

```
bool FStreamingNetworkFileHandle::Flush(const bool bFullFlush=false)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 294–297

```
296 Возвращает false
```

<a id="sym-1577506"></a>

## FStreamingNetworkFileHandle::Truncate

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 299 · function

```
bool FStreamingNetworkFileHandle::Truncate(int64 NewSize)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 299–302

```
301 Возвращает false
```

<a id="sym-1577507"></a>

## FStreamingNetworkPlatformFile::ShouldBeUsed

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 306 · function

```
bool FStreamingNetworkPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 306–329

```
308 Объявляет — bool bResult = FNetworkPlatformFile::ShouldBeUsed(Inner, CmdLine);
310 Если (bResult)
312   Записывает в bResult значение FParse::Param(CmdLine, TEXT("Streaming")) || !FPlatformMisc::SupportsLocalCaching()
313   Если (FPlatformMisc::AllowLocalCaching())
317     Объявляет — const bool bAllowCaching = FParse::Param(CmdLine, TEXT("AllowCaching"));
319     Если (bResult == false && !bAllowCaching)
321       Вызывает UE_LOGF(LogStreamingPlatformFile, Display, "Platform supports local caching, but requires explicitly specifying -AllowCaching to use it.")
323     Записывает в bResult значение bResult || !bAllowCaching
325   Вызывает UE_CLOGF(bResult, LogStreamingPlatformFile, Display, "Using streaming network file system.")
328 Возвращает bResult
```

<a id="sym-1577508"></a>

## FStreamingNetworkPlatformFile::InitializeInternal

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 332 · function

```
bool FStreamingNetworkPlatformFile::InitializeInternal(IPlatformFile * Inner,const TCHAR * HostIP)
```

AST · строки 332–389

```
335 Если (HostIP == nullptr)
337   Вызывает UE_LOGF(LogStreamingPlatformFile, Error, "No Host IP specified in the commandline.")
338   Записывает в bIsUsable значение false
340   Возвращает false
344 Объявляет — int32 OverridePort;
345 Если (FParse::Value(FCommandLine::Get(), TEXT("fileserverport="), OverridePort))
347   Вызывает UE_LOGF(LogStreamingPlatformFile, Display, "Overriding file server port: %d", OverridePort)
348   Записывает в FileServerPort значение OverridePort
352 Объявляет — FNetworkFileArchive Payload(NFS_Messages::GetFileList);
353 Вызывает FillGetFileList(Payload)
356 Объявляет — FArrayReader Response;
358 Если (SendPayloadAndReceiveResponse(Payload,Response))
361   Объявляет — FPackageFileVersion ServerPackageVersion;
362   Объявляет — int32 ServerPackageLicenseeVersion = 0;
363   Вызывает ProcessServerInitialResponse(Response, ServerPackageVersion, ServerPackageLicenseeVersion)
366   Объявляет — FString TestSyncFile = FPaths::Combine(*(FPaths::EngineDir()), TEXT("Config/BaseEngine.ini"));
367   Объявляет — IFileHandle* TestFileHandle = OpenRead(*TestSyncFile);
368   Если (TestFileHandle != nullptr)
370     Объявляет — uint8* FileContents = (uint8*)FMemory::Malloc(TestFileHandle->Size());
371     Если (!TestFileHandle->Read(FileContents, TestFileHandle->Size()))
373       Вызывает UE_LOGF(LogStreamingPlatformFile, Fatal, "Could not read test file %ls.", *TestSyncFile)
375     Вызывает FMemory::Free(FileContents)
376     Операция — delete TestFileHandle
378   Иначе
380     Вызывает UE_LOGF(LogStreamingPlatformFile, Fatal, "Could not open test file %ls.", *TestSyncFile)
383   Вызывает FCommandLine::AddToSubprocessCommandLine( *FString::Printf( TEXT("-StreamingHostIP=%s"), HostIP ), ECommandLineArgumentFlags::AllContexts )
385   Возвращает true
388 Возвращает false
```

<a id="sym-1577509"></a>

## FStreamingNetworkPlatformFile::~FStreamingNetworkPlatformFile

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 392 · function

```
FStreamingNetworkPlatformFile::~FStreamingNetworkPlatformFile()
```

AST · строки 392–394

```
393 Пустое тело функции.
```

<a id="sym-1577510"></a>

## FStreamingNetworkPlatformFile::DeleteFile

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 397 · function

```
bool FStreamingNetworkPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 397–417

```
399 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
400 Объявляет — FString RelativeFilename = Filename;
401 Вызывает MakeStandardNetworkFilename(RelativeFilename)
403 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::DeleteFile);
404 Операция — Payload << RelativeFilename
406 Объявляет — FArrayReader Response;
408 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
410   Возвращает false
413 Объявляет — uint32 Success = 0;
414 Операция — Response << Success
416 Возвращает !!Success
```

<a id="sym-1577511"></a>

## FStreamingNetworkPlatformFile::IsReadOnly

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 420 · function

```
bool FStreamingNetworkPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 420–426

```
422 Объявляет — FFileInfo Info;
423 Вызывает GetFileInfo(Filename, Info)
425 Возвращает Info.ReadOnly
```

<a id="sym-1577512"></a>

## FStreamingNetworkPlatformFile::MoveFile

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 429 · function

```
bool FStreamingNetworkPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 429–453

```
431 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
433 Объявляет — FString RelativeFrom = From;
434 Вызывает MakeStandardNetworkFilename(RelativeFrom)
435 Объявляет — FString RelativeTo = To;
436 Вызывает MakeStandardNetworkFilename(RelativeTo)
438 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::MoveFile);
439 Операция — Payload << RelativeFrom
440 Операция — Payload << RelativeTo
442 Объявляет — FArrayReader Response;
444 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
446   Возвращает false
449 Объявляет — uint32 Success = 0;
450 Операция — Response << Success
452 Возвращает !!Success
```

<a id="sym-1577513"></a>

## FStreamingNetworkPlatformFile::SetReadOnly

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 456 · function

```
bool FStreamingNetworkPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 456–479

```
458 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
460 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::SetReadOnly);
461 Объявляет — FString RelativeFilename = Filename;
462 Вызывает MakeStandardNetworkFilename(RelativeFilename)
464 Операция — Payload << RelativeFilename
465 Операция — Payload << bNewReadOnlyValue
468 Объявляет — FArrayReader Response;
470 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
472   Возвращает false
475 Объявляет — bool bSuccess = 0;
476 Операция — Response << bSuccess
478 Возвращает bSuccess
```

<a id="sym-1577514"></a>

## FStreamingNetworkPlatformFile::GetTimeStamp

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 482 · function

```
FDateTime FStreamingNetworkPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 482–488

```
484 Объявляет — FFileInfo Info;
485 Вызывает GetFileInfo(Filename, Info)
487 Возвращает Info.TimeStamp
```

<a id="sym-1577515"></a>

## FStreamingNetworkPlatformFile::SetTimeStamp

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 491 · function

```
void FStreamingNetworkPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 491–511

```
493 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
495 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::SetTimeStamp);
496 Объявляет — FString RelativeFilename = Filename;
497 Вызывает MakeStandardNetworkFilename(RelativeFilename)
498 Операция — Payload << RelativeFilename
499 Операция — Payload << DateTime
502 Объявляет — FArrayReader Response;
504 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
506   Завершает вызов без значения
509 Объявляет — bool bSuccess = 0;
510 Операция — Response << bSuccess
```

<a id="sym-1577516"></a>

## FStreamingNetworkPlatformFile::GetAccessTimeStamp

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 514 · function

```
FDateTime FStreamingNetworkPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 514–520

```
516 Объявляет — FFileInfo Info;
517 Вызывает GetFileInfo(Filename, Info)
519 Возвращает Info.AccessTimeStamp
```

<a id="sym-1577517"></a>

## FStreamingNetworkPlatformFile::OpenRead

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 523 · function

```
IFileHandle * FStreamingNetworkPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 523–531

```
525 Объявляет — FString RelativeFilename = Filename;
526 Вызывает MakeStandardNetworkFilename(RelativeFilename)
528 Объявляет — FStreamingNetworkFileHandle* FileHandle = SendOpenMessage(RelativeFilename, false, false, false);
530 Возвращает FileHandle
```

<a id="sym-1577518"></a>

## FStreamingNetworkPlatformFile::OpenWrite

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 534 · function

```
IFileHandle * FStreamingNetworkPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 534–541

```
536 Объявляет — FString RelativeFilename = Filename;
537 Вызывает MakeStandardNetworkFilename(RelativeFilename)
538 Объявляет — FStreamingNetworkFileHandle* FileHandle = SendOpenMessage(RelativeFilename, true, bAppend, bAllowRead);
540 Возвращает FileHandle
```

<a id="sym-1577519"></a>

## FStreamingNetworkPlatformFile::CreateDirectoryTree

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 543 · function

```
bool FStreamingNetworkPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

Возвращает результат IPlatformFile::CreateDirectoryTree с аргументами  Directory . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 543–546

```
545 Возвращает IPlatformFile::CreateDirectoryTree( Directory )
```

<a id="sym-1577520"></a>

## FStreamingNetworkPlatformFile::CreateDirectory

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 549 · function

```
bool FStreamingNetworkPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 549–570

```
551 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
553 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::CreateDirectory);
554 Объявляет — FString RelativeDirectory = Directory;
555 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
556 Операция — Payload << RelativeDirectory
559 Объявляет — FArrayReader Response;
561 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
563   Возвращает false
566 Объявляет — bool bSuccess = 0;
567 Операция — Response << bSuccess
569 Возвращает bSuccess
```

<a id="sym-1577521"></a>

## FStreamingNetworkPlatformFile::DeleteDirectory

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 573 · function

```
bool FStreamingNetworkPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 573–594

```
575 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
577 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::DeleteDirectory);
578 Объявляет — FString RelativeDirectory = Directory;
579 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
580 Операция — Payload << RelativeDirectory
583 Объявляет — FArrayReader Response;
585 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
587   Возвращает false
590 Объявляет — bool bSuccess = 0;
591 Операция — Response << bSuccess
593 Возвращает bSuccess
```

<a id="sym-1577522"></a>

## FStreamingNetworkPlatformFile::IterateDirectory

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 597 · function

```
bool FStreamingNetworkPlatformFile::IterateDirectory(const TCHAR * InDirectory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 597–627

```
599 Объявляет — FString RelativeDirectory = InDirectory;
600 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
603 Объявляет — bool bHadNoPath = InDirectory[0] == 0;
606 Объявляет — bool RetVal = true;
609 Объявляет — FServerTOC::FDirectory* ServerDirectory = ServerFiles.FindDirectory(RelativeDirectory);
610 Если (ServerDirectory != nullptr)
613   Цикл — for (FServerTOC::FDirectory::TIterator It(*ServerDirectory); It && RetVal == true; ++It)
615     Если (FPaths::GetPath(It.Key()) == RelativeDirectory)
618       Объявляет — bool bIsDirectory = It.Value() == 0;
621       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(bHadNoPath ? *FPaths::GetCleanFilename(It.Key()) : *It.Key(), bIsDirectory)
626 Возвращает RetVal
```

<a id="sym-1577523"></a>

## FStreamingNetworkPlatformFile::IterateDirectoryRecursively

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 630 · function

```
bool FStreamingNetworkPlatformFile::IterateDirectoryRecursively(const TCHAR * InDirectory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 630–657

```
632 Объявляет — FString RelativeDirectory = InDirectory;
633 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
635 Объявляет — bool RetVal = true;
638 Цикл — for (TMap<FString, FServerTOC::FDirectory*>::TIterator DirIt(ServerFiles.Directories); DirIt && RetVal == true; ++DirIt)
640   Если (DirIt.Key().StartsWith(RelativeDirectory))
642     Объявляет — FServerTOC::FDirectory& ServerDirectory = *DirIt.Value();
645     Цикл — for (FServerTOC::FDirectory::TIterator It(ServerDirectory); It && RetVal == true; ++It)
648       Объявляет — bool bIsDirectory = It.Value() == 0;
651       Записывает в RetVal значение Visitor.CallShouldVisitAndVisit(*It.Key(), bIsDirectory)
656 Возвращает RetVal
```

<a id="sym-1577524"></a>

## FStreamingNetworkPlatformFile::DeleteDirectoryRecursively

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 660 · function

```
bool FStreamingNetworkPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 660–681

```
662 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
664 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::DeleteDirectoryRecursively);
665 Объявляет — FString RelativeDirectory = Directory;
666 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
667 Операция — Payload << RelativeDirectory
670 Объявляет — FArrayReader Response;
672 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
674   Возвращает false
677 Объявляет — bool bSuccess = 0;
678 Операция — Response << bSuccess
680 Возвращает bSuccess
```

<a id="sym-1577525"></a>

## FStreamingNetworkPlatformFile::CopyFile

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 684 · function

```
bool FStreamingNetworkPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 684–706

```
686 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
688 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::CopyFile);
689 Объявляет — FString RelativeTo = To;
689 Вызывает MakeStandardNetworkFilename(RelativeTo)
690 Объявляет — FString RelativeFrom = From;
690 Вызывает MakeStandardNetworkFilename(RelativeFrom)
691 Операция — Payload << RelativeTo
692 Операция — Payload << RelativeFrom
695 Объявляет — FArrayReader Response;
697 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
699   Возвращает false
702 Объявляет — bool bSuccess = 0;
703 Операция — Response << bSuccess
705 Возвращает bSuccess
```

<a id="sym-1577526"></a>

## FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 709 · function

```
FString FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 709–727

```
711 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
713 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::ToAbsolutePathForRead);
714 Объявляет — FString RelativeFilename = Filename;
715 Вызывает MakeStandardNetworkFilename(RelativeFilename)
716 Операция — Payload << RelativeFilename
719 Объявляет — FArrayReader Response;
721 Если (SendPayloadAndReceiveResponse(Payload, Response) == true)
723   Операция — Response << RelativeFilename
726 Возвращает RelativeFilename
```

<a id="sym-1577527"></a>

## FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 730 · function

```
FString FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 730–748

```
732 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
734 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::ToAbsolutePathForWrite);
735 Объявляет — FString RelativeFilename = Filename;
736 Вызывает MakeStandardNetworkFilename(RelativeFilename)
737 Операция — Payload << RelativeFilename
740 Объявляет — FArrayReader Response;
742 Если (SendPayloadAndReceiveResponse(Payload, Response) == true)
744   Операция — Response << RelativeFilename
747 Возвращает RelativeFilename
```

<a id="sym-1577528"></a>

## FStreamingNetworkPlatformFile::DirectoryExists

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 751 · function

```
bool FStreamingNetworkPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 751–759

```
754 Объявляет — FString RelativeDirectory = Directory;
755 Вызывает MakeStandardNetworkFilename(RelativeDirectory)
756 Объявляет — FServerTOC::FDirectory* ServerDirectory = ServerFiles.FindDirectory(RelativeDirectory);
758 Возвращает ServerDirectory != nullptr
```

<a id="sym-1577529"></a>

## FStreamingNetworkPlatformFile::GetFileInfo

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 762 · function

```
void FStreamingNetworkPlatformFile::GetFileInfo(const TCHAR * Filename,FFileInfo & Info)
```

AST · строки 762–785

```
764 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
766 Объявляет — FString RelativeFilename = Filename;
767 Вызывает MakeStandardNetworkFilename(RelativeFilename)
769 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::GetFileInfo);
770 Операция — Payload << const_cast<FString&>(RelativeFilename)
773 Объявляет — FArrayReader Response;
774 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
776   Завершает вызов без значения
780 Операция — Response << Info.FileExists
781 Операция — Response << Info.ReadOnly
782 Операция — Response << Info.Size
783 Операция — Response << Info.TimeStamp
784 Операция — Response << Info.AccessTimeStamp
```

<a id="sym-1577530"></a>

## FStreamingNetworkPlatformFile::SendOpenMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 788 · function

```
FStreamingNetworkFileHandle * FStreamingNetworkPlatformFile::SendOpenMessage(const FString & Filename,bool bIsWriting,bool bAppend,bool bAllowRead)
```

AST · строки 788–829

```
790 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
792 Объявляет — FStreamingNetworkFileArchive Payload(bIsWriting ? NFS_Messages::OpenWrite : NFS_Messages::OpenRead);
793 Операция — Payload << const_cast<FString&>(Filename)
795 Если (bIsWriting)
797   Операция — Payload << bAppend
798   Операция — Payload << bAllowRead
802 Объявляет — FArrayReader Response;
803 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
805   Возвращает nullptr
809 Объявляет — uint64 HandleId = 0;
810 Операция — Response << HandleId
813 Объявляет — FDateTime ServerTimeStamp;
814 Операция — Response << ServerTimeStamp
817 Объявляет — int64 ServerFileSize = 0;
818 Операция — Response << ServerFileSize
820 Если (bIsWriting || ServerFileSize > 0)
822   Объявляет — FStreamingNetworkFileHandle* FileHandle = new FStreamingNetworkFileHandle(*this, *Filename, HandleId, ServerFileSize, bIsWriting);
823   Возвращает FileHandle
825 Иначе
827   Возвращает nullptr
```

<a id="sym-1577531"></a>

## FStreamingNetworkPlatformFile::SendReadMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 832 · function

```
bool FStreamingNetworkPlatformFile::SendReadMessage(uint64 HandleId,uint8 * Destination,int64 BytesToRead)
```

AST · строки 832–862

```
834 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
837 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::Read);
838 Операция — Payload << HandleId
839 Операция — Payload << BytesToRead
842 Объявляет — FArrayReader Response;
844 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
846   Возвращает false
850 Объявляет — int64 ServerBytesRead = 0;
851 Операция — Response << ServerBytesRead
853 Объявляет — bool bSuccess = (ServerBytesRead == BytesToRead);
855 Если (bSuccess)
858   Вызывает Response.Serialize(Destination, BytesToRead)
861 Возвращает bSuccess
```

<a id="sym-1577532"></a>

## FStreamingNetworkPlatformFile::SendReadMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 865 · function

```
bool FStreamingNetworkPlatformFile::SendReadMessage(uint64 HandleId,uint8 * Destination,int64 BytesToRead,int64 Offset)
```

AST · строки 865–891

```
867 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::ReadAt);
868 Операция — Payload << HandleId
869 Операция — Payload << BytesToRead
870 Операция — Payload << Offset
872 Объявляет — FArrayReader Response;
874 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
876   Возвращает false
879 Объявляет — int64 ServerBytesRead = 0;
880 Операция — Response << ServerBytesRead
882 Если (ServerBytesRead == BytesToRead)
884   Вызывает Response.Serialize(Destination, BytesToRead)
885   Возвращает true
887 Иначе
889   Возвращает false
```

<a id="sym-1577533"></a>

## FStreamingNetworkPlatformFile::SendWriteMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 893 · function

```
bool FStreamingNetworkPlatformFile::SendWriteMessage(uint64 HandleId,const uint8 * Source,int64 BytesToWrite)
```

AST · строки 893–916

```
895 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
898 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::Write);
899 Операция — Payload << HandleId
901 Операция — Payload << BytesToWrite
902 Вызывает Payload.Serialize(const_cast<uint8*>(Source), BytesToWrite)
904 Объявляет — FArrayReader Response;
906 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
908   Возвращает false
912 Объявляет — int64 ServerBytesWritten = 0;
913 Операция — Response << ServerBytesWritten
915 Возвращает (ServerBytesWritten == BytesToWrite)
```

<a id="sym-1577534"></a>

## FStreamingNetworkPlatformFile::SendSeekMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 919 · function

```
bool FStreamingNetworkPlatformFile::SendSeekMessage(uint64 HandleId,int64 NewPosition)
```

AST · строки 919–939

```
921 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
924 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::Seek);
925 Операция — Payload << HandleId
926 Операция — Payload << NewPosition
928 Объявляет — FArrayReader Response;
930 Если (SendPayloadAndReceiveResponse(Payload, Response) == false)
932   Возвращает false
935 Объявляет — int64 ServerNewPosition = -1;
936 Операция — Response << ServerNewPosition
938 Возвращает (ServerNewPosition == NewPosition)
```

<a id="sym-1577535"></a>

## FStreamingNetworkPlatformFile::SendCloseMessage

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 942 · function

```
bool FStreamingNetworkPlatformFile::SendCloseMessage(uint64 HandleId)
```

AST · строки 942–953

```
944 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
947 Объявляет — FStreamingNetworkFileArchive Payload(NFS_Messages::Close);
948 Операция — Payload << HandleId
950 Объявляет — FArrayReader Response;
952 Возвращает SendPayloadAndReceiveResponse(Payload, Response)
```

<a id="sym-1577536"></a>

## FStreamingNetworkPlatformFile::PerformHeartbeat

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 956 · function

```
void FStreamingNetworkPlatformFile::PerformHeartbeat()
```

AST · строки 956–969

```
958 Объявляет — FNetworkFileArchive Payload(NFS_Messages::Heartbeat);
961 Объявляет — FArrayReader Response;
963 Если (SendPayloadAndReceiveResponse(Payload,Response))
965   Завершает вызов без значения
968 Вызывает check(0)
```

<a id="sym-1577537"></a>

## FStreamingFileModule::GetPlatformFile

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 980 · function

```
IPlatformFile * FStreamingFileModule::GetPlatformFile()
```

AST · строки 980–984

```
982 Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton = MakeUnique<FStreamingNetworkPlatformFile>();
983 Возвращает AutoDestroySingleton.Get()
```

<a id="sym-1577538"></a>

## IMPLEMENT_MODULE

Source/Runtime/StreamingFile/Private/StreamingNetworkPlatformFile.cpp, строка 988 · prototype

```
IMPLEMENT_MODULE(FStreamingFileModule,StreamingFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1577539"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStreamingPlatformFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1577540"></a>

## FStreamingNetworkPlatformFile::InitializeInternal

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 135 · prototype

```
bool FStreamingNetworkPlatformFile::InitializeInternal(IPlatformFile * Inner,const TCHAR * HostIP)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577508)

Комментарий исходника

```
FNetworkPlatformFile interface
```

<a id="sym-1577541"></a>

## FStreamingNetworkPlatformFile::FStreamingNetworkPlatformFile

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 140 · function

```
FStreamingNetworkPlatformFile::FStreamingNetworkPlatformFile()
```

AST · строки 140–144

```
142 Записывает в HeartbeatFrequency значение -1.0f
143 Обновляет ConnectionFlags операцией |= с EConnectionFlags::Streaming
```

<a id="sym-1577542"></a>

## FStreamingNetworkPlatformFile::~FStreamingNetworkPlatformFile

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 147 · prototype

```
FStreamingNetworkPlatformFile::~FStreamingNetworkPlatformFile()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577509)

Комментарий исходника

```
Virtual destructor
```

<a id="sym-1577543"></a>

## FStreamingNetworkPlatformFile::GetTypeName

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 151 · function

```
const TCHAR * FStreamingNetworkPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "StreamingFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает TEXT("StreamingFile")
```

<a id="sym-1577544"></a>

## FStreamingNetworkPlatformFile::SendOpenMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 157 · prototype

```
class:FStreamingNetworkFileHandle * FStreamingNetworkPlatformFile::SendOpenMessage(const FString & Filename,bool bIsWriting,bool bAppend,bool bAllowRead)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577530)

Комментарий исходника

```
Sends Open message to the server and creates a new file handle if successful.
```

<a id="sym-1577545"></a>

## FStreamingNetworkPlatformFile::SendReadMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 160 · prototype

```
bool FStreamingNetworkPlatformFile::SendReadMessage(uint64 HandleId,uint8 * Destination,int64 BytesToRead)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577531)

Комментарий исходника

```
Sends Read message to the server.
```

<a id="sym-1577546"></a>

## FStreamingNetworkPlatformFile::SendReadMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 162 · prototype

```
bool FStreamingNetworkPlatformFile::SendReadMessage(uint64 HandleId,uint8 * Destination,int64 BytesToRead,int64 Offset)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577532)

<a id="sym-1577547"></a>

## FStreamingNetworkPlatformFile::SendWriteMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 165 · prototype

```
bool FStreamingNetworkPlatformFile::SendWriteMessage(uint64 HandleId,const uint8 * Source,int64 BytesToWrite)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577533)

Комментарий исходника

```
Sends Write message to the server.
```

<a id="sym-1577548"></a>

## FStreamingNetworkPlatformFile::SendSeekMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 168 · prototype

```
bool FStreamingNetworkPlatformFile::SendSeekMessage(uint64 HandleId,int64 NewPosition)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577534)

Комментарий исходника

```
Sends Seek message to the server.
```

<a id="sym-1577549"></a>

## FStreamingNetworkPlatformFile::SendCloseMessage

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 171 · prototype

```
bool FStreamingNetworkPlatformFile::SendCloseMessage(uint64 HandleId)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577535)

Комментарий исходника

```
Sends Close message to the server.
```

<a id="sym-1577550"></a>

## FStreamingNetworkPlatformFile::InitializeAfterSetActive

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 176 · function

```
void FStreamingNetworkPlatformFile::InitializeAfterSetActive()
```

AST · строки 176–176

```
176 Пустое тело функции.
```

<a id="sym-1577551"></a>

## FStreamingNetworkPlatformFile::ShouldBeUsed

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 180 · prototype

```
bool FStreamingNetworkPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577507)

<a id="sym-1577552"></a>

## FStreamingNetworkPlatformFile::GetLowerLevel

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 182 · function

```
IPlatformFile * FStreamingNetworkPlatformFile::GetLowerLevel()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 182–185

```
184 Возвращает nullptr
```

<a id="sym-1577553"></a>

## FStreamingNetworkPlatformFile::SetLowerLevel

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 186 · function

```
void FStreamingNetworkPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Передаёт управление check с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 186–189

```
188 Вызывает check(false)
```

<a id="sym-1577554"></a>

## FStreamingNetworkPlatformFile::GetName

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 191 · function

```
const TCHAR * FStreamingNetworkPlatformFile::GetName() const
```

Возвращает результат FStreamingNetworkPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает FStreamingNetworkPlatformFile::GetTypeName()
```

<a id="sym-1577555"></a>

## FStreamingNetworkPlatformFile::DeleteFile

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 196 · prototype

```
bool FStreamingNetworkPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577510)

<a id="sym-1577556"></a>

## FStreamingNetworkPlatformFile::IsReadOnly

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 197 · prototype

```
bool FStreamingNetworkPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577511)

<a id="sym-1577557"></a>

## FStreamingNetworkPlatformFile::MoveFile

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 198 · prototype

```
bool FStreamingNetworkPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577512)

<a id="sym-1577558"></a>

## FStreamingNetworkPlatformFile::SetReadOnly

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 199 · prototype

```
bool FStreamingNetworkPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577513)

<a id="sym-1577559"></a>

## FStreamingNetworkPlatformFile::GetTimeStamp

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 200 · prototype

```
FDateTime FStreamingNetworkPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577514)

<a id="sym-1577560"></a>

## FStreamingNetworkPlatformFile::SetTimeStamp

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 201 · prototype

```
void FStreamingNetworkPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577515)

<a id="sym-1577561"></a>

## FStreamingNetworkPlatformFile::GetAccessTimeStamp

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 202 · prototype

```
FDateTime FStreamingNetworkPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577516)

<a id="sym-1577562"></a>

## FStreamingNetworkPlatformFile::OpenRead

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 203 · prototype

```
IFileHandle * FStreamingNetworkPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577517)

<a id="sym-1577563"></a>

## FStreamingNetworkPlatformFile::OpenWrite

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 204 · prototype

```
IFileHandle * FStreamingNetworkPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577518)

<a id="sym-1577564"></a>

## FStreamingNetworkPlatformFile::DirectoryExists

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 205 · prototype

```
bool FStreamingNetworkPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577528)

<a id="sym-1577565"></a>

## FStreamingNetworkPlatformFile::CreateDirectoryTree

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 206 · prototype

```
bool FStreamingNetworkPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577519)

<a id="sym-1577566"></a>

## FStreamingNetworkPlatformFile::CreateDirectory

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 207 · prototype

```
bool FStreamingNetworkPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577520)

<a id="sym-1577567"></a>

## FStreamingNetworkPlatformFile::DeleteDirectory

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 208 · prototype

```
bool FStreamingNetworkPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577521)

<a id="sym-1577568"></a>

## FStreamingNetworkPlatformFile::IterateDirectory

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 209 · prototype

```
bool FStreamingNetworkPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577522)

<a id="sym-1577569"></a>

## FStreamingNetworkPlatformFile::IterateDirectoryRecursively

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 210 · prototype

```
bool FStreamingNetworkPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577523)

<a id="sym-1577570"></a>

## FStreamingNetworkPlatformFile::DeleteDirectoryRecursively

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 211 · prototype

```
bool FStreamingNetworkPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577524)

<a id="sym-1577571"></a>

## FStreamingNetworkPlatformFile::CopyFile

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 212 · prototype

```
bool FStreamingNetworkPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577525)

<a id="sym-1577572"></a>

## FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 213 · prototype

```
FString FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577526)

<a id="sym-1577573"></a>

## FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 214 · prototype

```
FString FStreamingNetworkPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577527)

<a id="sym-1577574"></a>

## FStreamingNetworkPlatformFile::PerformHeartbeat

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 220 · prototype

```
void FStreamingNetworkPlatformFile::PerformHeartbeat()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577536)

<a id="sym-1577575"></a>

## FStreamingNetworkPlatformFile::GetFileInfo

Source/Runtime/StreamingFile/Public/StreamingNetworkPlatformFile.h, строка 221 · prototype

```
void FStreamingNetworkPlatformFile::GetFileInfo(const TCHAR * Filename,FFileInfo & Info)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577529)

<a id="sym-1577576"></a>

## IMPLEMENT_MODULE

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FStreamingPauseRenderingModule,StreamingPauseRendering)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1577577"></a>

## FBackgroundView::FBackgroundView

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 26 · function

```
FBackgroundView::FBackgroundView(FTextureRHIRef RenderTargetTexture,FIntPoint InSize)
```

AST · строки 26–31

```
27 Инициализирует — : RenderTarget( new FSlateRenderTargetRHI(RenderTargetTexture, InSize.X, InSize.Y)) , Size(InSize)
30 Вызывает BeginInitResource(RenderTarget)
```

<a id="sym-1577578"></a>

## FBackgroundView::~FBackgroundView

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 33 · function

```
FBackgroundView::~FBackgroundView()
```

AST · строки 33–37

```
35 Вызывает ReleaseResourceAndFlush(RenderTarget)
36 Операция — delete RenderTarget
```

<a id="sym-1577579"></a>

## FBackgroundView::GetSize

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 40 · function

```
FIntPoint FBackgroundView::GetSize() const
```

AST · строки 40–43

```
42 Возвращает Size
```

<a id="sym-1577580"></a>

## FBackgroundView::GetViewportRenderTargetTexture

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 45 · function

```
FSlateShaderResource * FBackgroundView::GetViewportRenderTargetTexture() const
```

AST · строки 45–48

```
47 Возвращает RenderTarget
```

<a id="sym-1577581"></a>

## FBackgroundView::RequiresVsync

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 50 · function

```
bool FBackgroundView::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-1577582"></a>

## FStreamingPauseRenderingModule::FStreamingPauseRenderingModule

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 67 · function

```
FStreamingPauseRenderingModule::FStreamingPauseRenderingModule()
```

AST · строки 67–72

```
68 Инициализирует — : SceneViewport(nullptr) , ViewportWidget(nullptr) , BackgroundView(nullptr) , bMovieWasStarted(false)
72 Пустое тело функции.
```

<a id="sym-1577583"></a>

## FStreamingPauseRenderingModule::StartupModule

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 75 · function

```
void FStreamingPauseRenderingModule::StartupModule()
```

AST · строки 75–82

```
77 Вызывает BeginDelegate.BindRaw(this, &FStreamingPauseRenderingModule::BeginStreamingPause)
78 Вызывает EndDelegate.BindRaw(this, &FStreamingPauseRenderingModule::EndStreamingPause)
79 Вызывает check(GEngine)
80 Вызывает GEngine->RegisterBeginStreamingPauseRenderingDelegate(&BeginDelegate)
81 Вызывает GEngine->RegisterEndStreamingPauseRenderingDelegate(&EndDelegate)
```

<a id="sym-1577584"></a>

## FStreamingPauseRenderingModule::ShutdownModule

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 85 · function

```
void FStreamingPauseRenderingModule::ShutdownModule()
```

AST · строки 85–94

```
87 Вызывает BeginDelegate.Unbind()
88 Вызывает EndDelegate.Unbind()
89 Если ( GEngine )
91   Вызывает GEngine->RegisterBeginStreamingPauseRenderingDelegate(nullptr)
92   Вызывает GEngine->RegisterEndStreamingPauseRenderingDelegate(nullptr)
```

<a id="sym-1577585"></a>

## FStreamingPauseRenderingModule::BeginStreamingPause

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 97 · function

```
void FStreamingPauseRenderingModule::BeginStreamingPause(FViewport * GameViewport)
```

AST · строки 97–162

```
100 Если (IsMoviePlayerEnabled() && (GetMoviePlayer()->IsInitialized() && !GetMoviePlayer()->IsMovieCurrentlyPlaying()))
102   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamingPauseRenderingModule::BeginStreamingPause)
104   Вызывает check(GameViewport)
107   Записывает в ViewportWidget значение SNew(SViewport) .EnableGammaCorrection(false)
110   Вызывает ViewportWidget->SetContent ( SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) .Padding(FMargin(10.0f)) [ SNew(SThrobber) ] )
123   Объявляет — FIntPoint SizeXY = GameViewport->GetSizeXY();
124   Объявляет — bool bRenderLastFrame = CVarRenderLastFrameInStreamingPause.GetValueOnGameThread() != 0;
125   Записывает в bRenderLastFrame значение bRenderLastFrame && !(GEngine->StereoRenderingDevice.IsValid() && GameViewport->IsStereoRenderingAllowed())
127   Если (SizeXY.X > 0 && SizeXY.Y > 0 && bRenderLastFrame)
129     Объявляет — const TStrongPtrVariant<FViewportClient>& ViewportClientVariant = GameViewport->GetClientPtr();
130     Объявляет — FViewportClient* const ViewportClient = ViewportClientVariant.Get();
132     Записывает в SceneViewport значение MakeShared<FSceneViewport>(ViewportWidget)
134     Вызывает SceneViewport->UpdateViewportRHI(false, SizeXY.X, SizeXY.Y, EWindowMode::Fullscreen, PF_Unknown)
136     Вызывает SceneViewport->EnqueueBeginRenderFrame(false)
138     Объявляет — FCanvas Canvas(SceneViewport.Get(), nullptr, ViewportClient->GetWorld(), ViewportClient->GetWorld()->GetFeatureLevel());
140     Вызывает ViewportClient->Draw(SceneViewport.Get(), &Canvas)
142     Вызывает Canvas.Flush_GameThread()
144     Вызывает SceneViewport->EnqueueEndRenderFrame(false, false)
146     Записывает в BackgroundView значение MakeShareable(new FBackgroundView(SceneViewport->GetRenderTargetTexture(), SizeXY))
147     Вызывает ViewportWidget->SetViewportInterface(BackgroundView.ToSharedRef())
153   Объявляет — FLoadingScreenAttributes LoadingScreen;
154   Записывает в LoadingScreen.bAutoCompleteWhenLoadingCompletes значение true
155   Записывает в LoadingScreen.WidgetLoadingScreen значение ViewportWidget
156   Вызывает GetMoviePlayer()->SetupLoadingScreen(LoadingScreen)
157   Вызывает GetMoviePlayer()->PlayMovie()
160   Записывает в bMovieWasStarted значение true
```

<a id="sym-1577586"></a>

## FStreamingPauseRenderingModule::EndStreamingPause

Source/Runtime/StreamingPauseRendering/Private/StreamingPauseRendering.cpp, строка 164 · function

```
void FStreamingPauseRenderingModule::EndStreamingPause()
```

AST · строки 164–182

```
167 Если (bMovieWasStarted)
169   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStreamingPauseRenderingModule::EndStreamingPause)
172   Вызывает GetMoviePlayer()->WaitForMovieToFinish()
174   Записывает в ViewportWidget значение nullptr
175   Записывает в SceneViewport значение nullptr
176   Записывает в BackgroundView значение nullptr
178   Вызывает FlushRenderingCommands()
180   Записывает в bMovieWasStarted значение false
```

<a id="sym-1577587"></a>

## FStreamingPauseRenderingModule::FStreamingPauseRenderingModule

Source/Runtime/StreamingPauseRendering/Public/StreamingPauseRendering.h, строка 23 · prototype

```
FStreamingPauseRenderingModule::FStreamingPauseRenderingModule()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577582)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1577588"></a>

## FStreamingPauseRenderingModule::BeginStreamingPause

Source/Runtime/StreamingPauseRendering/Public/StreamingPauseRendering.h, строка 28 · prototype

```
void FStreamingPauseRenderingModule::BeginStreamingPause(class FViewport * Viewport)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577585)

Комментарий исходника

```
Enqueue the streaming pause to suspend rendering during blocking load.
```

<a id="sym-1577589"></a>

## FStreamingPauseRenderingModule::EndStreamingPause

Source/Runtime/StreamingPauseRendering/Public/StreamingPauseRendering.h, строка 33 · prototype

```
void FStreamingPauseRenderingModule::EndStreamingPause()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577586)

Комментарий исходника

```
Enqueue the streaming pause to resume rendering after blocking load is completed.
```

<a id="sym-1577590"></a>

## FStreamingPauseRenderingModule::StartupModule

Source/Runtime/StreamingPauseRendering/Public/StreamingPauseRendering.h, строка 39 · prototype

```
void FStreamingPauseRenderingModule::StartupModule()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577583)

<a id="sym-1577591"></a>

## FStreamingPauseRenderingModule::ShutdownModule

Source/Runtime/StreamingPauseRendering/Public/StreamingPauseRendering.h, строка 40 · prototype

```
void FStreamingPauseRenderingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577584)

<a id="sym-1577592"></a>

## GetAnalyticsProviderConfiguration

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 15 · function

```
FString GetAnalyticsProviderConfiguration(const FString & Name,bool)
```

AST · строки 15–20

```
17 Объявляет — FString Result;
18 Вызывает GConfig->GetString(*ProviderSection, *Name, Result, GEngineIni)
19 Возвращает Result
```

<a id="sym-1577593"></a>

## FAnalyticsProviderBroadcast::CreateAnalyticsProvider

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 22 · function

```
TSharedPtr<FAnalyticsProviderBroadcast> FAnalyticsProviderBroadcast::CreateAnalyticsProvider()
```

AST · строки 22–25

```
24 Возвращает MakeShared<FAnalyticsProviderBroadcast>()
```

<a id="sym-1577594"></a>

## FAnalyticsProviderBroadcast::GetAnalyticsProvider

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 27 · function

```
TWeakPtr<IAnalyticsProvider> FAnalyticsProviderBroadcast::GetAnalyticsProvider(const FString & Name)
```

AST · строки 27–31

```
29 Объявляет — TSharedPtr<IAnalyticsProvider>* ProviderPtr = Providers.Find(Name);
30 Возвращает ProviderPtr != nullptr ? *ProviderPtr : TSharedPtr<IAnalyticsProvider>()
```

<a id="sym-1577595"></a>

## FAnalyticsProviderBroadcast::FAnalyticsProviderBroadcast

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 33 · function

```
FAnalyticsProviderBroadcast::FAnalyticsProviderBroadcast()
```

AST · строки 33–165

```
35 Объявляет — const FString TelemetryProviderSection("StudioTelemetry.Provider");
37 Объявляет — TArray<FString> SectionNames;
39 Объявляет — FString ProviderName;
41 Если (FParse::Value(FCommandLine::Get(), TEXT("ST_Provider="), ProviderName))
43   Вызывает UE_LOGF(LogAnalytics, Display, "Selected Telemetry Provider %ls", *ProviderName)
46 Если (GConfig->GetSectionNames(GEngineIni, SectionNames))
48   Перебор — for (const FString& SectionName : SectionNames)
50     Если (SectionName.Find(TelemetryProviderSection) != INDEX_NONE)
52       Записывает в ProviderSection значение SectionName
54       Объявляет — FString UsageType;
57       Объявляет — bool Enabled = true;
58       Записывает в Enabled значение GConfig->GetBoolOrDefault(*ProviderSection, TEXT("Enabled"), true, GEngineIni)
60       Если (Enabled == false)
62         Вызывает UE_LOGF(LogAnalytics, Display, "Provider %ls is disabled for this application", *ProviderSection)
63         Переходит к следующей итерации — continue;
67       Если (GConfig->GetString(*ProviderSection, TEXT("UsageType"), UsageType, GEngineIni))
69         Объявляет — bool IsValidUseCase = false;
71         Ветка препроцессора — #if WITH_EDITOR
73           Если (UsageType.Find(TEXT("Editor")) != INDEX_NONE)
75             Обновляет IsValidUseCase операцией |= с true
77           Ветка препроцессора — #else
79             Если (UsageType.Find(TEXT("Runtime")) != INDEX_NONE)
81               Обновляет IsValidUseCase операцией |= с true
85         Ветка препроцессора — #if WITH_SERVER_CODE
87           Если (UsageType.Find(TEXT("Server")) != INDEX_NONE)
89             Обновляет IsValidUseCase операцией |= с true
93         Ветка препроцессора — #if WITH_CLIENT_CODE
95           Если (UsageType.Find(TEXT("Client")) != INDEX_NONE)
97             Обновляет IsValidUseCase операцией |= с true
101         Если (IsValidUseCase == false)
104           Переходит к следующей итерации — continue;
107       Иначе
110         Вызывает UE_LOGF(LogAnalytics, Warning, "There must be a valid UsageType specified for analytics provider %ls", *ProviderSection)
111         Переходит к следующей итерации — continue;
114       Объявляет — FString ProviderModuleName;
116       Если (GConfig->GetString(*ProviderSection, TEXT("ProviderModule"), ProviderModuleName, GEngineIni))
118         Объявляет — TSharedPtr<IAnalyticsProvider> AnalyticsProvider;
120         Объявляет — FString Name = GetAnalyticsProviderConfiguration("Name", true);
122         Если ( Name.IsEmpty() )
124           Вызывает UE_LOGF(LogAnalytics, Error, "There must be a valid Name specified for analytics provider %ls.", *ProviderSection)
125           Переходит к следующей итерации — continue;
127         Иначе
127           Если (Providers.Find(Name) )
129             Вызывает UE_LOGF(LogAnalytics, Warning, "An analytics provider with name %ls already exists.", *Name)
130             Переходит к следующей итерации — continue;
133         Если (ProviderName.Len() && Name != ProviderName)
136           Переходит к следующей итерации — continue;
140         Записывает в AnalyticsProvider значение FAnalytics::Get().CreateAnalyticsProvider(FName(ProviderModuleName), FAnalyticsProviderConfigurationDelegate::CreateStatic(&GetAnalyticsProviderConfiguration))
142         Если (AnalyticsProvider.IsValid())
144           Вызывает UE_LOGF(LogAnalytics, Display, "Created an analytics provider %ls from module %ls configuration %ls [%ls]", *Name, *ProviderModuleName, *GEngineIni, *ProviderSection)
145           Вызывает Providers.Add(Name, AnalyticsProvider)
147         Иначе
149           Вызывает UE_LOGF(LogAnalytics, Warning, "Unable to create an analytics provider %ls from module %ls configuration %ls [%ls]", *Name, *ProviderModuleName, *GEngineIni, *ProviderSection)
152       Иначе
154         Вызывает UE_LOGF(LogAnalytics, Warning, "There must be a valid ProviderModule specified for analytics provider %ls", *ProviderSection)
160 Если (ProviderName.Len() && Providers.IsEmpty())
163   Вызывает UE_LOGF(LogAnalytics, Warning, "Unable to find a named analytics provider %ls", *ProviderName)
```

<a id="sym-1577596"></a>

## FAnalyticsProviderBroadcast::SetSessionID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 167 · function

```
bool FAnalyticsProviderBroadcast::SetSessionID(const FString & InSessionID)
```

AST · строки 167–179

```
169 Записывает в SessionID значение InSessionID
171 Объявляет — bool bResult = true;
173 Цикл — for (TProviders::TConstIterator it(Providers); it; ++it)
175   Обновляет bResult операцией &= с (*it).Value->SetSessionID(InSessionID)
178 Возвращает bResult
```

<a id="sym-1577597"></a>

## FAnalyticsProviderBroadcast::GetSessionID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 181 · function

```
FString FAnalyticsProviderBroadcast::GetSessionID() const
```

AST · строки 181–184

```
183 Возвращает SessionID
```

<a id="sym-1577598"></a>

## FAnalyticsProviderBroadcast::SetUserID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 186 · function

```
void FAnalyticsProviderBroadcast::SetUserID(const FString & InUserID)
```

AST · строки 186–194

```
188 Записывает в UserID значение InUserID
190 Цикл — for (TProviders::TConstIterator it(Providers); it; ++it)
192   Вызывает (*it).Value->SetUserID(InUserID)
```

<a id="sym-1577599"></a>

## FAnalyticsProviderBroadcast::GetUserID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 196 · function

```
FString FAnalyticsProviderBroadcast::GetUserID() const
```

AST · строки 196–199

```
198 Возвращает UserID
```

<a id="sym-1577600"></a>

## FAnalyticsProviderBroadcast::SetDefaultEventAttributes

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 201 · function

```
void FAnalyticsProviderBroadcast::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

AST · строки 201–209

```
203 Записывает в DefaultEventAttributes значение Attributes
205 Цикл — for (TProviders::TConstIterator it(Providers); it; ++it)
207   Вызывает (*it).Value->SetDefaultEventAttributes(CopyTemp(DefaultEventAttributes))
```

<a id="sym-1577601"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttributesSafe

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 211 · function

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderBroadcast::GetDefaultEventAttributesSafe() const
```

AST · строки 211–214

```
213 Возвращает DefaultEventAttributes
```

<a id="sym-1577602"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttributeCount

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 216 · function

```
int32 FAnalyticsProviderBroadcast::GetDefaultEventAttributeCount() const
```

Возвращает результат DefaultEventAttributes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает DefaultEventAttributes.Num()
```

<a id="sym-1577603"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttribute

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 221 · function

```
FAnalyticsEventAttribute FAnalyticsProviderBroadcast::GetDefaultEventAttribute(int AttributeIndex) const
```

AST · строки 221–224

```
223 Возвращает DefaultEventAttributes.IsValidIndex(AttributeIndex)? DefaultEventAttributes[AttributeIndex] : FAnalyticsEventAttribute()
```

<a id="sym-1577604"></a>

## FAnalyticsProviderBroadcast::StartSession

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 226 · function

```
bool FAnalyticsProviderBroadcast::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 226–235

```
228 Объявляет — bool bResult = true;
230 Цикл — for (TProviders::TConstIterator it(Providers);it;++it)
232   Обновляет bResult операцией &= с (*it).Value->StartSession(Attributes)
234 Возвращает bResult
```

<a id="sym-1577605"></a>

## FAnalyticsProviderBroadcast::EndSession

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 237 · function

```
void FAnalyticsProviderBroadcast::EndSession()
```

AST · строки 237–248

```
239 Цикл — for (TProviders::TConstIterator it(Providers);it;++it)
241   Объявляет — TSharedPtr<IAnalyticsProvider> Provider = (*it).Value;
243   Вызывает Provider->EndSession()
244   Вызывает Provider.Reset()
247 Вызывает Providers.Reset()
```

<a id="sym-1577606"></a>

## FAnalyticsProviderBroadcast::FlushEvents

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 250 · function

```
void FAnalyticsProviderBroadcast::FlushEvents()
```

AST · строки 250–266

```
252 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FAnalyticsProviderBroadcast::FlushEvents)
254 Цикл — for (TProviders::TConstIterator it(Providers); it; ++it)
256   Вызывает (*it).Value->FlushEvents()
261 Если (FHttpModule* HttpModule = FModuleManager::GetModulePtr<FHttpModule>("HTTP"))
263   Объявляет — FHttpManager& HttpManager = HttpModule->GetHttpManager();
264   Вызывает HttpManager.Flush(EHttpFlushReason::FullFlush)
```

<a id="sym-1577607"></a>

## FAnalyticsProviderBroadcast::SetRecordEventCallback

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 268 · function

```
void FAnalyticsProviderBroadcast::SetRecordEventCallback(OnRecordEvent Callback)
```

Выполняет присваивание RecordEventCallback из Callback. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 268–271

```
270 Записывает в RecordEventCallback значение Callback
```

<a id="sym-1577608"></a>

## CheckForDuplicateAttributes

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 273 · function

```
void CheckForDuplicateAttributes(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 273–294

```
275 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
277   Цикл — for (int32 indexA = 0; indexA < Attributes.Num(); ++indexA)
279     Объявляет — const FString& AttributeName = Attributes[indexA].GetName();
281     Цикл — for (int32 indexB = indexA + 1; indexB < Attributes.Num(); ++indexB)
283       Объявляет — const bool IsDuplicateAttribute = AttributeName == Attributes[indexB].GetName();
285       Если (IsDuplicateAttribute)
287         Вызывает UE_LOGF(LogAnalytics, Warning, "Duplicate Attributes %ls Found For Event %ls", *AttributeName, *EventName)
290       Вызывает check(!IsDuplicateAttribute)
```

<a id="sym-1577609"></a>

## FAnalyticsProviderBroadcast::RecordEvent

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.cpp, строка 296 · function

```
void FAnalyticsProviderBroadcast::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

AST · строки 296–311

```
299 Вызывает CheckForDuplicateAttributes(EventName, Attributes)
301 Цикл — for (TProviders::TConstIterator it(Providers); it; ++it)
303   Вызывает (*it).Value->RecordEvent(EventName, Attributes, Mode)
306 Если (RecordEventCallback)
309   Вызывает RecordEventCallback(EventName, Attributes)
```

<a id="sym-1577610"></a>

## FAnalyticsProviderBroadcast::FAnalyticsProviderBroadcast

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 33 · prototype

```
FAnalyticsProviderBroadcast::FAnalyticsProviderBroadcast()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577595)

<a id="sym-1577611"></a>

## FAnalyticsProviderBroadcast::CreateAnalyticsProvider

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 35 · prototype

```
TSharedPtr<FAnalyticsProviderBroadcast> FAnalyticsProviderBroadcast::CreateAnalyticsProvider()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577593)

<a id="sym-1577612"></a>

## FAnalyticsProviderBroadcast::StartSession

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 37 · prototype

```
bool FAnalyticsProviderBroadcast::StartSession(const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577604)

<a id="sym-1577613"></a>

## FAnalyticsProviderBroadcast::EndSession

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 38 · prototype

```
void FAnalyticsProviderBroadcast::EndSession()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577605)

<a id="sym-1577614"></a>

## FAnalyticsProviderBroadcast::FlushEvents

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 39 · prototype

```
void FAnalyticsProviderBroadcast::FlushEvents()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577606)

<a id="sym-1577615"></a>

## FAnalyticsProviderBroadcast::SetDefaultEventAttributes

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 41 · prototype

```
void FAnalyticsProviderBroadcast::SetDefaultEventAttributes(TArray<FAnalyticsEventAttribute> && Attributes)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577600)

<a id="sym-1577616"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttributesSafe

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 42 · prototype

```
TArray<FAnalyticsEventAttribute> FAnalyticsProviderBroadcast::GetDefaultEventAttributesSafe() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577601)

<a id="sym-1577617"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttributeCount

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 43 · prototype

```
int32 FAnalyticsProviderBroadcast::GetDefaultEventAttributeCount() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577602)

<a id="sym-1577618"></a>

## FAnalyticsProviderBroadcast::GetDefaultEventAttribute

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 44 · prototype

```
FAnalyticsEventAttribute FAnalyticsProviderBroadcast::GetDefaultEventAttribute(int AttributeIndex) const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577603)

<a id="sym-1577619"></a>

## FAnalyticsProviderBroadcast::SetSessionID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 46 · prototype

```
bool FAnalyticsProviderBroadcast::SetSessionID(const FString & InSessionID)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577596)

<a id="sym-1577620"></a>

## FAnalyticsProviderBroadcast::SetUserID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 47 · prototype

```
void FAnalyticsProviderBroadcast::SetUserID(const FString & InUserID)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577598)

<a id="sym-1577621"></a>

## FAnalyticsProviderBroadcast::GetSessionID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 49 · prototype

```
FString FAnalyticsProviderBroadcast::GetSessionID() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577597)

<a id="sym-1577622"></a>

## FAnalyticsProviderBroadcast::GetUserID

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 50 · prototype

```
FString FAnalyticsProviderBroadcast::GetUserID() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577599)

<a id="sym-1577623"></a>

## FAnalyticsProviderBroadcast::RecordEvent

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 52 · function

```
void FAnalyticsProviderBroadcast::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

Передаёт управление RecordEvent с аргументами EventName, Attributes, EAnalyticsRecordEventMode::Cached. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает RecordEvent(EventName, Attributes, EAnalyticsRecordEventMode::Cached)
```

<a id="sym-1577624"></a>

## FAnalyticsProviderBroadcast::RecordEvent

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 57 · prototype

```
void FAnalyticsProviderBroadcast::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes,EAnalyticsRecordEventMode Mode)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577609)

<a id="sym-1577625"></a>

## FAnalyticsProviderBroadcast::SetRecordEventCallback

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 58 · prototype

```
void FAnalyticsProviderBroadcast::SetRecordEventCallback(OnRecordEvent Callback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577607)

<a id="sym-1577626"></a>

## FAnalyticsProviderBroadcast::HasValidProviders

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 59 · function

```
bool FAnalyticsProviderBroadcast::HasValidProviders() const
```

AST · строки 59–59

```
59 Возвращает Providers.Num() > 0
```

<a id="sym-1577627"></a>

## FAnalyticsProviderBroadcast::GetAnalyticsProvider

Source/Runtime/StudioTelemetry/Private/AnalyticsProviderBroadcast.h, строка 60 · prototype

```
TWeakPtr<IAnalyticsProvider> FAnalyticsProviderBroadcast::GetAnalyticsProvider(const FString & Name)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577594)

<a id="sym-1577628"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogStudioTelemetry)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1577629"></a>

## IMPLEMENT_MODULE

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 23 · function

```
IMPLEMENT_MODULE(FStudioTelemetry,StudioTelemetry)
```

Границы Ctags · строки 23–33

```
27 Объявляет — FString Result;
28 Если (false == FParse::Value(FCommandLine::Get(), *CommandLineVar, Result))
30   Записывает в Result значение FPlatformMisc::GetEnvironmentVariable(*EnvironmentVar)
32 Возвращает Result
```

<a id="sym-1577630"></a>

## FStudioTelemetry::Get

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 35 · function

```
FStudioTelemetry & FStudioTelemetry::Get()
```

Границы Ctags · строки 35–39

```
37 Объявляет — static FStudioTelemetry StudioTelemetryInstance;
38 Возвращает StudioTelemetryInstance
```

<a id="sym-1577631"></a>

## FStudioTelemetry::SetRecordEventCallback

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 41 · function

```
void FStudioTelemetry::SetRecordEventCallback(OnRecordEventCallback Callback)
```

AST · строки 41–50

```
43 Записывает в RecordEventCallback значение Callback
46 Если (AnalyticsProvider.IsValid())
48   Вызывает AnalyticsProvider->SetRecordEventCallback(RecordEventCallback)
```

<a id="sym-1577632"></a>

## FStudioTelemetry::StartSession

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 53 · function

```
bool FStudioTelemetry::StartSession()
```

AST · строки 53–220

```
55 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FStudioTelemetry::StartSession)
57 Если (IsSessionRunning())
59   Возвращает true
63 Вызывает LoadConfiguration()
65 Если (Config.bSendTelemetry == false)
68   Возвращает false
71 Объявляет — FScopeLock ScopeLock(&CriticalSection);
73 Записывает в AnalyticsProvider значение FAnalyticsProviderBroadcast::CreateAnalyticsProvider()
75 Если (AnalyticsProvider.IsValid())
77   Объявляет — TArray<FAnalyticsEventAttribute> DefaultAttributes;
78   Объявляет — TArray<FAnalyticsEventAttribute> SessionContextAttributes;
80   Объявляет — const FString UserID = FPlatformProcess::UserName(false);
81   Объявляет — const FString ProjectName = FApp::GetProjectName();
82   Объявляет — FString ComputerName = FPlatformProcess::ComputerName();
84   Объявляет — FString ProjectIDString;
85   Вызывает GConfig->GetString(TEXT("/Script/EngineSettings.GeneralProjectSettings"), TEXT("ProjectID"), ProjectIDString, GGameIni)
87   Объявляет — FGuid ProjectID;
89   Если (!ProjectIDString.IsEmpty())
91     Объявляет — TArray<FString> Elements;
92     Если (ProjectIDString.ParseIntoArray(Elements, TEXT("=")) == 5)
94       Записывает в ProjectID значение FGuid(FCString::Atoi(*(Elements[1])), FCString::Atoi(*(Elements[2])), FCString::Atoi(*(Elements[3])), FCString::Atoi(*(Elements[4])))
96     Иначе
98       Записывает в ProjectID значение FGuid(ProjectIDString)
102   Объявляет — FGuid SessionID = FApp::GetInstanceId();
105   Вызывает DefaultAttributes.Emplace(TEXT("Session_ID"), SessionID.ToString(EGuidFormats::DigitsWithHyphensInBraces))
106   Вызывает DefaultAttributes.Emplace(TEXT("Session_StartUTC"), FDateTime::UtcNow().ToUnixTimestampDecimal())
108   Объявляет — FString SessionLabel;
109   Если (FParse::Value(FCommandLine::Get(), TEXT("SessionLabel="), SessionLabel))
111     Вызывает DefaultAttributes.Emplace(TEXT("Session_Label"), SessionLabel)
115   Вызывает SessionContextAttributes.Emplace(TEXT("ProjectName"), ProjectName)
116   Вызывает SessionContextAttributes.Emplace(TEXT("ProjectID"), ProjectID)
118   Вызывает SessionContextAttributes.Emplace(TEXT("Build_Configuration"), LexToString(FApp::GetBuildConfiguration()))
119   Вызывает SessionContextAttributes.Emplace(TEXT("Build_BranchName"), FApp::GetBranchName().ToLower())
120   Вызывает SessionContextAttributes.Emplace(TEXT("Build_Changelist"), BuildSettings::GetCurrentChangelist())
122   Вызывает SessionContextAttributes.Emplace(TEXT("Config_IsEditor"), GIsEditor)
123   Вызывает SessionContextAttributes.Emplace(TEXT("Config_IsBuildMachine"), GIsBuildMachine)
124   Вызывает SessionContextAttributes.Emplace(TEXT("Config_IsRunningCommandlet"), IsRunningCommandlet())
125   Вызывает SessionContextAttributes.Emplace(TEXT("Config_IsDebuggerPresent"), FPlatformMisc::IsDebuggerPresent())
128   Если (Config.bSendUserData == true)
130     Вызывает SessionContextAttributes.Emplace(TEXT("User_ID"), UserID)
131     Вызывает SessionContextAttributes.Emplace(TEXT("Application_Commandline"), FCommandLine::Get())
135   Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_Platform"), FString(FPlatformProperties::IniPlatformName()))
138   Если (Config.bSendHardwareData == true)
140     Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_CPU"), FPlatformMisc::GetCPUBrand())
141     Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_CPU_Cores_Physical"), FPlatformMisc::NumberOfCores())
142     Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_CPU_Cores_Logical"), FPlatformMisc::NumberOfCoresIncludingHyperthreads())
143     Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_RAM"), static_cast<uint64>(FPlatformMemory::GetStats().TotalPhysical))
144     Вызывает SessionContextAttributes.Emplace(TEXT("Hardware_ComputerName"), ComputerName)
148   Если (Config.bSendOSData == true)
150     Объявляет — FString OSVersionLabel;
151     Объявляет — FString OSSubVersionLabel;
153     Вызывает FPlatformMisc::GetOSVersions(OSVersionLabel, OSSubVersionLabel)
155     Вызывает SessionContextAttributes.Emplace(TEXT("OS_Version"), FPlatformMisc::GetOSVersion())
156     Вызывает SessionContextAttributes.Emplace(TEXT("OS_VersionLabel"), OSVersionLabel)
157     Вызывает SessionContextAttributes.Emplace(TEXT("OS_VersionSubLabel"), OSSubVersionLabel)
158     Вызывает SessionContextAttributes.Emplace(TEXT("OS_ID"), FPlatformMisc::GetOperatingSystemId())
161   Объявляет — const FString HordeJobId = GetEnvironmentVariable(TEXT("HordeJobId="), TEXT("UE_HORDE_JOBID"));
162   Объявляет — const FString HordeServerURL = GetEnvironmentVariable(TEXT("HordeServerUrl="), TEXT("UE_HORDE_URL") );
165   Если (!HordeServerURL.IsEmpty() && !HordeJobId.IsEmpty())
167     Вызывает SessionContextAttributes.Emplace(TEXT("Horde_ServerURL"), HordeServerURL)
168     Вызывает SessionContextAttributes.Emplace(TEXT("Horde_JobID"), HordeJobId)
169     Вызывает SessionContextAttributes.Emplace(TEXT("Horde_StepID"), GetEnvironmentVariable(TEXT("HordeStepId="), TEXT("UE_HORDE_STEPID")))
170     Вызывает SessionContextAttributes.Emplace(TEXT("Horde_StepName"), GetEnvironmentVariable(TEXT("HordeStepName="), TEXT("UE_HORDE_STEPNAME")))
171     Вызывает SessionContextAttributes.Emplace(TEXT("Horde_TemplateName"), GetEnvironmentVariable(TEXT("HordeTemplateName="), TEXT("UE_HORDE_TEMPLATENAME")))
175   Если (Config.bSendSessionContext == true)
177     Вызывает DefaultAttributes.Append(SessionContextAttributes)
181   Вызывает AnalyticsProvider->SetUserID(UserID)
182   Вызывает AnalyticsProvider->SetSessionID(SessionID.ToString(EGuidFormats::DigitsWithHyphensInBraces))
183   Вызывает AnalyticsProvider->SetDefaultEventAttributes(MoveTemp(DefaultAttributes))
184   Вызывает AnalyticsProvider->SetRecordEventCallback(RecordEventCallback)
187   Вызывает AnalyticsProvider->StartSession()
190   Записывает в AnalyticsTracer значение FAnalytics::Get().CreateAnalyticsTracer()
191   Вызывает AnalyticsTracer->SetProvider(AnalyticsProvider)
192   Вызывает AnalyticsTracer->StartSession()
195   Вызывает FCoreDelegates::OnEnginePreExit.AddRaw(&FStudioTelemetry::Get(), &FStudioTelemetry::EndSession)
197   Записывает в SessionStartTime значение FDateTime::UtcNow()
198   Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
200   Если (Config.bSendSessionContext == false)
203     Записывает в Attributes значение SessionContextAttributes
206   Объявляет — const int32 SessionContextSchemaVersion = 2;
208   Вызывает Attributes.Emplace(TEXT("SchemaVersion"), SessionContextSchemaVersion)
210   Вызывает AnalyticsProvider->RecordEvent(TEXT("StudioTelemetry.SessionStart"), Attributes)
212   Вызывает OnStartSession.Broadcast()
214   Вызывает UE_LOGF(LogStudioTelemetry, Log, "Started StudioTelemetry Session")
216   Возвращает true
219 Возвращает false
```

<a id="sym-1577633"></a>

## FStudioTelemetry::EndSession

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 222 · function

```
void FStudioTelemetry::EndSession()
```

AST · строки 222–253

```
224 Если (IsSessionRunning())
226   Объявляет — FScopeLock ScopeLock(&CriticalSection);
228   Вызывает OnEndSession.Broadcast()
231   Если (AnalyticsTracer.IsValid())
233     Вызывает AnalyticsTracer->EndSession()
234     Вызывает AnalyticsTracer.Reset()
237   Если (AnalyticsProvider.IsValid())
239     Объявляет — const FTimespan SessionDuration = FDateTime::UtcNow() - SessionStartTime;
241     Объявляет — TArray<FAnalyticsEventAttribute> Attributes;
242     Вызывает Attributes.Emplace(TEXT("SchemaVersion"), 1)
243     Вызывает Attributes.Emplace(TEXT("Duration"), SessionDuration.GetTotalSeconds())
244     Вызывает AnalyticsProvider->RecordEvent(TEXT("StudioTelemetry.SessionEnd"), Attributes)
246     Вызывает AnalyticsProvider->FlushEvents()
247     Вызывает AnalyticsProvider->EndSession()
248     Вызывает AnalyticsProvider.Reset()
251   Вызывает UE_LOGF(LogStudioTelemetry, Log, "Ended StudioTelemetry Session")
```

<a id="sym-1577634"></a>

## FStudioTelemetry::IsSessionRunning

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 255 · function

```
bool FStudioTelemetry::IsSessionRunning() const
```

AST · строки 255–258

```
257 Возвращает AnalyticsProvider.IsValid() && AnalyticsProvider->HasValidProviders()
```

<a id="sym-1577635"></a>

## FStudioTelemetry::LoadConfiguration

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 260 · function

```
void FStudioTelemetry::LoadConfiguration()
```

AST · строки 260–291

```
262 Объявляет — const FString TelemetryConfigurationSection("StudioTelemetry.Config");
265 Объявляет — TArray<FString> SectionNames;
267 Если (GConfig->GetSectionNames(GEngineIni, SectionNames))
269   Перебор — for (const FString& SectionName : SectionNames)
271     Если (SectionName.Find(TelemetryConfigurationSection) != INDEX_NONE)
273       Вызывает GConfig->GetBool(*SectionName, TEXT("SendTelemetry"), Config.bSendTelemetry, GEngineIni)
274       Вызывает GConfig->GetBool(*SectionName, TEXT("SendUserData"), Config.bSendUserData, GEngineIni)
275       Вызывает GConfig->GetBool(*SectionName, TEXT("SendHardwareData"), Config.bSendHardwareData, GEngineIni)
276       Вызывает GConfig->GetBool(*SectionName, TEXT("SendOSData"), Config.bSendOSData, GEngineIni)
277       Вызывает GConfig->GetBool(*SectionName, TEXT("SendSessionContext"), Config.bSendSessionContext, GEngineIni)
284 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("ST_SendTelemetry="), Config.bSendTelemetry)
285 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("ST_SendUserData="), Config.bSendUserData)
286 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("ST_SendHardwareData="), Config.bSendHardwareData)
287 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("ST_SendOSData="), Config.bSendOSData)
288 Вызывает FParse::Bool(FCommandLine::Get(), TEXT("ST_SendSessionContext="), Config.bSendSessionContext)
```

<a id="sym-1577636"></a>

## FStudioTelemetry::RecordEvent

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 293 · function

```
void FStudioTelemetry::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 293–301

```
295 Объявляет — FScopeLock ScopeLock(&CriticalSection);
296 Если (AnalyticsProvider.IsValid())
298   Вызывает AnalyticsProvider->RecordEvent(EventName, Attributes)
299   Вызывает OnRecordEvent.Broadcast(EventName, Attributes)
```

<a id="sym-1577637"></a>

## FStudioTelemetry::RecordEvent

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 303 · function

```
void FStudioTelemetry::RecordEvent(const FName CategoryName,const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 303–311

```
305 Объявляет — FScopeLock ScopeLock(&CriticalSection);
306 Если (AnalyticsProvider.IsValid())
308   Вызывает AnalyticsProvider->RecordEvent(EventName, Attributes)
309   Вызывает OnRecordEvent.Broadcast(EventName, Attributes)
```

<a id="sym-1577638"></a>

## FStudioTelemetry::FlushEvents

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 313 · function

```
void FStudioTelemetry::FlushEvents()
```

AST · строки 313–320

```
315 Объявляет — FScopeLock ScopeLock(&CriticalSection);
316 Если (AnalyticsProvider.IsValid())
318   Вызывает AnalyticsProvider->FlushEvents()
```

<a id="sym-1577639"></a>

## FStudioTelemetry::RecordEventToProvider

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 322 · function

```
void FStudioTelemetry::RecordEventToProvider(const FString & ProviderName,const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes)
```

AST · строки 322–331

```
324 Объявляет — FScopeLock ScopeLock(&CriticalSection);
325 Объявляет — TSharedPtr<IAnalyticsProvider> NamedProvider = GetProvider(ProviderName).Pin();
327 Если (NamedProvider.IsValid())
329   Вызывает NamedProvider->RecordEvent(EventName, Attributes)
```

<a id="sym-1577640"></a>

## FStudioTelemetry::GetProvider

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 333 · function

```
TWeakPtr<IAnalyticsProvider> FStudioTelemetry::GetProvider()
```

AST · строки 333–336

```
335 Возвращает AnalyticsProvider
```

<a id="sym-1577641"></a>

## FStudioTelemetry::GetProvider

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 338 · function

```
TWeakPtr<IAnalyticsProvider> FStudioTelemetry::GetProvider(const FString & Name)
```

AST · строки 338–341

```
340 Возвращает AnalyticsProvider.IsValid()? AnalyticsProvider->GetAnalyticsProvider(Name) : TWeakPtr<IAnalyticsProvider>()
```

<a id="sym-1577642"></a>

## FStudioTelemetry::GetTracer

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 343 · function

```
TWeakPtr<IAnalyticsTracer> FStudioTelemetry::GetTracer()
```

AST · строки 343–346

```
345 Возвращает AnalyticsTracer
```

<a id="sym-1577643"></a>

## FStudioTelemetry::StartSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 348 · function

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::StartSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 348–351

```
350 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->StartSpan(Name, AdditionalAttributes) : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1577644"></a>

## FStudioTelemetry::StartSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 353 · function

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::StartSpan(const FName Name,TSharedPtr<IAnalyticsSpan> ParentSpan,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 353–356

```
355 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->StartSpan(Name, ParentSpan, AdditionalAttributes) : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1577645"></a>

## FStudioTelemetry::EndSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 358 · function

```
bool FStudioTelemetry::EndSpan(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 358–361

```
360 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->EndSpan(Span, AdditionalAttributes) : false
```

<a id="sym-1577646"></a>

## FStudioTelemetry::EndSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 363 · function

```
bool FStudioTelemetry::EndSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes)
```

AST · строки 363–366

```
365 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->EndSpan(Name, AdditionalAttributes) : false
```

<a id="sym-1577647"></a>

## FStudioTelemetry::GetSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 368 · function

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::GetSpan(const FName Name)
```

AST · строки 368–371

```
370 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->GetSpan(Name) : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1577648"></a>

## FStudioTelemetry::GetSessionSpan

Source/Runtime/StudioTelemetry/Private/StudioTelemetry.cpp, строка 373 · function

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::GetSessionSpan() const
```

AST · строки 373–376

```
375 Возвращает AnalyticsTracer.IsValid() ? AnalyticsTracer->GetSessionSpan() : TSharedPtr<IAnalyticsSpan>()
```

<a id="sym-1577649"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/StudioTelemetry/Private/StudioTelemetryLog.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogStudioTelemetry,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
StudioTelemetry plugin logging
```

<a id="sym-1577650"></a>

## FStudioTelemetry::IsAvailable

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 31 · function

```
bool FStudioTelemetry::IsAvailable()
```

AST · строки 31–31

```
31 Возвращает FStudioTelemetry::Get().IsSessionRunning()
```

<a id="sym-1577651"></a>

## FStudioTelemetry::Get

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 34 · prototype

```
FStudioTelemetry & FStudioTelemetry::Get()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577630)

Комментарий исходника

```
Access to the module singleton
```

<a id="sym-1577652"></a>

## FStudioTelemetry::GetProvider

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 37 · prototype

```
TWeakPtr<IAnalyticsProvider> FStudioTelemetry::GetProvider(const FString & ProviderName)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577641)

Комментарий исходника

```
Access to the a specific named analytics provider within the system
```

<a id="sym-1577653"></a>

## FStudioTelemetry::GetProvider

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 40 · prototype

```
TWeakPtr<IAnalyticsProvider> FStudioTelemetry::GetProvider()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577640)

Комментарий исходника

```
Access to the broadcast analytics provider for the system
```

<a id="sym-1577654"></a>

## FStudioTelemetry::GetTracer

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 43 · prototype

```
TWeakPtr<IAnalyticsTracer> FStudioTelemetry::GetTracer()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577642)

Комментарий исходника

```
Access to the tracer for the system
```

<a id="sym-1577655"></a>

## FStudioTelemetry::StartSession

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 46 · prototype

```
bool FStudioTelemetry::StartSession()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577632)

Комментарий исходника

```
Starts a new analytics session. Returns true if the session was already running or started successfully
```

<a id="sym-1577656"></a>

## FStudioTelemetry::EndSession

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 49 · prototype

```
void FStudioTelemetry::EndSession()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577633)

Комментарий исходника

```
Ends an existing analytics session
```

<a id="sym-1577657"></a>

## FStudioTelemetry::IsSessionRunning

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 52 · prototype

```
bool FStudioTelemetry::IsSessionRunning() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577634)

Комментарий исходника

```
Is Session Running
```

<a id="sym-1577658"></a>

## FStudioTelemetry::RecordEvent

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 55 · prototype

```
void FStudioTelemetry::RecordEvent(const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577636)

Комментарий исходника

```
Thread safe method to record an event to all registered analytics providers
```

<a id="sym-1577659"></a>

## FStudioTelemetry::RecordEvent

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 58 · prototype

```
void FStudioTelemetry::RecordEvent(const FName CategoryName,const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577637)

Комментарий исходника

```
Thread safe method to record an event to all registered analytics providers
```

<a id="sym-1577660"></a>

## FStudioTelemetry::RecordEventToProvider

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 61 · prototype

```
void FStudioTelemetry::RecordEventToProvider(const FString & ProviderName,const FString & EventName,const TArray<FAnalyticsEventAttribute> & Attributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577639)

Комментарий исходника

```
Thread safe method to record an event to the specifically named analytics provider
```

<a id="sym-1577661"></a>

## FStudioTelemetry::FlushEvents

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 64 · prototype

```
void FStudioTelemetry::FlushEvents()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577638)

Комментарий исходника

```
Thread safe method to flush all events on all registered analytics providers
```

<a id="sym-1577662"></a>

## FStudioTelemetry::StartSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 67 · prototype

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::StartSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577643)

Комментарий исходника

```
Start a new span specifying the parent
```

<a id="sym-1577663"></a>

## FStudioTelemetry::StartSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 70 · prototype

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::StartSpan(const FName Name,TSharedPtr<IAnalyticsSpan> ParentSpan,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577644)

Комментарий исходника

```
Start a new span specifying the parent
```

<a id="sym-1577664"></a>

## FStudioTelemetry::EndSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 73 · prototype

```
bool FStudioTelemetry::EndSpan(TSharedPtr<IAnalyticsSpan> Span,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577645)

Комментарий исходника

```
End an existing span
```

<a id="sym-1577665"></a>

## FStudioTelemetry::EndSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 76 · prototype

```
bool FStudioTelemetry::EndSpan(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={})
```

[Разбор связанной реализации](symbols-1578.md#sym-1577646)

Комментарий исходника

```
End an existing span by name
```

<a id="sym-1577666"></a>

## FStudioTelemetry::GetSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 79 · prototype

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::GetSpan(const FName Name)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577647)

Комментарий исходника

```
Get an active span by name, non active spans will not be available
```

<a id="sym-1577667"></a>

## FStudioTelemetry::GetSessionSpan

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 82 · prototype

```
TSharedPtr<IAnalyticsSpan> FStudioTelemetry::GetSessionSpan() const
```

[Разбор связанной реализации](symbols-1578.md#sym-1577648)

Комментарий исходника

```
Get the root session span
```

<a id="sym-1577668"></a>

## FStudioTelemetry::SetRecordEventCallback

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 85 · prototype

```
void FStudioTelemetry::SetRecordEventCallback(OnRecordEventCallback)
```

[Разбор связанной реализации](symbols-1578.md#sym-1577631)

Комментарий исходника

```
Callback for interception of telemetry events recording that can be used by Developers to send telemetry events to their own back end, though it is recommended that Developers implement their own IAnalyticsProvider via their own IAnalyticsProviderModule
```

<a id="sym-1577669"></a>

## FStudioTelemetry::DECLARE_MULTICAST_DELEGATE

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 88 · prototype

```
FStudioTelemetry::DECLARE_MULTICAST_DELEGATE(FOnStartSession)
```

Явное объявление · строки 88–88

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStartSession). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1577670"></a>

## FStudioTelemetry::GetOnStartSession

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 89 · function

```
FOnStartSession & FStudioTelemetry::GetOnStartSession()
```

Границы Ctags · строки 89–89

```
89 Возвращает OnStartSession
```

<a id="sym-1577671"></a>

## FStudioTelemetry::DECLARE_MULTICAST_DELEGATE

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 91 · prototype

```
FStudioTelemetry::DECLARE_MULTICAST_DELEGATE(FOnEndSession)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnEndSession). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1577672"></a>

## FStudioTelemetry::GetOnEndSession

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 92 · function

```
FOnEndSession & FStudioTelemetry::GetOnEndSession()
```

Границы Ctags · строки 92–92

```
92 Возвращает OnEndSession
```

<a id="sym-1577673"></a>

## FStudioTelemetry::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 94 · prototype

```
FStudioTelemetry::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnRecordEvent,const FString &,const TArray<FAnalyticsEventAttribute> &)
```

Явное объявление · строки 94–94

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnRecordEvent,const FString &,const TArray<FAnalyticsEventAttribute> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1577674"></a>

## FStudioTelemetry::GetOnRecordEvent

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 95 · function

```
FOnRecordEvent & FStudioTelemetry::GetOnRecordEvent()
```

Границы Ctags · строки 95–95

```
95 Возвращает OnRecordEvent
```

<a id="sym-1577675"></a>

## FStudioTelemetry::FSessionScope::FSessionScope

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 101 · function

```
FStudioTelemetry::FSessionScope::FSessionScope()
```

AST · строки 101–104

```
103 Вызывает FStudioTelemetry::Get().StartSession()
```

<a id="sym-1577676"></a>

## FStudioTelemetry::FSessionScope::~FSessionScope

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 106 · function

```
FStudioTelemetry::FSessionScope::~FSessionScope()
```

AST · строки 106–109

```
108 Вызывает FStudioTelemetry::Get().EndSession()
```

<a id="sym-1577677"></a>

## FStudioTelemetry::FSpanScope::FSpanScope

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 116 · function

```
FStudioTelemetry::FSpanScope::FSpanScope(const FName Name,const TArray<FAnalyticsEventAttribute> & AdditionalAttributes={} )
```

AST · строки 116–122

```
118 Если (FStudioTelemetry::Get().IsAvailable())
120   Записывает в Span значение FStudioTelemetry::Get().StartSpan(Name, AdditionalAttributes)
```

<a id="sym-1577678"></a>

## FStudioTelemetry::FSpanScope::~FSpanScope

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 124 · function

```
FStudioTelemetry::FSpanScope::~FSpanScope()
```

AST · строки 124–130

```
126 Если (FStudioTelemetry::Get().IsAvailable())
128   Вызывает FStudioTelemetry::Get().EndSpan(Span)
```

<a id="sym-1577679"></a>

## FStudioTelemetry::LoadConfiguration

Source/Runtime/StudioTelemetry/Public/StudioTelemetry.h, строка 139 · prototype

```
void FStudioTelemetry::LoadConfiguration()
```

[Разбор связанной реализации](symbols-1578.md#sym-1577635)

Комментарий исходника

```
Configure the plugin
```

<a id="sym-1577680"></a>

## syms_version_string

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 10 · function

```
SYMS_API SYMS_String8 syms_version_string(void)
```

Возвращает результат syms_str8_lit с аргументами SYMS_VERSION_STR. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–12

```
11 Возвращает syms_str8_lit(SYMS_VERSION_STR)
```

<a id="sym-1577681"></a>

## syms_make_u64_range

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 18 · function

```
SYMS_API SYMS_U64Range syms_make_u64_range(SYMS_U64 min,SYMS_U64 max)
```

AST · строки 18–21

```
19 Объявляет — SYMS_U64Range result = {min, max};
20 Возвращает (result)
```

<a id="sym-1577682"></a>

## syms_make_u64_inrange

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 24 · function

```
SYMS_API SYMS_U64Range syms_make_u64_inrange(SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 size)
```

AST · строки 24–28

```
25 Вызывает SYMS_ASSERT(range.min + offset + size <= range.max)
26 Объявляет — SYMS_U64Range result = syms_make_u64_range(range.min + offset, range.min + offset + size);
27 Возвращает result
```

<a id="sym-1577683"></a>

## syms_u64_range_size

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 31 · function

```
SYMS_API SYMS_U64 syms_u64_range_size(SYMS_U64Range range)
```

AST · строки 31–34

```
32 Объявляет — SYMS_U64 result = range.max - range.min;
33 Возвращает (result)
```

<a id="sym-1577684"></a>

## syms_hash_djb2

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 40 · function

```
SYMS_API SYMS_U64 syms_hash_djb2(SYMS_String8 string)
```

AST · строки 40–43

```
41 Объявляет — SYMS_U64 result = syms_hash_djb2_continue(string, syms_hash_djb2_initial);
42 Возвращает (result)
```

<a id="sym-1577685"></a>

## syms_hash_djb2_continue

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 46 · function

```
SYMS_API SYMS_U64 syms_hash_djb2_continue(SYMS_String8 string,SYMS_U64 intermediate_hash)
```

AST · строки 46–54

```
47 Объявляет — SYMS_U8 *ptr = string.str;
48 Объявляет — SYMS_U8 *opl = string.str + string.size;
49 Объявляет — SYMS_U64 result = intermediate_hash;
50 Цикл — for (; ptr < opl; ptr += 1)
51   Записывает в result значение ((result << 5) + result) + (*ptr)
53 Возвращает (result)
```

<a id="sym-1577686"></a>

## syms_hash_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 57 · function

```
SYMS_API SYMS_U64 syms_hash_u64(SYMS_U64 x)
```

AST · строки 57–61

```
58 Объявляет — SYMS_U64 a = (x >> 10) | (x << 54);
59 Объявляет — SYMS_U64 b = a*5381;
60 Возвращает (b)
```

<a id="sym-1577687"></a>

## syms_serial_first_field

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 70 · function

```
SYMS_API SYMS_SerialField * syms_serial_first_field(SYMS_SerialType * type)
```

AST · строки 70–76

```
71 Объявляет — SYMS_SerialField *result = 0;
72 Если (type->kind == SYMS_SerialTypeKind_Struct)
73   Записывает в result значение (SYMS_SerialField*)type->children
75 Возвращает (result)
```

<a id="sym-1577688"></a>

## syms_serial_first_value

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 79 · function

```
SYMS_API SYMS_SerialValue * syms_serial_first_value(SYMS_SerialType * type)
```

AST · строки 79–85

```
80 Объявляет — SYMS_SerialValue *result = 0;
81 Если (type->kind == SYMS_SerialTypeKind_Enum)
82   Записывает в result значение (SYMS_SerialValue*)type->children
84 Возвращает (result)
```

<a id="sym-1577689"></a>

## syms_serial_first_flag

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 88 · function

```
SYMS_API SYMS_SerialFlag * syms_serial_first_flag(SYMS_SerialType * type)
```

AST · строки 88–94

```
89 Объявляет — SYMS_SerialFlag *result = 0;
90 Если (type->kind == SYMS_SerialTypeKind_Flags)
91   Записывает в result значение (SYMS_SerialFlag*)type->children
93 Возвращает (result)
```

<a id="sym-1577690"></a>

## syms_serial_value_from_enum_value

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 97 · function

```
SYMS_API SYMS_SerialValue * syms_serial_value_from_enum_value(SYMS_SerialType * type,SYMS_U64 value)
```

AST · строки 97–108

```
98 Объявляет — SYMS_SerialValue *result = &syms_null_serial_value;
99 Если (type->kind == SYMS_SerialTypeKind_Enum)
100   Объявляет — SYMS_U64 enum_idx = type->enum_index_from_value(value);
101   Если (enum_idx < type->child_count)
103     Объявляет — SYMS_SerialValue *values = (SYMS_SerialValue*)type->children;
104     Записывает в result значение values + type->enum_index_from_value(value)
107 Возвращает (result)
```

<a id="sym-1577691"></a>

## syms_serial_flag_from_bit_offset

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 111 · function

```
SYMS_API SYMS_SerialFlag * syms_serial_flag_from_bit_offset(SYMS_SerialType * type,SYMS_U64 bit_off)
```

AST · строки 111–127

```
112 Объявляет — SYMS_SerialFlag *result = &syms_null_serial_flag;
115 Если (type->kind == SYMS_SerialTypeKind_Enum && bit_off < type->basic_size)
116   Объявляет — SYMS_U64 child_count = type->child_count;
117   Объявляет — SYMS_SerialFlag *flag = (SYMS_SerialFlag*)type->children;
118   Объявляет — SYMS_U32 bit = (1 << (SYMS_U32)bit_off);
119   Цикл — for (SYMS_U64 i = 0; i < child_count; i += 1, flag += 1)
120     Если ((flag->mask & bit) == bit)
121       Записывает в result значение flag
122       Выходит из ближайшего цикла или switch — break;
126 Возвращает (result)
```

<a id="sym-1577692"></a>

## syms_string_list_from_flags

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 130 · function

```
SYMS_API SYMS_String8List syms_string_list_from_flags(SYMS_Arena * arena,SYMS_SerialType * type,SYMS_U32 flags)
```

AST · строки 130–145

```
134 Объявляет — SYMS_String8List result = {0};
135 Если (type != 0)
136   Объявляет — SYMS_U32 flag_count = type->child_count;
137   Объявляет — SYMS_SerialFlag *flag = syms_serial_first_flag(type);
138   Цикл — for (SYMS_U32 i = 0; i < flag_count; i += 1, flag += 1)
139     Если (flag->mask == 1 && ((flags >> flag->bitshift) & 1))
140       Вызывает syms_string_list_push(arena, &result, flag->name)
144 Возвращает (result)
```

<a id="sym-1577693"></a>

## syms_enum_index_from_value_identity

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 148 · function

```
SYMS_API SYMS_U64 syms_enum_index_from_value_identity(SYMS_U64 v)
```

AST · строки 148–148

```
148 Возвращает (v)
```

<a id="sym-1577694"></a>

## syms_codepoint_is_whitespace

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 154 · function

```
SYMS_API SYMS_B32 syms_codepoint_is_whitespace(SYMS_U32 codepoint)
```

AST · строки 154–157

```
155 Возвращает (codepoint == ' ' || codepoint == '\n' || codepoint == '\r' || codepoint == '\t' || codepoint == '\f' || codepoint == '\v')
```

<a id="sym-1577695"></a>

## syms_lowercase_from_codepoint

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 160 · function

```
SYMS_API SYMS_U32 syms_lowercase_from_codepoint(SYMS_U32 codepoint)
```

AST · строки 160–165

```
161 Если (codepoint >= 'A' && codepoint <= 'Z')
162   Обновляет codepoint операцией += с 'a' - 'A'
164 Возвращает codepoint
```

<a id="sym-1577696"></a>

## syms_str8

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 169 · function

```
SYMS_API SYMS_String8 syms_str8(SYMS_U8 * str,SYMS_U64 size)
```

AST · строки 169–172

```
170 Объявляет — SYMS_String8 result = {str, size};
171 Возвращает (result)
```

<a id="sym-1577697"></a>

## syms_str8_cstring

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 175 · function

```
SYMS_API SYMS_String8 syms_str8_cstring(char * str)
```

AST · строки 175–181

```
176 Объявляет — SYMS_U8 *first = (SYMS_U8*)str;
177 Объявляет — SYMS_U8 *ptr = first;
178 Цикл — for (;*ptr != 0; ptr += 1)
178   Операция — ;
179 Объявляет — SYMS_String8 result = syms_str8_range(first, ptr);
180 Возвращает (result)
```

<a id="sym-1577698"></a>

## syms_str8_range

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 184 · function

```
SYMS_API SYMS_String8 syms_str8_range(SYMS_U8 * first,SYMS_U8 * opl)
```

AST · строки 184–187

```
185 Объявляет — SYMS_String8 result = {first, (SYMS_U64)(opl - first)};
186 Возвращает (result)
```

<a id="sym-1577699"></a>

## syms_str8_skip_chop_whitespace

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 190 · function

```
SYMS_API SYMS_String8 syms_str8_skip_chop_whitespace(SYMS_String8 str)
```

AST · строки 190–207

```
191 Объявляет — SYMS_U8 *opl = str.str + str.size;
192 Объявляет — SYMS_U8 *first = str.str;
193 Цикл — for (;first < opl; first += 1)
194   Если (!syms_codepoint_is_whitespace(*first))
195     Выходит из ближайшего цикла или switch — break;
198 Объявляет — SYMS_U8 *last = opl - 1;
199 Цикл — for (;last >= first; last -= 1)
200   Если (!syms_codepoint_is_whitespace(*last))
201     Выходит из ближайшего цикла или switch — break;
204 Обновляет last операцией += с 1
205 Объявляет — SYMS_String8 result = syms_str8_range(first, last);
206 Возвращает (result)
```

<a id="sym-1577700"></a>

## syms_string_match

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 210 · function

```
SYMS_API SYMS_B32 syms_string_match(SYMS_String8 a,SYMS_String8 b,SYMS_StringMatchFlags flags)
```

AST · строки 210–243

```
211 Объявляет — SYMS_B32 result = syms_false;
212 Если (a.size == b.size || (flags & SYMS_StringMatchFlag_RightSideSloppy))
213   Объявляет — SYMS_U64 size = SYMS_MIN(a.size, b.size);
214   Записывает в result значение syms_true
215   Если (size > 0)
217     Объявляет — SYMS_B32 case_insensitive = (flags & SYMS_StringMatchFlag_CaseInsensitive);
218     Объявляет — SYMS_B32 slash_insensitive = (flags & SYMS_StringMatchFlag_SlashInsensitive);
221     Объявляет — SYMS_U8 *aptr = a.str;
222     Объявляет — SYMS_U8 *bptr = b.str;
223     Объявляет — SYMS_U8 *bopl = bptr + size;
224     Цикл — for (;bptr < bopl; aptr += 1, bptr += 1)
225       Объявляет — SYMS_U8 at = *aptr;
226       Объявляет — SYMS_U8 bt = *bptr;
227       Если (case_insensitive)
228         Записывает в at значение syms_lowercase_from_codepoint(at)
229         Записывает в bt значение syms_lowercase_from_codepoint(bt)
231       Если (slash_insensitive)
232         Записывает в at значение (at == '\\' ? '/' : at)
233         Записывает в bt значение (bt == '\\' ? '/' : bt)
235       Если (at != bt)
236         Записывает в result значение syms_false
237         Выходит из ближайшего цикла или switch — break;
242 Возвращает (result)
```

<a id="sym-1577701"></a>

## syms_decode_utf8

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 246 · function

```
SYMS_API SYMS_U8 * syms_decode_utf8(SYMS_U8 * p,SYMS_U32 * dst)
```

AST · строки 246–261

```
248 Объявляет — SYMS_U32 res, n;
249 Выбор ветви — switch (*p & 0xf0)
250   Ветка 0xf0
250     Записывает в res значение *p & 0x07
250     Записывает в n значение 3
250     Выходит из ближайшего цикла или switch — break;
251   Ветка 0xe0
251     Записывает в res значение *p & 0x0f
251     Записывает в n значение 2
251     Выходит из ближайшего цикла или switch — break;
252   Ветка 0xd0
253   Ветка 0xc0
253     Записывает в res значение *p & 0x1f
253     Записывает в n значение 1
253     Выходит из ближайшего цикла или switch — break;
254   Ветка default
254     Записывает в res значение *p
254     Записывает в n значение 0
254     Выходит из ближайшего цикла или switch — break;
256 Цикл с условием — while (n--)
257   Записывает в res значение (res << 6) | (*(++p) & 0x3f)
259 Записывает в *dst значение res
260 Возвращает p + 1
```

<a id="sym-1577702"></a>

## syms_string_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 264 · function

```
SYMS_API void syms_string_list_push_node(SYMS_String8Node * node,SYMS_String8List * list,SYMS_String8 string)
```

AST · строки 264–269

```
265 Записывает в node->string значение string
266 Вызывает SYMS_QueuePush(list->first, list->last, node)
267 Обновляет list->node_count операцией += с 1
268 Обновляет list->total_size операцией += с string.size
```

<a id="sym-1577703"></a>

## syms_string_list_push_node_front

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 272 · function

```
SYMS_API void syms_string_list_push_node_front(SYMS_String8Node * node,SYMS_String8List * list,SYMS_String8 string)
```

AST · строки 272–279

```
275 Записывает в node->string значение string
276 Вызывает SYMS_QueuePushFront(list->first, list->last, node)
277 Обновляет list->node_count операцией += с 1
278 Обновляет list->total_size операцией += с string.size
```

<a id="sym-1577704"></a>

## syms_string_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 282 · function

```
SYMS_API void syms_string_list_push(SYMS_Arena * arena,SYMS_String8List * list,SYMS_String8 string)
```

AST · строки 282–285

```
283 Объявляет — SYMS_String8Node *node = syms_push_array(arena, SYMS_String8Node, 1);
284 Вызывает syms_string_list_push_node(node, list, string)
```

<a id="sym-1577705"></a>

## syms_string_list_push_front

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 288 · function

```
SYMS_API void syms_string_list_push_front(SYMS_Arena * arena,SYMS_String8List * list,SYMS_String8 string)
```

AST · строки 288–291

```
289 Объявляет — SYMS_String8Node *node = syms_push_array(arena, SYMS_String8Node, 1);
290 Вызывает syms_string_list_push_node_front(node, list, string)
```

<a id="sym-1577706"></a>

## syms_string_list_concat

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 294 · function

```
SYMS_API SYMS_String8List syms_string_list_concat(SYMS_String8List * left,SYMS_String8List * right)
```

AST · строки 294–312

```
295 Объявляет — SYMS_String8List result = {0};
296 Записывает в result.node_count значение left->node_count + right->node_count
297 Записывает в result.total_size значение left->total_size + right->total_size
298 Если (left->last != 0)
299   Записывает в left->last->next значение right->first
301 Записывает в result.first значение left->first
302 Если (result.first == 0)
303   Записывает в result.first значение right->first
305 Записывает в result.last значение right->last
306 Если (result.last == 0)
307   Записывает в result.last значение left->last
309 Вызывает syms_memzero_struct(left)
310 Вызывает syms_memzero_struct(right)
311 Возвращает (result)
```

<a id="sym-1577707"></a>

## syms_string_list_join

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 315 · function

```
SYMS_API SYMS_String8 syms_string_list_join(SYMS_Arena * arena,SYMS_String8List * list,SYMS_StringJoin * join_ptr)
```

AST · строки 315–350

```
317 Объявляет — SYMS_StringJoin join = {0};
318 Если (join_ptr != 0)
319   Вызывает syms_memmove(&join, join_ptr, sizeof(join))
323 Объявляет — SYMS_String8 result = {0};
324 Записывает в result.size значение list->total_size + join.pre.size + join.post.size
325 Если (list->node_count >= 2)
326   Обновляет result.size операцией += с (list->node_count - 1)*join.sep.size
328 Записывает в result.str значение syms_push_array(arena, SYMS_U8, result.size + 1)
331 Объявляет — SYMS_U8 *ptr = result.str;
332 Вызывает syms_memmove(ptr, join.pre.str, join.pre.size)
333 Обновляет ptr операцией += с join.pre.size
334 Цикл — for (SYMS_String8Node *node = list->first, *next = 0; node != 0; node = next)
337   Вызывает syms_memmove(ptr, node->string.str, node->string.size)
338   Обновляет ptr операцией += с node->string.size
339   Записывает в next значение node->next
340   Если (next != 0)
341     Вызывает syms_memmove(ptr, join.sep.str, join.sep.size)
342     Обновляет ptr операцией += с join.sep.size
345 Вызывает syms_memmove(ptr, join.post.str, join.post.size)
346 Обновляет ptr операцией += с join.post.size
347 Записывает в *ptr значение 0
349 Возвращает (result)
```

<a id="sym-1577708"></a>

## syms_push_string_copy

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 353 · function

```
SYMS_API SYMS_String8 syms_push_string_copy(SYMS_Arena * arena,SYMS_String8 string)
```

AST · строки 353–358

```
354 Объявляет — SYMS_String8 result = syms_str8(syms_push_array(arena, SYMS_U8, string.size+1), string.size);
355 Вызывает syms_memmove(result.str, string.str, string.size)
356 Записывает в result.str[string.size] значение 0
357 Возвращает result
```

<a id="sym-1577709"></a>

## syms_string_trunc_symbol_heuristic

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 361 · function

```
SYMS_API SYMS_String8 syms_string_trunc_symbol_heuristic(SYMS_String8 string)
```

AST · строки 361–387

```
362 Объявляет — SYMS_U8 *opl = string.str + string.size;
364 Объявляет — SYMS_U8 *b = string.str;
365 Цикл — for (;b < opl; b += 1)
366   Объявляет — SYMS_U8 c = *b;
367   Объявляет — SYMS_B32 ident = (('A' <= c && c <= 'Z') || ('a' <= c && c <= 'z') || ('0' <= c && c <= '9') || c == '_' || c == '$' || c == ':' || c >= 128);
371   Если (!ident)
372     Выходит из ближайшего цикла или switch — break;
376 Объявляет — SYMS_U8 *a = b;
377 Цикл — for (;a > string.str;)
378   Обновляет a операцией -= с 1
379   Если (*a == ':')
380     Обновляет a операцией += с 1
381     Выходит из ближайшего цикла или switch — break;
385 Объявляет — SYMS_String8 result = syms_str8_range(a, b);
386 Возвращает (result)
```

<a id="sym-1577710"></a>

## syms_string_split

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 390 · function

```
SYMS_API SYMS_String8List syms_string_split(SYMS_Arena * arena,SYMS_String8 input,SYMS_U32 delimiter)
```

AST · строки 390–416

```
392 Объявляет — SYMS_String8List result;
393 Вызывает syms_memzero_struct(&result)
395 Объявляет — SYMS_U8 *ptr = input.str;
396 Объявляет — SYMS_U8 *end = input.str + input.size;
397 Объявляет — SYMS_U64 size = 0;
398 Цикл — for (;;)
399   Объявляет — SYMS_U32 cp = 0;
400   Объявляет — SYMS_U8 *pn = syms_decode_utf8(ptr, &cp);
401   Если (cp == delimiter)
402     Объявляет — SYMS_String8 split = syms_str8(ptr - size, size);
403     Вызывает syms_string_list_push(arena, &result, split)
404     Записывает в size значение 0
405   Иначе
405     Если (pn >= end || cp == 0)
406       Вызывает SYMS_ASSERT(pn == end)
407       Объявляет — SYMS_String8 last = syms_str8(pn - size, size);
408       Вызывает syms_string_list_push(arena, &result, last)
409       Выходит из ближайшего цикла или switch — break;
411   Обновляет size операцией += с 1
412   Записывает в ptr значение pn
415 Возвращает result
```

<a id="sym-1577711"></a>

## syms_u64_from_string

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 422 · function

```
SYMS_API SYMS_U64 syms_u64_from_string(SYMS_String8 str,SYMS_U32 radix)
```

AST с фрагментами · строки 422–475

```
428 Объявляет — SYMS_LOCAL SYMS_U8 v_from_c[32] = { 0x00,0x01,0x02,0x03,0x04,0x05,0x06,0x07, 0x08,0x09,0xFF,0xFF,0xFF,0xFF,0xFF,0xFF, 0xFF,0x0A,0x0B,0x0C,0x0D,0x0E,0x0F,0xFF, 0xFF,0xFF,0xFF,0xFF,0xFF,0xFF,0xFF,0xFF, };
442 Объявляет — SYMS_LOCAL SYMS_B8 m_from_c[32] = { 0,0,0,0,0,0,1,1, 1,0,0,0,1,0,0,0, 0,0,0,0,0,0,0,0, 0,0,0,0,0,0,0,0, };
454 Объявляет — SYMS_U64 result = 0;
455 Если (2 <= radix && radix <= 16)
456   Объявляет — SYMS_U8 *ptr = str.str;
457   Объявляет — SYMS_U8 *opl = str.str + str.size;
458   Цикл — for (; ptr < opl; ptr += 1)
459     Объявляет — SYMS_U8 x = *ptr;
460     Объявляет — SYMS_B8 mask = m_from_c[x >> 3];
461     Если (!mask)
462       Записывает в result значение 0
463       Выходит из ближайшего цикла или switch — break;
465     Объявляет — SYMS_U8 value = (v_from_c[(x - 0x30)%0x20]);
466     Если (value >= radix)
467       Записывает в result значение 0
468       Выходит из ближайшего цикла или switch — break;
470     Обновляет result операцией *= с radix
471     Обновляет result операцией += с value
474 Возвращает (result)
```

<a id="sym-1577712"></a>

## syms_s64_from_string_c_rules

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 478 · function

```
SYMS_API SYMS_S64 syms_s64_from_string_c_rules(SYMS_String8 str)
```

AST · строки 478–518

```
479 Объявляет — SYMS_U8 *ptr = str.str;
480 Объявляет — SYMS_U8 *opl = str.str + str.size;
483 Объявляет — SYMS_S64 sign = 1;
484 Цикл — for (;ptr < opl; ptr += 1)
485   Если (*ptr == '-')
486     Обновляет sign операцией *= с -1
488   Иначе
488     Если (*ptr == '+')
491     Иначе
492       Выходит из ближайшего цикла или switch — break;
497 Объявляет — SYMS_U32 radix = 10;
498 Если (ptr < opl && *ptr == '0')
499   Обновляет ptr операцией += с 1
500   Записывает в radix значение 010
501   Если (ptr < opl)
502     Если (*ptr == 'x')
503       Записывает в radix значение 0x10
504       Обновляет ptr операцией += с 1
506     Иначе
506       Если (*ptr == 'b')
507         Записывает в radix значение 2
508         Обновляет ptr операцией += с 1
514 Объявляет — SYMS_U64 x = syms_u64_from_string(syms_str8_range(ptr, opl), radix);
516 Объявляет — SYMS_S64 result = ((SYMS_S64)x)*sign;
517 Возвращает (result)
```

<a id="sym-1577713"></a>

## syms_string_from_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 521 · function

```
SYMS_API SYMS_String8 syms_string_from_u64(SYMS_Arena * arena,SYMS_U64 x)
```

AST · строки 521–551

```
522 Объявляет — SYMS_U8 buffer[64];
523 Объявляет — SYMS_U8 *ptr = buffer;
524 Если (x == 0)
525   Записывает в *ptr значение '0'
526   Обновляет ptr операцией += с 1
528 Иначе
529   Цикл — for (;;)
530     Записывает в *ptr значение (x%10) + '0'
531     Обновляет ptr операцией += с 1
532     Обновляет x операцией /= с 10
533     Если (x == 0)
534       Выходит из ближайшего цикла или switch — break;
538   Объявляет — SYMS_U8 *a = buffer;
539   Объявляет — SYMS_U8 *b = ptr - 1;
540   Цикл — for (;a < b;)
541     Объявляет — SYMS_U8 t = *a;
542     Записывает в *a значение *b
543     Записывает в *b значение t
544     Обновляет a операцией += с 1
545     Обновляет b операцией -= с 1
549 Объявляет — SYMS_String8 result = syms_push_string_copy(arena, syms_str8_range(buffer, ptr));
550 Возвращает (result)
```

<a id="sym-1577714"></a>

## syms_u64_range_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 557 · function

```
SYMS_API void syms_u64_range_list_push_node(SYMS_U64RangeNode * node,SYMS_U64RangeList * list,SYMS_U64Range range)
```

AST · строки 557–561

```
558 Вызывает SYMS_QueuePush(list->first, list->last, node)
559 Обновляет list->node_count операцией += с 1
560 Записывает в node->range значение range
```

<a id="sym-1577715"></a>

## syms_u64_range_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 564 · function

```
SYMS_API void syms_u64_range_list_push(SYMS_Arena * arena,SYMS_U64RangeList * list,SYMS_U64Range range)
```

AST · строки 564–567

```
565 Объявляет — SYMS_U64RangeNode *node = syms_push_array(arena, SYMS_U64RangeNode, 1);
566 Вызывает syms_u64_range_list_push_node(node, list, range)
```

<a id="sym-1577716"></a>

## syms_u64_range_list_concat

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 570 · function

```
SYMS_API void syms_u64_range_list_concat(SYMS_U64RangeList * list,SYMS_U64RangeList * to_push)
```

AST · строки 570–582

```
572 Если (list->last == 0)
574   Записывает в *list значение *to_push
576 Иначе
576   Если (to_push->first != 0)
578     Записывает в list->last->next значение to_push->first
579     Записывает в list->last значение to_push->last
580     Обновляет list->node_count операцией += с to_push->node_count
```

<a id="sym-1577717"></a>

## syms_u64_range_array_from_list

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 585 · function

```
SYMS_API SYMS_U64RangeArray syms_u64_range_array_from_list(SYMS_Arena * arena,SYMS_U64RangeList * list)
```

AST · строки 585–601

```
586 Объявляет — SYMS_U64RangeArray result = {0};
587 Записывает в result.count значение list->node_count
588 Записывает в result.ranges значение syms_push_array(arena, SYMS_U64Range, result.count)
589 Объявляет — SYMS_U64Range *range_ptr = result.ranges;
590 Объявляет — SYMS_U64Range *range_opl = result.ranges + result.count;
591 Цикл — for (SYMS_U64RangeNode *node = list->first; node != 0 && range_ptr < range_opl; node = node->next, range_ptr += 1)
594   Записывает в *range_ptr значение node->range
596 Если (range_ptr < range_opl)
597   Вызывает syms_arena_put_back(arena, (range_opl - range_ptr)*sizeof(*range_ptr))
598   Записывает в result.count значение (range_ptr - result.ranges)
600 Возвращает (result)
```

<a id="sym-1577718"></a>

## syms_u64_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 607 · function

```
SYMS_API void syms_u64_list_push_node(SYMS_U64Node * node,SYMS_U64List * list,SYMS_U64 v)
```

AST · строки 607–611

```
608 Вызывает SYMS_QueuePush(list->first, list->last, node)
609 Обновляет list->count операцией += с 1
610 Записывает в node->u64 значение v
```

<a id="sym-1577719"></a>

## syms_u64_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 614 · function

```
SYMS_API void syms_u64_list_push(SYMS_Arena * arena,SYMS_U64List * list,SYMS_U64 v)
```

AST · строки 614–617

```
615 Объявляет — SYMS_U64Node *node = syms_push_array(arena, SYMS_U64Node, 1);
616 Вызывает syms_u64_list_push_node(node, list, v)
```

<a id="sym-1577720"></a>

## syms_u64_list_concat_in_place

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 620 · function

```
SYMS_API void syms_u64_list_concat_in_place(SYMS_U64List * dst,SYMS_U64List * src)
```

AST · строки 620–630

```
621 Если (dst->last == 0)
622   Записывает в *dst значение *src
624 Иначе
624   Если (src->first != 0)
625     Записывает в dst->last->next значение src->first
626     Записывает в dst->last значение src->last
627     Обновляет dst->count операцией += с src->count
629 Вызывает syms_memzero_struct(src)
```

<a id="sym-1577721"></a>

## syms_u64_array_from_list

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 633 · function

```
SYMS_API SYMS_U64Array syms_u64_array_from_list(SYMS_Arena * arena,SYMS_U64List * list)
```

AST · строки 633–644

```
634 Объявляет — SYMS_U64Array result = {0};
635 Записывает в result.u64 значение syms_push_array(arena, SYMS_U64, list->count)
636 Записывает в result.count значение list->count
637 Объявляет — SYMS_U64 *ptr = result.u64;
638 Цикл — for (SYMS_U64Node *node = list->first; node != 0; node = node->next, ptr += 1)
641   Записывает в *ptr значение node->u64
643 Возвращает (result)
```

<a id="sym-1577722"></a>

## syms_1based_checked_lookup_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 651 · function

```
SYMS_API SYMS_U64 syms_1based_checked_lookup_u64(SYMS_U64 * u64,SYMS_U64 count,SYMS_U64 n)
```

AST · строки 651–657

```
652 Объявляет — SYMS_U64 result = 0;
653 Если (1 <= n && n <= count)
654   Записывает в result значение u64[n - 1]
656 Возвращает (result)
```

<a id="sym-1577723"></a>

## syms_arena_push_align

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 664 · function

```
SYMS_API void syms_arena_push_align(SYMS_Arena * arena,SYMS_U64 pow2_boundary)
```

AST · строки 664–669

```
665 Объявляет — SYMS_U64 pos = syms_arena_get_pos(arena);
666 Объявляет — SYMS_U64 next_pos = SYMS_AlignPow2(pos, pow2_boundary);
667 Объявляет — SYMS_U64 align_amt = next_pos - pos;
668 Вызывает syms_arena_push(arena, align_amt)
```

<a id="sym-1577724"></a>

## syms_arena_put_back

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 672 · function

```
SYMS_API void syms_arena_put_back(SYMS_Arena * arena,SYMS_U64 amount)
```

AST · строки 672–679

```
673 Объявляет — SYMS_U64 pos = syms_arena_get_pos(arena);
674 Объявляет — SYMS_U64 new_pos = 0;
675 Если (pos >= amount)
676   Записывает в new_pos значение pos - amount
678 Вызывает syms_arena_pop_to(arena, new_pos)
```

<a id="sym-1577725"></a>

## syms_arena_temp_begin

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 682 · function

```
SYMS_API SYMS_ArenaTemp syms_arena_temp_begin(SYMS_Arena * arena)
```

AST · строки 682–686

```
683 Объявляет — SYMS_U64 pos = syms_arena_get_pos(arena);
684 Объявляет — SYMS_ArenaTemp result = {arena, pos};
685 Возвращает (result)
```

<a id="sym-1577726"></a>

## syms_arena_temp_end

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 689 · function

```
SYMS_API void syms_arena_temp_end(SYMS_ArenaTemp temp)
```

Передаёт управление syms_arena_pop_to с аргументами temp.arena, temp.pos. Сам вызов записан как отдельная инструкция.

AST · строки 689–691

```
690 Вызывает syms_arena_pop_to(temp.arena, temp.pos)
```

<a id="sym-1577727"></a>

## syms_get_scratch

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 694 · function

```
SYMS_API SYMS_ArenaTemp syms_get_scratch(SYMS_Arena ** conflicts,SYMS_U64 conflict_count)
```

AST · строки 694–704

```
696 Объявляет — SYMS_Arena *compatible_arena = syms_get_implicit_thread_arena(conflicts, conflict_count);
699 Объявляет — SYMS_ArenaTemp result = {0};
700 Если (compatible_arena != 0)
701   Записывает в result значение syms_arena_temp_begin(compatible_arena)
703 Возвращает (result)
```

<a id="sym-1577728"></a>

## syms_sort_node_push

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 710 · function

```
SYMS_API SYMS_SortNode * syms_sort_node_push(SYMS_Arena * arena,SYMS_SortNode ** stack,SYMS_SortNode ** free_stack,SYMS_U64 first,SYMS_U64 opl)
```

AST · строки 710–723

```
712 Объявляет — SYMS_SortNode *result = *free_stack;
713 Если (result != 0)
714   Вызывает SYMS_StackPop(*free_stack)
716 Иначе
717   Записывает в result значение syms_push_array(arena, SYMS_SortNode, 1)
719 Вызывает SYMS_StackPush(*stack, result)
720 Записывает в result->first значение first
721 Записывает в result->opl значение opl
722 Возвращает (result)
```

<a id="sym-1577729"></a>

## syms_set_lane

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 731 · function

```
SYMS_API void syms_set_lane(SYMS_U64 lane)
```

Выполняет присваивание syms_thread_lane из lane. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 731–733

```
732 Записывает в syms_thread_lane значение lane
```

<a id="sym-1577730"></a>

## syms_get_lane

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 736 · function

```
SYMS_API SYMS_U64 syms_get_lane(void)
```

AST · строки 736–738

```
737 Возвращает (syms_thread_lane)
```

<a id="sym-1577731"></a>

## syms_based_range_ptr

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 744 · function

```
SYMS_API void * syms_based_range_ptr(void * base,SYMS_U64Range range,SYMS_U64 offset)
```

AST · строки 744–750

```
745 Объявляет — void *result = 0;
746 Если (offset < syms_u64_range_size(range))
747   Записывает в result значение ((char*)base + range.min + offset)
749 Возвращает (result)
```

<a id="sym-1577732"></a>

## syms_based_range_read

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 753 · function

```
SYMS_API SYMS_U64 syms_based_range_read(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 out_size,void * out)
```

AST · строки 753–762

```
754 Объявляет — SYMS_U64 result = 0;
755 Объявляет — void *ptr = syms_based_range_ptr(base, range, offset);
756 Если (ptr != 0)
757   Объявляет — SYMS_U64 max_size = syms_u64_range_size(range) - offset;
758   Записывает в result значение SYMS_ClampTop(out_size, max_size)
759   Вызывает syms_memmove(out, ptr, result)
761 Возвращает (result)
```

<a id="sym-1577733"></a>

## syms_based_range_read_uleb128

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 765 · function

```
SYMS_API SYMS_U64 syms_based_range_read_uleb128(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 * out_value)
```

AST · строки 765–789

```
767 Объявляет — SYMS_U64 value = 0;
768 Объявляет — SYMS_U64 bytes_read = 0;
769 Объявляет — SYMS_U64 shift = 0;
770 Объявляет — SYMS_U8 byte = 0;
771 Цикл — for(SYMS_U64 read_offset = offset; syms_based_range_read_struct(base, range, read_offset, &byte) == 1; read_offset += 1)
775   Обновляет bytes_read операцией += с 1
776   Объявляет — SYMS_U8 val = byte & 0x7fu;
777   Обновляет value операцией |= с ((SYMS_U64)val) << shift
778   Если ((byte&0x80u) == 0)
780     Выходит из ближайшего цикла или switch — break;
782   Обновляет shift операцией += с 7u
784 Если (out_value != 0)
786   Записывает в *out_value значение value
788 Возвращает bytes_read
```

<a id="sym-1577734"></a>

## syms_based_range_read_sleb128

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 792 · function

```
SYMS_API SYMS_U64 syms_based_range_read_sleb128(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_S64 * out_value)
```

AST · строки 792–820

```
794 Объявляет — SYMS_U64 value = 0;
795 Объявляет — SYMS_U64 bytes_read = 0;
796 Объявляет — SYMS_U64 shift = 0;
797 Объявляет — SYMS_U8 byte = 0;
798 Цикл — for(SYMS_U64 read_offset = offset; syms_based_range_read_struct(base, range, read_offset, &byte) == 1; read_offset += 1)
802   Обновляет bytes_read операцией += с 1
803   Объявляет — SYMS_U8 val = byte & 0x7fu;
804   Обновляет value операцией |= с ((SYMS_U64)val) << shift
805   Обновляет shift операцией += с 7u
806   Если ((byte&0x80u) == 0)
808     Если (shift < sizeof(value) * 8 && (byte & 0x40u) != 0)
810       Обновляет value операцией |= с -(SYMS_S64)(1ull << shift)
812     Выходит из ближайшего цикла или switch — break;
815 Если (out_value != 0)
817   Записывает в *out_value значение value
819 Возвращает bytes_read
```

<a id="sym-1577735"></a>

## syms_based_range_read_string

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 823 · function

```
SYMS_API SYMS_String8 syms_based_range_read_string(void * base,SYMS_U64Range range,SYMS_U64 offset)
```

AST · строки 823–834

```
824 Объявляет — SYMS_String8 result = {0};
825 Объявляет — char *ptr = (char *)syms_based_range_ptr(base, range, offset);
826 Если (ptr != 0)
827   Объявляет — char *first = ptr;
828   Объявляет — char *opl = (char*)base + range.max;
829   Цикл — for (;ptr < opl && *ptr != 0; ptr += 1)
829     Операция — ;
830   Записывает в result.str значение (SYMS_U8*)first
831   Записывает в result.size значение (SYMS_U64)(ptr - first)
833 Возвращает (result)
```

<a id="sym-1577736"></a>

## syms_memory_view_make

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 840 · function

```
SYMS_API SYMS_MemoryView syms_memory_view_make(SYMS_String8 data,SYMS_U64 base)
```

AST · строки 840–846

```
841 Объявляет — SYMS_MemoryView result = {0};
842 Записывает в result.data значение data.str
843 Записывает в result.addr_first значение base
844 Записывает в result.addr_opl значение base + data.size
845 Возвращает (result)
```

<a id="sym-1577737"></a>

## syms_memory_view_read

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 849 · function

```
SYMS_API SYMS_B32 syms_memory_view_read(SYMS_MemoryView * memview,SYMS_U64 addr,SYMS_U64 size,void * ptr)
```

AST · строки 849–858

```
850 Объявляет — SYMS_B32 result = syms_false;
851 Если (memview->addr_first <= addr && addr <= addr + size && addr + size <= memview->addr_opl)
854   Записывает в result значение syms_true
855   Вызывает syms_memmove(ptr, (SYMS_U8*)memview->data + addr - memview->addr_first, size)
857 Возвращает (result)
```

<a id="sym-1577738"></a>

## syms_unwind_result_missed_read

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 861 · function

```
SYMS_API void syms_unwind_result_missed_read(SYMS_UnwindResult * unwind_result,SYMS_U64 addr)
```

AST · строки 861–865

```
862 Записывает в unwind_result->dead значение syms_true
863 Записывает в unwind_result->missed_read значение syms_true
864 Записывает в unwind_result->missed_read_addr значение addr
```

<a id="sym-1577739"></a>

## syms_bswap_u16

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 871 · function

```
SYMS_API SYMS_U16 syms_bswap_u16(SYMS_U16 x)
```

AST · строки 871–876

```
873 Объявляет — SYMS_U16 result = (((x & 0xFF00) >> 8) | ((x & 0x00FF) << 8));
875 Возвращает result
```

<a id="sym-1577740"></a>

## syms_bswap_u32

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 879 · function

```
SYMS_API SYMS_U32 syms_bswap_u32(SYMS_U32 x)
```

AST · строки 879–886

```
881 Объявляет — SYMS_U32 result = (((x & 0xFF000000) >> 24) | ((x & 0x00FF0000) >> 8) | ((x & 0x0000FF00) << 8) | ((x & 0x000000FF) << 24));
885 Возвращает result
```

<a id="sym-1577741"></a>

## syms_bswap_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 889 · function

```
SYMS_API SYMS_U64 syms_bswap_u64(SYMS_U64 x)
```

AST · строки 889–901

```
892 Объявляет — SYMS_U64 result = (((x & 0xFF00000000000000ULL) >> 56) | ((x & 0x00FF000000000000ULL) >> 40) | ((x & 0x0000FF0000000000ULL) >> 24) | ((x & 0x000000FF00000000ULL) >> 8) | ((x & 0x00000000FF000000ULL) << 8) | ((x & 0x0000000000FF0000ULL) << 24) | ((x & 0x000000000000FF00ULL) << 40) | ((x & 0x00000000000000FFULL) << 56));
900 Возвращает result
```

<a id="sym-1577742"></a>

## syms_bswap_bytes

Source/Runtime/SymsLib/syms/core/base/syms_base.c, строка 904 · function

```
SYMS_API void syms_bswap_bytes(void * p,SYMS_U64 size)
```

AST · строки 904–910

```
906 Цикл — for(SYMS_U32 i = 0, k = size - 1; i < size / 2; ++i, --k)
908   Вызывает SYMS_Swap(SYMS_U8, ((SYMS_U8*)p)[k], ((SYMS_U8*)p)[i])
```

<a id="sym-1577743"></a>

## syms_version_string

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 439 · prototype

```
SYMS_C_LINKAGE_BEGIN SYMS_API SYMS_String8 syms_version_string(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577744"></a>

## syms_make_u64_range

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 444 · prototype

```
SYMS_API SYMS_U64Range syms_make_u64_range(SYMS_U64 min,SYMS_U64 max)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1152](symbols-1579.md#sym-1578025)

<a id="sym-1577745"></a>

## syms_make_u64_inrange

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 445 · prototype

```
SYMS_API SYMS_U64Range syms_make_u64_inrange(SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577746"></a>

## syms_u64_range_size

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 446 · prototype

```
SYMS_API SYMS_U64 syms_u64_range_size(SYMS_U64Range range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577747"></a>

## syms_hash_djb2

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 452 · prototype

```
SYMS_API SYMS_U64 syms_hash_djb2(SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577748"></a>

## syms_hash_djb2_continue

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 453 · prototype

```
SYMS_API SYMS_U64 syms_hash_djb2_continue(SYMS_String8 string,SYMS_U64 intermediate_hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577749"></a>

## syms_hash_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 455 · prototype

```
SYMS_API SYMS_U64 syms_hash_u64(SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577750"></a>

## syms_serial_first_field

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 465 · prototype

```
SYMS_API SYMS_SerialField * syms_serial_first_field(SYMS_SerialType * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577751"></a>

## syms_serial_first_value

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 466 · prototype

```
SYMS_API SYMS_SerialValue * syms_serial_first_value(SYMS_SerialType * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577752"></a>

## syms_serial_first_flag

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 467 · prototype

```
SYMS_API SYMS_SerialFlag * syms_serial_first_flag(SYMS_SerialType * type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577753"></a>

## syms_serial_value_from_enum_value

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 469 · prototype

```
SYMS_API SYMS_SerialValue * syms_serial_value_from_enum_value(SYMS_SerialType * type,SYMS_U64 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577754"></a>

## syms_serial_flag_from_bit_offset

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 470 · prototype

```
SYMS_API SYMS_SerialFlag * syms_serial_flag_from_bit_offset(SYMS_SerialType * type,SYMS_U64 bit_off)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577755"></a>

## syms_string_list_from_flags

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 472 · prototype

```
SYMS_API SYMS_String8List syms_string_list_from_flags(SYMS_Arena * arena,SYMS_SerialType * type,SYMS_U32 flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577756"></a>

## syms_enum_index_from_value_identity

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 474 · prototype

```
SYMS_API SYMS_U64 syms_enum_index_from_value_identity(SYMS_U64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577757"></a>

## syms_codepoint_is_whitespace

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 479 · prototype

```
SYMS_API SYMS_B32 syms_codepoint_is_whitespace(SYMS_U32 codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577758"></a>

## syms_lowercase_from_codepoint

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 480 · prototype

```
SYMS_API SYMS_U32 syms_lowercase_from_codepoint(SYMS_U32 codepoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577759"></a>

## syms_str8

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 486 · prototype

```
SYMS_API SYMS_String8 syms_str8(SYMS_U8 * str,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577760"></a>

## syms_str8_cstring

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 487 · prototype

```
SYMS_API SYMS_String8 syms_str8_cstring(char * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577761"></a>

## syms_str8_range

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 488 · prototype

```
SYMS_API SYMS_String8 syms_str8_range(SYMS_U8 * first,SYMS_U8 * opl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577762"></a>

## syms_str8_skip_chop_whitespace

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 490 · prototype

```
SYMS_API SYMS_String8 syms_str8_skip_chop_whitespace(SYMS_String8 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577763"></a>

## syms_string_match

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 492 · prototype

```
SYMS_API SYMS_B32 syms_string_match(SYMS_String8 a,SYMS_String8 b,SYMS_StringMatchFlags flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577764"></a>

## syms_decode_utf8

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 493 · prototype

```
SYMS_API SYMS_U8 * syms_decode_utf8(SYMS_U8 * p,SYMS_U32 * dst)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577765"></a>

## syms_string_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 495 · prototype

```
SYMS_API void syms_string_list_push_node(SYMS_String8Node * node,SYMS_String8List * list,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 284](symbols-1578.md#sym-1577704) · [строка 326](symbols-1579.md#sym-1578317)

<a id="sym-1577766"></a>

## syms_string_list_push_node_front

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 497 · prototype

```
SYMS_API void syms_string_list_push_node_front(SYMS_String8Node * node,SYMS_String8List * list,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 290](symbols-1578.md#sym-1577705)

<a id="sym-1577767"></a>

## syms_string_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 499 · prototype

```
SYMS_API void syms_string_list_push(SYMS_Arena * arena,SYMS_String8List * list,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 140](symbols-1578.md#sym-1577692) · [строка 403](symbols-1578.md#sym-1577710) · [строка 37](symbols-1578.md#sym-1577808) · [строка 117](symbols-1578.md#sym-1577814)

<a id="sym-1577768"></a>

## syms_string_list_push_front

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 500 · prototype

```
SYMS_API void syms_string_list_push_front(SYMS_Arena * arena,SYMS_String8List * list,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 706](symbols-1579.md#sym-1578919)

<a id="sym-1577769"></a>

## syms_string_list_concat

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 501 · prototype

```
SYMS_API SYMS_String8List syms_string_list_concat(SYMS_String8List * left,SYMS_String8List * right)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577770"></a>

## syms_string_list_join

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 504 · prototype

```
SYMS_API SYMS_String8 syms_string_list_join(SYMS_Arena * arena,SYMS_String8List * list,SYMS_StringJoin * join)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577771"></a>

## syms_push_string_copy

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 505 · prototype

```
SYMS_API SYMS_String8 syms_push_string_copy(SYMS_Arena * arena,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577772"></a>

## syms_string_trunc_symbol_heuristic

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 507 · prototype

```
SYMS_API SYMS_String8 syms_string_trunc_symbol_heuristic(SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577773"></a>

## syms_string_split

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 509 · prototype

```
SYMS_API SYMS_String8List syms_string_split(SYMS_Arena * arena,SYMS_String8 input,SYMS_U32 delimiter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577774"></a>

## syms_u64_from_string

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 514 · prototype

```
SYMS_API SYMS_U64 syms_u64_from_string(SYMS_String8 str,SYMS_U32 radix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577775"></a>

## syms_s64_from_string_c_rules

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 515 · prototype

```
SYMS_API SYMS_S64 syms_s64_from_string_c_rules(SYMS_String8 str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577776"></a>

## syms_string_from_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 517 · prototype

```
SYMS_API SYMS_String8 syms_string_from_u64(SYMS_Arena * arena,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577777"></a>

## syms_u64_range_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 522 · prototype

```
SYMS_API void syms_u64_range_list_push_node(SYMS_U64RangeNode * node,SYMS_U64RangeList * list,SYMS_U64Range range)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 566](symbols-1578.md#sym-1577715)

<a id="sym-1577778"></a>

## syms_u64_range_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 523 · prototype

```
SYMS_API void syms_u64_range_list_push(SYMS_Arena * arena,SYMS_U64RangeList * list,SYMS_U64Range range)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1324](symbols-1578.md#sym-1577896) · [строка 893](symbols-1579.md#sym-1578014) · [строка 1304](symbols-1579.md#sym-1578028) · [строка 1685](symbols-1579.md#sym-1578036)

<a id="sym-1577779"></a>

## syms_u64_range_list_concat

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 524 · prototype

```
SYMS_API void syms_u64_range_list_concat(SYMS_U64RangeList * list,SYMS_U64RangeList * to_push)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 2816](symbols-1579.md#sym-1578058)

<a id="sym-1577780"></a>

## syms_u64_range_array_from_list

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 526 · prototype

```
SYMS_API SYMS_U64RangeArray syms_u64_range_array_from_list(SYMS_Arena * arena,SYMS_U64RangeList * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577781"></a>

## syms_u64_list_push_node

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 531 · prototype

```
SYMS_API void syms_u64_list_push_node(SYMS_U64Node * node,SYMS_U64List * list,SYMS_U64 v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 616](symbols-1578.md#sym-1577719)

<a id="sym-1577782"></a>

## syms_u64_list_push

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 532 · prototype

```
SYMS_API void syms_u64_list_push(SYMS_Arena * arena,SYMS_U64List * list,SYMS_U64 v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577783"></a>

## syms_u64_list_concat_in_place

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 533 · prototype

```
SYMS_API void syms_u64_list_concat_in_place(SYMS_U64List * dst,SYMS_U64List * src)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577784"></a>

## syms_u64_array_from_list

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 534 · prototype

```
SYMS_API SYMS_U64Array syms_u64_array_from_list(SYMS_Arena * arena,SYMS_U64List * list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577785"></a>

## syms_1based_checked_lookup_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 539 · prototype

```
SYMS_API SYMS_U64 syms_1based_checked_lookup_u64(SYMS_U64 * u64,SYMS_U64 count,SYMS_U64 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577786"></a>

## syms_arena_push_align

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 555 · prototype

```
SYMS_API void syms_arena_push_align(SYMS_Arena * arena,SYMS_U64 boundary)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 982](symbols-1578.md#sym-1577887)

<a id="sym-1577787"></a>

## syms_arena_put_back

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 556 · prototype

```
SYMS_API void syms_arena_put_back(SYMS_Arena * arena,SYMS_U64 amount)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 597](symbols-1578.md#sym-1577717) · [строка 304](symbols-1578.md#sym-1577869) · [строка 864](symbols-1579.md#sym-1578652) · [строка 906](symbols-1579.md#sym-1578653)

<a id="sym-1577788"></a>

## syms_arena_temp_begin

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 558 · prototype

```
SYMS_API SYMS_ArenaTemp syms_arena_temp_begin(SYMS_Arena * arena)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577789"></a>

## syms_arena_temp_end

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 559 · prototype

```
SYMS_API void syms_arena_temp_end(SYMS_ArenaTemp frame)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1406](symbols-1578.md#sym-1577896) · [строка 1085](symbols-1579.md#sym-1578019) · [строка 4196](symbols-1579.md#sym-1578083) · [строка 4639](symbols-1579.md#sym-1578093)

<a id="sym-1577790"></a>

## syms_get_scratch

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 566 · prototype

```
SYMS_API SYMS_ArenaTemp syms_get_scratch(SYMS_Arena ** conflicts,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577791"></a>

## syms_sort_node_push

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 574 · prototype

```
SYMS_API SYMS_SortNode * syms_sort_node_push(SYMS_Arena * arena,SYMS_SortNode ** stack,SYMS_SortNode ** free_stack,SYMS_U64 first,SYMS_U64 opl)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 603](symbols-1579.md#sym-1578643)

<a id="sym-1577792"></a>

## syms_set_lane

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 580 · prototype

```
SYMS_API void syms_set_lane(SYMS_U64 lane)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577793"></a>

## syms_get_lane

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 581 · prototype

```
SYMS_API SYMS_U64 syms_get_lane(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577794"></a>

## syms_based_range_ptr

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 586 · prototype

```
SYMS_API void * syms_based_range_ptr(void * base,SYMS_U64Range range,SYMS_U64 offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577795"></a>

## syms_based_range_read

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 587 · prototype

```
SYMS_API SYMS_U64 syms_based_range_read(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 out_size,void * out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1574](symbols-1579.md#sym-1578034) · [строка 25](symbols-1579.md#sym-1578283) · [строка 189](symbols-1579.md#sym-1578991) · [строка 460](symbols-1580.md#sym-1579496)

<a id="sym-1577796"></a>

## syms_based_range_read_uleb128

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 588 · prototype

```
SYMS_API SYMS_U64 syms_based_range_read_uleb128(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_U64 * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577797"></a>

## syms_based_range_read_sleb128

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 589 · prototype

```
SYMS_API SYMS_U64 syms_based_range_read_sleb128(void * base,SYMS_U64Range range,SYMS_U64 offset,SYMS_S64 * out_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577798"></a>

## syms_based_range_read_string

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 591 · prototype

```
SYMS_API SYMS_String8 syms_based_range_read_string(void * base,SYMS_U64Range range,SYMS_U64 offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577799"></a>

## syms_memory_view_make

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 598 · prototype

```
SYMS_API SYMS_MemoryView syms_memory_view_make(SYMS_String8 data,SYMS_U64 base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577800"></a>

## syms_memory_view_read

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 599 · prototype

```
SYMS_API SYMS_B32 syms_memory_view_read(SYMS_MemoryView * memview,SYMS_U64 addr,SYMS_U64 size,void * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577801"></a>

## syms_unwind_result_missed_read

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 604 · prototype

```
SYMS_API void syms_unwind_result_missed_read(SYMS_UnwindResult * unwind_result,SYMS_U64 addr)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 308](symbols-1580.md#sym-1579493) · [строка 351](symbols-1580.md#sym-1579523) · [строка 557](symbols-1580.md#sym-1579524)

<a id="sym-1577802"></a>

## syms_bswap_u16

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 609 · prototype

```
SYMS_API SYMS_U16 syms_bswap_u16(SYMS_U16 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577803"></a>

## syms_bswap_u32

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 610 · prototype

```
SYMS_API SYMS_U32 syms_bswap_u32(SYMS_U32 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577804"></a>

## syms_bswap_u64

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 611 · prototype

```
SYMS_API SYMS_U64 syms_bswap_u64(SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577805"></a>

## syms_bswap_bytes

Source/Runtime/SymsLib/syms/core/base/syms_base.h, строка 612 · prototype

```
SYMS_API void syms_bswap_bytes(void * p,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577806"></a>

## syms_push_stringfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 12 · function

```
SYMS_API SYMS_String8 syms_push_stringfv__dev(SYMS_Arena * arena,char * fmt,va_list args)
```

AST · строки 12–23

```
14 Объявляет — va_list args2;
15 Вызывает va_copy(args2, args)
16 Объявляет — SYMS_U32 needed_bytes = vsnprintf(0, 0, fmt, args) + 1;
17 Объявляет — SYMS_String8 result = {0};
18 Записывает в result.str значение syms_push_array(arena, SYMS_U8, needed_bytes)
19 Записывает в result.size значение vsnprintf((char*)result.str, needed_bytes, fmt, args2)
20 Записывает в result.str[result.size] значение 0
21 Вызывает va_end(args2)
22 Возвращает (result)
```

<a id="sym-1577807"></a>

## syms_push_stringf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 26 · function

```
SYMS_API SYMS_String8 syms_push_stringf__dev(SYMS_Arena * arena,char * fmt,...)
```

AST · строки 26–32

```
27 Объявляет — va_list args;
28 Вызывает va_start(args, fmt)
29 Объявляет — SYMS_String8 result = syms_push_stringfv__dev(arena, fmt, args);
30 Вызывает va_end(args)
31 Возвращает (result)
```

<a id="sym-1577808"></a>

## syms_string_list_pushfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 35 · function

```
SYMS_API void syms_string_list_pushfv__dev(SYMS_Arena * arena,SYMS_String8List * list,char * fmt,va_list args)
```

AST · строки 35–38

```
36 Объявляет — SYMS_String8 string = syms_push_stringfv__dev(arena, fmt, args);
37 Вызывает syms_string_list_push(arena, list, string)
```

<a id="sym-1577809"></a>

## syms_string_list_pushf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 41 · function

```
SYMS_API void syms_string_list_pushf__dev(SYMS_Arena * arena,SYMS_String8List * list,char * fmt,...)
```

AST · строки 41–46

```
42 Объявляет — va_list args;
43 Вызывает va_start(args, fmt)
44 Вызывает syms_string_list_pushfv__dev(arena, list, fmt, args)
45 Вызывает va_end(args)
```

<a id="sym-1577810"></a>

## syms_log_set_filter__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 59 · function

```
SYMS_API void syms_log_set_filter__dev(SYMS_LogFeatures features,SYMS_U64 uid)
```

AST · строки 59–62

```
60 Записывает в syms_log_filter_features__dev значение features
61 Записывает в syms_log_filter_uid__dev значение uid
```

<a id="sym-1577811"></a>

## syms_log_open__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 71 · function

```
SYMS_API SYMS_U32 syms_log_open__dev(SYMS_B32 enabled)
```

AST · строки 71–77

```
72 Объявляет — SYMS_U32 prev_state = syms_log_state__dev;
73 Объявляет — SYMS_B32 new_is_enabled = (enabled && prev_state != 1);
74 Объявляет — SYMS_U32 new_state = new_is_enabled ? 2 : 1;
75 Записывает в syms_log_state__dev значение new_state
76 Возвращает (prev_state)
```

<a id="sym-1577812"></a>

## syms_log_close__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 80 · function

```
SYMS_API void syms_log_close__dev(SYMS_U32 prev_state)
```

Выполняет присваивание syms_log_state__dev из prev_state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 80–82

```
81 Записывает в syms_log_state__dev значение prev_state
```

<a id="sym-1577813"></a>

## syms_log_is_enabled__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 85 · function

```
SYMS_API SYMS_B32 syms_log_is_enabled__dev(void)
```

AST · строки 85–88

```
86 Объявляет — SYMS_B32 result = (syms_log_state__dev == 2);
87 Возвращает (result)
```

<a id="sym-1577814"></a>

## syms_log_open_annotated__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 91 · function

```
SYMS_API SYMS_U32 syms_log_open_annotated__dev(SYMS_LogFeatures features,SYMS_U64 uid)
```

AST с фрагментами · строки 91–134

```
92 Объявляет — SYMS_LogFeatures filter_features = syms_log_filter_features__dev;
93 Объявляет — SYMS_U64 filter_uid = syms_log_filter_uid__dev;
94 Объявляет — SYMS_B32 enable = ((filter_features == 0 || (filter_features & features) != 0) && (uid == 0 || filter_uid == 0 || uid == filter_uid));
96 Объявляет — SYMS_U32 result = syms_log_open__dev(enable);
97 Объявляет — SYMS_B32 is_enabled = (syms_log_state__dev == 2);
98 Если (is_enabled)
99   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
102   Объявляет — SYMS_String8List features_list = {0};
103   Цикл — for (SYMS_U32 i = 0; i < 1; i += 1)
104     Объявляет — SYMS_U32 bit = (1 << i);
105     Если ((features & bit) != 0)
106       Объявляет — SYMS_String8 feature_str = {0};
107       Выбор ветви — switch (bit)
108         Ветка SYMS_LogFeature_LineTable
108           Записывает в feature_str значение syms_str8_lit("line_table")
108           Выходит из ближайшего цикла или switch — break;
109         Ветка SYMS_LogFeature_DwarfUnitRanges
109           Записывает в feature_str значение syms_str8_lit("dwarf_unit_ranges")
109           Выходит из ближайшего цикла или switch — break;
110         Ветка SYMS_LogFeature_DwarfTags
110           Записывает в feature_str значение syms_str8_lit("dwarf_tags")
110           Выходит из ближайшего цикла или switch — break;
111         Ветка SYMS_LogFeature_DwarfUnwind
111           Записывает в feature_str значение syms_str8_lit("dwarf_unwind")
111           Выходит из ближайшего цикла или switch — break;
112         Ветка SYMS_LogFeature_DwarfCFILookup
112           Записывает в feature_str значение syms_str8_lit("dwarf_cfi_lookup")
112           Выходит из ближайшего цикла или switch — break;
113         Ветка SYMS_LogFeature_DwarfCFIDecode
113           Записывает в feature_str значение syms_str8_lit("dwarf_cfi_decode")
113           Выходит из ближайшего цикла или switch — break;
114         Ветка SYMS_LogFeature_DwarfCFIApply
114           Записывает в feature_str значение syms_str8_lit("dwarf_cfi_apply")
114           Выходит из ближайшего цикла или switch — break;
115         Ветка SYMS_LogFeature_PEEpilog
115           Записывает в feature_str значение syms_str8_lit("pe_epilog")
115           Выходит из ближайшего цикла или switch — break;
117       Вызывает syms_string_list_push(scratch.arena, &features_list, feature_str)
120   Объявляет — SYMS_String8 features = syms_str8_lit("misc");
121   Если (features_list.first != 0)
122     Объявляет — SYMS_StringJoin join = {0};
123     Записывает в join.sep значение syms_str8_lit(" ")
124     Записывает в features значение syms_string_list_join(scratch.arena, &features_list, &join)
128   Объявляет — SYMS_String8 string = syms_push_stringf__dev(scratch.arena, "logging [%.*s %" SYMS_PRIu64 "]\n", syms_expand_string(features), uid);
130   Вызывает SYMS_LOG_RAW_APPEND(string)
131   Вызывает syms_release_scratch(scratch)
133 Возвращает (result)
```

<a id="sym-1577815"></a>

## syms_logfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 137 · function

```
SYMS_API void syms_logfv__dev(char * fmt,va_list args)
```

AST · строки 137–145

```
138 Объявляет — SYMS_B32 is_enabled = (syms_log_state__dev == 2);
139 Если (is_enabled)
140   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
141   Объявляет — SYMS_String8 string = syms_push_stringfv__dev(scratch.arena, fmt, args);
142   Вызывает SYMS_LOG_RAW_APPEND(string)
143   Вызывает syms_release_scratch(scratch)
```

<a id="sym-1577816"></a>

## syms_logf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 148 · function

```
SYMS_API void syms_logf__dev(char * fmt,...)
```

AST · строки 148–153

```
149 Объявляет — va_list args;
150 Вызывает va_start(args, fmt)
151 Вызывает syms_logfv__dev(fmt, args)
152 Вызывает va_end(args)
```

<a id="sym-1577817"></a>

## syms_prof_equip_thread__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 174 · function

```
SYMS_API void syms_prof_equip_thread__dev(SYMS_ProfState * prof_state)
```

AST · строки 174–177

```
175 Записывает в syms_prof_state__dev значение prof_state
176 Вызывает MemoryZeroStruct(prof_state)
```

<a id="sym-1577818"></a>

## syms_prof_equip_thread_auto__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 180 · function

```
SYMS_API void syms_prof_equip_thread_auto__dev(void)
```

AST · строки 180–183

```
181 Объявляет — SYMS_ProfState *prof_state = (SYMS_ProfState*)SYMS_PROF_ALLOC(sizeof(SYMS_ProfState));
182 Вызывает syms_prof_equip_thread__dev(prof_state)
```

<a id="sym-1577819"></a>

## syms_prof_unequip_thread__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 186 · function

```
SYMS_API void syms_prof_unequip_thread__dev(void)
```

Выполняет присваивание syms_prof_state__dev из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–188

```
187 Записывает в syms_prof_state__dev значение 0
```

<a id="sym-1577820"></a>

## syms_prof_push__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 191 · function

```
SYMS_API SYMS_U64 * syms_prof_push__dev(void)
```

AST с фрагментами · строки 191–217

```
193 Объявляет — SYMS_LOCAL SYMS_U64 dummy[2];
194 Объявляет — SYMS_U64 *result = dummy;
195 Объявляет — SYMS_ProfState *prof_state = syms_prof_state__dev;
196 Если (prof_state != 0)
199   Объявляет — SYMS_ProfChain *chain = prof_state->current;
200   Если (chain == 0 || chain->ptr + 16 > (SYMS_U8*)chain + SYMS_PROF_BLOCK_SIZE)
201     Записывает в chain значение prof_state->free
202     Если (chain != 0)
203       Вызывает SYMS_StackPop(prof_state->free)
205     Иначе
206       Записывает в chain значение (SYMS_ProfChain*)SYMS_PROF_ALLOC(SYMS_PROF_BLOCK_SIZE)
208     Вызывает SYMS_QueuePush(prof_state->first, prof_state->current, chain)
209     Записывает в chain->ptr значение (SYMS_U8*)(chain + 1)
213   Записывает в result значение (SYMS_U64*)chain->ptr
214   Обновляет chain->ptr операцией += с 16
216 Возвращает (result)
```

<a id="sym-1577821"></a>

## syms_prof_paste__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 220 · function

```
SYMS_API void syms_prof_paste__dev(SYMS_ProfState * sub_state)
```

AST · строки 220–242

```
221 Объявляет — SYMS_ProfState *prof_state = syms_prof_state__dev;
222 Если (prof_state != 0 && sub_state != 0)
223   Если (sub_state->first != 0)
224     Если (prof_state->current == 0)
225       Записывает в prof_state->first значение sub_state->first
227     Иначе
228       Записывает в prof_state->current->next значение sub_state->first
230     Записывает в prof_state->current значение sub_state->current
232   Если (sub_state->free != 0)
233     Если (prof_state->free != 0)
234       Объявляет — SYMS_ProfChain *last_chain = sub_state->free;
235       Цикл — for (; last_chain->next != 0; last_chain = last_chain->next)
235         Операция — ;
236       Записывает в last_chain->next значение prof_state->free
238     Записывает в prof_state->free значение sub_state->free
240   Вызывает syms_memzero_struct(sub_state)
```

<a id="sym-1577822"></a>

## syms_prof_lock__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 245 · function

```
SYMS_API SYMS_ProfLock syms_prof_lock__dev(SYMS_Arena * arena)
```

AST · строки 245–267

```
246 Объявляет — SYMS_ProfLock result = {syms_prof_state__dev};
247 Записывает в syms_prof_state__dev значение 0
248 Если (result.state != 0)
249   Объявляет — SYMS_U64 chain_count = 0;
250   Цикл — for (SYMS_ProfChain *chain = result.state->first; chain != 0; chain = chain->next, chain_count += 1)
252     Операция — ;
254   Объявляет — SYMS_U64 size = chain_count*SYMS_PROF_BLOCK_SIZE;
255   Объявляет — SYMS_U8 *str = syms_push_array(arena, SYMS_U8, size);
256   Объявляет — SYMS_U8 *ptr = str;
257   Цикл — for (SYMS_ProfChain *chain = result.state->first; chain != 0; chain = chain->next)
260     Объявляет — SYMS_U64 chain_size = (SYMS_U64)(chain->ptr - (SYMS_U8*)(chain + 1));
261     Вызывает syms_memmove(ptr, (chain + 1), chain_size)
262     Обновляет ptr операцией += с chain_size
264   Записывает в result.data значение syms_str8_range(str, ptr)
266 Возвращает (result)
```

<a id="sym-1577823"></a>

## syms_prof_clear__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 270 · function

```
SYMS_API void syms_prof_clear__dev(SYMS_ProfLock lock)
```

AST · строки 270–279

```
271 Если (lock.state != 0)
272   Если (lock.state->current != 0)
273     Записывает в lock.state->current->next значение lock.state->free
274     Записывает в lock.state->free значение lock.state->first
276   Записывает в lock.state->first значение 0
277   Записывает в lock.state->current значение 0
```

<a id="sym-1577824"></a>

## syms_prof_unlock__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 282 · function

```
SYMS_API void syms_prof_unlock__dev(SYMS_ProfLock lock)
```

Выполняет присваивание syms_prof_state__dev из lock.state. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–284

```
283 Записывает в syms_prof_state__dev значение lock.state
```

<a id="sym-1577825"></a>

## syms_prof_tree__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 287 · function

```
SYMS_API SYMS_ProfTree syms_prof_tree__dev(SYMS_Arena * arena,SYMS_String8 data)
```

AST с фрагментами · строки 287–395

```
288 Объявляет — SYMS_ProfTree result = {0};
290 Если (data.size > 0)
292   Записывает в result.bucket_count значение 16381
293   Записывает в result.buckets значение syms_push_array_zero(arena, SYMS_ProfTreeNode*, result.bucket_count)
296   Записывает в result.root значение syms_push_array_zero(arena, SYMS_ProfTreeNode, 1)
298   Объявляет — SYMS_String8 key = syms_str8_lit("<root>");
299   Объявляет — SYMS_U64 hash = syms_hash_djb2(key);
300   Объявляет — SYMS_U64 index = hash%result.bucket_count;
301   Вызывает SYMS_StackPush(result.buckets[index], result.root)
302   Обновляет result.count операцией += с 1
303   Записывает в result.root->hash значение hash
304   Записывает в result.root->key значение key
308   Объявляет — SYMS_ProfTreeNode *tree_walk_ptr = result.root;
309   Объявляет — SYMS_U64 depth = 1;
310   Записывает в result.height значение 1
313   Объявляет — SYMS_U64 rounded_size = data.size&~15;
314   Объявляет — SYMS_U64 *ptr = (SYMS_U64*)data.str;
315   Объявляет — SYMS_U64 *opl = ptr + (rounded_size/8);
316   Цикл — for (;ptr < opl; ptr += 2)
317     Если (*ptr != 0)
319       Объявляет — char *label = (char*)(ptr[0]);
320       Объявляет — SYMS_U64 time_min = ptr[1];
323       Объявляет — SYMS_U64 parent_hash = tree_walk_ptr->hash;
324       Объявляет — SYMS_String8 key = syms_str8_cstring(label);
325       Объявляет — SYMS_U64 hash = syms_hash_djb2_continue(key, parent_hash);
326       Объявляет — SYMS_U64 index = hash%result.bucket_count;
329       Объявляет — SYMS_ProfTreeNode *tree_node = 0;
330       Цикл — for (SYMS_ProfTreeNode *bucket_node = result.buckets[index]; bucket_node != 0; bucket_node = bucket_node->next)
333         Если (bucket_node->hash == hash && syms_string_match(bucket_node->key, key, 0) && bucket_node->tree_parent == tree_walk_ptr)
336           Записывает в tree_node значение bucket_node
337           Выходит из ближайшего цикла или switch — break;
342       Если (tree_node == 0)
343         Записывает в tree_node значение syms_push_array_zero(arena, SYMS_ProfTreeNode, 1)
346         Вызывает SYMS_StackPush(result.buckets[index], tree_node)
347         Обновляет result.count операцией += с 1
348         Записывает в tree_node->hash значение hash
349         Записывает в tree_node->key значение key
352         Вызывает SYMS_QueuePush_N(tree_walk_ptr->tree_first, tree_walk_ptr->tree_last, tree_node, tree_next)
353         Записывает в tree_node->tree_parent значение tree_walk_ptr
357       Вызывает SYMS_ASSERT(tree_node->time_min == 0)
358       Записывает в tree_node->time_min значение time_min
361       Записывает в tree_walk_ptr значение tree_node
362       Обновляет depth операцией += с 1
363       Записывает в result.height значение SYMS_MAX(depth, result.height)
366       Записывает в result.max_key_size значение SYMS_MAX(result.max_key_size, key.size)
368     Иначе
370       Если (tree_walk_ptr->tree_parent == 0)
371         Записывает в tree_walk_ptr значение 0
372         Выходит из ближайшего цикла или switch — break;
376       Объявляет — SYMS_U64 time_max = ptr[1];
379       Обновляет tree_walk_ptr->count операцией += с 1
380       Обновляет tree_walk_ptr->total_time операцией += с time_max - tree_walk_ptr->time_min
381       Записывает в tree_walk_ptr->time_min значение 0
384       Записывает в tree_walk_ptr значение tree_walk_ptr->tree_parent
385       Обновляет depth операцией -= с 1
391   Вызывает SYMS_ASSERT(tree_walk_ptr == result.root)
394 Возвращает (result)
```

<a id="sym-1577826"></a>

## syms_prof_tree_sort_in_place__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 398 · function

```
SYMS_API void syms_prof_tree_sort_in_place__dev(SYMS_ProfTreeNode * root)
```

AST с фрагментами · строки 398–443

```
400 Если (root->tree_first != 0)
401   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
404   Объявляет — SYMS_U64 count = 0;
405   Цикл — for (SYMS_ProfTreeNode *node = root->tree_first; node != 0; node = node->tree_next, count += 1)
407     Операция — ;
410   Объявляет — SYMS_ProfTreeNode **array = syms_push_array(scratch.arena, SYMS_ProfTreeNode*, count);
412   Объявляет — SYMS_ProfTreeNode **ptr = array;
413   Цикл — for (SYMS_ProfTreeNode *node = root->tree_first; node != 0; node = node->tree_next, ptr += 1)
416     Записывает в *ptr значение node
421   Вызывает syms_prof_tree_sort_pointer_array__dev(array, count)
425   Объявляет — SYMS_ProfTreeNode **ptr = array;
426   Записывает в root->tree_first значение *ptr
427   Цикл — for (SYMS_U64 i = 1; i < count; i += 1, ptr += 1)
428     Записывает в ptr[0]->tree_next значение ptr[1]
430   Записывает в ptr[0]->tree_next значение 0
431   Записывает в root->tree_last значение *ptr
434   Вызывает syms_release_scratch(scratch)
438 Цикл — for (SYMS_ProfTreeNode *node = root->tree_first; node != 0; node = node->tree_next)
441   Вызывает syms_prof_tree_sort_in_place__dev(node)
```

<a id="sym-1577827"></a>

## syms_prof_tree_sort_pointer_array__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 446 · function

```
SYMS_API void syms_prof_tree_sort_pointer_array__dev(SYMS_ProfTreeNode ** array,SYMS_U64 count)
```

AST с фрагментами · строки 446–473

```
447 Если (count > 1)
448   Объявляет — SYMS_U64 last = count - 1;
451   Объявляет — SYMS_U64 mid = count/2;
452   Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_ProfTreeNode*, array[mid], array[last])
452   Операция — ;
455   Объявляет — SYMS_U64 key = array[last]->total_time;
456   Объявляет — SYMS_U64 j = 0;
457   Цикл — for (SYMS_U64 i = 0; i < last; i += 1)
458     Если (array[i]->total_time > key)
459       Если (j != i)
460         Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_ProfTreeNode*, array[i], array[j])
460         Операция — ;
462       Обновляет j операцией += с 1
466   Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_ProfTreeNode*, array[j], array[last])
466   Операция — ;
469   Объявляет — SYMS_U64 pivot = j;
470   Вызывает syms_prof_tree_sort_pointer_array__dev(array, pivot)
471   Вызывает syms_prof_tree_sort_pointer_array__dev(array + pivot + 1, (count - pivot - 1))
```

<a id="sym-1577828"></a>

## syms_prof_stringize_tree__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 476 · function

```
SYMS_API void syms_prof_stringize_tree__dev(SYMS_Arena * arena,SYMS_ProfTree * tree,SYMS_String8List * out)
```

AST · строки 476–479

```
477 Объявляет — SYMS_U64 align = tree->max_key_size + tree->height;
478 Вызывает syms_prof_stringize_tree__rec__dev(arena, tree->root, out, align, 0)
```

<a id="sym-1577829"></a>

## syms_prof_stringize_tree__rec__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 484 · function

```
SYMS_API void syms_prof_stringize_tree__rec__dev(SYMS_Arena * arena,SYMS_ProfTreeNode * node,SYMS_String8List * out,SYMS_U64 align,SYMS_U64 indent)
```

AST с фрагментами · строки 484–496

```
486 Объявляет — SYMS_LOCAL const char spaces[] = "                                                ";
487 Вызывает syms_string_list_pushf__dev(arena, out, "%.*s%-*.*s %12lluus [%8llu]\n", (int)indent, spaces, (int)(align - indent), syms_expand_string(node->key), node->total_time, node->count)
491 Цикл — for (SYMS_ProfTreeNode *child = node->tree_first; child != 0; child = child->tree_next)
494   Вызывает syms_prof_stringize_tree__rec__dev(arena, child, out, align, indent + 1)
```

<a id="sym-1577830"></a>

## syms_prof_stringize_basic__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.c, строка 499 · function

```
SYMS_API void syms_prof_stringize_basic__dev(SYMS_Arena * arena,SYMS_ProfLock lock,SYMS_String8List * out)
```

AST · строки 499–505

```
500 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
501 Объявляет — SYMS_ProfTree tree = syms_prof_tree__dev(scratch.arena, lock.data);
502 Вызывает syms_prof_tree_sort_in_place__dev(tree.root)
503 Вызывает syms_prof_stringize_tree__dev(arena, &tree, out)
504 Вызывает syms_release_scratch(scratch)
```

<a id="sym-1577831"></a>

## syms_push_stringfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 98 · prototype

```
SYMS_API SYMS_String8 syms_push_stringfv__dev(SYMS_Arena * arena,char * fmt,va_list args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577832"></a>

## syms_push_stringf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 99 · prototype

```
SYMS_API SYMS_String8 syms_push_stringf__dev(SYMS_Arena * arena,char * fmt,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577833"></a>

## syms_string_list_pushfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 101 · prototype

```
SYMS_API void syms_string_list_pushfv__dev(SYMS_Arena * arena,SYMS_String8List * list,char * fmt,va_list args)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 44](symbols-1578.md#sym-1577809)

<a id="sym-1577834"></a>

## syms_string_list_pushf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 103 · prototype

```
SYMS_API void syms_string_list_pushf__dev(SYMS_Arena * arena,SYMS_String8List * list,char * fmt,...)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 487](symbols-1578.md#sym-1577829)

<a id="sym-1577835"></a>

## syms_log_set_filter__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 123 · prototype

```
SYMS_API void syms_log_set_filter__dev(SYMS_LogFeatures features,SYMS_U64 uid)
```

[Одноимённые определения макроса](macros.md#macro-2363)

<a id="sym-1577836"></a>

## syms_log_open__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 125 · prototype

```
SYMS_API SYMS_U32 syms_log_open__dev(SYMS_B32 enabled)
```

[Одноимённые определения макроса](macros.md#macro-2361)

<a id="sym-1577837"></a>

## syms_log_close__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 126 · prototype

```
SYMS_API void syms_log_close__dev(SYMS_U32 prev_state)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577838"></a>

## syms_log_is_enabled__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 127 · prototype

```
SYMS_API SYMS_B32 syms_log_is_enabled__dev(void)
```

[Одноимённые определения макроса](macros.md#macro-2360)

<a id="sym-1577839"></a>

## syms_log_open_annotated__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 128 · prototype

```
SYMS_API SYMS_U32 syms_log_open_annotated__dev(SYMS_LogFeatures features,SYMS_U64 uid)
```

[Одноимённые определения макроса](macros.md#macro-2362)

<a id="sym-1577840"></a>

## syms_logfv__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 130 · prototype

```
SYMS_API void syms_logfv__dev(char * fmt,va_list args)
```

[Одноимённые определения макроса](macros.md#macro-2365)

Употребления имени в той же области · [строка 151](symbols-1578.md#sym-1577816)

<a id="sym-1577841"></a>

## syms_logf__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 131 · prototype

```
SYMS_API void syms_logf__dev(char * fmt,...)
```

[Одноимённые определения макроса](macros.md#macro-2364)

<a id="sym-1577842"></a>

## syms_prof_equip_thread__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 166 · prototype

```
SYMS_API void syms_prof_equip_thread__dev(SYMS_ProfState * prof_state)
```

[Одноимённые определения макроса](macros.md#macro-2367)

Употребления имени в той же области · [строка 182](symbols-1578.md#sym-1577818)

<a id="sym-1577843"></a>

## syms_prof_equip_thread_auto__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 167 · prototype

```
SYMS_API void syms_prof_equip_thread_auto__dev(void)
```

[Одноимённые определения макроса](macros.md#macro-2368)

<a id="sym-1577844"></a>

## syms_prof_unequip_thread__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 168 · prototype

```
SYMS_API void syms_prof_unequip_thread__dev(void)
```

[Одноимённые определения макроса](macros.md#macro-2378)

<a id="sym-1577845"></a>

## syms_prof_push__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 169 · prototype

```
SYMS_API SYMS_U64 * syms_prof_push__dev(void)
```

[Одноимённые определения макроса](macros.md#macro-2371)

<a id="sym-1577846"></a>

## syms_prof_paste__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 170 · prototype

```
SYMS_API void syms_prof_paste__dev(SYMS_ProfState * sub_state)
```

[Одноимённые определения макроса](macros.md#macro-2370)

<a id="sym-1577847"></a>

## syms_prof_lock__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 172 · prototype

```
SYMS_API SYMS_ProfLock syms_prof_lock__dev(SYMS_Arena * arena)
```

[Одноимённые определения макроса](macros.md#macro-2369)

<a id="sym-1577848"></a>

## syms_prof_clear__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 173 · prototype

```
SYMS_API void syms_prof_clear__dev(SYMS_ProfLock lock)
```

[Одноимённые определения макроса](macros.md#macro-2366)

<a id="sym-1577849"></a>

## syms_prof_unlock__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 174 · prototype

```
SYMS_API void syms_prof_unlock__dev(SYMS_ProfLock lock)
```

[Одноимённые определения макроса](macros.md#macro-2379)

<a id="sym-1577850"></a>

## syms_prof_tree__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 176 · prototype

```
SYMS_API SYMS_ProfTree syms_prof_tree__dev(SYMS_Arena * arena,SYMS_String8 data)
```

[Одноимённые определения макроса](macros.md#macro-2375)

<a id="sym-1577851"></a>

## syms_prof_tree_sort_in_place__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 177 · prototype

```
SYMS_API void syms_prof_tree_sort_in_place__dev(SYMS_ProfTreeNode * root)
```

[Одноимённые определения макроса](macros.md#macro-2376)

Употребления имени в той же области · [строка 502](symbols-1578.md#sym-1577830)

<a id="sym-1577852"></a>

## syms_prof_tree_sort_pointer_array__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 178 · prototype

```
SYMS_API void syms_prof_tree_sort_pointer_array__dev(SYMS_ProfTreeNode ** array,SYMS_U64 count)
```

[Одноимённые определения макроса](macros.md#macro-2377)

Употребления имени в той же области · [строка 421](symbols-1578.md#sym-1577826)

<a id="sym-1577853"></a>

## syms_prof_stringize_tree__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 181 · prototype

```
SYMS_API void syms_prof_stringize_tree__dev(SYMS_Arena * arena,SYMS_ProfTree * tree,SYMS_String8List * out)
```

[Одноимённые определения макроса](macros.md#macro-2373)

Употребления имени в той же области · [строка 503](symbols-1578.md#sym-1577830)

<a id="sym-1577854"></a>

## syms_prof_stringize_tree__rec__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 183 · prototype

```
SYMS_API void syms_prof_stringize_tree__rec__dev(SYMS_Arena * arena,SYMS_ProfTreeNode * node,SYMS_String8List * out,SYMS_U64 align,SYMS_U64 indent)
```

[Одноимённые определения макроса](macros.md#macro-2374)

Употребления имени в той же области · [строка 478](symbols-1578.md#sym-1577828)

<a id="sym-1577855"></a>

## syms_prof_stringize_basic__dev

Source/Runtime/SymsLib/syms/core/base/syms_dev.h, строка 186 · prototype

```
SYMS_API void syms_prof_stringize_basic__dev(SYMS_Arena * arena,SYMS_ProfLock lock,SYMS_String8List * out)
```

[Одноимённые определения макроса](macros.md#macro-2372)

<a id="sym-1577856"></a>

## syms_string_cons

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 10 · function

```
SYMS_API SYMS_String8 syms_string_cons(SYMS_Arena * arena,SYMS_StringCons * cons,SYMS_String8 string)
```

AST · строки 10–37

```
11 Вызывает SYMS_ProfBegin("syms_string_cons")
12 Объявляет — SYMS_String8 result = {0};
13 Если (SYMS_STRING_CONS_BUCKET_COUNT > 0 && string.size > 0)
14   Объявляет — SYMS_U64 hash = syms_hash_djb2(string);
15   Объявляет — SYMS_U64 bucket_index = hash%SYMS_STRING_CONS_BUCKET_COUNT;
16   Цикл — for (SYMS_StringConsNode *node = cons->buckets[bucket_index]; node != 0; node = node->next)
19     Если (node->hash == hash && syms_string_match(string, node->string, 0))
20       Записывает в result значение node->string
21       Выходит из ближайшего цикла или switch — break;
24   Если (result.str == 0)
26     Объявляет — SYMS_String8 stable_string = syms_push_string_copy(arena, string);
28     Объявляет — SYMS_StringConsNode *new_node = syms_push_array(arena, SYMS_StringConsNode, 1);
29     Вызывает SYMS_StackPush(cons->buckets[bucket_index], new_node)
30     Записывает в new_node->string значение stable_string
31     Записывает в new_node->hash значение hash
32     Записывает в result значение new_node->string
35 Вызывает SYMS_ProfEnd()
36 Возвращает (result)
```

<a id="sym-1577857"></a>

## syms_data_idx_cons_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 41 · function

```
SYMS_API SYMS_DataIdxCons syms_data_idx_cons_alloc(SYMS_Arena * arena,SYMS_U64 bucket_count)
```

AST с фрагментами · строки 41–46

```
42 Объявляет — SYMS_DataIdxCons result = {0};
43 Записывает в result.bucket_count значение bucket_count
44 Записывает в result.buckets значение syms_push_array_zero(arena, SYMS_DataIdxConsNode*, bucket_count)
45 Возвращает (result)
```

<a id="sym-1577858"></a>

## syms_data_idx_cons

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 49 · function

```
SYMS_API SYMS_U64 syms_data_idx_cons(SYMS_Arena * arena,SYMS_DataIdxCons * cons,SYMS_String8 data)
```

AST · строки 49–82

```
50 Вызывает SYMS_ProfBegin("syms_data_idx_cons")
51 Объявляет — SYMS_U64 result = 0;
52 Если (cons->bucket_count > 0 && data.size > 0)
53   Объявляет — SYMS_U64 hash = syms_hash_djb2(data);
54   Объявляет — SYMS_U64 bucket_index = hash%cons->bucket_count;
55   Цикл — for (SYMS_DataIdxConsNode *node = cons->buckets[bucket_index]; node != 0; node = node->bucket_next)
58     Если (node->hash == hash && syms_string_match(data, node->data, 0))
59       Записывает в result значение node->id
60       Выходит из ближайшего цикла или switch — break;
63   Если (result == 0)
65     Объявляет — SYMS_U64 new_id = cons->count + 1;
67     Объявляет — SYMS_String8 stable_data = syms_push_string_copy(arena, data);
69     Объявляет — SYMS_DataIdxConsNode *new_node = syms_push_array_zero(arena, SYMS_DataIdxConsNode, 1);
70     Вызывает SYMS_StackPush_N(cons->buckets[bucket_index], new_node, bucket_next)
71     Вызывает SYMS_QueuePush_N(cons->first, cons->last, new_node, all_next)
72     Обновляет cons->count операцией += с 1
73     Обновляет cons->total_size операцией += с data.size
74     Записывает в new_node->data значение stable_data
75     Записывает в new_node->hash значение hash
76     Записывает в new_node->id значение new_id
77     Записывает в result значение new_id
80 Вызывает SYMS_ProfEnd()
81 Возвращает (result)
```

<a id="sym-1577859"></a>

## syms_u64_set_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 89 · function

```
SYMS_API SYMS_U64Set syms_u64_set_alloc(SYMS_Arena * arena,SYMS_U64 cap)
```

AST · строки 89–94

```
90 Объявляет — SYMS_U64Set result = {0};
91 Записывает в result.cap значение cap
92 Записывает в result.vals значение syms_push_array_zero(arena, SYMS_U64, cap)
93 Возвращает (result)
```

<a id="sym-1577860"></a>

## syms_u64_set__bs

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 97 · function

```
SYMS_API SYMS_U64 syms_u64_set__bs(SYMS_U64Set * set,SYMS_U64 x)
```

AST · строки 97–132

```
98 Вызывает SYMS_ProfBegin("syms_u64_set__bs")
105 Объявляет — SYMS_U64 count = set->count;
106 Объявляет — SYMS_U64 *vals = set->vals;
107 Объявляет — SYMS_U64 result = set->count;
108 Если (count > 0 && x <= vals[count - 1])
109   Объявляет — SYMS_U64 first = 0;
110   Объявляет — SYMS_U64 opl = count;
111   Цикл — for (;;)
112     Если (first + 1 >= opl)
113       Выходит из ближайшего цикла или switch — break;
115     Объявляет — SYMS_U64 mid = (first + opl - 1)/2;
116     Объявляет — SYMS_U64 v = vals[mid];
117     Если (x < v)
118       Записывает в opl значение mid + 1
120     Иначе
120       Если (x > v)
121         Записывает в first значение mid + 1
123       Иначе
124         Записывает в first значение mid
125         Выходит из ближайшего цикла или switch — break;
128   Записывает в result значение first
130 Вызывает SYMS_ProfEnd()
131 Возвращает (result)
```

<a id="sym-1577861"></a>

## syms_u64_set_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 135 · function

```
SYMS_API SYMS_B32 syms_u64_set_insert(SYMS_U64Set * set,SYMS_U64 x)
```

AST · строки 135–150

```
136 Вызывает SYMS_ProfBegin("syms_u64_set_insert")
137 Объявляет — SYMS_B32 result = 0;
138 Объявляет — SYMS_U64 index = syms_u64_set__bs(set, x);
139 Объявляет — SYMS_U64 *vals = set->vals;
140 Объявляет — SYMS_U64 count = set->count;
141 Если (index < set->cap && (index == count || vals[index] != x))
142   Вызывает syms_memmove(vals + index + 1, vals + index, sizeof(SYMS_U64)*(count - index))
144   Записывает в vals[index] значение x
145   Записывает в set->count значение count + 1
146   Записывает в result значение 1
148 Вызывает SYMS_ProfEnd()
149 Возвращает (result)
```

<a id="sym-1577862"></a>

## syms_u64_set_erase

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 153 · function

```
SYMS_API void syms_u64_set_erase(SYMS_U64Set * set,SYMS_U64 x)
```

AST · строки 153–164

```
154 Вызывает SYMS_ProfBegin("syms_u64_set_erase")
155 Объявляет — SYMS_U64 index = syms_u64_set__bs(set, x);
156 Объявляет — SYMS_U64 *vals = set->vals;
157 Объявляет — SYMS_U64 count = set->count;
158 Если (index < count && vals[index] == x)
159   Вызывает syms_memmove(vals + index, vals + index + 1, sizeof(SYMS_U64)*(count - index - 1))
161   Записывает в set->count значение count - 1
163 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577863"></a>

## syms_spatial_map_1d_binary_search

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 172 · function

```
SYMS_API SYMS_U64 syms_spatial_map_1d_binary_search(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

AST · строки 172–208

```
173 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_binary_search")
180 Объявляет — SYMS_U64 result = SYMS_U64_MAX;
181 Объявляет — SYMS_SpatialMap1DRange *ranges = map->ranges;
182 Объявляет — SYMS_U64 count = map->count;
183 Если (count > 0 && ranges[0].range.min <= x)
184   Объявляет — SYMS_U64 first = 0;
185   Объявляет — SYMS_U64 opl = count;
186   Цикл — for (;;)
187     Объявляет — SYMS_U64 mid = (first + opl)/2;
188     Объявляет — SYMS_U64 rmin = ranges[mid].range.min;
189     Если (x < rmin)
190       Записывает в opl значение mid
192     Иначе
192       Если (x > rmin)
193         Записывает в first значение mid
195       Иначе
196         Записывает в first значение mid
197         Выходит из ближайшего цикла или switch — break;
199     Если (first + 1 >= opl)
200       Выходит из ближайшего цикла или switch — break;
203   Записывает в result значение first
206 Вызывает SYMS_ProfEnd()
207 Возвращает (result)
```

<a id="sym-1577864"></a>

## syms_spatial_map_1d_index_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 211 · function

```
SYMS_API SYMS_U64 syms_spatial_map_1d_index_from_point(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

AST · строки 211–223

```
212 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_index_from_point")
213 Объявляет — SYMS_U64 index = syms_spatial_map_1d_binary_search(map, x);
216 Объявляет — SYMS_U64 result = SYMS_U64_MAX;
217 Если (index != SYMS_U64_MAX && x < map->ranges[index].range.max)
219   Записывает в result значение index
221 Вызывает SYMS_ProfEnd()
222 Возвращает (result)
```

<a id="sym-1577865"></a>

## syms_spatial_map_1d_value_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 226 · function

```
SYMS_API SYMS_U64 syms_spatial_map_1d_value_from_point(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

AST · строки 226–235

```
227 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_value_from_point")
228 Объявляет — SYMS_U64 index = syms_spatial_map_1d_index_from_point(map, x);
229 Объявляет — SYMS_U64 result = 0;
230 Если (index < map->count)
231   Записывает в result значение map->ranges[index].val
233 Вызывает SYMS_ProfEnd()
234 Возвращает (result)
```

<a id="sym-1577866"></a>

## syms_spatial_map_1d_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 240 · function

```
SYMS_API SYMS_SpatialMap1D syms_spatial_map_1d_copy(SYMS_Arena * arena,SYMS_SpatialMap1D * map)
```

AST · строки 240–246

```
241 Объявляет — SYMS_SpatialMap1D result = {0};
242 Записывает в result.count значение map->count
243 Записывает в result.ranges значение syms_push_array(arena, SYMS_SpatialMap1DRange, result.count)
244 Вызывает syms_memmove(result.ranges, map->ranges, sizeof(SYMS_SpatialMap1DRange)*result.count)
245 Возвращает (result)
```

<a id="sym-1577867"></a>

## syms_spatial_map_1d_loose_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 251 · function

```
SYMS_API void syms_spatial_map_1d_loose_push(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose,SYMS_U64 val,SYMS_U64RangeArray ranges)
```

AST · строки 251–259

```
253 Объявляет — SYMS_SpatialMap1DNode *node = syms_push_array(arena, SYMS_SpatialMap1DNode, 1);
254 Вызывает syms_memzero_struct(&node->range)
255 Записывает в node->ranges значение ranges
256 Записывает в node->val значение val
257 Вызывает SYMS_QueuePush(loose->first, loose->last, node)
258 Обновляет loose->total_count операцией += с ranges.count
```

<a id="sym-1577868"></a>

## syms_spatial_map_1d_loose_push_single

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 262 · function

```
SYMS_API void syms_spatial_map_1d_loose_push_single(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose,SYMS_U64 val,SYMS_U64Range range)
```

AST · строки 262–270

```
264 Объявляет — SYMS_SpatialMap1DNode *node = syms_push_array(arena, SYMS_SpatialMap1DNode, 1);
265 Записывает в node->range значение range
266 Вызывает syms_memzero_struct(&node->ranges)
267 Записывает в node->val значение val
268 Вызывает SYMS_QueuePush(loose->first, loose->last, node)
269 Обновляет loose->total_count операцией += с 1
```

<a id="sym-1577869"></a>

## syms_spatial_map_1d_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 273 · function

```
SYMS_API SYMS_SpatialMap1D syms_spatial_map_1d_bake(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose)
```

AST · строки 273–316

```
274 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_bake")
276 Объявляет — SYMS_U64 count = loose->total_count;
277 Объявляет — SYMS_SpatialMap1DRange *ranges = syms_push_array(arena, SYMS_SpatialMap1DRange, count);
278 Объявляет — SYMS_SpatialMap1DRange *range_ptr = ranges;
279 Цикл — for (SYMS_SpatialMap1DNode *node = loose->first; node != 0; node = node->next)
282   Объявляет — SYMS_U64 val = node->val;
285   Объявляет — SYMS_U64Range range = node->range;
286   Если (range.min < range.max)
287     Записывает в range_ptr->range значение range
288     Записывает в range_ptr->val значение val
289     Обновляет range_ptr операцией += с 1
293   Объявляет — SYMS_U64 count = node->ranges.count;
294   Объявляет — SYMS_U64Range *range = node->ranges.ranges;
295   Цикл — for (SYMS_U64 i = 0; i < count; i += 1, range += 1)
296     Если (range->min < range->max)
297       Записывает в range_ptr->range значение *range
298       Записывает в range_ptr->val значение val
299       Обновляет range_ptr операцией += с 1
303 Объявляет — SYMS_U64 final_count = (SYMS_U64)(range_ptr - ranges);
304 Вызывает syms_arena_put_back(arena, sizeof(SYMS_SpatialMap1DRange)*(count - final_count))
307 Если (!syms_spatial_map_1d_array_check_sorted(ranges, final_count))
308   Вызывает syms_spatial_map_1d_array_sort(ranges, final_count)
312 Объявляет — SYMS_SpatialMap1D result = {ranges, final_count};
314 Вызывает SYMS_ProfEnd()
315 Возвращает (result)
```

<a id="sym-1577870"></a>

## syms_spatial_map_1d_array_check_sorted

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 319 · function

```
SYMS_API SYMS_B32 syms_spatial_map_1d_array_check_sorted(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

AST · строки 319–331

```
320 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_array_check_sorted")
321 Объявляет — SYMS_B32 result = syms_true;
322 Объявляет — SYMS_SpatialMap1DRange *range_ptr = ranges;
323 Цикл — for (SYMS_U64 i = 1; i < count; i += 1, range_ptr += 1)
324   Если (range_ptr->range.min > (range_ptr + 1)->range.min)
325     Записывает в result значение syms_false
326     Выходит из ближайшего цикла или switch — break;
329 Вызывает SYMS_ProfEnd()
330 Возвращает (result)
```

<a id="sym-1577871"></a>

## syms_spatial_map_1d_array_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 334 · function

```
SYMS_API void syms_spatial_map_1d_array_sort(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

AST · строки 334–338

```
335 Вызывает SYMS_ProfBegin("syms_spatial_map_1d_array_sort")
336 Вызывает syms_spatial_map_1d_array_sort__rec(ranges, count)
337 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577872"></a>

## syms_spatial_map_1d_array_sort__rec

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 341 · function

```
SYMS_API void syms_spatial_map_1d_array_sort__rec(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

AST · строки 341–407

```
342 Если (count > 4)
343   Объявляет — SYMS_U64 last = count - 1;
346   Объявляет — SYMS_U64 mid = count/2;
347   Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[mid], ranges[last])
350   Объявляет — SYMS_B32 equal_send_left = 0;
351   Объявляет — SYMS_U64 key = ranges[last].range.min;
352   Объявляет — SYMS_U64 j = 0;
353   Цикл — for (SYMS_U64 i = 0; i < last; i += 1)
354     Объявляет — SYMS_B32 send_left = (ranges[i].range.min < key);
355     Если (!send_left && ranges[i].range.min == key)
356       Записывает в send_left значение equal_send_left
357       Записывает в equal_send_left значение !equal_send_left
359     Если (send_left)
360       Если (j != i)
361         Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[i], ranges[j])
363       Обновляет j операцией += с 1
367   Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[j], ranges[last])
370   Объявляет — SYMS_U64 pivot = j;
371   Вызывает syms_spatial_map_1d_array_sort__rec(ranges, pivot)
372   Вызывает syms_spatial_map_1d_array_sort__rec(ranges + pivot + 1, (count - pivot - 1))
374 Иначе
374   Если (count == 2)
375     Если (ranges[0].range.min > ranges[1].range.min)
376       Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[0], ranges[1])
379   Иначе
379     Если (count == 3)
380       Если (ranges[0].range.min > ranges[1].range.min)
381         Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[0], ranges[1])
383       Если (ranges[1].range.min > ranges[2].range.min)
384         Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[1], ranges[2])
385         Если (ranges[0].range.min > ranges[1].range.min)
386           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[0], ranges[1])
390     Иначе
390       Если (count == 4)
391         Если (ranges[0].range.min > ranges[1].range.min)
392           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[0], ranges[1])
394         Если (ranges[2].range.min > ranges[3].range.min)
395           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[2], ranges[3])
397         Если (ranges[0].range.min > ranges[2].range.min)
398           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[0], ranges[2])
400         Если (ranges[1].range.min > ranges[3].range.min)
401           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[1], ranges[3])
403         Если (ranges[1].range.min > ranges[2].range.min)
404           Вызывает SYMS_Swap(SYMS_SpatialMap1DRange, ranges[1], ranges[2])
```

<a id="sym-1577873"></a>

## syms_spatial_multi_map_1d_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 412 · function

```
SYMS_API SYMS_SpatialMultiMap1D syms_spatial_multi_map_1d_bake(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose)
```

AST · строки 412–564

```
413 Вызывает SYMS_ProfBegin("syms_spatial_multi_map_1d_bake")
414 Объявляет — SYMS_SpatialMultiMap1D result = {0};
416 Если (loose->total_count > 0)
418   Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena, 1);
419   Объявляет — SYMS_U64 max_endpoint_count = loose->total_count*2;
420   Объявляет — SYMS_1DEndPoint *endpoints = syms_push_array(scratch.arena, SYMS_1DEndPoint, max_endpoint_count);
422   Объявляет — SYMS_U64 endpoint_count = 0;
424   Объявляет — SYMS_1DEndPoint *endpoint_ptr = endpoints;
425   Цикл — for (SYMS_SpatialMap1DNode *node = loose->first; node != 0; node = node->next)
428     Объявляет — SYMS_U64 val = node->val;
431     Объявляет — SYMS_U64Range range = node->range;
432     Если (range.min < range.max)
433       Записывает в endpoint_ptr->x значение range.min
434       Записывает в endpoint_ptr->val значение val
435       Записывает в endpoint_ptr->open значение 1
436       Обновляет endpoint_ptr операцией += с 1
438       Записывает в endpoint_ptr->x значение range.max
439       Записывает в endpoint_ptr->val значение val
440       Записывает в endpoint_ptr->open значение 0
441       Обновляет endpoint_ptr операцией += с 1
445     Объявляет — SYMS_U64 count = node->ranges.count;
446     Объявляет — SYMS_U64Range *range = node->ranges.ranges;
447     Цикл — for (SYMS_U64 i = 0; i < count; i += 1, range += 1)
448       Если (range->min < range->max)
449         Записывает в endpoint_ptr->x значение range->min
450         Записывает в endpoint_ptr->val значение val
451         Записывает в endpoint_ptr->open значение 1
452         Обновляет endpoint_ptr операцией += с 1
454         Записывает в endpoint_ptr->x значение range->max
455         Записывает в endpoint_ptr->val значение val
456         Записывает в endpoint_ptr->open значение 0
457         Обновляет endpoint_ptr операцией += с 1
462   Записывает в endpoint_count значение (SYMS_U64)(endpoint_ptr - endpoints)
464   Объявляет — SYMS_U64 range_count = endpoint_count/2;
467   Вызывает syms_spatial_map_1d_endpoint_sort(endpoints, endpoint_count)
470   Объявляет — SYMS_SpatialMap1D spatial_map = {0};
471   Объявляет — SYMS_DataIdxCons data_cons = syms_data_idx_cons_alloc(scratch.arena, loose->total_count);
472   Если (endpoint_count > 0)
474     Объявляет — SYMS_SpatialMap1DRange *ranges = syms_push_array(arena, SYMS_SpatialMap1DRange, range_count);
477     Объявляет — SYMS_SpatialMap1DRange *range_ptr = ranges;
478     Объявляет — SYMS_1DEndPoint *endpoint_ptr = endpoints;
479     Объявляет — SYMS_1DEndPoint *endpoint_opl = endpoints + endpoint_count;
480     Объявляет — SYMS_U64Set set = syms_u64_set_alloc(scratch.arena, range_count);
483     Объявляет — SYMS_U64 prev_x = 0;
484     Объявляет — SYMS_B32 has_prev = 0;
485     Цикл — for (;endpoint_ptr < endpoint_opl;)
487       Объявляет — SYMS_U64 this_x = endpoint_ptr->x;
490       Если (has_prev && set.count > 0)
492         Объявляет — SYMS_String8 data = {0};
493         Записывает в data.str значение (SYMS_U8*)set.vals
494         Записывает в data.size значение set.count*sizeof(*set.vals)
495         Объявляет — SYMS_U64 set_number = syms_data_idx_cons(scratch.arena, &data_cons, data);
498         Записывает в range_ptr->range.min значение prev_x
499         Записывает в range_ptr->range.max значение this_x
500         Записывает в range_ptr->val значение set_number
501         Обновляет range_ptr операцией += с 1
505       Цикл — for (;endpoint_ptr < endpoint_opl && endpoint_ptr->x == this_x; endpoint_ptr += 1)
507         Если (endpoint_ptr->open)
508           Вызывает syms_u64_set_insert(&set, endpoint_ptr->val)
510         Иначе
511           Вызывает syms_u64_set_erase(&set, endpoint_ptr->val)
516       Записывает в prev_x значение this_x
517       Записывает в has_prev значение 1
523     Вызывает SYMS_ASSERT(set.count == 0)
526     Записывает в spatial_map.ranges значение ranges
527     Записывает в spatial_map.count значение (SYMS_U64)(range_ptr - ranges)
531   Объявляет — SYMS_U64 set_count = data_cons.count;
532   Объявляет — SYMS_U64 *set_end_points = syms_push_array(arena, SYMS_U64, set_count + 1);
533   Объявляет — SYMS_U8 *set_data = syms_push_array(arena, SYMS_U8, data_cons.total_size);
536   Объявляет — SYMS_U64 *set_end_point_ptr = set_end_points;
537   Объявляет — SYMS_U64 set_data_pos = 0;
540   Записывает в *set_end_point_ptr значение 0
541   Обновляет set_end_point_ptr операцией += с 1
542   Цикл — for (SYMS_DataIdxConsNode *node = data_cons.first; node != 0; node = node->all_next)
545     Объявляет — SYMS_U64 data_size = node->data.size;
546     Вызывает syms_memmove(set_data + set_data_pos, node->data.str, data_size)
547     Обновляет set_data_pos операцией += с data_size
548     Записывает в *set_end_point_ptr значение set_data_pos
549     Обновляет set_end_point_ptr операцией += с 1
554   Записывает в result.spatial_map значение spatial_map
555   Записывает в result.set_end_points значение set_end_points
556   Записывает в result.set_data значение set_data
557   Записывает в result.set_count значение set_count
559   Вызывает syms_release_scratch(scratch)
562 Вызывает SYMS_ProfEnd()
563 Возвращает (result)
```

<a id="sym-1577874"></a>

## syms_spatial_multi_map_1d_array_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 567 · function

```
SYMS_API SYMS_U64Array syms_spatial_multi_map_1d_array_from_point(SYMS_SpatialMultiMap1D * map,SYMS_U64 x)
```

AST · строки 567–581

```
568 Вызывает SYMS_ProfBegin("syms_spatial_multi_map_array_from_point")
569 Объявляет — SYMS_U64Array result = {0};
570 Объявляет — SYMS_U64 set_number = syms_spatial_map_1d_value_from_point(&map->spatial_map, x);
571 Если (0 < set_number && set_number <= map->set_count)
572   Объявляет — SYMS_U64 *end_points = map->set_end_points;
573   Объявляет — SYMS_U64 set_index = set_number - 1;
574   Объявляет — SYMS_U64 first = end_points[set_index];
575   Объявляет — SYMS_U64 opl = end_points[set_index + 1];
576   Записывает в result.u64 значение (SYMS_U64*)(map->set_data + first)
577   Записывает в result.count значение (opl - first)/8
579 Вызывает SYMS_ProfEnd()
580 Возвращает (result)
```

<a id="sym-1577875"></a>

## syms_spatial_map_1d_endpoint_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 585 · function

```
SYMS_API void syms_spatial_map_1d_endpoint_sort(SYMS_1DEndPoint * endpoints,SYMS_U64 count)
```

AST · строки 585–651

```
586 Если (count > 4)
587   Объявляет — SYMS_U64 last = count - 1;
590   Объявляет — SYMS_U64 mid = count/2;
591   Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[mid], endpoints[last])
594   Объявляет — SYMS_B32 equal_send_left = 0;
595   Объявляет — SYMS_U64 key = endpoints[last].x;
596   Объявляет — SYMS_U64 j = 0;
597   Цикл — for (SYMS_U64 i = 0; i < last; i += 1)
598     Объявляет — SYMS_B32 send_left = (endpoints[i].x < key);
599     Если (!send_left && endpoints[i].x == key)
600       Записывает в send_left значение equal_send_left
601       Записывает в equal_send_left значение !equal_send_left
603     Если (send_left)
604       Если (j != i)
605         Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[i], endpoints[j])
607       Обновляет j операцией += с 1
611   Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[j], endpoints[last])
614   Объявляет — SYMS_U64 pivot = j;
615   Вызывает syms_spatial_map_1d_endpoint_sort(endpoints, pivot)
616   Вызывает syms_spatial_map_1d_endpoint_sort(endpoints + pivot + 1, (count - pivot - 1))
618 Иначе
618   Если (count == 2)
619     Если (endpoints[0].x > endpoints[1].x)
620       Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[0], endpoints[1])
623   Иначе
623     Если (count == 3)
624       Если (endpoints[0].x > endpoints[1].x)
625         Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[0], endpoints[1])
627       Если (endpoints[1].x > endpoints[2].x)
628         Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[1], endpoints[2])
629         Если (endpoints[0].x > endpoints[1].x)
630           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[0], endpoints[1])
634     Иначе
634       Если (count == 4)
635         Если (endpoints[0].x > endpoints[1].x)
636           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[0], endpoints[1])
638         Если (endpoints[2].x > endpoints[3].x)
639           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[2], endpoints[3])
641         Если (endpoints[0].x > endpoints[2].x)
642           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[0], endpoints[2])
644         Если (endpoints[1].x > endpoints[3].x)
645           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[1], endpoints[3])
647         Если (endpoints[1].x > endpoints[2].x)
648           Вызывает SYMS_Swap(SYMS_1DEndPoint, endpoints[1], endpoints[2])
```

<a id="sym-1577876"></a>

## syms_spatial_map_1d_invariants

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 656 · function

```
SYMS_API SYMS_B32 syms_spatial_map_1d_invariants(SYMS_SpatialMap1D * map)
```

AST · строки 656–669

```
657 Объявляет — SYMS_B32 result = syms_true;
658 Объявляет — SYMS_U64 count = map->count;
659 Если (count > 0)
660   Объявляет — SYMS_SpatialMap1DRange *range = map->ranges;
661   Цикл — for (SYMS_U64 i = 1; i < count; i += 1)
662     Вызывает SYMS_INVARIANT(result, range->range.min < range->range.max)
663     Вызывает SYMS_INVARIANT(result, range->range.max <= (range + 1)->range.min)
665   Вызывает SYMS_INVARIANT(result, range->range.min < range->range.max)
667 Операция — finish_invariants:;
668 Возвращает (result)
```

<a id="sym-1577877"></a>

## syms_file_id_2_name_map_hash

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 677 · function

```
SYMS_API SYMS_U64 syms_file_id_2_name_map_hash(SYMS_UnitID uid,SYMS_FileID file_id)
```

AST · строки 677–680

```
678 Объявляет — SYMS_U64 result = syms_hash_u64(file_id + uid*97);
679 Возвращает (result)
```

<a id="sym-1577878"></a>

## syms_file_id_2_name_map_name_from_id

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 684 · function

```
SYMS_API SYMS_String8 syms_file_id_2_name_map_name_from_id(SYMS_FileID2NameMap * buckets,SYMS_UnitID uid,SYMS_FileID file_id)
```

AST · строки 684–702

```
685 Вызывает SYMS_ProfBegin("syms_file_id_2_name_map_name_from_id")
686 Объявляет — SYMS_U64 hash = syms_file_id_2_name_map_hash(uid, file_id);
687 Объявляет — SYMS_U64 bucket_index = hash%SYMS_FILE_ID_TO_NAME_MAP_BUCKET_COUNT;
688 Объявляет — SYMS_String8 result = {0};
689 Цикл — for (SYMS_FileID2NameNode *node = buckets->buckets[bucket_index]; node != 0; node = node->next)
692   Если (node->uid == uid && node->file_id == file_id)
693     Записывает в result значение node->name
694     Если (result.size == 0)
695       Записывает в result.size значение SYMS_U64_MAX
697     Выходит из ближайшего цикла или switch — break;
700 Вызывает SYMS_ProfEnd()
701 Возвращает (result)
```

<a id="sym-1577879"></a>

## syms_file_id_2_name_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 706 · function

```
SYMS_API SYMS_FileID2NameMap syms_file_id_2_name_map_copy(SYMS_Arena * arena,SYMS_StringCons * cons,SYMS_FileID2NameMap * map)
```

AST · строки 706–749

```
707 Объявляет — SYMS_FileID2NameMap result = {0};
710 Объявляет — SYMS_U64 count = map->count;
711 Объявляет — SYMS_FileID2NameNode **dst_buckets = result.buckets;
712 Объявляет — SYMS_FileID2NameNode *nodes = syms_push_array(arena, SYMS_FileID2NameNode, count);
716 Объявляет — SYMS_FileID2NameNode *dst_node = nodes;
717 Объявляет — SYMS_FileID2NameNode **dst_bucket = dst_buckets;
718 Объявляет — SYMS_FileID2NameNode **src_bucket = map->buckets;
719 Объявляет — SYMS_FileID2NameNode **opl = src_bucket + SYMS_FILE_ID_TO_NAME_MAP_BUCKET_COUNT;
720 Цикл — for (; src_bucket < opl; dst_bucket += 1, src_bucket += 1)
721   Объявляет — SYMS_FileID2NameNode **chain_ptr = dst_bucket;
722   Цикл — for (SYMS_FileID2NameNode *node = *src_bucket; node != 0; node = node->next)
726     Объявляет — SYMS_String8 name;
727     Если (cons != 0)
728       Записывает в name значение syms_string_cons(arena, cons, node->name)
730     Иначе
731       Записывает в name значение syms_push_string_copy(arena, node->name)
734     Записывает в dst_node->uid значение node->uid
735     Записывает в dst_node->file_id значение node->file_id
736     Записывает в dst_node->name значение name
738     Записывает в *chain_ptr значение dst_node
739     Записывает в chain_ptr значение &dst_node->next
741   Записывает в *chain_ptr значение 0
746 Записывает в result.count значение count
748 Возвращает (result)
```

<a id="sym-1577880"></a>

## syms_file_id_2_name_map_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 754 · function

```
SYMS_API void syms_file_id_2_name_map_insert(SYMS_Arena * arena,SYMS_FileID2NameMap * map,SYMS_UnitID uid,SYMS_FileID file_id,SYMS_String8 name)
```

AST · строки 754–767

```
756 Вызывает SYMS_ProfBegin("syms_file_id_2_name_map_insert")
757 Объявляет — SYMS_U64 hash = syms_file_id_2_name_map_hash(uid, file_id);
758 Объявляет — SYMS_U64 bucket_index = hash%SYMS_FILE_ID_TO_NAME_MAP_BUCKET_COUNT;
760 Объявляет — SYMS_FileID2NameNode *new_node = syms_push_array(arena, SYMS_FileID2NameNode, 1);
761 Записывает в new_node->uid значение uid
762 Записывает в new_node->file_id значение file_id
763 Записывает в new_node->name значение name
764 Вызывает SYMS_StackPush(map->buckets[bucket_index], new_node)
765 Обновляет map->count операцией += с 1
766 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577881"></a>

## syms_name_2_file_id_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 776 · function

```
SYMS_API SYMS_Name2FileIDMap syms_name_2_file_id_map_copy(SYMS_Arena * arena,SYMS_StringCons * cons,SYMS_Name2FileIDMap * map)
```

AST · строки 776–814

```
777 Вызывает SYMS_ProfBegin("syms_name_2_file_id_map_copy")
780 Объявляет — SYMS_U64 file_count = map->file_count;
781 Объявляет — SYMS_Name2FileIDMapFile *files = syms_push_array(arena, SYMS_Name2FileIDMapFile, file_count);
783 Объявляет — SYMS_Name2FileIDMapFile *file_src_ptr = map->files;
784 Объявляет — SYMS_Name2FileIDMapFile *opl = file_src_ptr + file_count;
785 Объявляет — SYMS_Name2FileIDMapFile *file_dst_ptr = files;
786 Цикл — for (; file_src_ptr < opl; file_src_ptr += 1, file_dst_ptr += 1)
788   Объявляет — SYMS_U64 unit_count = file_src_ptr->unit_count;
789   Объявляет — SYMS_Name2FileIDMapUnit *units = syms_push_array(arena, SYMS_Name2FileIDMapUnit, unit_count);
790   Вызывает syms_memmove(units, file_dst_ptr->units, sizeof(*units)*unit_count)
792   Объявляет — SYMS_String8 name;
793   Если (cons != 0)
794     Записывает в name значение syms_string_cons(arena, cons, file_src_ptr->name)
796   Иначе
797     Записывает в name значение syms_push_string_copy(arena, file_src_ptr->name)
800   Записывает в file_dst_ptr->name значение name
801   Записывает в file_dst_ptr->units значение units
802   Записывает в file_dst_ptr->unit_count значение unit_count
807 Объявляет — SYMS_Name2FileIDMap result = {0};
808 Записывает в result.files значение files
809 Записывает в result.file_count значение file_count
811 Вызывает SYMS_ProfEnd()
813 Возвращает (result)
```

<a id="sym-1577882"></a>

## syms_name_2_file_id_map_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 819 · function

```
SYMS_API SYMS_Name2FileIDMap syms_name_2_file_id_map_bake(SYMS_Arena * arena,SYMS_Name2FileIDMapLoose * loose)
```

AST · строки 819–853

```
820 Вызывает SYMS_ProfBegin("syms_name_2_file_id_map_bake")
823 Объявляет — SYMS_Name2FileIDMapFile *files = syms_push_array(arena, SYMS_Name2FileIDMapFile, loose->count);
824 Объявляет — SYMS_Name2FileIDMapFile *file_ptr = files;
825 Цикл — for (SYMS_Name2FileIDMapFileNode *node = loose->first; node != 0; node = node->next, file_ptr += 1)
829   Объявляет — SYMS_U64 count = node->count;
830   Объявляет — SYMS_Name2FileIDMapUnit *units = syms_push_array(arena, SYMS_Name2FileIDMapUnit, count);
831   Объявляет — SYMS_Name2FileIDMapUnit *unit_ptr = units;
832   Цикл — for (SYMS_Name2FileIDMapUnitNode *unit_node = node->first; unit_node != 0; unit_node = unit_node->next, unit_ptr += 1)
835     Записывает в unit_ptr->uid значение unit_node->uid
836     Записывает в unit_ptr->file_id значение unit_node->file_id
840   Записывает в file_ptr->name значение node->name
841   Записывает в file_ptr->units значение units
842   Записывает в file_ptr->unit_count значение count
846 Объявляет — SYMS_Name2FileIDMap result = {0};
847 Записывает в result.files значение files
848 Записывает в result.file_count значение loose->count
850 Вызывает SYMS_ProfEnd()
852 Возвращает (result)
```

<a id="sym-1577883"></a>

## syms_name_2_file_id_map_loose_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 856 · function

```
SYMS_API void syms_name_2_file_id_map_loose_push(SYMS_Arena * arena,SYMS_Name2FileIDMapLoose * map,SYMS_String8 name_cons,SYMS_UnitID uid,SYMS_FileID file_id)
```

AST · строки 856–888

```
858 Вызывает SYMS_ProfBegin("syms_name_2_file_id_map_loose_push")
860 Объявляет — SYMS_Name2FileIDMapFileNode *file_node = 0;
861 Цикл — for (SYMS_Name2FileIDMapFileNode *node = map->first; node != 0; node = node->next)
864   Если (name_cons.str == node->name.str)
865     Записывает в file_node значение node
866     Выходит из ближайшего цикла или switch — break;
871 Если (file_node == 0)
872   Объявляет — SYMS_Name2FileIDMapFileNode *new_node = syms_push_array_zero(arena, SYMS_Name2FileIDMapFileNode, 1);
873   Записывает в new_node->name значение name_cons
874   Вызывает SYMS_QueuePush(map->first, map->last, new_node)
875   Обновляет map->count операцией += с 1
877   Записывает в file_node значение new_node
881 Объявляет — SYMS_Name2FileIDMapUnitNode *unit_node = syms_push_array(arena, SYMS_Name2FileIDMapUnitNode, 1);
882 Записывает в unit_node->uid значение uid
883 Записывает в unit_node->file_id значение file_id
885 Вызывает SYMS_QueuePush(file_node->first, file_node->last, unit_node)
886 Обновляет file_node->count операцией += с 1
887 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577884"></a>

## syms_id_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 897 · function

```
SYMS_API SYMS_IDMap syms_id_map_copy(SYMS_Arena * arena,SYMS_IDMap * map)
```

AST с фрагментами · строки 897–934

```
899 Объявляет — SYMS_U64 bucket_count = map->bucket_count;
900 Объявляет — SYMS_U64 node_count = map->node_count;
901 Объявляет — SYMS_IDMapNode **dst_buckets = syms_push_array(arena, SYMS_IDMapNode*, bucket_count);
902 Объявляет — SYMS_IDMapNode *nodes = syms_push_array(arena, SYMS_IDMapNode, node_count);
906 Объявляет — SYMS_IDMapNode *dst_node = nodes;
907 Объявляет — SYMS_IDMapNode **dst_bucket = dst_buckets;
908 Объявляет — SYMS_IDMapNode **src_bucket = map->buckets;
909 Объявляет — SYMS_IDMapNode **opl = src_bucket + bucket_count;
910 Цикл — for (; src_bucket < opl; dst_bucket += 1, src_bucket += 1)
911   Объявляет — SYMS_IDMapNode **chain_ptr = dst_bucket;
912   Цикл — for (SYMS_IDMapNode *node = *src_bucket; node != 0; node = node->next)
916     Объявляет — SYMS_U64 count = node->count;
917     Записывает в dst_node->count значение count
918     Вызывает syms_memmove(dst_node->key, node->key, sizeof(*node->key)*count)
919     Вызывает syms_memmove(dst_node->val, node->val, sizeof(*node->val)*count)
921     Записывает в *chain_ptr значение dst_node
922     Записывает в chain_ptr значение &dst_node->next
928 Объявляет — SYMS_IDMap result = {0};
929 Записывает в result.buckets значение dst_buckets
930 Записывает в result.bucket_count значение bucket_count
931 Записывает в result.node_count значение node_count
933 Возвращает (result)
```

<a id="sym-1577885"></a>

## syms_id_map_ptr_from_u64

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 939 · function

```
SYMS_API void * syms_id_map_ptr_from_u64(SYMS_IDMap * map,SYMS_U64 key)
```

AST · строки 939–961

```
940 Вызывает SYMS_ProfBegin("syms_id_map_ptr_from_u64")
941 Объявляет — void *result = 0;
942 Если (map->bucket_count > 0)
943   Объявляет — SYMS_U64 hash = syms_hash_u64(key);
944   Объявляет — SYMS_U64 index = hash%map->bucket_count;
945   Цикл — for (SYMS_IDMapNode *node = map->buckets[index]; node != 0; node = node->next)
948     Объявляет — SYMS_U64 count = node->count;
949     Объявляет — SYMS_U64 *kptr = node->key;
950     Цикл — for (SYMS_U64 i = 0; i < count; i += 1, kptr += 1)
951       Если (*kptr == key)
952         Записывает в result значение node->val[i]
953         Переходит к метке — goto dbl_break;
957   Операция — dbl_break:;
959 Вызывает SYMS_ProfEnd()
960 Возвращает (result)
```

<a id="sym-1577886"></a>

## syms_id_map_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 966 · function

```
SYMS_API SYMS_IDMap syms_id_map_alloc(SYMS_Arena * arena,SYMS_U64 bucket_count)
```

AST с фрагментами · строки 966–971

```
967 Объявляет — SYMS_IDMap result = {0};
968 Записывает в result.buckets значение syms_push_array_zero(arena, SYMS_IDMapNode*, bucket_count)
969 Записывает в result.bucket_count значение bucket_count
970 Возвращает (result)
```

<a id="sym-1577887"></a>

## syms_id_map_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 974 · function

```
SYMS_API void syms_id_map_insert(SYMS_Arena * arena,SYMS_IDMap * map,SYMS_U64 key,void * val)
```

AST · строки 974–995

```
975 Вызывает SYMS_ProfBegin("syms_id_map_insert")
976 Если (map->bucket_count > 0)
977   Объявляет — SYMS_U64 hash = syms_hash_u64(key);
978   Объявляет — SYMS_U64 index = hash%map->bucket_count;
980   Объявляет — SYMS_IDMapNode *node = map->buckets[index];
981   Если (node == 0 || node->count == SYMS_ID_MAP_NODE_CAP)
982     Вызывает syms_arena_push_align(arena, 64)
983     Записывает в node значение syms_push_array(arena, SYMS_IDMapNode, 1)
984     Записывает в node->count значение 0
985     Вызывает SYMS_StackPush(map->buckets[index], node)
986     Обновляет map->node_count операцией += с 1
989   Объявляет — SYMS_U64 i = node->count;
990   Записывает в node->key[i] значение key
991   Записывает в node->val[i] значение val
992   Обновляет node->count операцией += с 1
994 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577888"></a>

## syms_symbol_name_map_array_from_string

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1004 · function

```
SYMS_API SYMS_SymbolIDArray syms_symbol_name_map_array_from_string(SYMS_SymbolNameMap * map,SYMS_String8 string)
```

AST · строки 1004–1019

```
1005 Вызывает SYMS_ProfBegin("syms_symbol_name_map_array_from_string")
1006 Объявляет — SYMS_SymbolIDArray result = {0};
1007 Объявляет — SYMS_U64 hash = syms_hash_djb2(string);
1008 Объявляет — SYMS_U64 bucket_index = hash%SYMS_SYMBOL_NAME_MAP_BUCKET_COUNT;
1009 Цикл — for (SYMS_SymbolNameNode *node = map->buckets[bucket_index]; node != 0; node = node->next_bucket)
1012   Если (node->hash == hash && syms_string_match(node->name, string, 0))
1013     Записывает в result значение node->sid_array
1014     Выходит из ближайшего цикла или switch — break;
1017 Вызывает SYMS_ProfEnd()
1018 Возвращает (result)
```

<a id="sym-1577889"></a>

## syms_symbol_name_map_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1024 · function

```
SYMS_API void syms_symbol_name_map_push(SYMS_Arena * arena,SYMS_SymbolNameMapLoose * map,SYMS_String8 name,SYMS_SymbolID sid)
```

AST · строки 1024–1062

```
1026 Вызывает SYMS_ProfBegin("syms_symbol_name_map_push")
1028 Объявляет — SYMS_U64 hash = syms_hash_djb2(name);
1029 Объявляет — SYMS_U64 bucket_index = hash%SYMS_SYMBOL_NAME_MAP_BUCKET_COUNT;
1032 Объявляет — SYMS_SymbolNameNodeLoose *node = 0;
1033 Цикл — for (SYMS_SymbolNameNodeLoose *bucket = map->buckets[bucket_index]; bucket != 0; bucket = bucket->next_bucket)
1036   Если (bucket->hash == hash && syms_string_match(name, bucket->name, 0))
1038     Записывает в node значение bucket
1039     Выходит из ближайшего цикла или switch — break;
1044 Если (node == 0)
1045   Записывает в node значение syms_push_array_zero(arena, SYMS_SymbolNameNodeLoose, 1)
1046   Вызывает SYMS_StackPush_N(map->buckets[bucket_index], node, next_bucket)
1047   Вызывает SYMS_QueuePush(map->first, map->last, node)
1048   Обновляет map->node_count операцией += с 1
1049   Записывает в node->name значение syms_push_string_copy(arena, name)
1050   Записывает в node->hash значение hash
1055 Объявляет — SYMS_SymbolIDNode *sid_node = syms_push_array_zero(arena, SYMS_SymbolIDNode, 1);
1056 Вызывает SYMS_QueuePush(node->sid_list.first, node->sid_list.last, sid_node)
1057 Обновляет node->sid_list.count операцией += с 1
1058 Записывает в sid_node->id значение sid
1061 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577890"></a>

## syms_symbol_name_map_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1065 · function

```
SYMS_API SYMS_SymbolNameMap syms_symbol_name_map_bake(SYMS_Arena * arena,SYMS_SymbolNameMapLoose * loose)
```

AST · строки 1065–1117

```
1066 Вызывает SYMS_ProfBegin("syms_symbol_name_map_bake")
1068 Объявляет — SYMS_SymbolNameMap result = {0};
1069 Объявляет — SYMS_SymbolNameNode **buckets = result.buckets;
1072 Объявляет — SYMS_U64 node_count = loose->node_count;
1073 Объявляет — SYMS_SymbolNameNode *nodes = syms_push_array(arena, SYMS_SymbolNameNode, node_count);
1076 Объявляет — SYMS_SymbolNameNode *node_ptr = nodes;
1077 Цикл — for (SYMS_SymbolNameNodeLoose *loose_node = loose->first; loose_node != 0; loose_node = loose_node->next)
1081   Объявляет — SYMS_String8 name = syms_push_string_copy(arena, loose_node->name);
1084   Объявляет — SYMS_U64 hash = loose_node->hash;
1087   Объявляет — SYMS_SymbolIDArray sid_array = {0};
1088   Записывает в sid_array.count значение loose_node->sid_list.count
1089   Записывает в sid_array.ids значение syms_push_array(arena, SYMS_SymbolID, sid_array.count)
1091   Объявляет — SYMS_SymbolID *sid_ptr = sid_array.ids;
1092   Цикл — for (SYMS_SymbolIDNode *sid_node = loose_node->sid_list.first; sid_node != 0; sid_node = sid_node->next)
1095     Записывает в *sid_ptr значение sid_node->id
1096     Обновляет sid_ptr операцией += с 1
1101   Объявляет — SYMS_U64 bucket_index = hash%SYMS_SYMBOL_NAME_MAP_BUCKET_COUNT;
1102   Вызывает SYMS_StackPush_N(buckets[bucket_index], node_ptr, next_bucket)
1105   Записывает в node_ptr->name значение name
1106   Записывает в node_ptr->hash значение hash
1107   Записывает в node_ptr->sid_array значение sid_array
1108   Обновляет node_ptr операцией += с 1
1112 Записывает в result.nodes значение nodes
1113 Записывает в result.node_count значение node_count
1115 Вызывает SYMS_ProfEnd()
1116 Возвращает (result)
```

<a id="sym-1577891"></a>

## syms_line_index_from_voff__binary_search

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1126 · function

```
SYMS_API SYMS_U64 syms_line_index_from_voff__binary_search(SYMS_Line * lines,SYMS_U64 ender_index,SYMS_U64 voff)
```

AST · строки 1126–1153

```
1127 Вызывает SYMS_ProfBegin("syms_line_index_from_voff__binary_search")
1128 Объявляет — SYMS_U64 result = SYMS_U64_MAX;
1129 Если (ender_index > 0 && lines->voff <= voff && voff < (lines + ender_index)->voff)
1134   Объявляет — SYMS_U64 first = 0;
1135   Объявляет — SYMS_U64 opl = ender_index;
1136   Цикл — for (;;)
1137     Объявляет — SYMS_U64 mid = (first + opl)/2;
1138     Объявляет — SYMS_U64 lvoff = lines[mid].voff;
1139     Если (lvoff > voff)
1140       Записывает в opl значение mid
1142     Иначе
1143       Записывает в first значение mid
1145     Если (first + 1 >= opl)
1146       Выходит из ближайшего цикла или switch — break;
1149   Записывает в result значение first
1151 Вызывает SYMS_ProfEnd()
1152 Возвращает (result)
```

<a id="sym-1577892"></a>

## syms_line_from_sequence_voff

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1156 · function

```
SYMS_API SYMS_Line syms_line_from_sequence_voff(SYMS_LineTable * line_table,SYMS_U64 seq_number,SYMS_U64 voff)
```

AST · строки 1156–1166

```
1157 Объявляет — SYMS_Line result = {0};
1158 Если (0 < seq_number && seq_number <= line_table->sequence_count)
1159   Объявляет — SYMS_U64 first = line_table->sequence_index_array[seq_number - 1];
1160   Объявляет — SYMS_U64 opl = line_table->sequence_index_array[seq_number];
1161   Объявляет — SYMS_U64 last = opl - 1;
1162   Объявляет — SYMS_U64 index = syms_line_index_from_voff__binary_search(line_table->line_array + first, last - first, voff);
1163   Записывает в result значение line_table->line_array[first + index]
1165 Возвращает (result)
```

<a id="sym-1577893"></a>

## syms_line_table_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1171 · function

```
SYMS_API SYMS_LineTable syms_line_table_copy(SYMS_Arena * arena,SYMS_LineTable * line_table)
```

AST · строки 1171–1195

```
1172 Вызывает SYMS_ProfBegin("syms_line_table_copy")
1174 Объявляет — SYMS_LineTable result = {0};
1175 Если (line_table->sequence_index_array != 0)
1177   Объявляет — SYMS_U64 sequence_count = line_table->sequence_count;
1178   Объявляет — SYMS_U64 *sequence_index_array = syms_push_array(arena, SYMS_U64, sequence_count + 1);
1179   Вызывает syms_memmove(sequence_index_array, line_table->sequence_index_array, sizeof(SYMS_U64)*(sequence_count + 1))
1181   Объявляет — SYMS_U64 line_count = line_table->line_count;
1182   Объявляет — SYMS_Line *line_array = syms_push_array(arena, SYMS_Line, line_count);
1183   Вызывает syms_memmove(line_array, line_table->line_array, sizeof(*line_array)*line_count)
1186   Записывает в result.sequence_index_array значение sequence_index_array
1187   Записывает в result.sequence_count значение sequence_count
1188   Записывает в result.line_array значение line_array
1189   Записывает в result.line_count значение line_count
1192 Вызывает SYMS_ProfEnd()
1194 Возвращает (result)
```

<a id="sym-1577894"></a>

## syms_line_table_rewrite_file_ids_in_place

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1198 · function

```
SYMS_API void syms_line_table_rewrite_file_ids_in_place(SYMS_FileIDArray * file_ids,SYMS_LineTable * line_table)
```

AST · строки 1198–1237

```
1199 Вызывает SYMS_ProfBegin("syms_line_table_rewrite_file_ids_in_place")
1202 Если (file_ids->count != 0)
1208   Объявляет — SYMS_FileID last_file_id = 0;
1209   Объявляет — SYMS_U64 last_file_index = SYMS_U64_MAX;
1212   Объявляет — SYMS_FileID *file_id_array = file_ids->ids;
1213   Объявляет — SYMS_FileID *file_id_opl = file_id_array + file_ids->count;
1214   Объявляет — SYMS_Line *line_ptr = line_table->line_array;
1215   Объявляет — SYMS_Line *opl = line_ptr + line_table->line_count;
1216   Цикл — for (; line_ptr < opl; line_ptr += 1)
1218     Если (line_ptr->src_coord.file_id != last_file_id)
1219       Записывает в last_file_id значение line_ptr->src_coord.file_id
1220       Записывает в last_file_index значение 1
1221       Цикл — for (SYMS_FileID *file_id_ptr = file_id_array; file_id_ptr < file_id_opl; file_id_ptr += 1, last_file_index += 1)
1224         Если (*file_id_ptr == last_file_id)
1225           Выходит из ближайшего цикла или switch — break;
1229     Объявляет — SYMS_U64 index = last_file_index;
1232     Записывает в line_ptr->src_coord.file_id значение index
1236 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577895"></a>

## syms_line_table_with_indexes_from_parse

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1240 · function

```
SYMS_API SYMS_LineTable syms_line_table_with_indexes_from_parse(SYMS_Arena * arena,SYMS_LineParseOut * parse)
```

AST · строки 1240–1244

```
1241 Объявляет — SYMS_LineTable result = syms_line_table_copy(arena, &parse->line_table);
1242 Вызывает syms_line_table_rewrite_file_ids_in_place(&parse->file_id_array, &result)
1243 Возвращает (result)
```

<a id="sym-1577896"></a>

## syms_line_to_addr_map_from_line_table

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1251 · function

```
SYMS_API SYMS_FileToLineToAddrMap syms_line_to_addr_map_from_line_table(SYMS_Arena * arena,SYMS_LineTable * line_table)
```

AST с фрагментами · строки 1251–1417

```
1252 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
1255 Объявляет — SYMS_FileToLineToAddrLoose loose = {0};
1258 Объявляет — SYMS_FileToLineToAddrLooseFile *cached_file_node = 0;
1259 Объявляет — SYMS_U64 cached_file_id = 0;
1262 Объявляет — SYMS_U64 *seq_idx_ptr = line_table->sequence_index_array;
1263 Объявляет — SYMS_U64 seq_count = line_table->sequence_count;
1264 Цикл — for (SYMS_U64 i = 0; i < seq_count; i += 1)
1266   Объявляет — SYMS_U64 first = *seq_idx_ptr;
1267   Обновляет seq_idx_ptr операцией += с 1
1268   Объявляет — SYMS_U64 opl = *seq_idx_ptr;
1271   Если (first < opl)
1272     Объявляет — SYMS_Line *line_ptr = line_table->line_array + first;
1273     Объявляет — SYMS_U64 last = opl - 1;
1274     Цикл — for (SYMS_U64 j = first; j < last; j += 1, line_ptr += 1)
1276       Объявляет — SYMS_U64 line_file_id = line_ptr->src_coord.file_id;
1277       Объявляет — SYMS_U32 line_number = line_ptr->src_coord.line;
1280       Объявляет — SYMS_FileToLineToAddrLooseFile *file_node = 0;
1281       Если (line_file_id == cached_file_id)
1282         Записывает в file_node значение cached_file_node
1284       Иначе
1285         Цикл — for (SYMS_FileToLineToAddrLooseFile *node = loose.first; node != 0; node = node->next)
1288           Если (node->file_id == line_file_id)
1289             Записывает в file_node значение node
1290             Выходит из ближайшего цикла или switch — break;
1294       Если (file_node == 0)
1295         Записывает в file_node значение syms_push_array_zero(scratch.arena, SYMS_FileToLineToAddrLooseFile, 1)
1296         Вызывает SYMS_QueuePush(loose.first, loose.last, file_node)
1297         Обновляет loose.count операцией += с 1
1298         Записывает в file_node->file_id значение line_file_id
1302       Записывает в cached_file_id значение line_file_id
1303       Записывает в cached_file_node значение file_node
1306       Объявляет — SYMS_FileToLineToAddrLooseLine *line_node = 0;
1307       Цикл — for (SYMS_FileToLineToAddrLooseLine *node = file_node->first; node != 0; node = node->next)
1310         Если (node->line == line_number)
1311           Записывает в line_node значение node
1312           Выходит из ближайшего цикла или switch — break;
1315       Если (line_node == 0)
1316         Записывает в line_node значение syms_push_array_zero(scratch.arena, SYMS_FileToLineToAddrLooseLine, 1)
1317         Вызывает SYMS_QueuePush(file_node->first, file_node->last, line_node)
1318         Обновляет file_node->line_count операцией += с 1
1319         Записывает в line_node->line значение line_number
1323       Объявляет — SYMS_U64Range range = syms_make_u64_range(line_ptr->voff, (line_ptr + 1)->voff);
1324       Вызывает syms_u64_range_list_push(scratch.arena, &line_node->ranges, range)
1325       Обновляет file_node->range_count операцией += с 1
1331 Объявляет — SYMS_U64 bucket_count = 0;
1332 Если (loose.count > 0)
1333   Записывает в bucket_count значение ((loose.count + 1)*3/2) | 1
1336 Объявляет — SYMS_FileToLineToAddrNode **buckets = syms_push_array_zero(arena, SYMS_FileToLineToAddrNode*, bucket_count);
1337 Цикл — for (SYMS_FileToLineToAddrLooseFile *loose_file_node = loose.first; loose_file_node != 0; loose_file_node = loose_file_node->next)
1340   Объявляет — SYMS_ArenaTemp temp = syms_arena_temp_begin(scratch.arena);
1343   Объявляет — SYMS_U64 line_count = loose_file_node->line_count;
1344   Объявляет — SYMS_U64 range_count = loose_file_node->range_count;
1347   Объявляет — SYMS_FileToLineToAddrLooseLine **array = syms_push_array(scratch.arena, SYMS_FileToLineToAddrLooseLine*, line_count);
1350   Объявляет — SYMS_FileToLineToAddrLooseLine **line_ptr = array;
1351   Цикл — for (SYMS_FileToLineToAddrLooseLine *loose_line_node = loose_file_node->first; loose_line_node != 0; loose_line_node = loose_line_node->next, line_ptr += 1)
1354     Записывает в *line_ptr значение loose_line_node
1357   Вызывает syms_line_to_addr_line_sort(array, line_count)
1360   Объявляет — SYMS_U64Range *ranges = syms_push_array(arena, SYMS_U64Range, range_count);
1361   Объявляет — SYMS_U32 *line_range_indexes = syms_push_array(arena, SYMS_U32, line_count + 1);
1362   Объявляет — SYMS_U32 *line_numbers = syms_push_array(arena, SYMS_U32, line_count);
1364   Объявляет — SYMS_U32 line_range_index = 0;
1365   Объявляет — SYMS_U32 *line_range_index_ptr = line_range_indexes;
1366   Объявляет — SYMS_U32 *line_number_ptr = line_numbers;
1369   Объявляет — SYMS_FileToLineToAddrLooseLine **line_ptr = array;
1370   Цикл — for (SYMS_U64 i = 0; i < line_count; i += 1, line_ptr += 1)
1372     Записывает в *line_number_ptr значение (**line_ptr).line
1373     Записывает в *line_range_index_ptr значение line_range_index
1374     Объявляет — SYMS_U64Range *first_range_ptr = ranges + line_range_index;
1375     Объявляет — SYMS_U64Range *range_ptr = first_range_ptr;
1376     Цикл — for (SYMS_U64RangeNode *node = (**line_ptr).ranges.first; node != 0; node = node->next, range_ptr += 1)
1379       Записывает в *range_ptr значение node->range
1383     Обновляет line_number_ptr операцией += с 1
1384     Обновляет line_range_index_ptr операцией += с 1
1385     Обновляет line_range_index операцией += с (SYMS_U64)(range_ptr - first_range_ptr)
1389   Записывает в *line_range_index_ptr значение line_range_index
1393   Объявляет — SYMS_LineToAddrMap *new_map = syms_push_array(arena, SYMS_LineToAddrMap, 1);
1394   Записывает в new_map->ranges значение ranges
1395   Записывает в new_map->line_range_indexes значение line_range_indexes
1396   Записывает в new_map->line_numbers значение line_numbers
1397   Записывает в new_map->line_count значение line_count
1400   Объявляет — SYMS_FileToLineToAddrNode *new_file_node = syms_push_array(arena, SYMS_FileToLineToAddrNode, 1);
1401   Записывает в new_file_node->file_id значение loose_file_node->file_id
1402   Записывает в new_file_node->map значение new_map
1403   Объявляет — SYMS_U64 bucket_index = loose_file_node->file_id%bucket_count;
1404   Вызывает SYMS_StackPush(buckets[bucket_index], new_file_node)
1406   Вызывает syms_arena_temp_end(temp)
1409 Вызывает syms_release_scratch(scratch)
1412 Объявляет — SYMS_FileToLineToAddrMap result = {0};
1413 Записывает в result.buckets значение buckets
1414 Записывает в result.bucket_count значение bucket_count
1416 Возвращает (result)
```

<a id="sym-1577897"></a>

## syms_line_to_addr_map_lookup_file_id

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1420 · function

```
SYMS_API SYMS_LineToAddrMap * syms_line_to_addr_map_lookup_file_id(SYMS_FileToLineToAddrMap * map,SYMS_FileID file_id)
```

AST · строки 1420–1434

```
1421 Объявляет — SYMS_LineToAddrMap *result = &syms_line_to_addr_map_nil;
1422 Если (map->bucket_count > 0)
1423   Объявляет — SYMS_U64 bucket_index = file_id%map->bucket_count;
1424   Цикл — for (SYMS_FileToLineToAddrNode *node = map->buckets[bucket_index]; node != 0; node = node->next)
1427     Если (node->file_id == file_id)
1428       Записывает в result значение node->map
1429       Выходит из ближайшего цикла или switch — break;
1433 Возвращает (result)
```

<a id="sym-1577898"></a>

## syms_line_to_addr_map_lookup_nearest_line_number

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1437 · function

```
SYMS_API SYMS_U64RangeArray syms_line_to_addr_map_lookup_nearest_line_number(SYMS_LineToAddrMap * map,SYMS_U32 line,SYMS_U32 * actual_line_out)
```

AST · строки 1437–1453

```
1439 Объявляет — SYMS_U64 count = map->line_count;
1440 Объявляет — SYMS_U32 *numbers = map->line_numbers;
1441 Объявляет — SYMS_U64 index = syms_index_from_n__u32__binary_search_round_up(numbers, count, line);
1442 Если (count > 0 && index >= count)
1443   Записывает в index значение count - 1
1445 Объявляет — SYMS_U64RangeArray result = {0};
1446 Если (index < count)
1447   Объявляет — SYMS_U32 *range_indexes = map->line_range_indexes;
1448   Записывает в result.ranges значение map->ranges + range_indexes[index]
1449   Записывает в result.count значение range_indexes[index + 1] - range_indexes[index]
1450   Записывает в *actual_line_out значение numbers[index]
1452 Возвращает (result)
```

<a id="sym-1577899"></a>

## syms_line_to_addr_line_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1457 · function

```
SYMS_API void syms_line_to_addr_line_sort(SYMS_FileToLineToAddrLooseLine ** array,SYMS_U64 count)
```

AST · строки 1457–1461

```
1458 Вызывает SYMS_ProfBegin("syms_line_to_addr_line_sort")
1459 Вызывает syms_line_to_addr_line_sort__rec(array, count)
1460 Вызывает SYMS_ProfEnd()
```

<a id="sym-1577900"></a>

## syms_line_to_addr_line_sort__rec

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1464 · function

```
SYMS_API void syms_line_to_addr_line_sort__rec(SYMS_FileToLineToAddrLooseLine ** array,SYMS_U64 count)
```

AST с фрагментами · строки 1464–1524

```
1465 Если (count > 4)
1466   Объявляет — SYMS_U64 last = count - 1;
1469   Объявляет — SYMS_U64 mid = count/2;
1470   Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[mid], array[last])
1470   Операция — ;
1473   Объявляет — SYMS_U64 key = array[last]->line;
1474   Объявляет — SYMS_U64 j = 0;
1475   Цикл — for (SYMS_U64 i = 0; i < last; i += 1)
1476     Если (array[i]->line < key)
1477       Если (j != i)
1478         Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[i], array[j])
1478         Операция — ;
1480       Обновляет j операцией += с 1
1484   Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[j], array[last])
1484   Операция — ;
1487   Объявляет — SYMS_U64 pivot = j;
1488   Вызывает syms_line_to_addr_line_sort__rec(array, pivot)
1489   Вызывает syms_line_to_addr_line_sort__rec(array + pivot + 1, (count - pivot - 1))
1491 Иначе
1491   Если (count == 2)
1492     Если (array[0]->line > array[1]->line)
1493       Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[0], array[1])
1493       Операция — ;
1496   Иначе
1496     Если (count == 3)
1497       Если (array[0]->line > array[1]->line)
1498         Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[0], array[1])
1498         Операция — ;
1500       Если (array[1]->line > array[2]->line)
1501         Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[1], array[2])
1501         Операция — ;
1502         Если (array[0]->line > array[1]->line)
1503           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[0], array[1])
1503           Операция — ;
1507     Иначе
1507       Если (count == 4)
1508         Если (array[0]->line > array[1]->line)
1509           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[0], array[1])
1509           Операция — ;
1511         Если (array[2]->line > array[3]->line)
1512           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[2], array[3])
1512           Операция — ;
1514         Если (array[0]->line > array[2]->line)
1515           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[0], array[2])
1515           Операция — ;
1517         Если (array[1]->line > array[3]->line)
1518           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[1], array[3])
1518           Операция — ;
1520         Если (array[1]->line > array[2]->line)
1521           Фрагмент с неоднозначным синтаксисом — SYMS_Swap(SYMS_FileToLineToAddrLooseLine*, array[1], array[2])
1521           Операция — ;
```

<a id="sym-1577901"></a>

## syms_string_array_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1531 · function

```
SYMS_API SYMS_String8Array syms_string_array_copy(SYMS_Arena * arena,SYMS_StringCons * cons,SYMS_String8Array * array)
```

AST · строки 1531–1561

```
1532 Вызывает SYMS_ProfBegin("syms_string_array_copy")
1535 Объявляет — SYMS_U64 count = array->count;
1536 Объявляет — SYMS_String8 *strings = syms_push_array(arena, SYMS_String8, count);
1539 Объявляет — SYMS_String8 *dst_ptr = strings;
1540 Объявляет — SYMS_String8 *src_ptr = array->strings;
1541 Объявляет — SYMS_String8 *opl = src_ptr + count;
1542 Цикл — for (; src_ptr < opl; src_ptr += 1, dst_ptr += 1)
1543   Объявляет — SYMS_String8 string;
1544   Если (cons != 0)
1545     Записывает в string значение syms_string_cons(arena, cons, *src_ptr)
1547   Иначе
1548     Записывает в string значение syms_push_string_copy(arena, *src_ptr)
1550   Записывает в *dst_ptr значение string
1554 Объявляет — SYMS_String8Array result = {0};
1555 Записывает в result.strings значение strings
1556 Записывает в result.count значение count
1558 Вызывает SYMS_ProfEnd()
1560 Возвращает (result)
```

<a id="sym-1577902"></a>

## syms_link_name_record_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1564 · function

```
SYMS_API SYMS_LinkNameRecArray syms_link_name_record_copy(SYMS_Arena * arena,SYMS_LinkNameRecArray * array)
```

AST · строки 1564–1579

```
1565 Вызывает SYMS_ProfBegin("syms_link_name_record_copy")
1566 Объявляет — SYMS_LinkNameRecArray result = {0};
1567 Записывает в result.count значение array->count
1568 Записывает в result.recs значение syms_push_array(arena, SYMS_LinkNameRec, result.count)
1570 Объявляет — SYMS_LinkNameRec *src = array->recs;
1571 Объявляет — SYMS_LinkNameRec *dst = result.recs;
1572 Цикл — for (SYMS_U64 i = 0; i < result.count; i += 1, src += 1, dst += 1)
1573   Записывает в dst->name значение syms_push_string_copy(arena, src->name)
1574   Записывает в dst->voff значение src->voff
1577 Вызывает SYMS_ProfEnd()
1578 Возвращает (result)
```

<a id="sym-1577903"></a>

## syms_index_from_n__u32__binary_search_round_up

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.c, строка 1585 · function

```
SYMS_API SYMS_U64 syms_index_from_n__u32__binary_search_round_up(SYMS_U32 * v,SYMS_U64 count,SYMS_U32 n)
```

AST · строки 1585–1617

```
1586 Вызывает SYMS_ProfBegin("syms_index_from_n__u32__binary_search_round_up")
1587 Объявляет — SYMS_U64 result = SYMS_U64_MAX;
1588 Если (count > 0 && n <= v[count - 1])
1594   Объявляет — SYMS_U64 first = 0;
1595   Объявляет — SYMS_U64 opl = count;
1596   Цикл — for (;;)
1597     Объявляет — SYMS_U64 mid = (first + opl - 1)/2;
1598     Объявляет — SYMS_U64 w = v[mid];
1599     Если (w < n)
1600       Записывает в first значение mid + 1
1602     Иначе
1602       Если (w > n)
1603         Записывает в opl значение mid + 1
1605       Иначе
1606         Записывает в first значение mid
1607         Выходит из ближайшего цикла или switch — break;
1609     Если (first + 1 >= opl)
1610       Выходит из ближайшего цикла или switch — break;
1613   Записывает в result значение first
1615 Вызывает SYMS_ProfEnd()
1616 Возвращает (result)
```

<a id="sym-1577904"></a>

## syms_string_cons

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 284 · prototype

```
SYMS_API SYMS_String8 syms_string_cons(SYMS_Arena * arena,SYMS_StringCons * cons,SYMS_String8 string)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577905"></a>

## syms_data_idx_cons_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 286 · prototype

```
SYMS_API SYMS_DataIdxCons syms_data_idx_cons_alloc(SYMS_Arena * arena,SYMS_U64 bucket_count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577906"></a>

## syms_data_idx_cons

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 287 · prototype

```
SYMS_API SYMS_U64 syms_data_idx_cons(SYMS_Arena * arena,SYMS_DataIdxCons * cons,SYMS_String8 data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577907"></a>

## syms_u64_set_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 292 · prototype

```
SYMS_API SYMS_U64Set syms_u64_set_alloc(SYMS_Arena * arena,SYMS_U64 cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577908"></a>

## syms_u64_set__bs

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 293 · prototype

```
SYMS_API SYMS_U64 syms_u64_set__bs(SYMS_U64Set * set,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577909"></a>

## syms_u64_set_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 294 · prototype

```
SYMS_API SYMS_B32 syms_u64_set_insert(SYMS_U64Set * set,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 508](symbols-1578.md#sym-1577873)

<a id="sym-1577910"></a>

## syms_u64_set_erase

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 295 · prototype

```
SYMS_API void syms_u64_set_erase(SYMS_U64Set * set,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 511](symbols-1578.md#sym-1577873)

<a id="sym-1577911"></a>

## syms_spatial_map_1d_binary_search

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 301 · prototype

```
SYMS_API SYMS_U64 syms_spatial_map_1d_binary_search(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

Комментарий исходника

```
- lookups into spatial maps
```

<a id="sym-1577912"></a>

## syms_spatial_map_1d_index_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 302 · prototype

```
SYMS_API SYMS_U64 syms_spatial_map_1d_index_from_point(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577913"></a>

## syms_spatial_map_1d_value_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 303 · prototype

```
SYMS_API SYMS_U64 syms_spatial_map_1d_value_from_point(SYMS_SpatialMap1D * map,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577914"></a>

## syms_spatial_map_1d_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 306 · prototype

```
SYMS_API SYMS_SpatialMap1D syms_spatial_map_1d_copy(SYMS_Arena * arena,SYMS_SpatialMap1D * map)
```

Комментарий исходника

```
- copying spatial maps
```

<a id="sym-1577915"></a>

## syms_spatial_map_1d_loose_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 309 · prototype

```
SYMS_API void syms_spatial_map_1d_loose_push(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose,SYMS_U64 val,SYMS_U64RangeArray ranges)
```

Комментарий исходника

```
- constructing spatial maps
```

<a id="sym-1577916"></a>

## syms_spatial_map_1d_loose_push_single

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 311 · prototype

```
SYMS_API void syms_spatial_map_1d_loose_push_single(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose,SYMS_U64 val,SYMS_U64Range range)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1415](symbols-1579.md#sym-1578676)

<a id="sym-1577917"></a>

## syms_spatial_map_1d_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 313 · prototype

```
SYMS_API SYMS_SpatialMap1D syms_spatial_map_1d_bake(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577918"></a>

## syms_spatial_map_1d_array_check_sorted

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 315 · prototype

```
SYMS_API SYMS_B32 syms_spatial_map_1d_array_check_sorted(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577919"></a>

## syms_spatial_map_1d_array_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 316 · prototype

```
SYMS_API void syms_spatial_map_1d_array_sort(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 308](symbols-1578.md#sym-1577869) · [строка 34](symbols-1579.md#sym-1578597) · [строка 868](symbols-1579.md#sym-1578652) · [строка 910](symbols-1579.md#sym-1578653)

<a id="sym-1577920"></a>

## syms_spatial_map_1d_array_sort__rec

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 317 · prototype

```
SYMS_API void syms_spatial_map_1d_array_sort__rec(SYMS_SpatialMap1DRange * ranges,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 336](symbols-1578.md#sym-1577871)

<a id="sym-1577921"></a>

## syms_spatial_multi_map_1d_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 320 · prototype

```
SYMS_API SYMS_SpatialMultiMap1D syms_spatial_multi_map_1d_bake(SYMS_Arena * arena,SYMS_SpatialMap1DLoose * loose)
```

Комментарий исходника

```
- support for the overlapping ranges
```

<a id="sym-1577922"></a>

## syms_spatial_multi_map_1d_array_from_point

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 322 · prototype

```
SYMS_API SYMS_U64Array syms_spatial_multi_map_1d_array_from_point(SYMS_SpatialMultiMap1D * map,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577923"></a>

## syms_spatial_map_1d_endpoint_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 324 · prototype

```
SYMS_API void syms_spatial_map_1d_endpoint_sort(SYMS_1DEndPoint * endpoints,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 467](symbols-1578.md#sym-1577873)

<a id="sym-1577924"></a>

## syms_spatial_map_1d_invariants

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 329 · prototype

```
SYMS_API SYMS_B32 syms_spatial_map_1d_invariants(SYMS_SpatialMap1D * map)
```

Комментарий исходника

```
- invariants for spatial maps
```

<a id="sym-1577925"></a>

## syms_file_id_2_name_map_hash

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 335 · prototype

```
SYMS_API SYMS_U64 syms_file_id_2_name_map_hash(SYMS_UnitID uid,SYMS_FileID file_id)
```

Комментарий исходника

```
- shared file id bucket definitions
```

<a id="sym-1577926"></a>

## syms_file_id_2_name_map_name_from_id

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 338 · prototype

```
SYMS_API SYMS_String8 syms_file_id_2_name_map_name_from_id(SYMS_FileID2NameMap * map,SYMS_UnitID uid,SYMS_FileID file_id)
```

Комментарий исходника

```
- lookups into file id buckets
```

<a id="sym-1577927"></a>

## syms_file_id_2_name_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 342 · prototype

```
SYMS_API SYMS_FileID2NameMap syms_file_id_2_name_map_copy(SYMS_Arena * arena,SYMS_StringCons * cons_optional,SYMS_FileID2NameMap * map)
```

Комментарий исходника

```
- copying file id buckets
```

<a id="sym-1577928"></a>

## syms_file_id_2_name_map_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 346 · prototype

```
SYMS_API void syms_file_id_2_name_map_insert(SYMS_Arena * arena,SYMS_FileID2NameMap * map,SYMS_UnitID uid,SYMS_FileID file_id,SYMS_String8 name)
```

Комментарий исходника

```
- constructing file id buckets
```

<a id="sym-1577929"></a>

## syms_name_2_file_id_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 355 · prototype

```
SYMS_API SYMS_Name2FileIDMap syms_name_2_file_id_map_copy(SYMS_Arena * arena,SYMS_StringCons * cons_optional,SYMS_Name2FileIDMap * file_map)
```

Комментарий исходника

```
- copying file maps
```

<a id="sym-1577930"></a>

## syms_name_2_file_id_map_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 359 · prototype

```
SYMS_API SYMS_Name2FileIDMap syms_name_2_file_id_map_bake(SYMS_Arena * arena,SYMS_Name2FileIDMapLoose * loose)
```

Комментарий исходника

```
- constructing file maps
```

<a id="sym-1577931"></a>

## syms_name_2_file_id_map_loose_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 361 · prototype

```
SYMS_API void syms_name_2_file_id_map_loose_push(SYMS_Arena * arena,SYMS_Name2FileIDMapLoose * map,SYMS_String8 name_cons,SYMS_UnitID uid,SYMS_FileID file_id)
```

Комментарий исходника

```
allen: Strings passed to this function should all be cons'ed in the same cons structure first.
```

<a id="sym-1577932"></a>

## syms_id_map_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 370 · prototype

```
SYMS_API SYMS_IDMap syms_id_map_copy(SYMS_Arena * arena,SYMS_IDMap * map)
```

Комментарий исходника

```
- copying id maps
```

<a id="sym-1577933"></a>

## syms_id_map_ptr_from_u64

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 373 · prototype

```
SYMS_API void * syms_id_map_ptr_from_u64(SYMS_IDMap * map,SYMS_U64 key)
```

Комментарий исходника

```
- lookups into id map
```

<a id="sym-1577934"></a>

## syms_id_map_alloc

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 376 · prototype

```
SYMS_API SYMS_IDMap syms_id_map_alloc(SYMS_Arena * arena,SYMS_U64 bucket_count)
```

Комментарий исходника

```
- constructing id maps
```

<a id="sym-1577935"></a>

## syms_id_map_insert

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 377 · prototype

```
SYMS_API void syms_id_map_insert(SYMS_Arena * arena,SYMS_IDMap * map,SYMS_U64 key,void * val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577936"></a>

## syms_symbol_name_map_array_from_string

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 386 · prototype

```
SYMS_API SYMS_SymbolIDArray syms_symbol_name_map_array_from_string(SYMS_SymbolNameMap * map,SYMS_String8 string)
```

Комментарий исходника

```
- lookups into symbol name map
```

<a id="sym-1577937"></a>

## syms_symbol_name_map_push

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 389 · prototype

```
SYMS_API void syms_symbol_name_map_push(SYMS_Arena * arena,SYMS_SymbolNameMapLoose * map,SYMS_String8 name,SYMS_SymbolID sid)
```

Комментарий исходника

```
- constructing symbol name maps
```

<a id="sym-1577938"></a>

## syms_symbol_name_map_bake

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 391 · prototype

```
SYMS_API SYMS_SymbolNameMap syms_symbol_name_map_bake(SYMS_Arena * arena,SYMS_SymbolNameMapLoose * loose)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577939"></a>

## syms_line_index_from_voff__binary_search

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 399 · prototype

```
SYMS_API SYMS_U64 syms_line_index_from_voff__binary_search(SYMS_Line * lines,SYMS_U64 ender_index,SYMS_U64 voff)
```

Комментарий исходника

```
- lookups into line tables
```

<a id="sym-1577940"></a>

## syms_line_from_sequence_voff

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 400 · prototype

```
SYMS_API SYMS_Line syms_line_from_sequence_voff(SYMS_LineTable * line_table,SYMS_U64 seq_index,SYMS_U64 voff)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577941"></a>

## syms_line_table_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 403 · prototype

```
SYMS_API SYMS_LineTable syms_line_table_copy(SYMS_Arena * arena,SYMS_LineTable * line_table)
```

Комментарий исходника

```
- copying and rewriting line tables
```

<a id="sym-1577942"></a>

## syms_line_table_rewrite_file_ids_in_place

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 404 · prototype

```
SYMS_API void syms_line_table_rewrite_file_ids_in_place(SYMS_FileIDArray * file_ids,SYMS_LineTable * line_table_in_out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1242](symbols-1578.md#sym-1577895)

<a id="sym-1577943"></a>

## syms_line_table_with_indexes_from_parse

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 406 · prototype

```
SYMS_API SYMS_LineTable syms_line_table_with_indexes_from_parse(SYMS_Arena * arena,SYMS_LineParseOut * parse)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577944"></a>

## syms_line_to_addr_map_from_line_table

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 413 · prototype

```
SYMS_API SYMS_FileToLineToAddrMap syms_line_to_addr_map_from_line_table(SYMS_Arena * arena,SYMS_LineTable * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577945"></a>

## syms_line_to_addr_map_lookup_file_id

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 416 · prototype

```
SYMS_API SYMS_LineToAddrMap * syms_line_to_addr_map_lookup_file_id(SYMS_FileToLineToAddrMap * map,SYMS_FileID file_id)
```

Комментарий исходника

```
- line-to-addr query
```

<a id="sym-1577946"></a>

## syms_line_to_addr_map_lookup_nearest_line_number

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 419 · prototype

```
SYMS_API SYMS_U64RangeArray syms_line_to_addr_map_lookup_nearest_line_number(SYMS_LineToAddrMap * map,SYMS_U32 line,SYMS_U32 * actual_line_out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577947"></a>

## syms_line_to_addr_line_sort

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 424 · prototype

```
SYMS_API void syms_line_to_addr_line_sort(SYMS_FileToLineToAddrLooseLine ** array,SYMS_U64 count)
```

Комментарий исходника

```
- line-to-addr map helpers
```

<a id="sym-1577948"></a>

## syms_line_to_addr_line_sort__rec

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 425 · prototype

```
SYMS_API void syms_line_to_addr_line_sort__rec(SYMS_FileToLineToAddrLooseLine ** array,SYMS_U64 count)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1459](symbols-1578.md#sym-1577899)

<a id="sym-1577949"></a>

## syms_string_array_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 430 · prototype

```
SYMS_API SYMS_String8Array syms_string_array_copy(SYMS_Arena * arena,SYMS_StringCons * cons_optional,SYMS_String8Array * array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577950"></a>

## syms_link_name_record_copy

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 433 · prototype

```
SYMS_API SYMS_LinkNameRecArray syms_link_name_record_copy(SYMS_Arena * arena,SYMS_LinkNameRecArray * array)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577951"></a>

## syms_index_from_n__u32__binary_search_round_up

Source/Runtime/SymsLib/syms/core/data_structures/syms_data_structures.h, строка 438 · prototype

```
SYMS_API SYMS_U64 syms_index_from_n__u32__binary_search_round_up(SYMS_U32 * v,SYMS_U64 count,SYMS_U32 n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577952"></a>

## syms_dw_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 17 · function

```
SYMS_API SYMS_String8 syms_dw_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

AST · строки 17–46

```
19 Объявляет — static char *strs[] = { "", ".debug_abbrev", ".debug_aranges", ".debug_frame", ".debug_info", ".debug_line", ".debug_loc", ".debug_macinfo", ".debug_pubnames", ".debug_pubtypes", ".debug_ranges", ".debug_str", ".debug_addr", ".debug_loclists", ".debug_rnglists", ".debug_str_offsets", ".debug_line_str", ".debug_names" };
40 Объявляет — SYMS_String8 str = { (SYMS_U8 *)strs[kind], syms_strlen(strs[kind]), };
45 Возвращает str
```

<a id="sym-1577953"></a>

## syms_dw_mach_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 49 · function

```
SYMS_API SYMS_String8 syms_dw_mach_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

AST · строки 49–78

```
51 Объявляет — static char *strs[] = { "", "__debug_abbrev", "__debug_aranges", "__debug_frame", "__debug_info", "__debug_line", "__debug_loc", "__debug_macinfo", "__debug_pubnames_DWARF", "__debug_pubtypes_DWARF", "__debug_ranges", "__debug_str", "__debug_addr", "__debug_loclists", "__debug_rnglists", "__debug_str_offsets", "__debug_line_str", "__debug_names" };
72 Объявляет — SYMS_String8 str = { (SYMS_U8 *)strs[kind], syms_strlen(strs[kind]), };
77 Возвращает str
```

<a id="sym-1577954"></a>

## syms_dw_dwo_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 81 · function

```
SYMS_API SYMS_String8 syms_dw_dwo_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

AST · строки 81–110

```
83 Объявляет — static char *strs[] = { "", ".debug_abbrev.dwo", ".debug_aranges.dwo", ".debug_frame.dwo", ".debug_info.dwo", ".debug_line.dwo", ".debug_loc.dwo", ".debug_macinfo.dwo", ".debug_pubnames.dwo", ".debug_pubtypes.dwo", ".debug_ranges.dwo", ".debug_str.dwo", ".debug_addr.dwo", ".debug_loclists.dwo", ".debug_rnglists.dwo", ".debug_str_offsets.dwo", ".debug_line_str.dwo", ".debug_names.dwo" };
104 Объявляет — SYMS_String8 str = { (SYMS_U8 *)strs[kind], syms_strlen(strs[kind]), };
109 Возвращает str
```

<a id="sym-1577955"></a>

## syms_dw_offset_size_from_mode

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 113 · function

```
SYMS_API SYMS_U64 syms_dw_offset_size_from_mode(SYMS_DwMode mode)
```

AST · строки 113–123

```
115 Объявляет — SYMS_U64 result = 0;
116 Выбор ветви — switch(mode)
118   Ветка default
118     Операция — SYMS_INVALID_CODE_PATH
118     Выходит из ближайшего цикла или switch — break;
119   Ветка SYMS_DwMode_32Bit
119     Записывает в result значение 4
119     Выходит из ближайшего цикла или switch — break;
120   Ветка SYMS_DwMode_64Bit
120     Записывает в result значение 8
120     Выходит из ближайшего цикла или switch — break;
122 Возвращает result
```

<a id="sym-1577956"></a>

## syms_dw_are_attrib_class_and_form_kind_compatible

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 126 · function

```
SYMS_API SYMS_B32 syms_dw_are_attrib_class_and_form_kind_compatible(SYMS_DwAttribClass attrib_class,SYMS_DwFormKind form_kind)
```

AST · строки 126–226

```
128 Объявляет — SYMS_B32 result = syms_false;
130 Выбор ветви — switch(attrib_class)
132   Ветка SYMS_DwAttribClass_ADDRESS
134     Записывает в result значение (form_kind == SYMS_DwFormKind_ADDRX || form_kind == SYMS_DwFormKind_ADDRX1 || form_kind == SYMS_DwFormKind_ADDRX2 || form_kind == SYMS_DwFormKind_ADDRX3 || form_kind == SYMS_DwFormKind_ADDRX4 || form_kind == SYMS_DwFormKind_ADDR)
136     Выходит из ближайшего цикла или switch — break;
138   Ветка SYMS_DwAttribClass_ADDRPTR
138   Ветка SYMS_DwAttribClass_LOCLIST
138   Ветка SYMS_DwAttribClass_LINEPTR
140     Записывает в result значение (form_kind == SYMS_DwFormKind_SEC_OFFSET)
141     Выходит из ближайшего цикла или switch — break;
143   Ветка SYMS_DwAttribClass_BLOCK
145     Записывает в result значение (form_kind == SYMS_DwFormKind_BLOCK || form_kind == SYMS_DwFormKind_BLOCK1 || form_kind == SYMS_DwFormKind_BLOCK2 || form_kind == SYMS_DwFormKind_BLOCK4)
147     Выходит из ближайшего цикла или switch — break;
149   Ветка SYMS_DwAttribClass_CONST
151     Записывает в result значение (form_kind == SYMS_DwFormKind_DATA1 || form_kind == SYMS_DwFormKind_DATA2 || form_kind == SYMS_DwFormKind_DATA4 || form_kind == SYMS_DwFormKind_DATA8 || form_kind == SYMS_DwFormKind_SDATA || form_kind == SYMS_DwFormKind_UDATA || form_kind == SYMS_DwFormKind_DATA16)
154     Выходит из ближайшего цикла или switch — break;
156   Ветка SYMS_DwAttribClass_EXPRLOC
158     Записывает в result значение (form_kind == SYMS_DwFormKind_EXPRLOC)
159     Выходит из ближайшего цикла или switch — break;
161   Ветка SYMS_DwAttribClass_FLAG
163     Записывает в result значение (form_kind == SYMS_DwFormKind_FLAG_PRESENT || form_kind == SYMS_DwFormKind_FLAG)
164     Выходит из ближайшего цикла или switch — break;
166   Ветка SYMS_DwAttribClass_LOCLISTPTR
168     Записывает в result значение (form_kind == SYMS_DwFormKind_LOCLISTX)
169     Записывает в result значение syms_true
170     Выходит из ближайшего цикла или switch — break;
172   Ветка SYMS_DwAttribClass_MACPTR
174     Записывает в result значение (form_kind == SYMS_DwFormKind_RNGLISTX || form_kind == SYMS_DwFormKind_SEC_OFFSET)
175     Записывает в result значение syms_true
176     Выходит из ближайшего цикла или switch — break;
178   Ветка SYMS_DwAttribClass_RNGLIST
180     Записывает в result значение (form_kind == SYMS_DwFormKind_RNGLISTX || form_kind == SYMS_DwFormKind_SEC_OFFSET)
181     Записывает в result значение syms_true
182     Выходит из ближайшего цикла или switch — break;
184   Ветка SYMS_DwAttribClass_RNGLISTPTR
186     Записывает в result значение (form_kind == SYMS_DwFormKind_RNGLISTX || form_kind == SYMS_DwFormKind_SEC_OFFSET)
187     Записывает в result значение syms_true
188     Выходит из ближайшего цикла или switch — break;
190   Ветка SYMS_DwAttribClass_REFERENCE
192     Записывает в result значение (form_kind == SYMS_DwFormKind_REF1 || form_kind == SYMS_DwFormKind_REF2 || form_kind == SYMS_DwFormKind_REF4 || form_kind == SYMS_DwFormKind_REF8 || form_kind == SYMS_DwFormKind_REF_UDATA || form_kind == SYMS_DwFormKind_REF_ADDR || form_kind == SYMS_DwFormKind_REF_SUP4 || form_kind == SYMS_DwFormKind_REF_SUP8 || form_kind == SYMS_DwFormKind_REF_SIG8)
197     Выходит из ближайшего цикла или switch — break;
199   Ветка SYMS_DwAttribClass_STRING
201     Записывает в result значение (form_kind == SYMS_DwFormKind_STRING || form_kind == SYMS_DwFormKind_STRX || form_kind == SYMS_DwFormKind_STRX1 || form_kind == SYMS_DwFormKind_STRX2 || form_kind == SYMS_DwFormKind_STRX3 || form_kind == SYMS_DwFormKind_STRX4 || form_kind == SYMS_DwFormKind_STRP || form_kind == SYMS_DwFormKind_STRP_SUP || form_kind == SYMS_DwFormKind_LINE_STRP)
210     Выходит из ближайшего цикла или switch — break;
212   Ветка SYMS_DwAttribClass_STROFFSETSPTR
214     Записывает в result значение form_kind == SYMS_DwFormKind_SEC_OFFSET
215     Выходит из ближайшего цикла или switch — break;
217   Ветка SYMS_DwAttribClass_UNDEFINED
219     Записывает в result значение syms_true
220     Выходит из ближайшего цикла или switch — break;
222   Ветка default
222     Выходит из ближайшего цикла или switch — break;
225 Возвращает result
```

<a id="sym-1577957"></a>

## syms_dw_type_kind_from_tag_encoding_size

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 229 · function

```
SYMS_API SYMS_TypeKind syms_dw_type_kind_from_tag_encoding_size(SYMS_DwTagKind tag_kind,SYMS_DwAttribTypeEncoding encoding,SYMS_U64 size)
```

AST · строки 229–316

```
231 Объявляет — SYMS_TypeKind result = SYMS_TypeKind_Null;
232 Выбор ветви — switch(tag_kind)
234   Ветка default
234     Выходит из ближайшего цикла или switch — break;
235   Ветка SYMS_DwTagKind_NULL
235     Записывает в result значение SYMS_TypeKind_Null
235     Выходит из ближайшего цикла или switch — break;
239   Ветка SYMS_DwTagKind_CONST_TYPE
240   Ветка SYMS_DwTagKind_PACKED_TYPE
241   Ветка SYMS_DwTagKind_REFERENCE_TYPE
242   Ветка SYMS_DwTagKind_RESTRICT_TYPE
243   Ветка SYMS_DwTagKind_RVALUE_REFERENCE_TYPE
244   Ветка SYMS_DwTagKind_SHARED_TYPE
245   Ветка SYMS_DwTagKind_VOLATILE_TYPE
245     Записывает в result значение SYMS_TypeKind_Modifier
245     Выходит из ближайшего цикла или switch — break;
248   Ветка SYMS_DwTagKind_ENUMERATION_TYPE
248     Записывает в result значение SYMS_TypeKind_Enum
248     Выходит из ближайшего цикла или switch — break;
249   Ветка SYMS_DwTagKind_CLASS_TYPE
249     Записывает в result значение SYMS_TypeKind_Class
249     Выходит из ближайшего цикла или switch — break;
250   Ветка SYMS_DwTagKind_STRUCTURE_TYPE
250     Записывает в result значение SYMS_TypeKind_Struct
250     Выходит из ближайшего цикла или switch — break;
251   Ветка SYMS_DwTagKind_UNION_TYPE
251     Записывает в result значение SYMS_TypeKind_Union
251     Выходит из ближайшего цикла или switch — break;
252   Ветка SYMS_DwTagKind_TYPEDEF
252     Записывает в result значение SYMS_TypeKind_Typedef
252     Выходит из ближайшего цикла или switch — break;
253   Ветка SYMS_DwTagKind_POINTER_TYPE
253     Записывает в result значение SYMS_TypeKind_Ptr
253     Выходит из ближайшего цикла или switch — break;
254   Ветка SYMS_DwTagKind_PTR_TO_MEMBER_TYPE
254     Записывает в result значение SYMS_TypeKind_MemberPtr
254     Выходит из ближайшего цикла или switch — break;
255   Ветка SYMS_DwTagKind_SUBROUTINE_TYPE
255     Записывает в result значение SYMS_TypeKind_Proc
255     Выходит из ближайшего цикла или switch — break;
256   Ветка SYMS_DwTagKind_ARRAY_TYPE
257   Ветка SYMS_DwTagKind_SUBRANGE_TYPE
257     Записывает в result значение SYMS_TypeKind_Array
257     Выходит из ближайшего цикла или switch — break;
258   Ветка SYMS_DwTagKind_BASE_TYPE
260     Выбор ветви — switch (encoding)
262       Ветка SYMS_DwAttribTypeEncoding_SIGNED_CHAR
263       Ветка SYMS_DwAttribTypeEncoding_SIGNED
265         Выбор ветви — switch(size)
267           Ветка 1
267             Записывает в result значение SYMS_TypeKind_Int8
267             Выходит из ближайшего цикла или switch — break;
268           Ветка 2
268             Записывает в result значение SYMS_TypeKind_Int16
268             Выходит из ближайшего цикла или switch — break;
269           Ветка 4
269             Записывает в result значение SYMS_TypeKind_Int32
269             Выходит из ближайшего цикла или switch — break;
270           Ветка 8
270             Записывает в result значение SYMS_TypeKind_Int64
270             Выходит из ближайшего цикла или switch — break;
271           Ветка default
271             Выходит из ближайшего цикла или switch — break;
273         Выходит из ближайшего цикла или switch — break;
274       Ветка SYMS_DwAttribTypeEncoding_UNSIGNED_CHAR
275       Ветка SYMS_DwAttribTypeEncoding_UNSIGNED
277         Выбор ветви — switch(size)
279           Ветка 1
279             Записывает в result значение SYMS_TypeKind_UInt8
279             Выходит из ближайшего цикла или switch — break;
280           Ветка 2
280             Записывает в result значение SYMS_TypeKind_UInt16
280             Выходит из ближайшего цикла или switch — break;
281           Ветка 4
281             Записывает в result значение SYMS_TypeKind_UInt32
281             Выходит из ближайшего цикла или switch — break;
282           Ветка 8
282             Записывает в result значение SYMS_TypeKind_UInt64
282             Выходит из ближайшего цикла или switch — break;
283           Ветка default
283             Выходит из ближайшего цикла или switch — break;
285         Выходит из ближайшего цикла или switch — break;
286       Ветка SYMS_DwAttribTypeEncoding_FLOAT
288         Выбор ветви — switch(size)
290           Ветка 4
290             Записывает в result значение SYMS_TypeKind_Float32
290             Выходит из ближайшего цикла или switch — break;
291           Ветка 8
291             Записывает в result значение SYMS_TypeKind_Float64
291             Выходит из ближайшего цикла или switch — break;
292           Ветка default
292             Выходит из ближайшего цикла или switch — break;
294         Выходит из ближайшего цикла или switch — break;
295       Ветка SYMS_DwAttribTypeEncoding_BOOLEAN
295         Записывает в result значение SYMS_TypeKind_Bool
295         Выходит из ближайшего цикла или switch — break;
297       Ветка SYMS_DwAttribTypeEncoding_COMPLEX_FLOAT
298       Ветка SYMS_DwAttribTypeEncoding_IMAGINARY_FLOAT
299       Ветка SYMS_DwAttribTypeEncoding_PACKED_DECIMAL
300       Ветка SYMS_DwAttribTypeEncoding_NUMERIC_STRING
301       Ветка SYMS_DwAttribTypeEncoding_EDITED
302       Ветка SYMS_DwAttribTypeEncoding_SIGNED_FIXED
303       Ветка SYMS_DwAttribTypeEncoding_UNSIGNED_FIXED
304       Ветка SYMS_DwAttribTypeEncoding_UTF
305       Ветка SYMS_DwAttribTypeEncoding_UCS
306       Ветка SYMS_DwAttribTypeEncoding_ASCII
309         Выходит из ближайшего цикла или switch — break;
311       Ветка default
311         Выходит из ближайшего цикла или switch — break;
313     Выходит из ближайшего цикла или switch — break;
315 Возвращает result
```

<a id="sym-1577958"></a>

## syms_dw_type_modifiers_from_tag_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 319 · function

```
SYMS_API SYMS_TypeModifiers syms_dw_type_modifiers_from_tag_kind(SYMS_DwTagKind tag_kind)
```

AST · строки 319–334

```
321 Объявляет — SYMS_TypeModifiers mods = 0;
322 Выбор ветви — switch(tag_kind)
324   Ветка SYMS_DwTagKind_CONST_TYPE
324     Обновляет mods операцией |= с SYMS_TypeModifier_Const
324     Выходит из ближайшего цикла или switch — break;
325   Ветка SYMS_DwTagKind_PACKED_TYPE
325     Обновляет mods операцией |= с SYMS_TypeModifier_Packed
325     Выходит из ближайшего цикла или switch — break;
326   Ветка SYMS_DwTagKind_REFERENCE_TYPE
326     Обновляет mods операцией |= с SYMS_TypeModifier_Reference
326     Выходит из ближайшего цикла или switch — break;
327   Ветка SYMS_DwTagKind_RESTRICT_TYPE
327     Обновляет mods операцией |= с SYMS_TypeModifier_Restrict
327     Выходит из ближайшего цикла или switch — break;
328   Ветка SYMS_DwTagKind_RVALUE_REFERENCE_TYPE
328     Обновляет mods операцией |= с SYMS_TypeModifier_RValueReference
328     Выходит из ближайшего цикла или switch — break;
329   Ветка SYMS_DwTagKind_SHARED_TYPE
329     Обновляет mods операцией |= с SYMS_TypeModifier_Shared
329     Выходит из ближайшего цикла или switch — break;
330   Ветка SYMS_DwTagKind_VOLATILE_TYPE
330     Обновляет mods операцией |= с SYMS_TypeModifier_Volatile
330     Выходит из ближайшего цикла или switch — break;
331   Ветка default
331     Выходит из ближайшего цикла или switch — break;
333 Возвращает mods
```

<a id="sym-1577959"></a>

## syms_dw_attrib_class_from_attrib_kind_extensions

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 337 · function

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_attrib_kind_extensions(SYMS_DwAttribKind attrib)
```

AST · строки 337–401

```
339 Объявляет — SYMS_DwAttribClass result = 0;
340 Выбор ветви — switch (attrib)
341   Ветка SYMS_DwAttribKind_GNU_VECTOR
341     Записывает в result значение SYMS_DwAttribClass_FLAG
341     Выходит из ближайшего цикла или switch — break;
342   Ветка SYMS_DwAttribKind_GNU_GUARDED_BY
342     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
342     Выходит из ближайшего цикла или switch — break;
343   Ветка SYMS_DwAttribKind_GNU_PT_GUARDED_BY
343     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
343     Выходит из ближайшего цикла или switch — break;
344   Ветка SYMS_DwAttribKind_GNU_GUARDED
344     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
344     Выходит из ближайшего цикла или switch — break;
345   Ветка SYMS_DwAttribKind_GNU_LOCKS_EXCLUDED
345     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
345     Выходит из ближайшего цикла или switch — break;
346   Ветка SYMS_DwAttribKind_GNU_EXCLUSIVE_LOCKS_REQUIRED
346     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
346     Выходит из ближайшего цикла или switch — break;
347   Ветка SYMS_DwAttribKind_GNU_SHARED_LOCKS_REQUIRED
347     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
347     Выходит из ближайшего цикла или switch — break;
348   Ветка SYMS_DwAttribKind_GNU_ODR_SIGNATURE
348     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
348     Выходит из ближайшего цикла или switch — break;
349   Ветка SYMS_DwAttribKind_GNU_TEMPLATE_NAME
349     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
349     Выходит из ближайшего цикла или switch — break;
350   Ветка SYMS_DwAttribKind_GNU_CALL_SITE_VALUE
350     Записывает в result значение SYMS_DwAttribClass_EXPRLOC
350     Выходит из ближайшего цикла или switch — break;
351   Ветка SYMS_DwAttribKind_GNU_CALL_SITE_DATA_VALUE
351     Записывает в result значение SYMS_DwAttribClass_EXPRLOC
351     Выходит из ближайшего цикла или switch — break;
352   Ветка SYMS_DwAttribKind_GNU_CALL_SITE_TARGET
352     Записывает в result значение SYMS_DwAttribClass_EXPRLOC
352     Выходит из ближайшего цикла или switch — break;
353   Ветка SYMS_DwAttribKind_GNU_CALL_SITE_TARGET_CLOBBERED
353     Записывает в result значение SYMS_DwAttribClass_EXPRLOC
353     Выходит из ближайшего цикла или switch — break;
354   Ветка SYMS_DwAttribKind_GNU_TAIL_CALL
354     Записывает в result значение SYMS_DwAttribClass_FLAG
354     Выходит из ближайшего цикла или switch — break;
355   Ветка SYMS_DwAttribKind_GNU_ALL_TAIL_CALL_SITES
355     Записывает в result значение SYMS_DwAttribClass_FLAG
355     Выходит из ближайшего цикла или switch — break;
356   Ветка SYMS_DwAttribKind_GNU_ALL_CALL_SITES
356     Записывает в result значение SYMS_DwAttribClass_FLAG
356     Выходит из ближайшего цикла или switch — break;
357   Ветка SYMS_DwAttribKind_GNU_ALL_SOURCE_CALL_SITES
357     Записывает в result значение SYMS_DwAttribClass_FLAG
357     Выходит из ближайшего цикла или switch — break;
358   Ветка SYMS_DwAttribKind_GNU_MACROS
358     Записывает в result значение SYMS_DwAttribClass_FLAG
358     Выходит из ближайшего цикла или switch — break;
359   Ветка SYMS_DwAttribKind_GNU_DELETED
359     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
359     Выходит из ближайшего цикла или switch — break;
360   Ветка SYMS_DwAttribKind_GNU_DWO_NAME
360     Записывает в result значение SYMS_DwAttribClass_STRING
360     Выходит из ближайшего цикла или switch — break;
361   Ветка SYMS_DwAttribKind_GNU_DWO_ID
361     Записывает в result значение SYMS_DwAttribClass_CONST
361     Выходит из ближайшего цикла или switch — break;
362   Ветка SYMS_DwAttribKind_GNU_RANGES_BASE
362     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
362     Выходит из ближайшего цикла или switch — break;
363   Ветка SYMS_DwAttribKind_GNU_ADDR_BASE
363     Записывает в result значение SYMS_DwAttribClass_ADDRPTR
363     Выходит из ближайшего цикла или switch — break;
364   Ветка SYMS_DwAttribKind_GNU_PUBNAMES
364     Записывает в result значение SYMS_DwAttribClass_FLAG
364     Выходит из ближайшего цикла или switch — break;
365   Ветка SYMS_DwAttribKind_GNU_PUBTYPES
365     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
365     Выходит из ближайшего цикла или switch — break;
366   Ветка SYMS_DwAttribKind_GNU_DISCRIMINATOR
366     Записывает в result значение SYMS_DwAttribClass_CONST
366     Выходит из ближайшего цикла или switch — break;
367   Ветка SYMS_DwAttribKind_GNU_LOCVIEWS
367     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
367     Выходит из ближайшего цикла или switch — break;
368   Ветка SYMS_DwAttribKind_GNU_ENTRY_VIEW
368     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
368     Выходит из ближайшего цикла или switch — break;
369   Ветка SYMS_DwAttribKind_VMS_RTNBEG_PD_ADDRESS
369     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
369     Выходит из ближайшего цикла или switch — break;
370   Ветка SYMS_DwAttribKind_USE_GNAT_DESCRIPTIVE_TYPE
370     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
370     Выходит из ближайшего цикла или switch — break;
371   Ветка SYMS_DwAttribKind_GNAT_DESCRIPTIVE_TYPE
371     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
371     Выходит из ближайшего цикла или switch — break;
372   Ветка SYMS_DwAttribKind_GNU_NUMERATOR
372     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
372     Выходит из ближайшего цикла или switch — break;
373   Ветка SYMS_DwAttribKind_GNU_DENOMINATOR
373     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
373     Выходит из ближайшего цикла или switch — break;
374   Ветка SYMS_DwAttribKind_GNU_BIAS
374     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
374     Выходит из ближайшего цикла или switch — break;
375   Ветка SYMS_DwAttribKind_UPC_THREADS_SCALED
375     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
375     Выходит из ближайшего цикла или switch — break;
376   Ветка SYMS_DwAttribKind_PGI_LBASE
376     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
376     Выходит из ближайшего цикла или switch — break;
377   Ветка SYMS_DwAttribKind_PGI_SOFFSET
377     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
377     Выходит из ближайшего цикла или switch — break;
378   Ветка SYMS_DwAttribKind_PGI_LSTRIDE
378     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
378     Выходит из ближайшего цикла или switch — break;
379   Ветка SYMS_DwAttribKind_LLVM_INCLUDE_PATH
379     Записывает в result значение SYMS_DwAttribClass_STRING
379     Выходит из ближайшего цикла или switch — break;
380   Ветка SYMS_DwAttribKind_LLVM_CONFIG_MACROS
380     Записывает в result значение SYMS_DwAttribClass_STRING
380     Выходит из ближайшего цикла или switch — break;
381   Ветка SYMS_DwAttribKind_LLVM_SYSROOT
381     Записывает в result значение SYMS_DwAttribClass_STRING
381     Выходит из ближайшего цикла или switch — break;
382   Ветка SYMS_DwAttribKind_LLVM_API_NOTES
382     Записывает в result значение SYMS_DwAttribClass_STRING
382     Выходит из ближайшего цикла или switch — break;
383   Ветка SYMS_DwAttribKind_LLVM_TAG_OFFSET
383     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
383     Выходит из ближайшего цикла или switch — break;
384   Ветка SYMS_DwAttribKind_APPLE_OPTIMIZED
384     Записывает в result значение SYMS_DwAttribClass_FLAG
384     Выходит из ближайшего цикла или switch — break;
385   Ветка SYMS_DwAttribKind_APPLE_FLAGS
385     Записывает в result значение SYMS_DwAttribClass_FLAG
385     Выходит из ближайшего цикла или switch — break;
386   Ветка SYMS_DwAttribKind_APPLE_ISA
386     Записывает в result значение SYMS_DwAttribClass_FLAG
386     Выходит из ближайшего цикла или switch — break;
387   Ветка SYMS_DwAttribKind_APPLE_BLOCK
387     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
387     Выходит из ближайшего цикла или switch — break;
388   Ветка SYMS_DwAttribKind_APPLE_MAJOR_RUNTIME_VERS
388     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
388     Выходит из ближайшего цикла или switch — break;
389   Ветка SYMS_DwAttribKind_APPLE_RUNTIME_CLASS
389     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
389     Выходит из ближайшего цикла или switch — break;
390   Ветка SYMS_DwAttribKind_APPLE_OMIT_FRAME_PTR
390     Записывает в result значение SYMS_DwAttribClass_FLAG
390     Выходит из ближайшего цикла или switch — break;
391   Ветка SYMS_DwAttribKind_APPLE_PROPERTY_NAME
391     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
391     Выходит из ближайшего цикла или switch — break;
392   Ветка SYMS_DwAttribKind_APPLE_PROPERTY_GETTER
392     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
392     Выходит из ближайшего цикла или switch — break;
393   Ветка SYMS_DwAttribKind_APPLE_PROPERTY_SETTER
393     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
393     Выходит из ближайшего цикла или switch — break;
394   Ветка SYMS_DwAttribKind_APPLE_PROPERTY_ATTRIBUTE
394     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
394     Выходит из ближайшего цикла или switch — break;
395   Ветка SYMS_DwAttribKind_APPLE_OBJC_COMPLETE_TYPE
395     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
395     Выходит из ближайшего цикла или switch — break;
396   Ветка SYMS_DwAttribKind_APPLE_PROPERTY
396     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
396     Выходит из ближайшего цикла или switch — break;
397   Ветка SYMS_DwAttribKind_APPLE_OBJ_DIRECT
397     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
397     Выходит из ближайшего цикла или switch — break;
398   Ветка SYMS_DwAttribKind_APPLE_SDK
398     Записывает в result значение SYMS_DwAttribClass_STRING
398     Выходит из ближайшего цикла или switch — break;
400 Возвращает result
```

<a id="sym-1577960"></a>

## syms_dw_attrib_class_from_attrib_kind_v2

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 404 · function

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_attrib_kind_v2(SYMS_DwAttribKind attrib)
```

AST · строки 404–470

```
406 Объявляет — SYMS_DwAttribClass result = 0;
407 Выбор ветви — switch (attrib)
408   Ветка SYMS_DwAttribKind_SIBLING
408     Записывает в result значение SYMS_DwAttribClass_REFERENCE
408     Выходит из ближайшего цикла или switch — break;
409   Ветка SYMS_DwAttribKind_LOCATION
409     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
409     Выходит из ближайшего цикла или switch — break;
410   Ветка SYMS_DwAttribKind_NAME
410     Записывает в result значение SYMS_DwAttribClass_STRING
410     Выходит из ближайшего цикла или switch — break;
411   Ветка SYMS_DwAttribKind_ORDERING
411     Записывает в result значение SYMS_DwAttribClass_CONST
411     Выходит из ближайшего цикла или switch — break;
412   Ветка SYMS_DwAttribKind_BYTE_SIZE
412     Записывает в result значение SYMS_DwAttribClass_CONST
412     Выходит из ближайшего цикла или switch — break;
413   Ветка SYMS_DwAttribKind_BIT_OFFSET
413     Записывает в result значение SYMS_DwAttribClass_CONST
413     Выходит из ближайшего цикла или switch — break;
414   Ветка SYMS_DwAttribKind_BIT_SIZE
414     Записывает в result значение SYMS_DwAttribClass_CONST
414     Выходит из ближайшего цикла или switch — break;
415   Ветка SYMS_DwAttribKind_STMT_LIST
415     Записывает в result значение SYMS_DwAttribClass_CONST
415     Выходит из ближайшего цикла или switch — break;
416   Ветка SYMS_DwAttribKind_LOW_PC
416     Записывает в result значение SYMS_DwAttribClass_ADDRESS
416     Выходит из ближайшего цикла или switch — break;
417   Ветка SYMS_DwAttribKind_HIGH_PC
417     Записывает в result значение SYMS_DwAttribClass_ADDRESS
417     Выходит из ближайшего цикла или switch — break;
418   Ветка SYMS_DwAttribKind_LANGUAGE
418     Записывает в result значение SYMS_DwAttribClass_CONST
418     Выходит из ближайшего цикла или switch — break;
419   Ветка SYMS_DwAttribKind_DISCR
419     Записывает в result значение SYMS_DwAttribClass_REFERENCE
419     Выходит из ближайшего цикла или switch — break;
420   Ветка SYMS_DwAttribKind_DISCR_VALUE
420     Записывает в result значение SYMS_DwAttribClass_CONST
420     Выходит из ближайшего цикла или switch — break;
421   Ветка SYMS_DwAttribKind_VISIBILITY
421     Записывает в result значение SYMS_DwAttribClass_CONST
421     Выходит из ближайшего цикла или switch — break;
422   Ветка SYMS_DwAttribKind_IMPORT
422     Записывает в result значение SYMS_DwAttribClass_REFERENCE
422     Выходит из ближайшего цикла или switch — break;
423   Ветка SYMS_DwAttribKind_STRING_LENGTH
423     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
423     Выходит из ближайшего цикла или switch — break;
424   Ветка SYMS_DwAttribKind_COMMON_REFERENCE
424     Записывает в result значение SYMS_DwAttribClass_REFERENCE
424     Выходит из ближайшего цикла или switch — break;
425   Ветка SYMS_DwAttribKind_COMP_DIR
425     Записывает в result значение SYMS_DwAttribClass_STRING
425     Выходит из ближайшего цикла или switch — break;
426   Ветка SYMS_DwAttribKind_CONST_VALUE
426     Записывает в result значение SYMS_DwAttribClass_STRING|SYMS_DwAttribClass_CONST|SYMS_DwAttribClass_BLOCK
426     Выходит из ближайшего цикла или switch — break;
427   Ветка SYMS_DwAttribKind_CONTAINING_TYPE
427     Записывает в result значение SYMS_DwAttribClass_REFERENCE
427     Выходит из ближайшего цикла или switch — break;
428   Ветка SYMS_DwAttribKind_DEFAULT_VALUE
428     Записывает в result значение SYMS_DwAttribClass_REFERENCE
428     Выходит из ближайшего цикла или switch — break;
429   Ветка SYMS_DwAttribKind_INLINE
429     Записывает в result значение SYMS_DwAttribClass_CONST
429     Выходит из ближайшего цикла или switch — break;
430   Ветка SYMS_DwAttribKind_IS_OPTIONAL
430     Записывает в result значение SYMS_DwAttribClass_FLAG
430     Выходит из ближайшего цикла или switch — break;
431   Ветка SYMS_DwAttribKind_LOWER_BOUND
431     Записывает в result значение SYMS_DwAttribClass_CONST|SYMS_DwAttribClass_REFERENCE
431     Выходит из ближайшего цикла или switch — break;
432   Ветка SYMS_DwAttribKind_PRODUCER
432     Записывает в result значение SYMS_DwAttribClass_STRING
432     Выходит из ближайшего цикла или switch — break;
433   Ветка SYMS_DwAttribKind_PROTOTYPED
433     Записывает в result значение SYMS_DwAttribClass_FLAG
433     Выходит из ближайшего цикла или switch — break;
434   Ветка SYMS_DwAttribKind_RETURN_ADDR
434     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
434     Выходит из ближайшего цикла или switch — break;
435   Ветка SYMS_DwAttribKind_START_SCOPE
435     Записывает в result значение SYMS_DwAttribClass_CONST
435     Выходит из ближайшего цикла или switch — break;
436   Ветка SYMS_DwAttribKind_BIT_STRIDE
436     Записывает в result значение SYMS_DwAttribClass_CONST
436     Выходит из ближайшего цикла или switch — break;
437   Ветка SYMS_DwAttribKind_UPPER_BOUND
437     Записывает в result значение SYMS_DwAttribClass_CONST|SYMS_DwAttribClass_REFERENCE
437     Выходит из ближайшего цикла или switch — break;
438   Ветка SYMS_DwAttribKind_ABSTRACT_ORIGIN
438     Записывает в result значение SYMS_DwAttribClass_REFERENCE
438     Выходит из ближайшего цикла или switch — break;
439   Ветка SYMS_DwAttribKind_ACCESSIBILITY
439     Записывает в result значение SYMS_DwAttribClass_CONST
439     Выходит из ближайшего цикла или switch — break;
440   Ветка SYMS_DwAttribKind_ADDRESS_CLASS
440     Записывает в result значение SYMS_DwAttribClass_CONST
440     Выходит из ближайшего цикла или switch — break;
441   Ветка SYMS_DwAttribKind_ARTIFICIAL
441     Записывает в result значение SYMS_DwAttribClass_FLAG
441     Выходит из ближайшего цикла или switch — break;
442   Ветка SYMS_DwAttribKind_BASE_TYPES
442     Записывает в result значение SYMS_DwAttribClass_REFERENCE
442     Выходит из ближайшего цикла или switch — break;
443   Ветка SYMS_DwAttribKind_CALLING_CONVENTION
443     Записывает в result значение SYMS_DwAttribClass_CONST
443     Выходит из ближайшего цикла или switch — break;
444   Ветка SYMS_DwAttribKind_COUNT
444     Записывает в result значение SYMS_DwAttribClass_CONST|SYMS_DwAttribClass_REFERENCE
444     Выходит из ближайшего цикла или switch — break;
445   Ветка SYMS_DwAttribKind_DATA_MEMBER_LOCATION
445     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_REFERENCE
445     Выходит из ближайшего цикла или switch — break;
446   Ветка SYMS_DwAttribKind_DECL_COLUMN
446     Записывает в result значение SYMS_DwAttribClass_CONST
446     Выходит из ближайшего цикла или switch — break;
447   Ветка SYMS_DwAttribKind_DECL_FILE
447     Записывает в result значение SYMS_DwAttribClass_CONST
447     Выходит из ближайшего цикла или switch — break;
448   Ветка SYMS_DwAttribKind_DECL_LINE
448     Записывает в result значение SYMS_DwAttribClass_CONST
448     Выходит из ближайшего цикла или switch — break;
449   Ветка SYMS_DwAttribKind_DECLARATION
449     Записывает в result значение SYMS_DwAttribClass_FLAG
449     Выходит из ближайшего цикла или switch — break;
450   Ветка SYMS_DwAttribKind_DISCR_LIST
450     Записывает в result значение SYMS_DwAttribClass_BLOCK
450     Выходит из ближайшего цикла или switch — break;
451   Ветка SYMS_DwAttribKind_ENCODING
451     Записывает в result значение SYMS_DwAttribClass_CONST
451     Выходит из ближайшего цикла или switch — break;
452   Ветка SYMS_DwAttribKind_EXTERNAL
452     Записывает в result значение SYMS_DwAttribClass_FLAG
452     Выходит из ближайшего цикла или switch — break;
453   Ветка SYMS_DwAttribKind_FRAME_BASE
453     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
453     Выходит из ближайшего цикла или switch — break;
454   Ветка SYMS_DwAttribKind_FRIEND
454     Записывает в result значение SYMS_DwAttribClass_REFERENCE
454     Выходит из ближайшего цикла или switch — break;
455   Ветка SYMS_DwAttribKind_IDENTIFIER_CASE
455     Записывает в result значение SYMS_DwAttribClass_CONST
455     Выходит из ближайшего цикла или switch — break;
456   Ветка SYMS_DwAttribKind_MACRO_INFO
456     Записывает в result значение SYMS_DwAttribClass_CONST
456     Выходит из ближайшего цикла или switch — break;
457   Ветка SYMS_DwAttribKind_NAMELIST_ITEM
457     Записывает в result значение SYMS_DwAttribClass_BLOCK
457     Выходит из ближайшего цикла или switch — break;
458   Ветка SYMS_DwAttribKind_PRIORITY
458     Записывает в result значение SYMS_DwAttribClass_REFERENCE
458     Выходит из ближайшего цикла или switch — break;
459   Ветка SYMS_DwAttribKind_SEGMENT
459     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
459     Выходит из ближайшего цикла или switch — break;
460   Ветка SYMS_DwAttribKind_SPECIFICATION
460     Записывает в result значение SYMS_DwAttribClass_REFERENCE
460     Выходит из ближайшего цикла или switch — break;
461   Ветка SYMS_DwAttribKind_STATIC_LINK
461     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
461     Выходит из ближайшего цикла или switch — break;
462   Ветка SYMS_DwAttribKind_TYPE
462     Записывает в result значение SYMS_DwAttribClass_REFERENCE
462     Выходит из ближайшего цикла или switch — break;
463   Ветка SYMS_DwAttribKind_USE_LOCATION
463     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_CONST
463     Выходит из ближайшего цикла или switch — break;
464   Ветка SYMS_DwAttribKind_VARIABLE_PARAMETER
464     Записывает в result значение SYMS_DwAttribClass_FLAG
464     Выходит из ближайшего цикла или switch — break;
465   Ветка SYMS_DwAttribKind_VIRTUALITY
465     Записывает в result значение SYMS_DwAttribClass_CONST
465     Выходит из ближайшего цикла или switch — break;
466   Ветка SYMS_DwAttribKind_VTABLE_ELEM_LOCATION
466     Записывает в result значение SYMS_DwAttribClass_BLOCK|SYMS_DwAttribClass_REFERENCE
466     Выходит из ближайшего цикла или switch — break;
467   Ветка default
467     Записывает в result значение syms_dw_attrib_class_from_attrib_kind_extensions(attrib)
467     Выходит из ближайшего цикла или switch — break;
469 Возвращает result
```

<a id="sym-1577961"></a>

## syms_dw_attrib_class_from_form_kind_v2

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.c, строка 473 · function

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_form_kind_v2(SYMS_DwFormKind form)
```

AST · строки 473–500

```
475 Объявляет — SYMS_DwAttribClass result = 0;
476 Выбор ветви — switch (form)
477   Ветка SYMS_DwFormKind_ADDR
477     Записывает в result значение SYMS_DwAttribClass_ADDRESS
477     Выходит из ближайшего цикла или switch — break;
478   Ветка SYMS_DwFormKind_BLOCK2
478     Записывает в result значение SYMS_DwAttribClass_BLOCK
478     Выходит из ближайшего цикла или switch — break;
479   Ветка SYMS_DwFormKind_BLOCK4
479     Записывает в result значение SYMS_DwAttribClass_BLOCK
479     Выходит из ближайшего цикла или switch — break;
480   Ветка SYMS_DwFormKind_DATA2
480     Записывает в result значение SYMS_DwAttribClass_CONST
480     Выходит из ближайшего цикла или switch — break;
481   Ветка SYMS_DwFormKind_DATA4
481     Записывает в result значение SYMS_DwAttribClass_CONST
481     Выходит из ближайшего цикла или switch — break;
482   Ветка SYMS_DwFormKind_DATA8
482     Записывает в result значение SYMS_DwAttribClass_CONST
482     Выходит из ближайшего цикла или switch — break;
483   Ветка SYMS_DwFormKind_STRING
483     Записывает в result значение SYMS_DwAttribClass_STRING
483     Выходит из ближайшего цикла или switch — break;
484   Ветка SYMS_DwFormKind_BLOCK
484     Записывает в result значение SYMS_DwAttribClass_BLOCK
484     Выходит из ближайшего цикла или switch — break;
485   Ветка SYMS_DwFormKind_BLOCK1
485     Записывает в result значение SYMS_DwAttribClass_BLOCK
485     Выходит из ближайшего цикла или switch — break;
486   Ветка SYMS_DwFormKind_DATA1
486     Записывает в result значение SYMS_DwAttribClass_CONST
486     Выходит из ближайшего цикла или switch — break;
487   Ветка SYMS_DwFormKind_FLAG
487     Записывает в result значение SYMS_DwAttribClass_FLAG
487     Выходит из ближайшего цикла или switch — break;
488   Ветка SYMS_DwFormKind_SDATA
488     Записывает в result значение SYMS_DwAttribClass_CONST
488     Выходит из ближайшего цикла или switch — break;
489   Ветка SYMS_DwFormKind_STRP
489     Записывает в result значение SYMS_DwAttribClass_STRING
489     Выходит из ближайшего цикла или switch — break;
490   Ветка SYMS_DwFormKind_UDATA
490     Записывает в result значение SYMS_DwAttribClass_CONST
490     Выходит из ближайшего цикла или switch — break;
491   Ветка SYMS_DwFormKind_REF_ADDR
491     Записывает в result значение SYMS_DwAttribClass_REFERENCE
491     Выходит из ближайшего цикла или switch — break;
492   Ветка SYMS_DwFormKind_REF1
492     Записывает в result значение SYMS_DwAttribClass_REFERENCE
492     Выходит из ближайшего цикла или switch — break;
493   Ветка SYMS_DwFormKind_REF2
493     Записывает в result значение SYMS_DwAttribClass_REFERENCE
493     Выходит из ближайшего цикла или switch — break;
494   Ветка SYMS_DwFormKind_REF4
494     Записывает в result значение SYMS_DwAttribClass_REFERENCE
494     Выходит из ближайшего цикла или switch — break;
495   Ветка SYMS_DwFormKind_REF8
495     Записывает в result значение SYMS_DwAttribClass_REFERENCE
495     Выходит из ближайшего цикла или switch — break;
496   Ветка SYMS_DwFormKind_REF_UDATA
496     Записывает в result значение SYMS_DwAttribClass_REFERENCE
496     Выходит из ближайшего цикла или switch — break;
497   Ветка SYMS_DwFormKind_INDIRECT
497     Записывает в result значение SYMS_DwAttribClass_UNDEFINED
499 Возвращает result
```

<a id="sym-1577962"></a>

## syms_dw_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 46 · prototype

```
SYMS_C_LINKAGE_BEGIN SYMS_API SYMS_String8 syms_dw_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577963"></a>

## syms_dw_mach_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 47 · prototype

```
SYMS_API SYMS_String8 syms_dw_mach_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577964"></a>

## syms_dw_dwo_name_string_from_section_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 49 · prototype

```
SYMS_API SYMS_String8 syms_dw_dwo_name_string_from_section_kind(SYMS_DwSectionKind kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577965"></a>

## syms_dw_offset_size_from_mode

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 50 · prototype

```
SYMS_API SYMS_U64 syms_dw_offset_size_from_mode(SYMS_DwMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577966"></a>

## syms_dw_are_attrib_class_and_form_kind_compatible

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 51 · prototype

```
SYMS_API SYMS_B32 syms_dw_are_attrib_class_and_form_kind_compatible(SYMS_DwAttribClass attrib_class,SYMS_DwFormKind form_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577967"></a>

## syms_dw_type_kind_from_tag_encoding_size

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 52 · prototype

```
SYMS_API SYMS_TypeKind syms_dw_type_kind_from_tag_encoding_size(SYMS_DwTagKind tag_kind,SYMS_DwAttribTypeEncoding encoding,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577968"></a>

## syms_dw_type_modifiers_from_tag_kind

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 53 · prototype

```
SYMS_API SYMS_TypeModifiers syms_dw_type_modifiers_from_tag_kind(SYMS_DwTagKind tag_kind)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577969"></a>

## syms_dw_attrib_class_from_attrib_kind_extensions

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 55 · prototype

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_attrib_kind_extensions(SYMS_DwAttribKind attrib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577970"></a>

## syms_dw_attrib_class_from_attrib_kind_v2

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 56 · prototype

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_attrib_kind_v2(SYMS_DwAttribKind attrib)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577971"></a>

## syms_dw_attrib_class_from_form_kind_v2

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf.h, строка 57 · prototype

```
SYMS_API SYMS_DwAttribClass syms_dw_attrib_class_from_form_kind_v2(SYMS_DwFormKind form)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577972"></a>

## syms_dw_expr__analyze_fast

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 17 · function

```
SYMS_API SYMS_DwSimpleLoc syms_dw_expr__analyze_fast(void * base,SYMS_U64Range range,SYMS_U64 text_section_base)
```

AST · строки 17–189

```
18 Объявляет — SYMS_DwSimpleLoc result = {SYMS_DwSimpleLocKind_Empty};
20 Объявляет — SYMS_U8 op = 0;
21 Если (syms_based_range_read(base, range, 0, 1, &op))
24   Объявляет — SYMS_U64 size_param = 0;
25   Объявляет — SYMS_B8 is_signed = 0;
28   Объявляет — SYMS_U64 step_cursor = 1;
29   Выбор ветви — switch (op)
33     Ветка SYMS_DwOp_LIT0
33     Ветка SYMS_DwOp_LIT1
33     Ветка SYMS_DwOp_LIT2
34     Ветка SYMS_DwOp_LIT3
34     Ветка SYMS_DwOp_LIT4
34     Ветка SYMS_DwOp_LIT5
35     Ветка SYMS_DwOp_LIT6
35     Ветка SYMS_DwOp_LIT7
35     Ветка SYMS_DwOp_LIT8
36     Ветка SYMS_DwOp_LIT9
36     Ветка SYMS_DwOp_LIT10
36     Ветка SYMS_DwOp_LIT11
37     Ветка SYMS_DwOp_LIT12
37     Ветка SYMS_DwOp_LIT13
37     Ветка SYMS_DwOp_LIT14
38     Ветка SYMS_DwOp_LIT15
38     Ветка SYMS_DwOp_LIT16
38     Ветка SYMS_DwOp_LIT17
39     Ветка SYMS_DwOp_LIT18
39     Ветка SYMS_DwOp_LIT19
39     Ветка SYMS_DwOp_LIT20
40     Ветка SYMS_DwOp_LIT21
40     Ветка SYMS_DwOp_LIT22
40     Ветка SYMS_DwOp_LIT23
41     Ветка SYMS_DwOp_LIT24
41     Ветка SYMS_DwOp_LIT25
41     Ветка SYMS_DwOp_LIT26
42     Ветка SYMS_DwOp_LIT27
42     Ветка SYMS_DwOp_LIT28
42     Ветка SYMS_DwOp_LIT29
43     Ветка SYMS_DwOp_LIT30
43     Ветка SYMS_DwOp_LIT31
45       Объявляет — SYMS_U64 x = op - SYMS_DwOp_LIT0;
46       Записывает в result.kind значение SYMS_DwSimpleLocKind_Address
47       Записывает в result.addr значение x
48       Выходит из ближайшего цикла или switch — break;
50     Ветка SYMS_DwOp_CONST1U
50       Записывает в size_param значение 1
50       Переходит к метке — goto const_n;
51     Ветка SYMS_DwOp_CONST2U
51       Записывает в size_param значение 2
51       Переходит к метке — goto const_n;
52     Ветка SYMS_DwOp_CONST4U
52       Записывает в size_param значение 4
52       Переходит к метке — goto const_n;
53     Ветка SYMS_DwOp_CONST8U
53       Записывает в size_param значение 8
53       Переходит к метке — goto const_n;
54     Ветка SYMS_DwOp_CONST1S
54       Записывает в size_param значение 1
54       Записывает в is_signed значение 1
54       Переходит к метке — goto const_n;
55     Ветка SYMS_DwOp_CONST2S
55       Записывает в size_param значение 2
55       Записывает в is_signed значение 1
55       Переходит к метке — goto const_n;
56     Ветка SYMS_DwOp_CONST4S
56       Записывает в size_param значение 4
56       Записывает в is_signed значение 1
56       Переходит к метке — goto const_n;
57     Ветка SYMS_DwOp_CONST8S
57       Записывает в size_param значение 8
57       Записывает в is_signed значение 1
57       Переходит к метке — goto const_n;
58       Операция — const_n: { SYMS_U64 x = 0; step_cursor += syms_based_range_read(base, range, step_cursor, size_param, &x); // sign extend if (is_signed){ SYMS_U64 bit_shift = (size_param << 3) - 1; if ((x >> bit_shift) != 0){ x |= ~((1 << bit_shift) - 1); } } result.kind = SYMS_DwSimpleLocKind_Address; result.addr = x; }
71       Выходит из ближайшего цикла или switch — break;
73     Ветка SYMS_DwOp_ADDR
75       Объявляет — SYMS_U64 offset = 0;
76       Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 8, &offset)
77       Объявляет — SYMS_U64 x = text_section_base + offset;
78       Записывает в result.kind значение SYMS_DwSimpleLocKind_Address
79       Записывает в result.addr значение x
80       Выходит из ближайшего цикла или switch — break;
82     Ветка SYMS_DwOp_CONSTU
84       Объявляет — SYMS_U64 x = 0;
85       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &x)
86       Записывает в result.kind значение SYMS_DwSimpleLocKind_Address
87       Записывает в result.addr значение x
88       Выходит из ближайшего цикла или switch — break;
90     Ветка SYMS_DwOp_CONSTS
92       Объявляет — SYMS_U64 x = 0;
93       Обновляет step_cursor операцией += с syms_based_range_read_sleb128(base, range, step_cursor, (SYMS_S64*)&x)
94       Записывает в result.kind значение SYMS_DwSimpleLocKind_Address
95       Записывает в result.addr значение x
96       Выходит из ближайшего цикла или switch — break;
101     Ветка SYMS_DwOp_REG0
101     Ветка SYMS_DwOp_REG1
101     Ветка SYMS_DwOp_REG2
102     Ветка SYMS_DwOp_REG3
102     Ветка SYMS_DwOp_REG4
102     Ветка SYMS_DwOp_REG5
103     Ветка SYMS_DwOp_REG6
103     Ветка SYMS_DwOp_REG7
103     Ветка SYMS_DwOp_REG8
104     Ветка SYMS_DwOp_REG9
104     Ветка SYMS_DwOp_REG10
104     Ветка SYMS_DwOp_REG11
105     Ветка SYMS_DwOp_REG12
105     Ветка SYMS_DwOp_REG13
105     Ветка SYMS_DwOp_REG14
106     Ветка SYMS_DwOp_REG15
106     Ветка SYMS_DwOp_REG16
106     Ветка SYMS_DwOp_REG17
107     Ветка SYMS_DwOp_REG18
107     Ветка SYMS_DwOp_REG19
107     Ветка SYMS_DwOp_REG20
108     Ветка SYMS_DwOp_REG21
108     Ветка SYMS_DwOp_REG22
108     Ветка SYMS_DwOp_REG23
109     Ветка SYMS_DwOp_REG24
109     Ветка SYMS_DwOp_REG25
109     Ветка SYMS_DwOp_REG26
110     Ветка SYMS_DwOp_REG27
110     Ветка SYMS_DwOp_REG28
110     Ветка SYMS_DwOp_REG29
111     Ветка SYMS_DwOp_REG30
111     Ветка SYMS_DwOp_REG31
113       Объявляет — SYMS_U64 reg_idx = op - SYMS_DwOp_REG0;
114       Записывает в result.kind значение SYMS_DwSimpleLocKind_Register
115       Записывает в result.reg_idx значение reg_idx
116       Выходит из ближайшего цикла или switch — break;
118     Ветка SYMS_DwOp_REGX
120       Объявляет — SYMS_U64 reg_idx = 0;
121       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &reg_idx)
122       Записывает в result.kind значение SYMS_DwSimpleLocKind_Register
123       Записывает в result.reg_idx значение reg_idx
124       Выходит из ближайшего цикла или switch — break;
129     Ветка SYMS_DwOp_IMPLICIT_VALUE
131       Объявляет — SYMS_U64 size = 0;
132       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &size)
133       Если (step_cursor + size <= range.max)
134         Объявляет — void *data = (SYMS_U8*)base + range.min + step_cursor;
135         Записывает в result.kind значение SYMS_DwSimpleLocKind_ValueLong
136         Записывает в result.val_long.str значение (SYMS_U8*)data
137         Записывает в result.val_long.size значение size
139       Обновляет step_cursor операцией += с size
140       Выходит из ближайшего цикла или switch — break;
142     Ветка SYMS_DwOp_STACK_VALUE
146       Записывает в result.kind значение SYMS_DwSimpleLocKind_Fail
147       Записывает в result.fail_kind значение SYMS_DwLocFailKind_BadData
148       Выходит из ближайшего цикла или switch — break;
155     Ветка SYMS_DwOp_PIECE
157       Объявляет — SYMS_U64 size = 0;
158       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &size)
159       Записывает в result.kind значение SYMS_DwSimpleLocKind_Empty
160       Выходит из ближайшего цикла или switch — break;
162     Ветка SYMS_DwOp_BIT_PIECE
164       Объявляет — SYMS_U64 bit_size = 0;
165       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &bit_size)
166       Объявляет — SYMS_U64 bit_off = 0;
167       Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &bit_off)
168       Записывает в result.kind значение SYMS_DwSimpleLocKind_Empty
169       Выходит из ближайшего цикла или switch — break;
174     Ветка default
176       Записывает в result.kind значение SYMS_DwSimpleLocKind_Fail
177       Записывает в result.fail_kind значение SYMS_DwLocFailKind_TooComplicated
178       Выходит из ближайшего цикла или switch — break;
182   Если (range.min + step_cursor < range.max)
183     Записывает в result.kind значение SYMS_DwSimpleLocKind_Fail
184     Записывает в result.fail_kind значение SYMS_DwLocFailKind_TooComplicated
188 Возвращает (result)
```

<a id="sym-1577973"></a>

## syms_dw_expr__analyze_details

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 192 · function

```
SYMS_API SYMS_DwExprAnalysis syms_dw_expr__analyze_details(void * in_base,SYMS_U64Range in_range,SYMS_DwExprMachineCallConfig * call_config)
```

AST · строки 192–572

```
193 Объявляет — SYMS_DwExprAnalysis result = {0};
196 Объявляет — SYMS_B32 has_call_func = (call_config != 0 && call_config->func != 0);
199 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(0, 0);
200 Объявляет — SYMS_DwExprAnalysisTask *unfinished_tasks = 0;
201 Объявляет — SYMS_DwExprAnalysisTask *finished_tasks = 0;
204 Объявляет — SYMS_String8 in_data = syms_str8((SYMS_U8*)in_base + in_range.min, in_range.max - in_range.min);
208 Объявляет — SYMS_DwExprAnalysisTask *new_task = syms_push_array(scratch.arena, SYMS_DwExprAnalysisTask, 1);
209 Записывает в new_task->p значение SYMS_U64_MAX
210 Записывает в new_task->data значение in_data
211 Вызывает SYMS_StackPush(unfinished_tasks, new_task)
215 Объявляет — SYMS_B32 last_was_implicit_loc = syms_false;
218 Цикл — for (;;)
220   Объявляет — SYMS_DwExprAnalysisTask *task = unfinished_tasks;
221   Если (task == 0)
222     Выходит из ближайшего цикла или switch — break;
225   Объявляет — SYMS_String8 task_data = task->data;
226   Объявляет — SYMS_U8 *task_base = task_data.str;
227   Объявляет — SYMS_U64Range task_range = {0, task_data.size};
230   Вызывает SYMS_StackPop(unfinished_tasks)
231   Вызывает SYMS_StackPush(finished_tasks, task)
234   Объявляет — SYMS_U64 cursor = 0;
235   Цикл — for (;;)
238     Объявляет — SYMS_U64 op_offset = cursor;
239     Объявляет — SYMS_U8 op = 0;
240     Если (syms_based_range_read(task_base, task_range, op_offset, 1, &op))
241       Объявляет — SYMS_U64 after_op_off = cursor + 1;
244       Если (last_was_implicit_loc)
245         Если (op != SYMS_DwOp_PIECE && op != SYMS_DwOp_BIT_PIECE)
246           Обновляет result.flags операцией |= с SYMS_DwExprFlag_BadData
247           Переходит к метке — goto finish;
252       Объявляет — SYMS_U64 size_param = 0;
253       Объявляет — SYMS_B8 is_signed = 0;
256       Объявляет — SYMS_U64 step_cursor = after_op_off;
257       Выбор ветви — switch (op)
261         Ветка SYMS_DwOp_LIT0
261         Ветка SYMS_DwOp_LIT1
261         Ветка SYMS_DwOp_LIT2
262         Ветка SYMS_DwOp_LIT3
262         Ветка SYMS_DwOp_LIT4
262         Ветка SYMS_DwOp_LIT5
263         Ветка SYMS_DwOp_LIT6
263         Ветка SYMS_DwOp_LIT7
263         Ветка SYMS_DwOp_LIT8
264         Ветка SYMS_DwOp_LIT9
264         Ветка SYMS_DwOp_LIT10
264         Ветка SYMS_DwOp_LIT11
265         Ветка SYMS_DwOp_LIT12
265         Ветка SYMS_DwOp_LIT13
265         Ветка SYMS_DwOp_LIT14
266         Ветка SYMS_DwOp_LIT15
266         Ветка SYMS_DwOp_LIT16
266         Ветка SYMS_DwOp_LIT17
267         Ветка SYMS_DwOp_LIT18
267         Ветка SYMS_DwOp_LIT19
267         Ветка SYMS_DwOp_LIT20
268         Ветка SYMS_DwOp_LIT21
268         Ветка SYMS_DwOp_LIT22
268         Ветка SYMS_DwOp_LIT23
269         Ветка SYMS_DwOp_LIT24
269         Ветка SYMS_DwOp_LIT25
269         Ветка SYMS_DwOp_LIT26
270         Ветка SYMS_DwOp_LIT27
270         Ветка SYMS_DwOp_LIT28
270         Ветка SYMS_DwOp_LIT29
271         Ветка SYMS_DwOp_LIT30
271         Ветка SYMS_DwOp_LIT31
272           Выходит из ближайшего цикла или switch — break;
274         Ветка SYMS_DwOp_CONST1U
274           Записывает в size_param значение 1
274           Переходит к метке — goto const_n;
275         Ветка SYMS_DwOp_CONST2U
275           Записывает в size_param значение 2
275           Переходит к метке — goto const_n;
276         Ветка SYMS_DwOp_CONST4U
276           Записывает в size_param значение 4
276           Переходит к метке — goto const_n;
277         Ветка SYMS_DwOp_CONST8U
277           Записывает в size_param значение 8
277           Переходит к метке — goto const_n;
278         Ветка SYMS_DwOp_CONST1S
278           Записывает в size_param значение 1
278           Записывает в is_signed значение 1
278           Переходит к метке — goto const_n;
279         Ветка SYMS_DwOp_CONST2S
279           Записывает в size_param значение 2
279           Записывает в is_signed значение 1
279           Переходит к метке — goto const_n;
280         Ветка SYMS_DwOp_CONST4S
280           Записывает в size_param значение 4
280           Записывает в is_signed значение 1
280           Переходит к метке — goto const_n;
281         Ветка SYMS_DwOp_CONST8S
281           Записывает в size_param значение 8
281           Записывает в is_signed значение 1
281           Переходит к метке — goto const_n;
282           Операция — const_n: { SYMS_U64 x = 0; step_cursor += syms_based_range_read(task_base, task_range, step_cursor, size_param, &x); }
286           Выходит из ближайшего цикла или switch — break;
288         Ветка SYMS_DwOp_ADDR
290           Объявляет — SYMS_U64 offset = 0;
291           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, 8, &offset)
292           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesTextBase
293           Выходит из ближайшего цикла или switch — break;
295         Ветка SYMS_DwOp_CONSTU
297           Объявляет — SYMS_U64 x = 0;
298           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &x)
299           Выходит из ближайшего цикла или switch — break;
301         Ветка SYMS_DwOp_CONSTS
303           Объявляет — SYMS_U64 x = 0;
304           Обновляет step_cursor операцией += с syms_based_range_read_sleb128(task_base, task_range, step_cursor, (SYMS_S64*)&x)
305           Выходит из ближайшего цикла или switch — break;
310         Ветка SYMS_DwOp_FBREG
312           Объявляет — SYMS_S64 offset = 0;
313           Обновляет step_cursor операцией += с syms_based_range_read_sleb128(task_base, task_range, step_cursor, &offset)
314           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesFrameBase
315           Выходит из ближайшего цикла или switch — break;
317         Ветка SYMS_DwOp_BREG0
317         Ветка SYMS_DwOp_BREG1
317         Ветка SYMS_DwOp_BREG2
318         Ветка SYMS_DwOp_BREG3
318         Ветка SYMS_DwOp_BREG4
318         Ветка SYMS_DwOp_BREG5
319         Ветка SYMS_DwOp_BREG6
319         Ветка SYMS_DwOp_BREG7
319         Ветка SYMS_DwOp_BREG8
320         Ветка SYMS_DwOp_BREG9
320         Ветка SYMS_DwOp_BREG10
320         Ветка SYMS_DwOp_BREG11
321         Ветка SYMS_DwOp_BREG12
321         Ветка SYMS_DwOp_BREG13
321         Ветка SYMS_DwOp_BREG14
322         Ветка SYMS_DwOp_BREG15
322         Ветка SYMS_DwOp_BREG16
322         Ветка SYMS_DwOp_BREG17
323         Ветка SYMS_DwOp_BREG18
323         Ветка SYMS_DwOp_BREG19
323         Ветка SYMS_DwOp_BREG20
324         Ветка SYMS_DwOp_BREG21
324         Ветка SYMS_DwOp_BREG22
324         Ветка SYMS_DwOp_BREG23
325         Ветка SYMS_DwOp_BREG24
325         Ветка SYMS_DwOp_BREG25
325         Ветка SYMS_DwOp_BREG26
326         Ветка SYMS_DwOp_BREG27
326         Ветка SYMS_DwOp_BREG28
326         Ветка SYMS_DwOp_BREG29
327         Ветка SYMS_DwOp_BREG30
327         Ветка SYMS_DwOp_BREG31
329           Объявляет — SYMS_S64 offset = 0;
330           Обновляет step_cursor операцией += с syms_based_range_read_sleb128(task_base, task_range, step_cursor, &offset)
331           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesRegisters
332           Выходит из ближайшего цикла или switch — break;
334         Ветка SYMS_DwOp_BREGX
336           Объявляет — SYMS_U64 reg_idx = 0;
337           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &reg_idx)
338           Объявляет — SYMS_S64 offset = 0;
339           Обновляет step_cursor операцией += с syms_based_range_read_sleb128(task_base, task_range, step_cursor, &offset)
340           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesRegisters
341           Выходит из ближайшего цикла или switch — break;
346         Ветка SYMS_DwOp_DUP
347         Ветка SYMS_DwOp_DROP
348           Выходит из ближайшего цикла или switch — break;
350         Ветка SYMS_DwOp_PICK
352           Объявляет — SYMS_U64 idx = 0;
353           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, 1, &idx)
354           Выходит из ближайшего цикла или switch — break;
356         Ветка SYMS_DwOp_OVER
357         Ветка SYMS_DwOp_SWAP
358         Ветка SYMS_DwOp_ROT
359           Выходит из ближайшего цикла или switch — break;
361         Ветка SYMS_DwOp_DEREF
363           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesMemory
364           Выходит из ближайшего цикла или switch — break;
366         Ветка SYMS_DwOp_DEREF_SIZE
368           Объявляет — SYMS_U64 size = 0;
369           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, 1, &size)
370           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesMemory
371           Выходит из ближайшего цикла или switch — break;
373         Ветка SYMS_DwOp_XDEREF
374         Ветка SYMS_DwOp_XDEREF_SIZE
376           Обновляет result.flags операцией |= с SYMS_DwExprFlag_NotSupported
377           Переходит к метке — goto finish;
378           Выходит из ближайшего цикла или switch — break;
380         Ветка SYMS_DwOp_PUSH_OBJECT_ADDRESS
382           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesObjectAddress
383           Выходит из ближайшего цикла или switch — break;
385         Ветка SYMS_DwOp_GNU_PUSH_TLS_ADDRESS
386         Ветка SYMS_DwOp_FORM_TLS_ADDRESS
388           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesTLSAddress
389           Выходит из ближайшего цикла или switch — break;
391         Ветка SYMS_DwOp_CALL_FRAME_CFA
393           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesCFA
394           Выходит из ближайшего цикла или switch — break;
399         Ветка SYMS_DwOp_ABS
400         Ветка SYMS_DwOp_AND
401         Ветка SYMS_DwOp_DIV
402         Ветка SYMS_DwOp_MINUS
403         Ветка SYMS_DwOp_MOD
404         Ветка SYMS_DwOp_MUL
405         Ветка SYMS_DwOp_NEG
406         Ветка SYMS_DwOp_NOT
407         Ветка SYMS_DwOp_OR
408         Ветка SYMS_DwOp_PLUS
409           Выходит из ближайшего цикла или switch — break;
411         Ветка SYMS_DwOp_PLUS_UCONST
413           Объявляет — SYMS_U64 y = 0;
414           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &y)
415           Выходит из ближайшего цикла или switch — break;
417         Ветка SYMS_DwOp_SHL
418         Ветка SYMS_DwOp_SHR
419         Ветка SYMS_DwOp_SHRA
420         Ветка SYMS_DwOp_XOR
421           Выходит из ближайшего цикла или switch — break;
426         Ветка SYMS_DwOp_LE
427         Ветка SYMS_DwOp_GE
428         Ветка SYMS_DwOp_EQ
429         Ветка SYMS_DwOp_LT
430         Ветка SYMS_DwOp_GT
431         Ветка SYMS_DwOp_NE
432           Выходит из ближайшего цикла или switch — break;
434         Ветка SYMS_DwOp_SKIP
435         Ветка SYMS_DwOp_BRA
437           Объявляет — SYMS_S16 d = 0;
438           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, 2, &d)
439           Обновляет result.flags операцией |= с SYMS_DwExprFlag_NonLinearFlow
440           Выходит из ближайшего цикла или switch — break;
442         Ветка SYMS_DwOp_CALL2
442           Записывает в size_param значение 2
442           Переходит к метке — goto callN;
443         Ветка SYMS_DwOp_CALL4
443           Записывает в size_param значение 4
443           Переходит к метке — goto callN;
444           Операция — callN: { SYMS_U64 p = 0; step_cursor += syms_based_range_read(task_base, task_range, step_cursor, size_param, &p); result.flags |= SYMS_DwExprFlag_UsesCallResolution|SYMS_DwExprFlag_NonLinearFlow; // add to task list if (has_call_func){ SYMS_DwExprAnalysisTask *existing = syms_dw_expr__analysis_task_from_p(unfinished_tasks, p); if (existing == 0){ existing = syms_dw_expr__analysis_task_from_p(finished_tasks, p);; } if (existing == 0){ SYMS_DwExprAnalysisTask *new_task = syms_push_array(scratch.arena, SYMS_DwExprAnalysisTask, 1); new_task->p = p; new_task->data = call_config->func(call_config->user_ptr, p); SYMS_StackPush(unfinished_tasks, new_task); } } }
463           Выходит из ближайшего цикла или switch — break;
465         Ветка SYMS_DwOp_CALL_REF
467           Обновляет result.flags операцией |= с SYMS_DwExprFlag_NotSupported
468           Переходит к метке — goto finish;
469           Выходит из ближайшего цикла или switch — break;
474         Ветка SYMS_DwOp_NOP
474           Выходит из ближайшего цикла или switch — break;
479         Ветка SYMS_DwOp_REG0
479         Ветка SYMS_DwOp_REG1
479         Ветка SYMS_DwOp_REG2
480         Ветка SYMS_DwOp_REG3
480         Ветка SYMS_DwOp_REG4
480         Ветка SYMS_DwOp_REG5
481         Ветка SYMS_DwOp_REG6
481         Ветка SYMS_DwOp_REG7
481         Ветка SYMS_DwOp_REG8
482         Ветка SYMS_DwOp_REG9
482         Ветка SYMS_DwOp_REG10
482         Ветка SYMS_DwOp_REG11
483         Ветка SYMS_DwOp_REG12
483         Ветка SYMS_DwOp_REG13
483         Ветка SYMS_DwOp_REG14
484         Ветка SYMS_DwOp_REG15
484         Ветка SYMS_DwOp_REG16
484         Ветка SYMS_DwOp_REG17
485         Ветка SYMS_DwOp_REG18
485         Ветка SYMS_DwOp_REG19
485         Ветка SYMS_DwOp_REG20
486         Ветка SYMS_DwOp_REG21
486         Ветка SYMS_DwOp_REG22
486         Ветка SYMS_DwOp_REG23
487         Ветка SYMS_DwOp_REG24
487         Ветка SYMS_DwOp_REG25
487         Ветка SYMS_DwOp_REG26
488         Ветка SYMS_DwOp_REG27
488         Ветка SYMS_DwOp_REG28
488         Ветка SYMS_DwOp_REG29
489         Ветка SYMS_DwOp_REG30
489         Ветка SYMS_DwOp_REG31
491           Записывает в last_was_implicit_loc значение syms_true
492           Выходит из ближайшего цикла или switch — break;
494         Ветка SYMS_DwOp_REGX
496           Объявляет — SYMS_U64 reg_idx = 0;
497           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, size_param, &reg_idx)
498           Записывает в last_was_implicit_loc значение syms_true
499           Выходит из ближайшего цикла или switch — break;
504         Ветка SYMS_DwOp_IMPLICIT_VALUE
506           Объявляет — SYMS_U64 size = 0;
507           Обновляет step_cursor операцией += с syms_based_range_read(task_base, task_range, step_cursor, size_param, &size)
508           Если (step_cursor + size > task_range.max)
509             Обновляет result.flags операцией |= с SYMS_DwExprFlag_BadData
510             Переходит к метке — goto finish;
512           Обновляет step_cursor операцией += с size
513           Записывает в last_was_implicit_loc значение syms_true
514           Выходит из ближайшего цикла или switch — break;
516         Ветка SYMS_DwOp_STACK_VALUE
518           Записывает в last_was_implicit_loc значение syms_true
519           Выходит из ближайшего цикла или switch — break;
524         Ветка SYMS_DwOp_PIECE
526           Объявляет — SYMS_U64 size = 0;
527           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &size)
528           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesComposite
530           Записывает в last_was_implicit_loc значение syms_false
531           Выходит из ближайшего цикла или switch — break;
533         Ветка SYMS_DwOp_BIT_PIECE
535           Объявляет — SYMS_U64 bit_size = 0;
536           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &bit_size)
537           Объявляет — SYMS_U64 bit_off = 0;
538           Обновляет step_cursor операцией += с syms_based_range_read_uleb128(task_base, task_range, step_cursor, &bit_off)
539           Обновляет result.flags операцией |= с SYMS_DwExprFlag_UsesComposite
541           Записывает в last_was_implicit_loc значение syms_false
542           Выходит из ближайшего цикла или switch — break;
547         Ветка default
549           Обновляет result.flags операцией |= с SYMS_DwExprFlag_NotSupported
550           Переходит к метке — goto finish;
551           Выходит из ближайшего цикла или switch — break;
555       Записывает в cursor значение step_cursor
559     Если (cursor < task_data.size)
560       Переходит к метке — goto finish_task;
564   Операция — finish_task:;
567 Операция — finish:;
569 Вызывает syms_release_scratch(scratch)
571 Возвращает (result)
```

<a id="sym-1577974"></a>

## syms_dw_expr__eval

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 578 · function

```
SYMS_API SYMS_DwLocation syms_dw_expr__eval(SYMS_Arena * arena_optional,void * expr_base,SYMS_U64Range expr_range,SYMS_DwExprMachineConfig * config)
```

AST · строки 578–1369

```
580 Объявляет — SYMS_DwLocation result = {0};
583 Объявляет — SYMS_ArenaTemp scratch = syms_get_scratch(&arena_optional, 1);
584 Объявляет — SYMS_DwExprStack stack = syms_dw_expr__stack_make(scratch.arena);
587 Объявляет — void *expr_ptr = (SYMS_U8*)expr_base + expr_range.min;
588 Объявляет — SYMS_U64 expr_size = expr_range.max - expr_range.min;
591 Объявляет — SYMS_DwExprCallStack call_stack = {0};
592 Вызывает syms_dw_expr__call_push(scratch.arena, &call_stack, expr_ptr, expr_size)
595 Объявляет — SYMS_DwSimpleLoc stashed_loc = {SYMS_DwSimpleLocKind_Address};
599 Объявляет — SYMS_U64 max_step_count = config->max_step_count;
600 Объявляет — SYMS_U64 step_counter = 0;
601 Цикл — for (;;)
603   Объявляет — SYMS_DwExprCall *call = syms_dw_expr__call_top(&call_stack);
604   Если (call == 0)
605     Переходит к метке — goto finish;
609   Объявляет — void *base = call->ptr;
610   Объявляет — SYMS_U64Range range = {0, call->size};
611   Объявляет — SYMS_U64 cursor = call->cursor;
614   Объявляет — SYMS_U64 op_offset = cursor;
615   Объявляет — SYMS_U8 op = 0;
616   Если (syms_based_range_read(base, range, op_offset, 1, &op))
617     Объявляет — SYMS_U64 after_op_off = cursor + 1;
620     Если (stashed_loc.kind != SYMS_DwSimpleLocKind_Address)
621       Если (op != SYMS_DwOp_PIECE && op != SYMS_DwOp_BIT_PIECE)
622         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
623         Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_BadData
624         Переходит к метке — goto finish;
629     Объявляет — SYMS_U64 size_param = 0;
630     Объявляет — SYMS_B8 is_signed = 0;
633     Объявляет — SYMS_U64 step_cursor = after_op_off;
634     Выбор ветви — switch (op)
638       Ветка SYMS_DwOp_LIT0
638       Ветка SYMS_DwOp_LIT1
638       Ветка SYMS_DwOp_LIT2
639       Ветка SYMS_DwOp_LIT3
639       Ветка SYMS_DwOp_LIT4
639       Ветка SYMS_DwOp_LIT5
640       Ветка SYMS_DwOp_LIT6
640       Ветка SYMS_DwOp_LIT7
640       Ветка SYMS_DwOp_LIT8
641       Ветка SYMS_DwOp_LIT9
641       Ветка SYMS_DwOp_LIT10
641       Ветка SYMS_DwOp_LIT11
642       Ветка SYMS_DwOp_LIT12
642       Ветка SYMS_DwOp_LIT13
642       Ветка SYMS_DwOp_LIT14
643       Ветка SYMS_DwOp_LIT15
643       Ветка SYMS_DwOp_LIT16
643       Ветка SYMS_DwOp_LIT17
644       Ветка SYMS_DwOp_LIT18
644       Ветка SYMS_DwOp_LIT19
644       Ветка SYMS_DwOp_LIT20
645       Ветка SYMS_DwOp_LIT21
645       Ветка SYMS_DwOp_LIT22
645       Ветка SYMS_DwOp_LIT23
646       Ветка SYMS_DwOp_LIT24
646       Ветка SYMS_DwOp_LIT25
646       Ветка SYMS_DwOp_LIT26
647       Ветка SYMS_DwOp_LIT27
647       Ветка SYMS_DwOp_LIT28
647       Ветка SYMS_DwOp_LIT29
648       Ветка SYMS_DwOp_LIT30
648       Ветка SYMS_DwOp_LIT31
650         Объявляет — SYMS_U64 x = op - SYMS_DwOp_LIT0;
651         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
652         Выходит из ближайшего цикла или switch — break;
654       Ветка SYMS_DwOp_CONST1U
654         Записывает в size_param значение 1
654         Переходит к метке — goto const_n;
655       Ветка SYMS_DwOp_CONST2U
655         Записывает в size_param значение 2
655         Переходит к метке — goto const_n;
656       Ветка SYMS_DwOp_CONST4U
656         Записывает в size_param значение 4
656         Переходит к метке — goto const_n;
657       Ветка SYMS_DwOp_CONST8U
657         Записывает в size_param значение 8
657         Переходит к метке — goto const_n;
658       Ветка SYMS_DwOp_CONST1S
658         Записывает в size_param значение 1
658         Записывает в is_signed значение 1
658         Переходит к метке — goto const_n;
659       Ветка SYMS_DwOp_CONST2S
659         Записывает в size_param значение 2
659         Записывает в is_signed значение 1
659         Переходит к метке — goto const_n;
660       Ветка SYMS_DwOp_CONST4S
660         Записывает в size_param значение 4
660         Записывает в is_signed значение 1
660         Переходит к метке — goto const_n;
661       Ветка SYMS_DwOp_CONST8S
661         Записывает в size_param значение 8
661         Записывает в is_signed значение 1
661         Переходит к метке — goto const_n;
662         Операция — const_n: { SYMS_U64 x = 0; step_cursor += syms_based_range_read(base, range, step_cursor, size_param, &x); // sign extend if (is_signed){ SYMS_U64 bit_shift = (size_param << 3) - 1; if ((x >> bit_shift) != 0){ x |= ~((1 << bit_shift) - 1); } } syms_dw_expr__stack_push(scratch.arena, &stack, x); }
674         Выходит из ближайшего цикла или switch — break;
676       Ветка SYMS_DwOp_ADDR
678         Объявляет — SYMS_U64 offset = 0;
679         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 8, &offset)
682         Объявляет — SYMS_B32 is_text_relative;
684         Объявляет — SYMS_U8 next_op = 0;
685         Вызывает syms_based_range_read_struct(base, range, step_cursor, &next_op)
686         Записывает в is_text_relative значение (next_op != SYMS_DwOp_GNU_PUSH_TLS_ADDRESS)
689         Объявляет — SYMS_U64 addr = offset;
691         Если (is_text_relative)
692           Если (config->text_section_base != 0)
693             Обновляет addr операцией += с *config->text_section_base
695           Иначе
696             Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
697             Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingTextBase
698             Переходит к метке — goto finish;
702         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, addr)
703         Выходит из ближайшего цикла или switch — break;
705       Ветка SYMS_DwOp_CONSTU
707         Объявляет — SYMS_U64 x = 0;
708         Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &x)
709         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
710         Выходит из ближайшего цикла или switch — break;
712       Ветка SYMS_DwOp_CONSTS
714         Объявляет — SYMS_U64 x = 0;
715         Обновляет step_cursor операцией += с syms_based_range_read_sleb128(base, range, step_cursor, (SYMS_S64*)&x)
716         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
717         Выходит из ближайшего цикла или switch — break;
722       Ветка SYMS_DwOp_FBREG
724         Объявляет — SYMS_S64 offset = 0;
725         Обновляет step_cursor операцией += с syms_based_range_read_sleb128(base, range, step_cursor, &offset)
726         Если (config->frame_base != 0)
727           Объявляет — SYMS_U64 x = *config->frame_base + offset;
728           Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
730         Иначе
731           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
732           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingFrameBase
733           Переходит к метке — goto finish;
735         Выходит из ближайшего цикла или switch — break;
737       Ветка SYMS_DwOp_BREG0
737       Ветка SYMS_DwOp_BREG1
737       Ветка SYMS_DwOp_BREG2
738       Ветка SYMS_DwOp_BREG3
738       Ветка SYMS_DwOp_BREG4
738       Ветка SYMS_DwOp_BREG5
739       Ветка SYMS_DwOp_BREG6
739       Ветка SYMS_DwOp_BREG7
739       Ветка SYMS_DwOp_BREG8
740       Ветка SYMS_DwOp_BREG9
740       Ветка SYMS_DwOp_BREG10
740       Ветка SYMS_DwOp_BREG11
741       Ветка SYMS_DwOp_BREG12
741       Ветка SYMS_DwOp_BREG13
741       Ветка SYMS_DwOp_BREG14
742       Ветка SYMS_DwOp_BREG15
742       Ветка SYMS_DwOp_BREG16
742       Ветка SYMS_DwOp_BREG17
743       Ветка SYMS_DwOp_BREG18
743       Ветка SYMS_DwOp_BREG19
743       Ветка SYMS_DwOp_BREG20
744       Ветка SYMS_DwOp_BREG21
744       Ветка SYMS_DwOp_BREG22
744       Ветка SYMS_DwOp_BREG23
745       Ветка SYMS_DwOp_BREG24
745       Ветка SYMS_DwOp_BREG25
745       Ветка SYMS_DwOp_BREG26
746       Ветка SYMS_DwOp_BREG27
746       Ветка SYMS_DwOp_BREG28
746       Ветка SYMS_DwOp_BREG29
747       Ветка SYMS_DwOp_BREG30
747       Ветка SYMS_DwOp_BREG31
749         Объявляет — SYMS_S64 offset = 0;
750         Обновляет step_cursor операцией += с syms_based_range_read_sleb128(base, range, step_cursor, &offset)
751         Объявляет — SYMS_U64 reg_idx = op - SYMS_DwOp_BREG0;
752         Объявляет — SYMS_DwRegsX64 *regs = config->regs;
753         Если (regs != 0)
754           Если (reg_idx < SYMS_ARRAY_SIZE(regs->r))
755             Объявляет — SYMS_U64 x = regs->r[reg_idx] + offset;
756             Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
758           Иначе
759             Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
760             Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_BadData
761             Записывает в stashed_loc.fail_data значение op_offset
762             Переходит к метке — goto finish;
765         Иначе
766           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
767           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingRegisters
768           Переходит к метке — goto finish;
770         Выходит из ближайшего цикла или switch — break;
772       Ветка SYMS_DwOp_BREGX
774         Объявляет — SYMS_U64 reg_idx = 0;
775         Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &reg_idx)
776         Объявляет — SYMS_S64 offset = 0;
777         Обновляет step_cursor операцией += с syms_based_range_read_sleb128(base, range, step_cursor, &offset)
778         Объявляет — SYMS_DwRegsX64 *regs = config->regs;
779         Если (regs != 0)
780           Если (reg_idx < SYMS_ARRAY_SIZE(regs->r))
781             Объявляет — SYMS_U64 x = regs->r[reg_idx] + offset;
782             Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
784           Иначе
785             Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
786             Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_BadData
787             Записывает в stashed_loc.fail_data значение op_offset
788             Переходит к метке — goto finish;
791         Иначе
792           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
793           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingRegisters
794           Переходит к метке — goto finish;
796         Выходит из ближайшего цикла или switch — break;
801       Ветка SYMS_DwOp_DUP
803         Объявляет — SYMS_U64 x = syms_dw_expr__stack_pick(&stack, 0);
804         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
805         Выходит из ближайшего цикла или switch — break;
807       Ветка SYMS_DwOp_DROP
809         Вызывает syms_dw_expr__stack_pop(&stack)
810         Выходит из ближайшего цикла или switch — break;
812       Ветка SYMS_DwOp_PICK
814         Объявляет — SYMS_U64 idx = 0;
815         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 1, &idx)
816         Объявляет — SYMS_U64 x = syms_dw_expr__stack_pick(&stack, idx);
817         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
818         Выходит из ближайшего цикла или switch — break;
820       Ветка SYMS_DwOp_OVER
822         Объявляет — SYMS_U64 x = syms_dw_expr__stack_pick(&stack, 1);
823         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
824         Выходит из ближайшего цикла или switch — break;
826       Ветка SYMS_DwOp_SWAP
828         Объявляет — SYMS_U64 a = syms_dw_expr__stack_pop(&stack);
829         Объявляет — SYMS_U64 b = syms_dw_expr__stack_pop(&stack);
830         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, b)
831         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, a)
832         Выходит из ближайшего цикла или switch — break;
834       Ветка SYMS_DwOp_ROT
836         Объявляет — SYMS_U64 a = syms_dw_expr__stack_pop(&stack);
837         Объявляет — SYMS_U64 b = syms_dw_expr__stack_pop(&stack);
838         Объявляет — SYMS_U64 c = syms_dw_expr__stack_pop(&stack);
839         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, a)
840         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, c)
841         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, b)
842         Выходит из ближайшего цикла или switch — break;
844       Ветка SYMS_DwOp_DEREF
846         Объявляет — SYMS_U64 addr = syms_dw_expr__stack_pop(&stack);
847         Объявляет — SYMS_B32 read_success = syms_false;
848         Объявляет — SYMS_MemoryView *memview = config->memview;
849         Если (memview != 0)
850           Объявляет — SYMS_U64 x = 0;
851           Если (syms_memory_view_read_struct(memview, addr, &x))
852             Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
853             Записывает в read_success значение syms_true
856         Если (!read_success)
857           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
858           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingMemory
859           Записывает в stashed_loc.fail_data значение addr
860           Переходит к метке — goto finish;
862         Выходит из ближайшего цикла или switch — break;
864       Ветка SYMS_DwOp_DEREF_SIZE
866         Объявляет — SYMS_U64 raw_size = 0;
867         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 1, &raw_size)
868         Объявляет — SYMS_U64 size = SYMS_ClampTop(raw_size, 8);
869         Объявляет — SYMS_U64 addr = syms_dw_expr__stack_pop(&stack);
870         Объявляет — SYMS_B32 read_success = syms_false;
871         Объявляет — SYMS_MemoryView *memview = config->memview;
872         Если (memview != 0)
873           Объявляет — SYMS_U64 x = 0;
874           Если (syms_memory_view_read(memview, addr, size, &x))
875             Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
876             Записывает в read_success значение syms_true
879         Если (!read_success)
880           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
881           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingMemory
882           Записывает в stashed_loc.fail_data значение addr
883           Переходит к метке — goto finish;
885         Выходит из ближайшего цикла или switch — break;
887       Ветка SYMS_DwOp_XDEREF
888       Ветка SYMS_DwOp_XDEREF_SIZE
890         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
891         Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_NotSupported
892         Переходит к метке — goto finish;
893         Выходит из ближайшего цикла или switch — break;
895       Ветка SYMS_DwOp_PUSH_OBJECT_ADDRESS
897         Если (config->object_address != 0)
898           Объявляет — SYMS_U64 x = *config->object_address;
899           Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
901         Иначе
902           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
903           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingObjectAddress
904           Переходит к метке — goto finish;
906         Выходит из ближайшего цикла или switch — break;
909       Ветка SYMS_DwOp_GNU_PUSH_TLS_ADDRESS
910       Ветка SYMS_DwOp_FORM_TLS_ADDRESS
912         Объявляет — SYMS_S64 s = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
914         Если (config->tls_address != 0)
915           Объявляет — SYMS_U64 x = *config->tls_address + s;
916           Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
918         Иначе
919           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
920           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingTLSAddress
921           Переходит к метке — goto finish;
923         Выходит из ближайшего цикла или switch — break;
925       Ветка SYMS_DwOp_CALL_FRAME_CFA
927         Если (config->cfa != 0)
928           Объявляет — SYMS_U64 x = *config->cfa;
929           Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
931         Иначе
932           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
933           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingCFA
934           Переходит к метке — goto finish;
936         Выходит из ближайшего цикла или switch — break;
941       Ветка SYMS_DwOp_ABS
943         Объявляет — SYMS_S64 s = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
944         Объявляет — SYMS_S64 x = (s < 0)?-s:s;
945         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
946         Выходит из ближайшего цикла или switch — break;
948       Ветка SYMS_DwOp_AND
950         Объявляет — SYMS_U64 x = syms_dw_expr__stack_pop(&stack);
951         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
952         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x&y)
953         Выходит из ближайшего цикла или switch — break;
955       Ветка SYMS_DwOp_DIV
957         Объявляет — SYMS_S64 d = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
958         Объявляет — SYMS_S64 n = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
959         Объявляет — SYMS_S64 x = (d == 0)?0:n/d;
960         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
961         Выходит из ближайшего цикла или switch — break;
963       Ветка SYMS_DwOp_MINUS
965         Объявляет — SYMS_U64 b = syms_dw_expr__stack_pop(&stack);
966         Объявляет — SYMS_U64 a = syms_dw_expr__stack_pop(&stack);
967         Объявляет — SYMS_U64 x = a - b;
968         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
969         Выходит из ближайшего цикла или switch — break;
971       Ветка SYMS_DwOp_MOD
973         Объявляет — SYMS_S64 d = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
974         Объявляет — SYMS_S64 n = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
975         Объявляет — SYMS_S64 x = (d == 0)?0:n%d;
976         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
977         Выходит из ближайшего цикла или switch — break;
979       Ветка SYMS_DwOp_MUL
981         Объявляет — SYMS_U64 b = syms_dw_expr__stack_pop(&stack);
982         Объявляет — SYMS_U64 a = syms_dw_expr__stack_pop(&stack);
983         Объявляет — SYMS_U64 x = a*b;
984         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
985         Выходит из ближайшего цикла или switch — break;
987       Ветка SYMS_DwOp_NEG
989         Объявляет — SYMS_S64 s = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
990         Объявляет — SYMS_S64 x = -s;
991         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
992         Выходит из ближайшего цикла или switch — break;
994       Ветка SYMS_DwOp_NOT
996         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
997         Объявляет — SYMS_U64 x = ~y;
998         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
999         Выходит из ближайшего цикла или switch — break;
1001       Ветка SYMS_DwOp_OR
1003         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1004         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1005         Объявляет — SYMS_U64 x = y | z;
1006         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1007         Выходит из ближайшего цикла или switch — break;
1009       Ветка SYMS_DwOp_PLUS
1011         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1012         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1013         Объявляет — SYMS_U64 x = y + z;
1014         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1015         Выходит из ближайшего цикла или switch — break;
1017       Ветка SYMS_DwOp_PLUS_UCONST
1019         Объявляет — SYMS_U64 y = 0;
1020         Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &y)
1021         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1022         Объявляет — SYMS_U64 x = y + z;
1023         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1024         Выходит из ближайшего цикла или switch — break;
1026       Ветка SYMS_DwOp_SHL
1028         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1029         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1030         Объявляет — SYMS_U64 x = 0;
1031         Если (y < 64)
1032           Записывает в x значение z << y
1034         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1035         Выходит из ближайшего цикла или switch — break;
1037       Ветка SYMS_DwOp_SHR
1039         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1040         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1041         Объявляет — SYMS_U64 x = 0;
1042         Если (y < 64)
1043           Записывает в x значение z >> y
1045         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1046         Выходит из ближайшего цикла или switch — break;
1048       Ветка SYMS_DwOp_SHRA
1050         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1051         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1052         Объявляет — SYMS_U64 x = 0;
1053         Если (y < 64)
1054           Записывает в x значение z >> y
1056           Если (y > 0 && (z & (1ull << 63)))
1057             Обновляет x операцией |= с ~((1 << (64 - y)) - 1)
1060         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1061         Выходит из ближайшего цикла или switch — break;
1063       Ветка SYMS_DwOp_XOR
1065         Объявляет — SYMS_U64 y = syms_dw_expr__stack_pop(&stack);
1066         Объявляет — SYMS_U64 z = syms_dw_expr__stack_pop(&stack);
1067         Объявляет — SYMS_U64 x = y ^ z;
1068         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1069         Выходит из ближайшего цикла или switch — break;
1074       Ветка SYMS_DwOp_LE
1076         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1077         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1078         Объявляет — SYMS_U64 x = (a <= b);
1079         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1080         Выходит из ближайшего цикла или switch — break;
1082       Ветка SYMS_DwOp_GE
1084         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1085         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1086         Объявляет — SYMS_U64 x = (a >= b);
1087         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1088         Выходит из ближайшего цикла или switch — break;
1090       Ветка SYMS_DwOp_EQ
1092         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1093         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1094         Объявляет — SYMS_U64 x = (a == b);
1095         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1096         Выходит из ближайшего цикла или switch — break;
1098       Ветка SYMS_DwOp_LT
1100         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1101         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1102         Объявляет — SYMS_U64 x = (a < b);
1103         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1104         Выходит из ближайшего цикла или switch — break;
1106       Ветка SYMS_DwOp_GT
1108         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1109         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1110         Объявляет — SYMS_U64 x = (a > b);
1111         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1112         Выходит из ближайшего цикла или switch — break;
1114       Ветка SYMS_DwOp_NE
1116         Объявляет — SYMS_S64 b = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1117         Объявляет — SYMS_S64 a = (SYMS_S64)syms_dw_expr__stack_pop(&stack);
1118         Объявляет — SYMS_U64 x = (a != b);
1119         Вызывает syms_dw_expr__stack_push(scratch.arena, &stack, x)
1120         Выходит из ближайшего цикла или switch — break;
1122       Ветка SYMS_DwOp_SKIP
1124         Объявляет — SYMS_S16 d = 0;
1125         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 2, &d)
1126         Записывает в step_cursor значение step_cursor + d
1127         Выходит из ближайшего цикла или switch — break;
1129       Ветка SYMS_DwOp_BRA
1131         Объявляет — SYMS_S16 d = 0;
1132         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 2, &d)
1133         Объявляет — SYMS_U64 b = syms_dw_expr__stack_pop(&stack);
1134         Если (b != 0)
1135           Записывает в step_cursor значение step_cursor + d
1137         Выходит из ближайшего цикла или switch — break;
1139       Ветка SYMS_DwOp_CALL2
1141         Объявляет — SYMS_U16 p = 0;
1142         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 2, &p)
1143         Если (config->call.func != 0)
1144           Объявляет — SYMS_String8 sub_data = config->call.func(config->call.user_ptr, p);
1145           Вызывает syms_dw_expr__call_push(scratch.arena, &call_stack, sub_data.str, sub_data.size)
1147         Иначе
1148           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1149           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingCallResolution
1150           Переходит к метке — goto finish;
1152         Выходит из ближайшего цикла или switch — break;
1154       Ветка SYMS_DwOp_CALL4
1156         Объявляет — SYMS_U32 p = 0;
1157         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, 4, &p)
1158         Если (config->call.func != 0)
1159           Объявляет — SYMS_String8 sub_data = config->call.func(config->call.user_ptr, p);
1160           Вызывает syms_dw_expr__call_push(scratch.arena, &call_stack, sub_data.str, sub_data.size)
1162         Иначе
1163           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1164           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingCallResolution
1165           Переходит к метке — goto finish;
1167         Выходит из ближайшего цикла или switch — break;
1169       Ветка SYMS_DwOp_CALL_REF
1171         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1172         Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_NotSupported
1173         Переходит к метке — goto finish;
1174         Выходит из ближайшего цикла или switch — break;
1179       Ветка SYMS_DwOp_NOP
1179         Выходит из ближайшего цикла или switch — break;
1184       Ветка SYMS_DwOp_REG0
1184       Ветка SYMS_DwOp_REG1
1184       Ветка SYMS_DwOp_REG2
1185       Ветка SYMS_DwOp_REG3
1185       Ветка SYMS_DwOp_REG4
1185       Ветка SYMS_DwOp_REG5
1186       Ветка SYMS_DwOp_REG6
1186       Ветка SYMS_DwOp_REG7
1186       Ветка SYMS_DwOp_REG8
1187       Ветка SYMS_DwOp_REG9
1187       Ветка SYMS_DwOp_REG10
1187       Ветка SYMS_DwOp_REG11
1188       Ветка SYMS_DwOp_REG12
1188       Ветка SYMS_DwOp_REG13
1188       Ветка SYMS_DwOp_REG14
1189       Ветка SYMS_DwOp_REG15
1189       Ветка SYMS_DwOp_REG16
1189       Ветка SYMS_DwOp_REG17
1190       Ветка SYMS_DwOp_REG18
1190       Ветка SYMS_DwOp_REG19
1190       Ветка SYMS_DwOp_REG20
1191       Ветка SYMS_DwOp_REG21
1191       Ветка SYMS_DwOp_REG22
1191       Ветка SYMS_DwOp_REG23
1192       Ветка SYMS_DwOp_REG24
1192       Ветка SYMS_DwOp_REG25
1192       Ветка SYMS_DwOp_REG26
1193       Ветка SYMS_DwOp_REG27
1193       Ветка SYMS_DwOp_REG28
1193       Ветка SYMS_DwOp_REG29
1194       Ветка SYMS_DwOp_REG30
1194       Ветка SYMS_DwOp_REG31
1196         Объявляет — SYMS_U64 reg_idx = op - SYMS_DwOp_REG0;
1197         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Register
1198         Записывает в stashed_loc.reg_idx значение reg_idx
1199         Выходит из ближайшего цикла или switch — break;
1201       Ветка SYMS_DwOp_REGX
1203         Объявляет — SYMS_U64 reg_idx = 0;
1204         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, size_param, &reg_idx)
1205         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Register
1206         Записывает в stashed_loc.reg_idx значение reg_idx
1207         Выходит из ближайшего цикла или switch — break;
1212       Ветка SYMS_DwOp_IMPLICIT_VALUE
1214         Объявляет — SYMS_U64 size = 0;
1215         Обновляет step_cursor операцией += с syms_based_range_read(base, range, step_cursor, size_param, &size)
1216         Если (step_cursor + size <= range.max)
1217           Объявляет — void *data = (SYMS_U8*)base + range.min + step_cursor;
1218           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_ValueLong
1219           Записывает в stashed_loc.val_long.str значение (SYMS_U8*)data
1220           Записывает в stashed_loc.val_long.size значение size
1222         Иначе
1223           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1224           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_BadData
1225           Переходит к метке — goto finish;
1227         Обновляет step_cursor операцией += с size
1228         Выходит из ближайшего цикла или switch — break;
1230       Ветка SYMS_DwOp_STACK_VALUE
1232         Объявляет — SYMS_U64 x = syms_dw_expr__stack_pop(&stack);
1233         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Value
1234         Записывает в stashed_loc.val значение x
1235         Выходит из ближайшего цикла или switch — break;
1240       Ветка SYMS_DwOp_PIECE
1241       Ветка SYMS_DwOp_BIT_PIECE
1243         Если (arena_optional == 0)
1244           Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1245           Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_MissingArenaForComposite
1246           Переходит к метке — goto finish;
1248         Иначе
1251           Объявляет — SYMS_U64 bit_size = 0;
1252           Объявляет — SYMS_U64 bit_off = 0;
1253           Объявляет — SYMS_B32 is_bit_loc = syms_false;
1254           Выбор ветви — switch (op)
1255             Ветка SYMS_DwOp_PIECE
1257               Объявляет — SYMS_U64 size = 0;
1258               Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &size)
1259               Записывает в bit_size значение size*8
1260               Выходит из ближайшего цикла или switch — break;
1261             Ветка SYMS_DwOp_BIT_PIECE
1263               Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &bit_size)
1264               Обновляет step_cursor операцией += с syms_based_range_read_uleb128(base, range, step_cursor, &bit_off)
1265               Записывает в is_bit_loc значение syms_true
1266               Выходит из ближайшего цикла или switch — break;
1270           Объявляет — SYMS_DwSimpleLoc piece_loc = stashed_loc;
1271           Если (piece_loc.kind == SYMS_DwSimpleLocKind_Address)
1272             Если (syms_dw_expr__stack_is_empty(&stack))
1273               Записывает в piece_loc.kind значение SYMS_DwSimpleLocKind_Empty
1275             Иначе
1276               Объявляет — SYMS_U64 x = syms_dw_expr__stack_pop(&stack);
1277               Записывает в piece_loc.addr значение x
1282           Объявляет — SYMS_DwPiece *piece = syms_push_array_zero(arena_optional, SYMS_DwPiece, 1);
1283           Вызывает SYMS_QueuePush(result.first_piece, result.last_piece, piece)
1284           Записывает в piece->loc значение piece_loc
1285           Записывает в piece->bit_size значение bit_size
1286           Записывает в piece->bit_off значение bit_off
1287           Записывает в piece->is_bit_loc значение is_bit_loc
1290           Вызывает syms_memzero_struct(&stashed_loc)
1292         Выходит из ближайшего цикла или switch — break;
1297       Ветка default
1299         Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1300         Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_NotSupported
1301         Переходит к метке — goto finish;
1302         Выходит из ближайшего цикла или switch — break;
1306     Записывает в cursor значение step_cursor
1310   Если (cursor < call->size)
1311     Записывает в call->cursor значение cursor
1313   Иначе
1314     Вызывает syms_dw_expr__call_pop(&call_stack)
1318   Обновляет step_counter операцией += с 1
1319   Если (step_counter == max_step_count)
1320     Записывает в stashed_loc.kind значение SYMS_DwSimpleLocKind_Fail
1321     Записывает в stashed_loc.fail_kind значение SYMS_DwLocFailKind_TimeOut
1322     Переходит к метке — goto finish;
1326 Операция — finish:;
1330 Объявляет — SYMS_DwSimpleLoc loc = stashed_loc;
1331 Если (result.first_piece == 0)
1334   Записывает в loc значение stashed_loc
1335   Если (loc.kind == SYMS_DwSimpleLocKind_Address)
1336     Если (syms_dw_expr__stack_is_empty(&stack))
1337       Записывает в loc.kind значение SYMS_DwSimpleLocKind_Empty
1339     Иначе
1340       Объявляет — SYMS_U64 x = syms_dw_expr__stack_pop(&stack);
1341       Записывает в loc.addr значение x
1347 Иначе
1350   Если (loc.kind == SYMS_DwSimpleLocKind_Address)
1351     Записывает в loc.kind значение SYMS_DwSimpleLocKind_Empty
1355   Если (loc.kind != SYMS_DwSimpleLocKind_Empty && loc.kind != SYMS_DwSimpleLocKind_Fail)
1357     Записывает в loc.kind значение SYMS_DwSimpleLocKind_Fail
1358     Записывает в loc.fail_kind значение SYMS_DwLocFailKind_BadData
1362 Записывает в result.non_piece_loc значение loc
1366 Вызывает syms_release_scratch(scratch)
1368 Возвращает (result)
```

<a id="sym-1577975"></a>

## syms_dw_expr__stack_make

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1375 · function

```
SYMS_API SYMS_DwExprStack syms_dw_expr__stack_make(SYMS_Arena * arena)
```

AST · строки 1375–1378

```
1376 Объявляет — SYMS_DwExprStack result = {0};
1377 Возвращает (result)
```

<a id="sym-1577976"></a>

## syms_dw_expr__stack_push

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1381 · function

```
SYMS_API void syms_dw_expr__stack_push(SYMS_Arena * arena,SYMS_DwExprStack * stack,SYMS_U64 x)
```

AST · строки 1381–1392

```
1382 Объявляет — SYMS_DwExprStackNode *node = stack->free_nodes;
1383 Если (node == 0)
1384   Вызывает SYMS_StackPop(stack->free_nodes)
1386 Иначе
1387   Записывает в node значение syms_push_array(arena, SYMS_DwExprStackNode, 1)
1389 Вызывает SYMS_StackPush(stack->stack, node)
1390 Записывает в node->val значение x
1391 Обновляет stack->count операцией += с 1
```

<a id="sym-1577977"></a>

## syms_dw_expr__stack_pop

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1395 · function

```
SYMS_API SYMS_U64 syms_dw_expr__stack_pop(SYMS_DwExprStack * stack)
```

AST · строки 1395–1404

```
1396 Объявляет — SYMS_U64 result = 0;
1397 Объявляет — SYMS_DwExprStackNode *node = stack->stack;
1398 Если (node != 0)
1399   Вызывает SYMS_StackPop(stack->stack)
1400   Обновляет stack->count операцией -= с 1
1401   Записывает в result значение node->val
1403 Возвращает (result)
```

<a id="sym-1577978"></a>

## syms_dw_expr__stack_pick

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1407 · function

```
SYMS_API SYMS_U64 syms_dw_expr__stack_pick(SYMS_DwExprStack * stack,SYMS_U64 idx)
```

AST · строки 1407–1419

```
1408 Объявляет — SYMS_U64 result = 0;
1409 Если (idx < stack->count)
1410   Объявляет — SYMS_U64 counter = idx;
1411   Объявляет — SYMS_DwExprStackNode *node = stack->stack;
1412   Цикл — for (;node != 0 && counter > 0; node = node->next, counter -= 1)
1413     Операция — ;
1414   Если (counter == 0 && node != 0)
1415     Записывает в result значение node->val
1418 Возвращает (result)
```

<a id="sym-1577979"></a>

## syms_dw_expr__stack_is_empty

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1422 · function

```
SYMS_API SYMS_B32 syms_dw_expr__stack_is_empty(SYMS_DwExprStack * stack)
```

AST · строки 1422–1425

```
1423 Объявляет — SYMS_B32 result = (stack->count == 0);
1424 Возвращает (result)
```

<a id="sym-1577980"></a>

## syms_dw_expr__call_top

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1430 · function

```
SYMS_API SYMS_DwExprCall * syms_dw_expr__call_top(SYMS_DwExprCallStack * stack)
```

AST · строки 1430–1433

```
1431 Объявляет — SYMS_DwExprCall *call = stack->stack;
1432 Возвращает (call)
```

<a id="sym-1577981"></a>

## syms_dw_expr__call_push

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1436 · function

```
SYMS_API void syms_dw_expr__call_push(SYMS_Arena * arena,SYMS_DwExprCallStack * stack,void * ptr,SYMS_U64 size)
```

AST · строки 1436–1447

```
1437 Объявляет — SYMS_DwExprCall *call = 0;
1438 Если (call != 0)
1439   Вызывает SYMS_StackPop(stack->free_calls)
1441 Иначе
1442   Записывает в call значение syms_push_array(arena, SYMS_DwExprCall, 1)
1444 Вызывает syms_memzero_struct(call)
1445 Вызывает SYMS_StackPush(stack->stack, call)
1446 Обновляет stack->depth операцией += с 1
```

<a id="sym-1577982"></a>

## syms_dw_expr__call_pop

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1450 · function

```
SYMS_API void syms_dw_expr__call_pop(SYMS_DwExprCallStack * stack)
```

AST · строки 1450–1456

```
1451 Объявляет — SYMS_DwExprCall *top = stack->stack;
1452 Если (top != 0)
1453   Вызывает SYMS_StackPop(stack->stack)
1454   Вызывает SYMS_StackPush(stack->free_calls, top)
```

<a id="sym-1577983"></a>

## syms_dw_expr__analysis_task_from_p

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.c, строка 1461 · function

```
SYMS_API SYMS_DwExprAnalysisTask * syms_dw_expr__analysis_task_from_p(SYMS_DwExprAnalysisTask * first,SYMS_U64 p)
```

AST · строки 1461–1472

```
1462 Объявляет — SYMS_DwExprAnalysisTask *result = 0;
1463 Цикл — for (SYMS_DwExprAnalysisTask *task = first; task != 0; task = task->next)
1466   Если (task->p == p)
1467     Записывает в result значение task
1468     Выходит из ближайшего цикла или switch — break;
1471 Возвращает (result)
```

<a id="sym-1577984"></a>

## syms_dw_expr__analyze_fast

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 265 · prototype

```
SYMS_API SYMS_DwSimpleLoc syms_dw_expr__analyze_fast(void * base,SYMS_U64Range range,SYMS_U64 text_section_base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577985"></a>

## syms_dw_expr__analyze_details

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 299 · prototype

```
SYMS_API SYMS_DwExprAnalysis syms_dw_expr__analyze_details(void * base,SYMS_U64Range range,SYMS_DwExprMachineCallConfig * call_config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577986"></a>

## syms_dw_expr__eval

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 306 · prototype

```
SYMS_API SYMS_DwLocation syms_dw_expr__eval(SYMS_Arena * arena_optional,void * base,SYMS_U64Range range,SYMS_DwExprMachineConfig * config)
```

Комментарий исходника

```
- full eval
```

<a id="sym-1577987"></a>

## syms_dw_expr__stack_make

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 311 · prototype

```
SYMS_API SYMS_DwExprStack syms_dw_expr__stack_make(SYMS_Arena * arena)
```

Комментарий исходника

```
- dw expr val stack
```

<a id="sym-1577988"></a>

## syms_dw_expr__stack_push

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 312 · prototype

```
SYMS_API void syms_dw_expr__stack_push(SYMS_Arena * arena,SYMS_DwExprStack * stack,SYMS_U64 x)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 651](symbols-1578.md#sym-1577974)

<a id="sym-1577989"></a>

## syms_dw_expr__stack_pop

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 313 · prototype

```
SYMS_API SYMS_U64 syms_dw_expr__stack_pop(SYMS_DwExprStack * stack)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 809](symbols-1578.md#sym-1577974)

<a id="sym-1577990"></a>

## syms_dw_expr__stack_pick

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 314 · prototype

```
SYMS_API SYMS_U64 syms_dw_expr__stack_pick(SYMS_DwExprStack * stack,SYMS_U64 idx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577991"></a>

## syms_dw_expr__stack_is_empty

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 315 · prototype

```
SYMS_API SYMS_B32 syms_dw_expr__stack_is_empty(SYMS_DwExprStack * stack)
```

Реализация для этой записи пока не установлена.

<a id="sym-1577992"></a>

## syms_dw_expr__call_top

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 318 · prototype

```
SYMS_API SYMS_DwExprCall * syms_dw_expr__call_top(SYMS_DwExprCallStack * stack)
```

Комментарий исходника

```
- dw expr call stack
```

<a id="sym-1577993"></a>

## syms_dw_expr__call_push

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 319 · prototype

```
SYMS_API void syms_dw_expr__call_push(SYMS_Arena * arena,SYMS_DwExprCallStack * stack,void * ptr,SYMS_U64 size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 592](symbols-1578.md#sym-1577974)

<a id="sym-1577994"></a>

## syms_dw_expr__call_pop

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 321 · prototype

```
SYMS_API void syms_dw_expr__call_pop(SYMS_DwExprCallStack * stack)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1314](symbols-1578.md#sym-1577974)

<a id="sym-1577995"></a>

## syms_dw_expr__analysis_task_from_p

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_expr.h, строка 325 · prototype

```
SYMS_API SYMS_DwExprAnalysisTask * syms_dw_expr__analysis_task_from_p(SYMS_DwExprAnalysisTask * first,SYMS_U64 p)
```

Комментарий исходника

```
- analysis tasks
```

<a id="sym-1577996"></a>

## syms_dw_hash_from_string

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_parser.c, строка 72 · function

```
SYMS_API SYMS_U64 syms_dw_hash_from_string(SYMS_String8 string)
```

AST · строки 72–80

```
74 Объявляет — SYMS_U64 result = 5381;
75 Цикл — for(SYMS_U64 i = 0; i < string.size; i += 1)
77   Записывает в result значение ((result << 5) + result) + string.str[i]
79 Возвращает result
```

<a id="sym-1577997"></a>

## syms_dw_hash_from_sid

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_parser.c, строка 84 · function

```
SYMS_API SYMS_U64 syms_dw_hash_from_sid(SYMS_SymbolID id)
```

AST · строки 84–99

```
86 Объявляет — SYMS_U64 low_bit = id & 1;
87 Объявляет — SYMS_U64 chaotic_bits = id & 0x0000000000000007;
88 Объявляет — SYMS_U64 hash = (id >> 3) | (chaotic_bits << 61);
89 Цикл — for(SYMS_U64 rot = 0; rot < chaotic_bits; rot += 1)
91   Объявляет — SYMS_U64 lower_portion = hash & 0x1FFFFFFFFFFFFFFF;
92   Объявляет — SYMS_U64 low_bit = lower_portion & 1;
93   Объявляет — SYMS_U64 lower_portion_rotated = (low_bit << 60) | (lower_portion >> 1);
94   Записывает в hash значение (hash & 0xE000000000000000) | lower_portion_rotated
96 Записывает в hash значение ((hash & 0xE000000000000000) >> 61) | ((hash & 0x1FFFFFFFFFFFFFFF) << 3)
97 Обновляет hash операцией |= с low_bit
98 Возвращает hash
```

<a id="sym-1577998"></a>

## syms_dw_hash_from_sid

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_parser.c, строка 102 · function

```
SYMS_API SYMS_U64 syms_dw_hash_from_sid(SYMS_SymbolID id)
```

AST · строки 102–109

```
104 Объявляет — SYMS_U64 low_bit = id & 1;
105 Объявляет — SYMS_U64 h = (id >> 4) << 1;
106 Обновляет h операцией &= с 0xfffffffffffffffe
107 Обновляет h операцией += с low_bit
108 Возвращает h
```

<a id="sym-1577999"></a>

## syms_dw_hash_from_sid

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_parser.c, строка 112 · function

```
SYMS_API SYMS_U64 syms_dw_hash_from_sid(SYMS_SymbolID id)
```

AST · строки 112–119

```
114 Объявляет — SYMS_U64 x = id;
115 Объявляет — SYMS_U64 z = (x += 0x9e3779b97f4a7c15);
116 Записывает в z значение (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9
117 Записывает в z значение (z ^ (z >> 27)) * 0x94d049bb133111eb
118 Возвращает z ^ (z >> 31)
```

<a id="sym-1578000"></a>

## syms_dw_hash_from_sid

Source/Runtime/SymsLib/syms/core/dwarf/syms_dwarf_parser.c, строка 122 · function

```
SYMS_API SYMS_U64 syms_dw_hash_from_sid(SYMS_SymbolID id)
```

AST · строки 122–134

```
124 Объявляет — SYMS_U64 key = id;
125 Записывает в key значение ~key + (key << 21)
126 Записывает в key значение (key << 21) - key - 1
127 Записывает в key значение key ^ (key >> 24)
128 Записывает в key значение (key + (key << 3)) + (key << 8)
129 Записывает в key значение key ^ (key >> 14)
130 Записывает в key значение (key + (key << 2)) + (key << 4)
131 Записывает в key значение key ^ (key >> 28)
132 Записывает в key значение key + (key << 31)
133 Возвращает key
```

