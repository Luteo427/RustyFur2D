# Записи 1423001–1424000

[По модулям](README.md) · [Предыдущий том](symbols-1423.md) · [Следующий том](symbols-1425.md)

<a id="sym-1423001"></a>

## Experimental::IIndexedCacheStorage::Get

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.cpp, строка 78 · function

```
IIndexedCacheStorage & Experimental::IIndexedCacheStorage::Get()
```

Возвращает результат IIndexedCacheStorage::GetOrCreateIndexedCacheStorage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 78–81

```
80 Возвращает IIndexedCacheStorage::GetOrCreateIndexedCacheStorage()
```

<a id="sym-1423002"></a>

## Experimental::IIndexedCacheStorage::Get

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 21 · prototype

```
IIndexedCacheStorage & Experimental::IIndexedCacheStorage::Get()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423001)

<a id="sym-1423003"></a>

## Experimental::IIndexedCacheStorage::GetOrCreateIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 23 · prototype

```
IIndexedCacheStorage & Experimental::IIndexedCacheStorage::GetOrCreateIndexedCacheStorage()
```

[Разбор связанной реализации](symbols-1423.md#sym-1423000)

<a id="sym-1423004"></a>

## Experimental::IIndexedCacheStorage::SupportsIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 30 · prototype

```
bool Experimental::IIndexedCacheStorage::SupportsIndexedCacheStorage()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423005"></a>

## Experimental::IIndexedCacheStorage::GetNumIndexedCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 37 · prototype

```
uint32 Experimental::IIndexedCacheStorage::GetNumIndexedCacheStorages()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423006"></a>

## Experimental::IIndexedCacheStorage::CreateCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 46 · prototype

```
bool Experimental::IIndexedCacheStorage::CreateCacheStorage(uint64 InRequestNumberOfBytes,int32 CacheStorageIndex)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423007"></a>

## Experimental::IIndexedCacheStorage::DestroyCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 54 · prototype

```
bool Experimental::IIndexedCacheStorage::DestroyCacheStorage(int32 InCacheStorageIndex)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423008"></a>

## Experimental::IIndexedCacheStorage::EnumerateCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 61 · prototype

```
void Experimental::IIndexedCacheStorage::EnumerateCacheStorages(TArray<int32> & OutCacheStorageIndices)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423009"></a>

## Experimental::IIndexedCacheStorage::GetCacheStorageInfo

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 69 · prototype

```
void Experimental::IIndexedCacheStorage::GetCacheStorageInfo(int32 InCacheStorageIndex,uint64 & OutCacheStorageDataSize,uint64 & OutCacheStorageJournalSize)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423010"></a>

## Experimental::IIndexedCacheStorage::GetCacheStorageMountPath

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 77 · prototype

```
void Experimental::IIndexedCacheStorage::GetCacheStorageMountPath(FString & OutPlatformMountPath,const FString & InMountName)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423011"></a>

## Experimental::IIndexedCacheStorage::MountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 86 · prototype

```
bool Experimental::IIndexedCacheStorage::MountCacheStorage(FString & OutPlatformMountPath,int32 InCacheStorageIndex,const FString & InMountName)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423012"></a>

## Experimental::IIndexedCacheStorage::UnmountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 92 · prototype

```
void Experimental::IIndexedCacheStorage::UnmountCacheStorage(const FString & InMountName)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423013"></a>

## Experimental::IIndexedCacheStorage::GetPersistentDownloadDirEarlyStartupSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 94 · prototype

```
uint64 Experimental::IIndexedCacheStorage::GetPersistentDownloadDirEarlyStartupSize()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423014"></a>

## Experimental::IIndexedCacheStorage::GetCacheStorageJournalSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorage.h, строка 96 · prototype

```
uint64 Experimental::IIndexedCacheStorage::GetCacheStorageJournalSize(uint64 CacheDataSize,uint32 CacheIndex)
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1423015"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 20 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogIndexedCacheStorageManager,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1423016"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogIndexedCacheStorageManager)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1423017"></a>

## Experimental::FCacheStorageMetaData::LexToString

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 38 · function

```
const TCHAR * Experimental::FCacheStorageMetaData::LexToString(ECacheStorageState Val)
```

AST · строки 38–49

```
40 Объявляет — static const TCHAR* Strings[] = { TEXT("ECacheStorageState::Deleted"), TEXT("ECacheStorageState::Created"), TEXT("ECacheStorageState::Mounted"), };
46 Операция — static_assert(int32(ECacheStorageState::Count) == UE_ARRAY_COUNT(Strings), "");
48 Возвращает Strings[int32(Val)]
```

<a id="sym-1423018"></a>

## Experimental::FCacheStorageMetaData::FCacheStorageMetaData

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 51 · function

```
Experimental::FCacheStorageMetaData::FCacheStorageMetaData(int32 InCacheIndex,const FString & InMountName,bool bCacheExists,uint64 InEarlyStartupSize)
```

AST · строки 51–57

```
52 Инициализирует — : MountName(InMountName) , CacheIndex(InCacheIndex) , EarlyStartupSize(InEarlyStartupSize)
56 Записывает в CacheStorageState значение bCacheExists ? ECacheStorageState::Created : ECacheStorageState::Deleted
```

<a id="sym-1423019"></a>

## Experimental::FCacheStorageMetaData::IsValid

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 59 · function

```
bool Experimental::FCacheStorageMetaData::IsValid() const
```

AST · строки 59–62

```
61 Возвращает !MountName.IsEmpty()
```

<a id="sym-1423020"></a>

## Experimental::FCacheStorageMetaData::GetMountName

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 64 · function

```
const FString & Experimental::FCacheStorageMetaData::GetMountName() const
```

Границы Ctags · строки 64–67

```
66 Возвращает MountName
```

<a id="sym-1423021"></a>

## Experimental::FCacheStorageMetaData::GetEarlyStartupSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 69 · function

```
uint64 Experimental::FCacheStorageMetaData::GetEarlyStartupSize() const
```

AST · строки 69–72

```
71 Возвращает EarlyStartupSize
```

<a id="sym-1423022"></a>

## Experimental::FCacheStorageMetaData::GetMountPath

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 74 · function

```
FString Experimental::FCacheStorageMetaData::GetMountPath() const
```

AST · строки 74–79

```
76 Объявляет — FString MountedPath;
77 Вызывает IIndexedCacheStorage::Get().GetCacheStorageMountPath(MountedPath, MountName)
78 Возвращает MountedPath
```

<a id="sym-1423023"></a>

## Experimental::FCacheStorageMetaData::WaitForPredicateWhileLocked

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 81 · function

```
void Experimental::FCacheStorageMetaData::WaitForPredicateWhileLocked(const TFunction<bool ()> & Predicate)
```

AST · строки 81–87

```
83 Цикл с условием — while (!Predicate())
85   Вызывает ConditionVariable.Wait(Mutex)
```

<a id="sym-1423024"></a>

## Experimental::FCacheStorageMetaData::NotifyWaitersWhileLocked

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 89 · function

```
void Experimental::FCacheStorageMetaData::NotifyWaitersWhileLocked()
```

Передаёт управление ConditionVariable.NotifyAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает ConditionVariable.NotifyAll()
```

<a id="sym-1423025"></a>

## Experimental::FCacheStorageMetaData::CreateCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 94 · function

```
bool Experimental::FCacheStorageMetaData::CreateCacheStorage(uint64 RequestNumberOfBytes)
```

AST · строки 94–133

```
96 Объявляет — UE::TUniqueLock Lock(Mutex);
98 Вызывает check(EarlyStartupSize == 0 || RequestNumberOfBytes == EarlyStartupSize)
100 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "CreateCacheStorage request for %llu bytes at cache %d. Current state %ls", RequestNumberOfBytes, CacheIndex, LexToString(CacheStorageState))
102 Вызывает WaitForPredicateWhileLocked([this]()->bool { return CacheStorageState != ECacheStorageState::Mounted; })
105 Операция — ;
107 Вызывает check(MountRefCount == 0)
116 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "CreateCacheStorage creating cache %d with %llu bytes", CacheIndex, RequestNumberOfBytes)
117 Объявляет — bool bCacheExists = IIndexedCacheStorage::Get().CreateCacheStorage(RequestNumberOfBytes, CacheIndex);
119 Если (bCacheExists)
121   Записывает в CacheStorageState значение ECacheStorageState::Created
122   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "CreateCacheStorage created cache %d at %ls. Current state %ls", CacheIndex, *MountName, LexToString(CacheStorageState))
124 Иначе
126   Записывает в CacheStorageState значение ECacheStorageState::Deleted
127   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "CreateCacheStorage failed to create cache %d at %ls. Current state %ls", CacheIndex, *MountName, LexToString(CacheStorageState))
130 Вызывает NotifyWaitersWhileLocked()
132 Возвращает bCacheExists
```

<a id="sym-1423026"></a>

## Experimental::FCacheStorageMetaData::CreateCacheStorage::__anoned6fd00e0102

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 103 · function

```
bool Experimental::FCacheStorageMetaData::CreateCacheStorage::__anoned6fd00e0102()
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [this]
104 Возвращает CacheStorageState != ECacheStorageState::Mounted
```

<a id="sym-1423027"></a>

## Experimental::FCacheStorageMetaData::DestroyCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 135 · function

```
void Experimental::FCacheStorageMetaData::DestroyCacheStorage()
```

AST · строки 135–169

```
137 Объявляет — UE::TUniqueLock Lock(Mutex);
139 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "DestroyCacheStorage request at cache %d. Current state %ls", CacheIndex, LexToString(CacheStorageState))
141 Вызывает WaitForPredicateWhileLocked([this]()->bool { return CacheStorageState != ECacheStorageState::Mounted; })
144 Операция — ;
146 Вызывает check(MountRefCount == 0)
148 Если (CacheStorageState == ECacheStorageState::Deleted)
150   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "DestroyCacheStorage skipped deletion of cache %d at %ls", CacheIndex, *MountName)
151   Завершает вызов без значения
154 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "DestroyCacheStorage deleting cache %d", CacheIndex)
155 Объявляет — bool bCachedDestroyed = IIndexedCacheStorage::Get().DestroyCacheStorage(CacheIndex);
157 Если (bCachedDestroyed)
159   Записывает в CacheStorageState значение ECacheStorageState::Deleted
160   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "DestroyCacheStorage deleted cache %d at %ls. Current state %ls", CacheIndex, *MountName, LexToString(CacheStorageState))
162 Иначе
164   Записывает в CacheStorageState значение ECacheStorageState::Created
165   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "DestroyCacheStorage failed to delete cache %d at %ls. Current state %ls", CacheIndex, *MountName, LexToString(CacheStorageState))
168 Вызывает NotifyWaitersWhileLocked()
```

<a id="sym-1423028"></a>

## Experimental::FCacheStorageMetaData::DestroyCacheStorage::__anoned6fd00e0202

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 142 · function

```
bool Experimental::FCacheStorageMetaData::DestroyCacheStorage::__anoned6fd00e0202()
```

Лямбда AST · строки 142–144

```
141 Захват лямбды — [this]
143 Возвращает CacheStorageState != ECacheStorageState::Mounted
```

<a id="sym-1423029"></a>

## Experimental::FCacheStorageMetaData::GetCacheStorageInfo

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 171 · function

```
uint64 Experimental::FCacheStorageMetaData::GetCacheStorageInfo()
```

AST · строки 171–193

```
173 Объявляет — UE::TUniqueLock Lock(Mutex);
175 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "GetCacheStorageInfo request at cache %d. Current state %ls", CacheIndex, LexToString(CacheStorageState))
177 Объявляет — uint64 CurrentDataSize = 0;
178 Объявляет — uint64 CurrentJournalSize = 0;
180 Если (CacheStorageState == ECacheStorageState::Deleted)
182   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "GetCacheStorageInfo cache %d is empty", CacheIndex)
183   Возвращает CurrentDataSize
186 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "GetCacheStorageInfo cache %d", CacheIndex)
187 Вызывает IIndexedCacheStorage::Get().GetCacheStorageInfo(CacheIndex, CurrentDataSize, CurrentJournalSize)
188 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "GetCacheStorageInfo cache %d = data %llu bytes / journal %llu bytes", CacheIndex, CurrentDataSize, CurrentJournalSize)
190 Вызывает NotifyWaitersWhileLocked()
192 Возвращает CurrentDataSize
```

<a id="sym-1423030"></a>

## Experimental::FCacheStorageMetaData::MountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 195 · function

```
FString Experimental::FCacheStorageMetaData::MountCacheStorage()
```

AST · строки 195–239

```
197 Объявляет — UE::TUniqueLock Lock(Mutex);
199 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "MountCacheStorage request at cache %d. Current state %ls", CacheIndex, LexToString(CacheStorageState))
201 Если (CacheStorageState == ECacheStorageState::Deleted)
203   Вызывает check(MountRefCount == 0)
204   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "MountCacheStorage skip mount for cache %d deleted", CacheIndex)
205   Возвращает FString()
208 Объявляет — FString MountedPath = GetMountPath();
209 Если (CacheStorageState == ECacheStorageState::Mounted)
211   Вызывает check(MountRefCount > 0)
212   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "MountCacheStorage skip mount for cache %d already mounted (%d)", CacheIndex, MountRefCount)
213   Операция — ++MountRefCount
214   Возвращает MountedPath
217 Вызывает check(MountRefCount == 0)
218 Вызывает check(CacheStorageState == ECacheStorageState::Created)
220 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "MountCacheStorage mounting cache %d at %ls", CacheIndex, *MountedPath)
221 Объявляет — bool bMounted = IIndexedCacheStorage::Get().MountCacheStorage(MountedPath, CacheIndex, MountName);
223 Вызывает check(MountRefCount == 0)
225 Если (bMounted)
227   Записывает в CacheStorageState значение ECacheStorageState::Mounted
228   Записывает в MountRefCount значение 1
229   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "MountCacheStorage mounted cache %d at %ls. Current state %ls", CacheIndex, *MountedPath, LexToString(CacheStorageState))
231 Иначе
233   Записывает в CacheStorageState значение ECacheStorageState::Created
234   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "MountCacheStorage failed to mount cache %d at %ls. Current state %ls", CacheIndex, *MountedPath, LexToString(CacheStorageState))
237 Вызывает NotifyWaitersWhileLocked()
238 Возвращает (bMounted) ? MountedPath : FString()
```

<a id="sym-1423031"></a>

## Experimental::FCacheStorageMetaData::UnmountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 242 · function

```
void Experimental::FCacheStorageMetaData::UnmountCacheStorage()
```

AST · строки 242–274

```
244 Объявляет — UE::TUniqueLock Lock(Mutex);
246 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "UnmountCacheStorage request at cache %d. Current state %ls", CacheIndex, LexToString(CacheStorageState))
248 Если (CacheStorageState == ECacheStorageState::Deleted || CacheStorageState == ECacheStorageState::Created)
250   Вызывает check(MountRefCount == 0)
251   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "UnmountCacheStorage skip unmount for cache %d already unmounted", CacheIndex)
252   Завершает вызов без значения
255 Вызывает check(CacheStorageState == ECacheStorageState::Mounted)
256 Вызывает check(MountRefCount > 0)
258 Если (MountRefCount > 1)
260   Операция — --MountRefCount
261   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "UnmountCacheStorage cache %d still mounted (%d)", CacheIndex, MountRefCount)
262   Завершает вызов без значения
265 Объявляет — FString MountedPath = GetMountPath();
266 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "UnmountCacheStorage unmounting cache %d at %ls", CacheIndex, *MountedPath)
267 Вызывает IIndexedCacheStorage::Get().UnmountCacheStorage(*MountName)
268 Записывает в CacheStorageState значение ECacheStorageState::Created
269 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Display, "UnmountCacheStorage unmounted cache %d at %ls. Current state %ls", CacheIndex, *MountedPath, LexToString(CacheStorageState))
271 Вызывает check(MountRefCount == 1)
272 Записывает в MountRefCount значение 0
273 Вызывает NotifyWaitersWhileLocked()
```

<a id="sym-1423032"></a>

## Experimental::FIndexedCacheStorageMetaData::FIndexedCacheStorageMetaData

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 291 · function

```
Experimental::FIndexedCacheStorageMetaData::FIndexedCacheStorageMetaData(FCacheStorageMetaDataArray && InCacheStorageMetaDataArray)
```

AST · строки 291–294

```
292 Инициализирует — : IndexedCacheEntriesMetaData(MoveTemp(InCacheStorageMetaDataArray))
293 Пустое тело функции.
```

<a id="sym-1423033"></a>

## Experimental::FIndexedCacheStorageManager::Get

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 302 · function

```
FIndexedCacheStorageManager & Experimental::FIndexedCacheStorageManager::Get()
```

Границы Ctags · строки 302–312

```
304 Объявляет — static FIndexedCacheStorageManager Instance;
305 Вызывает UE_CALL_ONCE([&] { GIndexedCacheStorageManager = &Instance; } )
311 Возвращает Instance
```

<a id="sym-1423034"></a>

## Experimental::FIndexedCacheStorageManager::Get::__anoned6fd00e0302

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 306 · function

```
Experimental::FIndexedCacheStorageManager::Get::__anoned6fd00e0302
```

Лямбда AST · строки 306–308

```
305 Захват лямбды — [&]
307 Записывает в GIndexedCacheStorageManager значение &Instance
```

<a id="sym-1423035"></a>

## Experimental::FIndexedCacheStorageManager::EnsureEarlyStartupCache

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 314 · function

```
void Experimental::FIndexedCacheStorageManager::EnsureEarlyStartupCache(const TArray<bool> & InCacheStorageAlreadyExists)
```

AST · строки 314–433

```
316 Объявляет — int32 EarlyStartupCacheIndex = GetStorageIndex(TEXT("EarlyStartupCache"));
317 Если (EarlyStartupCacheIndex == 0)
319   Вызывает LOG_ICS(Display, TEXT("No Storage named 'EarlyStartupCache' has been set. Skipping"))
320   Завершает вызов без значения
323 Объявляет — TArray<bool> CacheStorageAlreadyExists(InCacheStorageAlreadyExists);
325 Если (CacheStorageAlreadyExists[EarlyStartupCacheIndex])
327   Вызывает LOG_ICS(Error, TEXT("'EarlyStartupCache' entry already exists. Destroying it"))
328   Вызывает DestroyCacheStorage(EarlyStartupCacheIndex)
329   Записывает в CacheStorageAlreadyExists[EarlyStartupCacheIndex] значение false
332 Объявляет — TMap<int32, uint64> EarlyStartupCaches;
334 Объявляет — uint64 PersistentDownloadDirEarlyStartupSize = IIndexedCacheStorage::Get().GetPersistentDownloadDirEarlyStartupSize();
335 Если (PersistentDownloadDirEarlyStartupSize > 0)
337   Вызывает EarlyStartupCaches.Add(0, PersistentDownloadDirEarlyStartupSize)
340 Цикл — for (int32 CacheIndex = 0; CacheIndex < IndexedCacheStorageMetaData->IndexedCacheEntriesMetaData.Num(); ++CacheIndex)
342   Объявляет — FCacheStorageMetaData* CacheStorageMetaData = IndexedCacheStorageMetaData->IndexedCacheEntriesMetaData[CacheIndex].Get();
343   Если (CacheStorageMetaData == nullptr)
345     Переходит к следующей итерации — continue;
348   Объявляет — uint64 EarlyStartupSize = CacheStorageMetaData->GetEarlyStartupSize();
350   Если (EarlyStartupSize > 0)
352     Вызывает EarlyStartupCaches.Add(CacheIndex, EarlyStartupSize)
357 Объявляет — uint64 EarlyStartupCacheSize = 0;
358 Объявляет — uint64 NumCacheStorageInGroup = 0;
360 Перебор — for (const TPair<int32, uint64>& EarlyStartupCache : EarlyStartupCaches)
362   Объявляет — uint64 CacheStorageSizeForCommonAlloc = 0;
363   Объявляет — const int32 CacheStorageIndex = EarlyStartupCache.Key;
364   Объявляет — const uint64 CacheStorageNewDataSize = EarlyStartupCache.Value;
365   Объявляет — const uint64 CacheStorageNewJournalSize = IIndexedCacheStorage::Get().GetCacheStorageJournalSize(CacheStorageNewDataSize, CacheStorageIndex);
366   Если (CacheStorageAlreadyExists[CacheStorageIndex])
368     Объявляет — uint64 CacheStorageCurrentDataSize = 0;
369     Объявляет — uint64 CacheStorageCurrentJournalSize = 0;
370     Вызывает IIndexedCacheStorage::Get().GetCacheStorageInfo(CacheStorageIndex, CacheStorageCurrentDataSize, CacheStorageCurrentJournalSize)
371     Если (CacheStorageCurrentDataSize != CacheStorageNewDataSize || CacheStorageCurrentJournalSize != CacheStorageNewJournalSize)
373       Вызывает LOG_ICS(Display, TEXT("Cache %d size mismatch: data: %llu vs %llu. journal: %llu vs %llu. Destroying cache"), CacheStorageIndex, CacheStorageCurrentDataSize, CacheStorageNewDataSize, CacheStorageCurrentJournalSize, CacheStorageNewJournalSize)
376       Вызывает DestroyCacheStorage(CacheStorageIndex)
377       Записывает в CacheStorageSizeForCommonAlloc значение CacheStorageNewDataSize + CacheStorageNewJournalSize
379     Иначе
381       Вызывает LOG_ICS(Display, TEXT("Cache %d up to date with %llu bytes. Skipping from grouped alloc"), CacheStorageIndex, CacheStorageCurrentDataSize)
384   Иначе
384     Если (CacheStorageNewDataSize > 0)
386       Вызывает LOG_ICS(Display, TEXT("Cache %d does not exist, adding %llu bytes"), CacheStorageIndex, CacheStorageNewDataSize)
387       Записывает в CacheStorageSizeForCommonAlloc значение CacheStorageNewDataSize + CacheStorageNewJournalSize
390   Если (CacheStorageSizeForCommonAlloc > 0)
392     Обновляет EarlyStartupCacheSize операцией += с CacheStorageSizeForCommonAlloc
393     Операция — ++NumCacheStorageInGroup
397 Если (EarlyStartupCacheSize == 0)
399   Вызывает LOG_ICS(Display, TEXT("All caches are up-to-date, skipping reservation"))
400   Завершает вызов без значения
403 Если (NumCacheStorageInGroup <= 1)
405   Вызывает LOG_ICS(Display, TEXT("Only one cache requested, skipping reservation"))
406   Завершает вызов без значения
411 Объявляет — const uint64 MinGroupAllocSize = 2 << 20;
412 Записывает в EarlyStartupCacheSize значение FMath::Max(MinGroupAllocSize, EarlyStartupCacheSize)
415 Объявляет — uint64 EarlyStartupCacheSizeMetaData = IIndexedCacheStorage::Get().GetCacheStorageJournalSize(EarlyStartupCacheSize, EarlyStartupCacheIndex);
417 Обновляет EarlyStartupCacheSize операцией -= с FMath::Min(EarlyStartupCacheSizeMetaData, EarlyStartupCacheSize)
420 Записывает в EarlyStartupCacheSize значение FMath::Max(EarlyStartupCacheSizeMetaData, EarlyStartupCacheSize)
423 Вызывает LOG_ICS(Display, TEXT("Ensure %llu bytes through cache %d"), EarlyStartupCacheSize, EarlyStartupCacheIndex)
424 Объявляет — bool bCacheCreated = true;
425 Цикл с условием — while (true)
427   Если (CreateCacheStorage(EarlyStartupCacheSize, EarlyStartupCacheIndex))
429     Вызывает DestroyCacheStorage(EarlyStartupCacheIndex)
430     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1423036"></a>

## Experimental::ParseSizeParam

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 436 · function

```
uint64 Experimental::ParseSizeParam(FStringView Value)
```

AST · строки 436–449

```
438 Записывает в Value значение Value.TrimStartAndEnd()
440 Объявляет — uint64 Size = 0;
441 Вызывает LexFromString(Size, Value)
442 Если (Size > 0)
444   Если (Value.EndsWith(TEXT("GB")))
444     Возвращает Size << 30
445   Если (Value.EndsWith(TEXT("MB")))
445     Возвращает Size << 20
446   Если (Value.EndsWith(TEXT("KB")))
446     Возвращает Size << 10
448 Возвращает Size
```

<a id="sym-1423037"></a>

## Experimental::GetIniParameters

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 452 · function

```
bool Experimental::GetIniParameters(FString & OutIniName,FString & OutIniSection,FString & OutIniKey,const FString & IniString)
```

AST · строки 452–484

```
454 Объявляет — TArray<FStringView> ConfigStringArrayNameSize;
455 Вызывает UE::String::ParseTokens(IniString, TEXTVIEW(":"), [&](FStringView Element) { ConfigStringArrayNameSize.Add(Element); })
460 Если (ConfigStringArrayNameSize.Num() != 3 || ConfigStringArrayNameSize[0].Len() == 0 || ConfigStringArrayNameSize[1].Len() == 0 || ConfigStringArrayNameSize[2].Len() == 0 )
465   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Error while parsing %ls: expecting OutIniName:[OutIniSection]:OutIniKey", *IniString)
466   Возвращает false
469 Объявляет — FStringView IniSectionView = ConfigStringArrayNameSize[1];
470 Если (IniSectionView[0] != TEXT('[') || IniSectionView[IniSectionView.Len()-1] != TEXT(']'))
472   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Error while parsing ini section %.*ls", IniSectionView.Len(), IniSectionView.GetData())
473   Возвращает false
476 Вызывает IniSectionView.RemovePrefix(1)
477 Вызывает IniSectionView.RemoveSuffix(1)
479 Записывает в OutIniName значение ConfigStringArrayNameSize[0]
480 Записывает в OutIniSection значение IniSectionView
481 Записывает в OutIniKey значение ConfigStringArrayNameSize[2]
483 Возвращает true
```

<a id="sym-1423038"></a>

## Experimental::GetIniParameters::__anoned6fd00e0402

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 456 · function

```
Experimental::GetIniParameters::__anoned6fd00e0402(FStringView Element)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — [&]
457 Вызывает ConfigStringArrayNameSize.Add(Element)
```

<a id="sym-1423039"></a>

## Experimental::FIndexedCacheStorageManager::Initialize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 486 · function

```
void Experimental::FIndexedCacheStorageManager::Initialize()
```

AST · строки 486–640

```
488 Объявляет — uint32 NumIndexedCacheEntries = IIndexedCacheStorage::Get().GetNumIndexedCacheStorages();
489 Если (NumIndexedCacheEntries == 0)
491   Завершает вызов без значения
494 Объявляет — FCacheStorageMetaDataArray IndexedCacheEntriesMetaData;
495 Вызывает IndexedCacheEntriesMetaData.SetNum(NumIndexedCacheEntries)
497 Объявляет — TArray<int32> CacheStorageIndices;
498 Вызывает IIndexedCacheStorage::Get().EnumerateCacheStorages(CacheStorageIndices)
500 Объявляет — TArray<bool> CacheStorageAlreadyExists;
501 Вызывает CacheStorageAlreadyExists.SetNumZeroed(NumIndexedCacheEntries)
503 Перебор — for (int32 CacheStorageIndex : CacheStorageIndices)
505   Записывает в CacheStorageAlreadyExists[CacheStorageIndex] значение true
511 Объявляет — TArray<FString> StorageConfigs;
512 Вызывает GConfig->GetArray(TEXT("IndexedCacheStorage"), TEXT("Storage"), StorageConfigs, GEngineIni)
514 Объявляет — uint32 RegisteredStorages = 0;
515 Перебор — for (const FString& Category : StorageConfigs)
517   Объявляет — FString TrimmedCategory = Category;
518   Вызывает TrimmedCategory.TrimStartAndEndInline()
519   Если (TrimmedCategory.Left(1) == TEXT("("))
521     Вызывает TrimmedCategory.RightChopInline(1, EAllowShrinking::No)
523   Если (TrimmedCategory.Right(1) == TEXT(")"))
525     Вызывает TrimmedCategory.LeftChopInline(1, EAllowShrinking::No)
529   Объявляет — const TCHAR* PropertyName = TEXT("Name=");
530   Объявляет — const TCHAR* PropertyIndex = TEXT("Index=");
531   Объявляет — const TCHAR* PropertyMount = TEXT("Mount=");
532   Объявляет — const TCHAR* PropertyEarlyStartup = TEXT("EarlyStartup=");
533   Объявляет — FString StorageName;
534   Объявляет — int32 StorageIndex;
535   Объявляет — FString StorageMount;
537   Если (FParse::Value(*TrimmedCategory, PropertyName, StorageName) && FParse::Value(*TrimmedCategory, PropertyIndex, StorageIndex) && FParse::Value(*TrimmedCategory, PropertyMount, StorageMount))
541     Если (StorageName.Len() == 0)
543       Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Found empty Name in [IndexedCacheStorage]:Storage")
544       Переходит к следующей итерации — continue;
547     Если (StorageIndex <= 0 || StorageIndex >= (int32)NumIndexedCacheEntries)
549       Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Found invalid Index in [IndexedCacheStorage]:Storage: %d, max allowed = %d", StorageIndex, NumIndexedCacheEntries - 1)
550       Переходит к следующей итерации — continue;
553     Если (StorageMount.Len() == 0)
555       Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Found empty Mount in [IndexedCacheStorage]:Storage")
556       Переходит к следующей итерации — continue;
559     Вызывает StorageName.ReplaceInline(TEXT("\""), TEXT(""))
560     Вызывает StorageMount.ReplaceInline(TEXT("\""), TEXT(""))
562     Объявляет — int32& ExistingStorageIndex = StorageNameToStorageIndex.FindOrAdd(StorageName, 0);
563     Если (ExistingStorageIndex > 0)
565       Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Found an existing entry with name %ls in [IndexedCacheStorage]:Storage", *StorageName)
566       Переходит к следующей итерации — continue;
568     Записывает в ExistingStorageIndex значение StorageIndex
570     Объявляет — uint64 EarlyStartupSize = 0;
572     Объявляет — FString EarlyStartupIniPath;
573     Если (FParse::Value(*TrimmedCategory, PropertyEarlyStartup, EarlyStartupIniPath))
575       Объявляет — FString IniName;
576       Объявляет — FString IniSection;
577       Объявляет — FString IniKey;
578       Если (GetIniParameters(IniName, IniSection, IniKey, EarlyStartupIniPath))
581         Объявляет — FString EarlyStartupSizeStr = GConfig->GetStr(*IniSection, *IniKey, *IniName);
582         Записывает в EarlyStartupSize значение ParseSizeParam(EarlyStartupSizeStr)
583         Если (EarlyStartupSize == 0)
585           Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "%ls%ls specified, but no %ls:%ls exists in the %ls ini file", PropertyEarlyStartup, *EarlyStartupIniPath, *IniSection, *IniKey, *IniName)
589       Иначе
589         Если (TArray<FString> EarlyStartupIniPathArray; GConfig->GetArray(TEXT("IndexedCacheStorage"), *EarlyStartupIniPath, EarlyStartupIniPathArray, GEngineIni))
593           Перебор — for (const FString& IniPath : EarlyStartupIniPathArray)
595             Если (GetIniParameters(IniName, IniSection, IniKey, IniPath))
597               Объявляет — FString EarlyStartupSizeStr = GConfig->GetStr(*IniSection, *IniKey, *IniName);
598               Объявляет — const uint64 ParsedSize = ParseSizeParam(EarlyStartupSizeStr);
599               Если (ParsedSize == 0)
601                 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "%ls%ls specified, but no %ls:%ls exists in the %ls ini file", PropertyEarlyStartup, *IniPath, *IniSection, *IniKey, *IniName)
604               Обновляет EarlyStartupSize операцией += с ParsedSize
606             Иначе
608               Объявляет — const uint64 ParsedSize = ParseSizeParam(IniPath);
609               Если (ParsedSize == 0)
611                 Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "%ls%ls specified, but no does not specify a usable value", PropertyEarlyStartup, *IniPath)
614               Обновляет EarlyStartupSize операцией += с ParsedSize
621     Если (IndexedCacheEntriesMetaData[StorageIndex] == nullptr)
623       Записывает в IndexedCacheEntriesMetaData[StorageIndex] значение MakeUnique<FCacheStorageMetaData>(StorageIndex, StorageMount, CacheStorageAlreadyExists[StorageIndex], EarlyStartupSize)
624       Операция — ++RegisteredStorages
626     Иначе
628       Объявляет — const FString& ExistingName = IndexedCacheEntriesMetaData[StorageIndex]->GetMountName();
629       Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "Found an existing entry named %ls with at cache %d for name %ls in [IndexedCacheStorage]:Storage", *ExistingName, StorageIndex, *StorageName)
634 Записывает в bHasRegisteredEntries значение (RegisteredStorages > 0)
635 Если (bHasRegisteredEntries)
637   Записывает в IndexedCacheStorageMetaData значение MakeUnique<FIndexedCacheStorageMetaData>(MoveTemp(IndexedCacheEntriesMetaData))
638   Вызывает EnsureEarlyStartupCache(CacheStorageAlreadyExists)
```

<a id="sym-1423040"></a>

## Experimental::FIndexedCacheStorageManager::SupportsIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 642 · function

```
bool Experimental::FIndexedCacheStorageManager::SupportsIndexedCacheStorage()
```

AST · строки 642–645

```
644 Возвращает bHasRegisteredEntries && IIndexedCacheStorage::Get().SupportsIndexedCacheStorage()
```

<a id="sym-1423041"></a>

## Experimental::FIndexedCacheStorageManager::GetStorageIndex

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 647 · function

```
int32 Experimental::FIndexedCacheStorageManager::GetStorageIndex(const FString & StorageName)
```

AST · строки 647–651

```
649 Объявляет — int32* StorageIndex = StorageNameToStorageIndex.Find(StorageName);
650 Возвращает StorageIndex ? *StorageIndex : 0
```

<a id="sym-1423042"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheEarlyStartupSize

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 653 · function

```
uint64 Experimental::FIndexedCacheStorageManager::GetCacheEarlyStartupSize(int32 CacheIndex)
```

AST · строки 653–663

```
655 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
656 Если (CacheStorageMetaData == nullptr)
658   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "GetCacheEarlyStartupSize skip invalid cache %d", CacheIndex)
659   Возвращает 0
662 Возвращает CacheStorageMetaData->GetEarlyStartupSize()
```

<a id="sym-1423043"></a>

## Experimental::FIndexedCacheStorageManager::EnumerateCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 665 · function

```
void Experimental::FIndexedCacheStorageManager::EnumerateCacheStorages(TArray<FString> & OutCacheStorageNames)
```

AST · строки 665–672

```
667 Вызывает OutCacheStorageNames.Reserve(StorageNameToStorageIndex.Num())
668 Перебор — for (const TPair<FString, int32>& StorageNameToStorageIndexIter : StorageNameToStorageIndex)
670   Вызывает OutCacheStorageNames.Add(StorageNameToStorageIndexIter.Key)
```

<a id="sym-1423044"></a>

## Experimental::FIndexedCacheStorageManager::CreateCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 674 · function

```
bool Experimental::FIndexedCacheStorageManager::CreateCacheStorage(uint64 RequestNumberOfBytes,int32 CacheIndex)
```

AST · строки 674–684

```
676 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
677 Если (CacheStorageMetaData == nullptr)
679   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "CreateCacheStorage skip invalid cache %d", CacheIndex)
680   Возвращает false
683 Возвращает CacheStorageMetaData->CreateCacheStorage(RequestNumberOfBytes)
```

<a id="sym-1423045"></a>

## Experimental::FIndexedCacheStorageManager::DestroyCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 686 · function

```
void Experimental::FIndexedCacheStorageManager::DestroyCacheStorage(int32 CacheIndex)
```

AST · строки 686–696

```
688 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
689 Если (CacheStorageMetaData == nullptr)
691   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "DestroyCacheStorage skip invalid cache %d", CacheIndex)
692   Завершает вызов без значения
695 Вызывает CacheStorageMetaData->DestroyCacheStorage()
```

<a id="sym-1423046"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheStorageCapacity

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 698 · function

```
uint64 Experimental::FIndexedCacheStorageManager::GetCacheStorageCapacity(int32 CacheIndex)
```

AST · строки 698–708

```
700 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
701 Если (CacheStorageMetaData == nullptr)
703   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Warning, "GetCacheStorageCapacity skip invalid cache %d", CacheIndex)
704   Возвращает 0
707 Возвращает CacheStorageMetaData->GetCacheStorageInfo()
```

<a id="sym-1423047"></a>

## Experimental::FIndexedCacheStorageManager::MountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 710 · function

```
FString Experimental::FIndexedCacheStorageManager::MountCacheStorage(int32 CacheIndex)
```

AST · строки 710–720

```
712 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
713 Если (CacheStorageMetaData == nullptr)
715   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Warning, "MountCacheStorage skip invalid cache %d", CacheIndex)
716   Возвращает FString()
719 Возвращает CacheStorageMetaData->MountCacheStorage()
```

<a id="sym-1423048"></a>

## Experimental::FIndexedCacheStorageManager::UnmountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 722 · function

```
void Experimental::FIndexedCacheStorageManager::UnmountCacheStorage(int32 CacheIndex)
```

AST · строки 722–732

```
724 Объявляет — FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
725 Если (CacheStorageMetaData == nullptr)
727   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Warning, "UnmountCacheStorage skip invalid cache %d", CacheIndex)
728   Завершает вызов без значения
731 Возвращает CacheStorageMetaData->UnmountCacheStorage()
```

<a id="sym-1423049"></a>

## Experimental::FIndexedCacheStorageManager::GetMountName

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 734 · function

```
FString Experimental::FIndexedCacheStorageManager::GetMountName(int32 CacheIndex)
```

AST · строки 734–744

```
736 Объявляет — const FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
737 Если (CacheStorageMetaData == nullptr)
739   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Warning, "GetMountName skip invalid cache %d", CacheIndex)
740   Возвращает FString()
743 Возвращает CacheStorageMetaData->GetMountName()
```

<a id="sym-1423050"></a>

## Experimental::FIndexedCacheStorageManager::GetMountPath

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 746 · function

```
FString Experimental::FIndexedCacheStorageManager::GetMountPath(int32 CacheIndex)
```

AST · строки 746–756

```
748 Объявляет — const FCacheStorageMetaData* CacheStorageMetaData = GetCacheStorageMetaData(CacheIndex);
749 Если (CacheStorageMetaData == nullptr)
751   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Warning, "GetMountPath skip invalid cache %d", CacheIndex)
752   Возвращает FString()
755 Возвращает CacheStorageMetaData->GetMountPath()
```

<a id="sym-1423051"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheStorageMetaData

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 758 · function

```
FCacheStorageMetaData * Experimental::FIndexedCacheStorageManager::GetCacheStorageMetaData(int32 CacheIndex)
```

AST · строки 758–774

```
761 Объявляет — bool bValid = CacheIndex > 0 && IndexedCacheStorageMetaData && CacheIndex < IndexedCacheStorageMetaData->IndexedCacheEntriesMetaData.Num();
762 Если (!bValid)
764   Возвращает nullptr
767 Объявляет — FCacheStorageMetaData* OutCacheStorageMetaData = IndexedCacheStorageMetaData->IndexedCacheEntriesMetaData[CacheIndex].Get();
768 Если (OutCacheStorageMetaData && OutCacheStorageMetaData->IsValid())
770   Возвращает OutCacheStorageMetaData
773 Возвращает nullptr
```

<a id="sym-1423052"></a>

## Experimental::IndexedCacheStorageManager_Debug::CopyFiles

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 779 · prototype

```
void Experimental::IndexedCacheStorageManager_Debug::CopyFiles(const FString & TargetDirectory)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423060)

<a id="sym-1423053"></a>

## Experimental::IndexedCacheStorageManager_Debug::ListFiles

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 780 · prototype

```
void Experimental::IndexedCacheStorageManager_Debug::ListFiles()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423057)

<a id="sym-1423054"></a>

## Experimental::IndexedCacheStorageManager_Debug::__anoned6fd00e0502

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 786 · function

```
Experimental::IndexedCacheStorageManager_Debug::__anoned6fd00e0502(const TArray<FString>& Args)
```

Лямбда AST · строки 786–794

```
785 Захват лямбды — []
787 Если (Args.IsEmpty())
789   Вызывает UE_LOGF(LogIndexedCacheStorageManager, Error, "usage: ics.CopyFiles <DestDir>")
790   Завершает вызов без значения
793 Вызывает CopyFiles(Args[0])
```

<a id="sym-1423055"></a>

## Experimental::IndexedCacheStorageManager_Debug::__anoned6fd00e0602

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 800 · function

```
Experimental::IndexedCacheStorageManager_Debug::__anoned6fd00e0602(const TArray<FString>&)
```

Лямбда AST · строки 800–802

```
799 Захват лямбды — []
801 Вызывает ListFiles()
```

<a id="sym-1423056"></a>

## Experimental::IndexedCacheStorageManager_Debug::CollectCacheIndices

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 804 · function

```
void Experimental::IndexedCacheStorageManager_Debug::CollectCacheIndices(TArray<int32> & CacheIndices)
```

AST · строки 804–825

```
806 Объявляет — uint32 NumIndexedCacheEntries = IIndexedCacheStorage::Get().GetNumIndexedCacheStorages();
807 Вызывает CacheIndices.Reserve(NumIndexedCacheEntries+1)
809 Если (FPaths::HasProjectPersistentDownloadDir())
811   Вызывает CacheIndices.Add(0)
814 Цикл — for (uint32 CacheIndex = 1; CacheIndex < NumIndexedCacheEntries; ++CacheIndex)
816   Объявляет — uint64 CacheCapacity = FIndexedCacheStorageManager::Get().GetCacheStorageCapacity(CacheIndex);
817   Если (CacheCapacity == 0)
819     Переходит к следующей итерации — continue;
822   Вызывает CacheIndices.Add(CacheIndex)
```

<a id="sym-1423057"></a>

## Experimental::IndexedCacheStorageManager_Debug::ListFiles

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 827 · function

```
void Experimental::IndexedCacheStorageManager_Debug::ListFiles()
```

AST · строки 827–866

```
829 Объявляет — TArray<int32> CacheIndices;
830 Вызывает CollectCacheIndices(CacheIndices)
832 Вызывает UE_LOGF(LogConsoleResponse, Display, "Listing cache files ...")
834 Вызывает AsyncTask( ENamedThreads::AnyBackgroundThreadNormalTask, [CacheIndices]() mutable { for (int32 CacheIndex : CacheIndices) { FIndexedCacheStorageScopeMount IndexedCacheStorageScopeMount(CacheIndex); FString SourcePath = (CacheIndex == 0) ? FPaths::ProjectPersistentDownloadDir() : IndexedCacheStorageScopeMount.MountPath; if (SourcePath.IsEmpty()) { return; } IFileManager::Get().IterateDirectoryStatRecursively( *SourcePath, [](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid) { int64 FileSize = !StatData.bIsDirectory ? StatData.FileSize : 0; UE_LOGF(LogConsoleResponse, Display, "%10llu %ls%c", FileSize, FileOrDir, (StatData.bIsDirectory ? TEXT('/') : TEXT('\0'))); } return true; } ); } UE_LOGF(LogConsoleResponse, Display, "Listing cache files done"); } )
```

<a id="sym-1423058"></a>

## Experimental::IndexedCacheStorageManager_Debug::ListFiles::__anoned6fd00e0702

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 836 · function

```
Experimental::IndexedCacheStorageManager_Debug::ListFiles::__anoned6fd00e0702()
```

Лямбда AST · строки 836–864

```
835 Захват лямбды — [CacheIndices]
837 Перебор — for (int32 CacheIndex : CacheIndices)
839   Объявляет — FIndexedCacheStorageScopeMount IndexedCacheStorageScopeMount(CacheIndex);
841   Объявляет — FString SourcePath = (CacheIndex == 0) ? FPaths::ProjectPersistentDownloadDir() : IndexedCacheStorageScopeMount.MountPath;
843   Если (SourcePath.IsEmpty())
845     Завершает вызов без значения
848   Вызывает IFileManager::Get().IterateDirectoryStatRecursively( *SourcePath, [](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid) { int64 FileSize = !StatData.bIsDirectory ? StatData.FileSize : 0; UE_LOGF(LogConsoleResponse, Display, "%10llu %ls%c", FileSize, FileOrDir, (StatData.bIsDirectory ? TEXT('/') : TEXT('\0'))); } return true; } )
862 Вызывает UE_LOGF(LogConsoleResponse, Display, "Listing cache files done")
```

<a id="sym-1423059"></a>

## Experimental::IndexedCacheStorageManager_Debug::ListFiles::__anoned6fd00e0702::__anoned6fd00e0802

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 851 · function

```
Experimental::IndexedCacheStorageManager_Debug::ListFiles::__anoned6fd00e0702::__anoned6fd00e0802(const TCHAR* FileOrDir, const FFileStatData& StatData)
```

Лямбда AST · строки 851–858

```
850 Захват лямбды — []
852 Если (StatData.bIsValid)
854   Объявляет — int64 FileSize = !StatData.bIsDirectory ? StatData.FileSize : 0;
855   Вызывает UE_LOGF(LogConsoleResponse, Display, "%10llu %ls%c", FileSize, FileOrDir, (StatData.bIsDirectory ? TEXT('/') : TEXT('\0')))
857 Возвращает true
```

<a id="sym-1423060"></a>

## Experimental::IndexedCacheStorageManager_Debug::CopyFiles

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 868 · function

```
void Experimental::IndexedCacheStorageManager_Debug::CopyFiles(const FString & InTargetDirectory)
```

AST · строки 868–947

```
870 Если (!IFileManager::Get().DirectoryExists(*InTargetDirectory))
872   Вызывает IFileManager::Get().MakeDirectory(*InTargetDirectory)
875 Объявляет — TArray<int32> CacheIndices;
876 Вызывает CollectCacheIndices(CacheIndices)
878 Объявляет — FString TargetDirectory(InTargetDirectory);
880 Вызывает UE_LOGF(LogConsoleResponse, Display, "Copy files to %ls ...", *TargetDirectory)
882 Вызывает AsyncTask( ENamedThreads::AnyBackgroundThreadNormalTask, [CacheIndices, TargetDirectory]() mutable { for (int32 CacheIndex : CacheIndices) { FIndexedCacheStorageScopeMount IndexedCacheStorageScopeMount(CacheIndex); FString SourcePath = (CacheIndex == 0) ? FPaths::ProjectPersistentDownloadDir() : IndexedCacheStorageScopeMount.MountPath; if (SourcePath.IsEmpty()) { return; } if (!SourcePath.EndsWith(TEXT("/"))) { SourcePath += TEXT("/"); } TArray<FString> SourceFiles; TArray<FString> DestFiles; FString TargetDirectoryCache = FString::Printf(TEXT("%s/cache_%02d"), *TargetDirectory, CacheIndex); IFileManager::Get().IterateDirectoryStatRecursively( *SourcePath, [SourcePath, TargetDirectoryCache, &SourceFiles, &DestFiles](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid) { FString RelativeSourceFile(FileOrDir); if (StatData.bIsDirectory && !RelativeSourceFile.EndsWith(TEXT("/"))) { RelativeSourceFile += TEXT("/"); } FPaths::MakePathRelativeTo(RelativeSourceFile, *SourcePath); FString DestFile = TargetDirectoryCache / RelativeSourceFile; FString DestDir = StatData.bIsDirectory ? DestFile : FPaths::GetPath(DestFile); if (StatData.bIsDirectory) { IFileManager::Get().MakeDirectory(*DestDir, true); } else { SourceFiles.Add(FileOrDir); DestFiles.Add(DestFile); } } return true; } ); for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFiles.Num(); ++SourceFileIndex) { UE_LOGF(LogConsoleResponse, Display, "[%d/%d] %ls -> %ls", SourceFileIndex+1, SourceFiles.Num(), *SourceFiles[SourceFileIndex], *DestFiles[SourceFileIndex]); IFileManager::Get().Copy(*DestFiles[SourceFileIndex], *SourceFiles[SourceFileIndex]); } } UE_LOGF(LogConsoleResponse, Display, "Copy files to %ls done", *TargetDirectory); } )
```

<a id="sym-1423061"></a>

## Experimental::IndexedCacheStorageManager_Debug::CopyFiles::__anoned6fd00e0902

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 884 · function

```
Experimental::IndexedCacheStorageManager_Debug::CopyFiles::__anoned6fd00e0902()
```

Лямбда AST · строки 884–945

```
883 Захват лямбды — [CacheIndices, TargetDirectory]
885 Перебор — for (int32 CacheIndex : CacheIndices)
887   Объявляет — FIndexedCacheStorageScopeMount IndexedCacheStorageScopeMount(CacheIndex);
889   Объявляет — FString SourcePath = (CacheIndex == 0) ? FPaths::ProjectPersistentDownloadDir() : IndexedCacheStorageScopeMount.MountPath;
891   Если (SourcePath.IsEmpty())
893     Завершает вызов без значения
896   Если (!SourcePath.EndsWith(TEXT("/")))
898     Обновляет SourcePath операцией += с TEXT("/")
901   Объявляет — TArray<FString> SourceFiles;
902   Объявляет — TArray<FString> DestFiles;
904   Объявляет — FString TargetDirectoryCache = FString::Printf(TEXT("%s/cache_%02d"), *TargetDirectory, CacheIndex);
906   Вызывает IFileManager::Get().IterateDirectoryStatRecursively( *SourcePath, [SourcePath, TargetDirectoryCache, &SourceFiles, &DestFiles](const TCHAR* FileOrDir, const FFileStatData& StatData) { if (StatData.bIsValid) { FString RelativeSourceFile(FileOrDir); if (StatData.bIsDirectory && !RelativeSourceFile.EndsWith(TEXT("/"))) { RelativeSourceFile += TEXT("/"); } FPaths::MakePathRelativeTo(RelativeSourceFile, *SourcePath); FString DestFile = TargetDirectoryCache / RelativeSourceFile; FString DestDir = StatData.bIsDirectory ? DestFile : FPaths::GetPath(DestFile); if (StatData.bIsDirectory) { IFileManager::Get().MakeDirectory(*DestDir, true); } else { SourceFiles.Add(FileOrDir); DestFiles.Add(DestFile); } } return true; } )
937   Цикл — for (int32 SourceFileIndex = 0; SourceFileIndex < SourceFiles.Num(); ++SourceFileIndex)
939     Вызывает UE_LOGF(LogConsoleResponse, Display, "[%d/%d] %ls -> %ls", SourceFileIndex+1, SourceFiles.Num(), *SourceFiles[SourceFileIndex], *DestFiles[SourceFileIndex])
940     Вызывает IFileManager::Get().Copy(*DestFiles[SourceFileIndex], *SourceFiles[SourceFileIndex])
944 Вызывает UE_LOGF(LogConsoleResponse, Display, "Copy files to %ls done", *TargetDirectory)
```

<a id="sym-1423062"></a>

## Experimental::IndexedCacheStorageManager_Debug::CopyFiles::__anoned6fd00e0902::__anoned6fd00e0a02

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageManager.cpp, строка 909 · function

```
Experimental::IndexedCacheStorageManager_Debug::CopyFiles::__anoned6fd00e0902::__anoned6fd00e0a02(const TCHAR* FileOrDir, const FFileStatData& StatData)
```

Лямбда AST · строки 909–934

```
908 Захват лямбды — [SourcePath, TargetDirectoryCache, &SourceFiles, &DestFiles]
910 Если (StatData.bIsValid)
912   Объявляет — FString RelativeSourceFile(FileOrDir);
914   Если (StatData.bIsDirectory && !RelativeSourceFile.EndsWith(TEXT("/")))
916     Обновляет RelativeSourceFile операцией += с TEXT("/")
919   Вызывает FPaths::MakePathRelativeTo(RelativeSourceFile, *SourcePath)
920   Объявляет — FString DestFile = TargetDirectoryCache / RelativeSourceFile;
921   Объявляет — FString DestDir = StatData.bIsDirectory ? DestFile : FPaths::GetPath(DestFile);
923   Если (StatData.bIsDirectory)
925     Вызывает IFileManager::Get().MakeDirectory(*DestDir, true)
927   Иначе
929     Вызывает SourceFiles.Add(FileOrDir)
930     Вызывает DestFiles.Add(DestFile)
933 Возвращает true
```

<a id="sym-1423063"></a>

## Experimental::FIndexedCacheStorageModule::StartupModule

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageModule.cpp, строка 10 · function

```
void Experimental::FIndexedCacheStorageModule::StartupModule()
```

AST · строки 10–13

```
12 Вызывает FIndexedCacheStorageManager::Get().Initialize()
```

<a id="sym-1423064"></a>

## Experimental::FIndexedCacheStorageModule::ShutdownModule

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageModule.cpp, строка 15 · function

```
void Experimental::FIndexedCacheStorageModule::ShutdownModule()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1423065"></a>

## IMPLEMENT_MODULE

Source/Runtime/Experimental/IndexedCacheStorage/Private/IndexedCacheStorageModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(Experimental::FIndexedCacheStorageModule,IndexedCacheStorage)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1423066"></a>

## Experimental::FIndexedCacheStorageModule::StartupModule

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 21 · prototype

```
void Experimental::FIndexedCacheStorageModule::StartupModule()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423063)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-1423067"></a>

## Experimental::FIndexedCacheStorageModule::ShutdownModule

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 22 · prototype

```
void Experimental::FIndexedCacheStorageModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423064)

<a id="sym-1423068"></a>

## Experimental::FIndexedCacheStorageManager::Get

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 32 · prototype

```
UE_API FIndexedCacheStorageManager & Experimental::FIndexedCacheStorageManager::Get()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423033)

<a id="sym-1423069"></a>

## Experimental::FIndexedCacheStorageManager::SupportsIndexedCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 35 · prototype

```
UE_API bool Experimental::FIndexedCacheStorageManager::SupportsIndexedCacheStorage()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423040)

Комментарий исходника

```
Returns whether ICS is supported
```

<a id="sym-1423070"></a>

## Experimental::FIndexedCacheStorageManager::GetStorageIndex

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 43 · prototype

```
UE_API int32 Experimental::FIndexedCacheStorageManager::GetStorageIndex(const FString & CacheStorageName)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423041)

Комментарий исходника

```
Returns the cache index registered to that storage name. Registration happens in the config section:
[IndexedCacheStorage]
+Storage=(Name="StorageName",Index=StorageIndex,Mount="StorageMount",EarlyStartup=IniName:[IniSection]:IniKey)
The EarlyStartup attribute is optional. It will try to fetch the value from the specified init path
The value in the ini file can be written as 512, 512KB, 512MB or 512GB
Requires that ones of the entries in the Storage array is called EarlyStartupCache
```

<a id="sym-1423071"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheEarlyStartupSize

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 46 · prototype

```
UE_API uint64 Experimental::FIndexedCacheStorageManager::GetCacheEarlyStartupSize(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423042)

Комментарий исходника

```
Returns 0 if no early startup size configured
```

<a id="sym-1423072"></a>

## Experimental::FIndexedCacheStorageManager::EnumerateCacheStorages

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 49 · prototype

```
UE_API void Experimental::FIndexedCacheStorageManager::EnumerateCacheStorages(TArray<FString> & OutCacheStorageNames)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423043)

Комментарий исходника

```
returns all registered storage names. The assoaciated cache storages might not have been created
```

<a id="sym-1423073"></a>

## Experimental::FIndexedCacheStorageManager::CreateCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 52 · prototype

```
UE_API bool Experimental::FIndexedCacheStorageManager::CreateCacheStorage(uint64 RequestNumberOfBytes,int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423044)

Комментарий исходника

```
Create a new storage at the specified index. Will destroy the previous one if it had a different capacity
```

<a id="sym-1423074"></a>

## Experimental::FIndexedCacheStorageManager::DestroyCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 55 · prototype

```
UE_API void Experimental::FIndexedCacheStorageManager::DestroyCacheStorage(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423045)

Комментарий исходника

```
Destroy the specified cache storage
```

<a id="sym-1423075"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheStorageCapacity

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 58 · prototype

```
UE_API uint64 Experimental::FIndexedCacheStorageManager::GetCacheStorageCapacity(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423046)

Комментарий исходника

```
Returns 0 if no cache currently exists
```

<a id="sym-1423076"></a>

## Experimental::FIndexedCacheStorageManager::MountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 61 · prototype

```
UE_API FString Experimental::FIndexedCacheStorageManager::MountCacheStorage(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423047)

Комментарий исходника

```
Returns the path of the mounted cache
```

<a id="sym-1423077"></a>

## Experimental::FIndexedCacheStorageManager::UnmountCacheStorage

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 64 · prototype

```
UE_API void Experimental::FIndexedCacheStorageManager::UnmountCacheStorage(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423048)

Комментарий исходника

```
Requests unmounting for CacheIndex. Actually unmounts if # of UnmountCacheEntry == # of MountCacheStorage for the same index
```

<a id="sym-1423078"></a>

## Experimental::FIndexedCacheStorageManager::GetMountName

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 67 · prototype

```
UE_API FString Experimental::FIndexedCacheStorageManager::GetMountName(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423049)

Комментарий исходника

```
Returns mount name in cache index is mounted, empty if not mounted
```

<a id="sym-1423079"></a>

## Experimental::FIndexedCacheStorageManager::GetMountPath

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 70 · prototype

```
UE_API FString Experimental::FIndexedCacheStorageManager::GetMountPath(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423050)

Комментарий исходника

```
Helper to retrieve the mount path. Equivalent to GetCacheStorageMountPath(GetMountName)
```

<a id="sym-1423080"></a>

## Experimental::FIndexedCacheStorageManager::Initialize

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 75 · prototype

```
void Experimental::FIndexedCacheStorageManager::Initialize()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423039)

<a id="sym-1423081"></a>

## Experimental::FIndexedCacheStorageManager::EnsureEarlyStartupCache

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 76 · prototype

```
void Experimental::FIndexedCacheStorageManager::EnsureEarlyStartupCache(const TArray<bool> & CacheStorageAlreadyExists)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423035)

<a id="sym-1423082"></a>

## Experimental::FIndexedCacheStorageManager::GetCacheStorageMetaData

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 77 · prototype

```
FCacheStorageMetaData * Experimental::FIndexedCacheStorageManager::GetCacheStorageMetaData(int32 CacheIndex)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423051)

<a id="sym-1423083"></a>

## Experimental::FIndexedCacheStorageScopeMount::FIndexedCacheStorageScopeMount

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 86 · function

```
Experimental::FIndexedCacheStorageScopeMount::FIndexedCacheStorageScopeMount(int32 InMountPoint)
```

AST · строки 86–90

```
87 Инициализирует — : MountPoint(InMountPoint)
89 Записывает в MountPath значение Experimental::FIndexedCacheStorageManager::Get().MountCacheStorage(MountPoint)
```

<a id="sym-1423084"></a>

## Experimental::FIndexedCacheStorageScopeMount::~FIndexedCacheStorageScopeMount

Source/Runtime/Experimental/IndexedCacheStorage/Public/IndexedCacheStorageManager.h, строка 92 · function

```
Experimental::FIndexedCacheStorageScopeMount::~FIndexedCacheStorageScopeMount()
```

AST · строки 92–95

```
94 Вызывает Experimental::FIndexedCacheStorageManager::Get().UnmountCacheStorage(MountPoint)
```

<a id="sym-1423085"></a>

## UE::IoStore::HTTP::FCertRoots::FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 73 · prototype

```
UE::IoStore::HTTP::FCertRoots::FCertRoots()
```

Явное объявление · строки 73–73

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423086"></a>

## UE::IoStore::HTTP::FCertRoots::~FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 74 · prototype

```
UE_API UE::IoStore::HTTP::FCertRoots::~FCertRoots()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423660)

<a id="sym-1423087"></a>

## UE::IoStore::HTTP::FCertRoots::FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 75 · prototype

```
UE_API UE::IoStore::HTTP::FCertRoots::FCertRoots(FMemoryView PemData)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423661)

<a id="sym-1423088"></a>

## UE::IoStore::HTTP::FCertRoots::FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 76 · function

```
UE::IoStore::HTTP::FCertRoots::FCertRoots(FCertRoots && Rhs)
```

AST · строки 76–76

```
76 Записывает в *this значение MoveTemp(Rhs)
```

<a id="sym-1423089"></a>

## UE::IoStore::HTTP::FCertRoots::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 77 · function

```
FCertRoots & UE::IoStore::HTTP::FCertRoots::operator =(FCertRoots && Rhs)
```

Границы Ctags · строки 77–77

```
77 Вызывает Swap(Handle, Rhs.Handle)
77 Возвращает *this
```

<a id="sym-1423090"></a>

## UE::IoStore::HTTP::FCertRoots::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 78 · function

```
bool UE::IoStore::HTTP::FCertRoots::IsValid() const
```

Результат определяет оператор != для левого операнда Handle и правого операнда 0.

AST · строки 78–78

```
78 Возвращает Handle != 0
```

<a id="sym-1423091"></a>

## UE::IoStore::HTTP::FCertRoots::Num

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 79 · prototype

```
UE_API int32 UE::IoStore::HTTP::FCertRoots::Num() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423662)

<a id="sym-1423092"></a>

## UE::IoStore::HTTP::FCertRoots::SetDefault

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 80 · prototype

```
UE_API void UE::IoStore::HTTP::FCertRoots::SetDefault(FCertRoots && CertRoots)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423663)

<a id="sym-1423093"></a>

## UE::IoStore::HTTP::FCertRoots::NoTls

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 81 · prototype

```
UE_API FCertRootsRef UE::IoStore::HTTP::FCertRoots::NoTls()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423664)

<a id="sym-1423094"></a>

## UE::IoStore::HTTP::FCertRoots::Default

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 82 · prototype

```
UE_API FCertRootsRef UE::IoStore::HTTP::FCertRoots::Default()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423665)

<a id="sym-1423095"></a>

## UE::IoStore::HTTP::FCertRoots::Explicit

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 83 · prototype

```
UE_API FCertRootsRef UE::IoStore::HTTP::FCertRoots::Explicit(const FCertRoots & CertRoots)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423666)

<a id="sym-1423096"></a>

## UE::IoStore::HTTP::FCertRoots::FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 89 · prototype

```
UE::IoStore::HTTP::FCertRoots::FCertRoots(const FCertRoots &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423097"></a>

## UE::IoStore::HTTP::FCertRoots::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 90 · prototype

```
FCertRoots & UE::IoStore::HTTP::FCertRoots::operator =(const FCertRoots &)
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423098"></a>

## UE::IoStore::HTTP::FConnectionPool::FParams::SetHostFromUrl

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 99 · prototype

```
UE_API int32 UE::IoStore::HTTP::FConnectionPool::FParams::SetHostFromUrl(FAnsiStringView Url)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423331)

<a id="sym-1423099"></a>

## UE::IoStore::HTTP::FConnectionPool::FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 114 · prototype

```
UE::IoStore::HTTP::FConnectionPool::FConnectionPool()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423100"></a>

## UE::IoStore::HTTP::FConnectionPool::FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 115 · prototype

```
UE_API UE::IoStore::HTTP::FConnectionPool::FConnectionPool(const FParams & Params)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423332)

<a id="sym-1423101"></a>

## UE::IoStore::HTTP::FConnectionPool::~FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 116 · prototype

```
UE_API UE::IoStore::HTTP::FConnectionPool::~FConnectionPool()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423333)

<a id="sym-1423102"></a>

## UE::IoStore::HTTP::FConnectionPool::FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 117 · function

```
UE::IoStore::HTTP::FConnectionPool::FConnectionPool(FConnectionPool && Rhs)
```

AST · строки 117–117

```
117 Записывает в *this значение MoveTemp(Rhs)
```

<a id="sym-1423103"></a>

## UE::IoStore::HTTP::FConnectionPool::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 118 · function

```
FConnectionPool & UE::IoStore::HTTP::FConnectionPool::operator =(FConnectionPool && Rhs)
```

Границы Ctags · строки 118–118

```
118 Вызывает Swap(Ptr, Rhs.Ptr)
118 Возвращает *this
```

<a id="sym-1423104"></a>

## UE::IoStore::HTTP::FConnectionPool::Resolve

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 119 · prototype

```
UE_API bool UE::IoStore::HTTP::FConnectionPool::Resolve()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423334)

<a id="sym-1423105"></a>

## UE::IoStore::HTTP::FConnectionPool::GetIps

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 120 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FConnectionPool::GetIps(uint32 * Out,uint32 Count) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423335)

<a id="sym-1423106"></a>

## UE::IoStore::HTTP::FConnectionPool::Describe

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 121 · prototype

```
UE_API void UE::IoStore::HTTP::FConnectionPool::Describe(FAnsiStringBuilderBase &) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423336)

<a id="sym-1423107"></a>

## UE::IoStore::HTTP::FConnectionPool::IsValidHostUrl

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 123 · prototype

```
UE_API bool UE::IoStore::HTTP::FConnectionPool::IsValidHostUrl(FAnsiStringView Url)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423337)

<a id="sym-1423108"></a>

## UE::IoStore::HTTP::FConnectionPool::FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 130 · prototype

```
UE::IoStore::HTTP::FConnectionPool::FConnectionPool(const FConnectionPool &)
```

Явное объявление · строки 130–130

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423109"></a>

## UE::IoStore::HTTP::FConnectionPool::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 131 · prototype

```
FConnectionPool & UE::IoStore::HTTP::FConnectionPool::operator =(const FConnectionPool &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423110"></a>

## UE::IoStore::HTTP::FRequest::~FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 138 · prototype

```
UE_API UE::IoStore::HTTP::FRequest::~FRequest()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423283)

<a id="sym-1423111"></a>

## UE::IoStore::HTTP::FRequest::FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 139 · prototype

```
UE_API UE::IoStore::HTTP::FRequest::FRequest(FRequest && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423281)

<a id="sym-1423112"></a>

## UE::IoStore::HTTP::FRequest::FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 140 · prototype

```
UE::IoStore::HTTP::FRequest::FRequest(const FRequest &)
```

Явное объявление · строки 140–140

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423113"></a>

## UE::IoStore::HTTP::FRequest::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 141 · prototype

```
UE_API FRequest & UE::IoStore::HTTP::FRequest::operator =(FRequest && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423282)

<a id="sym-1423114"></a>

## UE::IoStore::HTTP::FRequest::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 142 · prototype

```
FRequest & UE::IoStore::HTTP::FRequest::operator =(const FRequest &)
```

Явное объявление · строки 142–142

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423115"></a>

## UE::IoStore::HTTP::FRequest::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 143 · function

```
bool UE::IoStore::HTTP::FRequest::IsValid() const
```

Результат определяет оператор != для левого операнда Ptr и правого операнда nullptr.

AST · строки 143–143

```
143 Возвращает Ptr != nullptr
```

<a id="sym-1423116"></a>

## UE::IoStore::HTTP::FRequest::Accept

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 144 · prototype

```
UE_API void UE::IoStore::HTTP::FRequest::Accept(EMimeType MimeType)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423284)

<a id="sym-1423117"></a>

## UE::IoStore::HTTP::FRequest::Accept

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 145 · prototype

```
UE_API void UE::IoStore::HTTP::FRequest::Accept(FAnsiStringView MimeType)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423285)

<a id="sym-1423118"></a>

## UE::IoStore::HTTP::FRequest::Header

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 146 · prototype

```
UE_API void UE::IoStore::HTTP::FRequest::Header(FAnsiStringView Key,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423286)

<a id="sym-1423119"></a>

## UE::IoStore::HTTP::FRequest::Content

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 147 · prototype

```
UE_API void UE::IoStore::HTTP::FRequest::Content(const void * Data,SIZE_T Size,EMimeType MimeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1423120"></a>

## UE::IoStore::HTTP::FRequest::Content

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 148 · prototype

```
UE_API void UE::IoStore::HTTP::FRequest::Content(const void * Data,SIZE_T Size,FAnsiStringView MimeType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1423121"></a>

## UE::IoStore::HTTP::FRequest::FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 152 · prototype

```
UE::IoStore::HTTP::FRequest::FRequest()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423122"></a>

## UE::IoStore::HTTP::FResponse::GetStatus

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 162 · prototype

```
UE_API EStatusCodeClass UE::IoStore::HTTP::FResponse::GetStatus() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423287)

<a id="sym-1423123"></a>

## UE::IoStore::HTTP::FResponse::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 163 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FResponse::GetStatusCode() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423288)

<a id="sym-1423124"></a>

## UE::IoStore::HTTP::FResponse::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 164 · prototype

```
UE_API FAnsiStringView UE::IoStore::HTTP::FResponse::GetStatusMessage() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423289)

<a id="sym-1423125"></a>

## UE::IoStore::HTTP::FResponse::GetContentStatus

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 165 · prototype

```
UE_API EContentStatus UE::IoStore::HTTP::FResponse::GetContentStatus() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423290)

<a id="sym-1423126"></a>

## UE::IoStore::HTTP::FResponse::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 166 · prototype

```
UE_API int64 UE::IoStore::HTTP::FResponse::GetContentLength() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423291)

<a id="sym-1423127"></a>

## UE::IoStore::HTTP::FResponse::GetContentType

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 167 · prototype

```
UE_API EMimeType UE::IoStore::HTTP::FResponse::GetContentType() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423292)

<a id="sym-1423128"></a>

## UE::IoStore::HTTP::FResponse::GetContentType

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 168 · prototype

```
UE_API void UE::IoStore::HTTP::FResponse::GetContentType(FAnsiStringView & Out) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423293)

<a id="sym-1423129"></a>

## UE::IoStore::HTTP::FResponse::GetHeader

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 169 · prototype

```
UE_API FAnsiStringView UE::IoStore::HTTP::FResponse::GetHeader(FAnsiStringView Name) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423294)

<a id="sym-1423130"></a>

## UE::IoStore::HTTP::FResponse::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 170 · prototype

```
UE_API void UE::IoStore::HTTP::FResponse::ReadHeaders(FHeaderSink Sink) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423296)

<a id="sym-1423131"></a>

## UE::IoStore::HTTP::FResponse::SetDestination

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 171 · prototype

```
UE_API void UE::IoStore::HTTP::FResponse::SetDestination(FIoBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423297)

<a id="sym-1423132"></a>

## UE::IoStore::HTTP::FResponse::FResponse

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 174 · prototype

```
UE::IoStore::HTTP::FResponse::FResponse()
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423133"></a>

## UE::IoStore::HTTP::FResponse::FResponse

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 175 · prototype

```
UE::IoStore::HTTP::FResponse::FResponse(const FResponse &)
```

Явное объявление · строки 175–175

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423134"></a>

## UE::IoStore::HTTP::FResponse::FResponse

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 176 · prototype

```
UE::IoStore::HTTP::FResponse::FResponse(FResponse &&)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423135"></a>

## UE::IoStore::HTTP::FResponse::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 177 · prototype

```
FResponse & UE::IoStore::HTTP::FResponse::operator =(const FResponse &)
```

Явное объявление · строки 177–177

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423136"></a>

## UE::IoStore::HTTP::FResponse::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 178 · prototype

```
FResponse & UE::IoStore::HTTP::FResponse::operator =(FResponse &&)
```

Явное объявление · строки 178–178

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423137"></a>

## UE::IoStore::HTTP::FTicketPerf::FSample::GetTotalMs

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 191 · function

```
uint32 UE::IoStore::HTTP::FTicketPerf::FSample::GetTotalMs() const
```

AST · строки 191–191

```
191 Возвращает SendMs + WaitMs + RecvMs
```

<a id="sym-1423138"></a>

## UE::IoStore::HTTP::FTicketPerf::FSample::GetSizeEstKiB

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 192 · function

```
uint32 UE::IoStore::HTTP::FTicketPerf::FSample::GetSizeEstKiB() const
```

AST · строки 192–192

```
192 Возвращает (RecvKiBps * RecvMs) / 1000
```

<a id="sym-1423139"></a>

## UE::IoStore::HTTP::FTicketPerf::GetSample

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 195 · prototype

```
UE_API FSample UE::IoStore::HTTP::FTicketPerf::GetSample() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1424.md#sym-1423140) · [вариант 2](symbols-1424.md#sym-1423308)

<a id="sym-1423140"></a>

## UE::IoStore::HTTP::FTicketPerf::GetSample

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 199 · function

```
FTicketPerf::FSample UE::IoStore::HTTP::FTicketPerf::GetSample() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !IAS_HTTP_WITH_PERF
```

AST · строки 199–199

```
199 Возвращает {}
```

<a id="sym-1423141"></a>

## UE::IoStore::HTTP::FTicketStatus::GetId

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 214 · prototype

```
UE_API EId UE::IoStore::HTTP::FTicketStatus::GetId() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423298)

<a id="sym-1423142"></a>

## UE::IoStore::HTTP::FTicketStatus::GetParam

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 215 · prototype

```
UE_API UPTRINT UE::IoStore::HTTP::FTicketStatus::GetParam() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423299)

<a id="sym-1423143"></a>

## UE::IoStore::HTTP::FTicketStatus::GetTicket

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 216 · prototype

```
UE_API FTicket UE::IoStore::HTTP::FTicketStatus::GetTicket() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423300)

<a id="sym-1423144"></a>

## UE::IoStore::HTTP::FTicketStatus::GetIndex

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 217 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FTicketStatus::GetIndex() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423301)

<a id="sym-1423145"></a>

## UE::IoStore::HTTP::FTicketStatus::IsComplete

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 218 · prototype

```
UE_API bool UE::IoStore::HTTP::FTicketStatus::IsComplete() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423302)

<a id="sym-1423146"></a>

## UE::IoStore::HTTP::FTicketStatus::GetResponse

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 219 · prototype

```
UE_API FResponse & UE::IoStore::HTTP::FTicketStatus::GetResponse() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423303)

<a id="sym-1423147"></a>

## UE::IoStore::HTTP::FTicketStatus::GetContent

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 220 · prototype

```
UE_API const FIoBuffer & UE::IoStore::HTTP::FTicketStatus::GetContent() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423306)

<a id="sym-1423148"></a>

## UE::IoStore::HTTP::FTicketStatus::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 221 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FTicketStatus::GetContentLength() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423304)

<a id="sym-1423149"></a>

## UE::IoStore::HTTP::FTicketStatus::GetPerf

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 222 · prototype

```
UE_API const FTicketPerf & UE::IoStore::HTTP::FTicketStatus::GetPerf() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423305)

<a id="sym-1423150"></a>

## UE::IoStore::HTTP::FTicketStatus::GetError

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 223 · prototype

```
UE_API FError UE::IoStore::HTTP::FTicketStatus::GetError() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423307)

<a id="sym-1423151"></a>

## UE::IoStore::HTTP::FTicketStatus::FTicketStatus

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 226 · prototype

```
UE::IoStore::HTTP::FTicketStatus::FTicketStatus()
```

Явное объявление · строки 226–226

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423152"></a>

## UE::IoStore::HTTP::FTicketStatus::FTicketStatus

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 227 · prototype

```
UE::IoStore::HTTP::FTicketStatus::FTicketStatus(const FTicketStatus &)
```

Явное объявление · строки 227–227

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423153"></a>

## UE::IoStore::HTTP::FTicketStatus::FTicketStatus

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 228 · prototype

```
UE::IoStore::HTTP::FTicketStatus::FTicketStatus(FTicketStatus &&)
```

Явное объявление · строки 228–228

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423154"></a>

## UE::IoStore::HTTP::FTicketStatus::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 229 · prototype

```
FTicketStatus & UE::IoStore::HTTP::FTicketStatus::operator =(const FTicketStatus &)
```

Явное объявление · строки 229–229

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423155"></a>

## UE::IoStore::HTTP::FTicketStatus::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 230 · prototype

```
FTicketStatus & UE::IoStore::HTTP::FTicketStatus::operator =(FTicketStatus &&)
```

Явное объявление · строки 230–230

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423156"></a>

## UE::IoStore::HTTP::FLoopPerf::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 241 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FLoopPerf::GetTotalRecvKiB() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423426)

<a id="sym-1423157"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBpsCount

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 242 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBpsCount() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423427)

<a id="sym-1423158"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 243 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps(uint32 Index) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423428)

<a id="sym-1423159"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 244 · prototype

```
UE_API void UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps(uint32 (& Out)[RecvBucketCount]) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423429)

<a id="sym-1423160"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 245 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423430)

<a id="sym-1423161"></a>

## UE::IoStore::HTTP::FLoopPerf::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 246 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FLoopPerf::GetTimeToFirstByteMs() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423431)

<a id="sym-1423162"></a>

## UE::IoStore::HTTP::FEventLoop::Get

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 273 · function

```
FRequest UE::IoStore::HTTP::FEventLoop::Get(T &&...t)
```

AST · строки 273–273

```
273 Возвращает Request("GET", Forward<T&&>(t)...)
```

<a id="sym-1423163"></a>

## UE::IoStore::HTTP::FEventLoop::Post

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 274 · function

```
FRequest UE::IoStore::HTTP::FEventLoop::Post(T &&...t)
```

AST · строки 274–274

```
274 Возвращает Request("POST", Forward<T&&>(t)...)
```

<a id="sym-1423164"></a>

## UE::IoStore::HTTP::FEventLoop::FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 276 · prototype

```
UE_API UE::IoStore::HTTP::FEventLoop::FEventLoop()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423535)

<a id="sym-1423165"></a>

## UE::IoStore::HTTP::FEventLoop::~FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 277 · prototype

```
UE_API UE::IoStore::HTTP::FEventLoop::~FEventLoop()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423536)

<a id="sym-1423166"></a>

## UE::IoStore::HTTP::FEventLoop::SamplePerf

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 278 · prototype

```
UE_API void UE::IoStore::HTTP::FEventLoop::SamplePerf(FLoopPerf & Perf) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423537)

<a id="sym-1423167"></a>

## UE::IoStore::HTTP::FEventLoop::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 279 · prototype

```
UE_API uint32 UE::IoStore::HTTP::FEventLoop::Tick(int32 PollTimeoutMs=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423538)

<a id="sym-1423168"></a>

## UE::IoStore::HTTP::FEventLoop::Throttle

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 280 · prototype

```
UE_API void UE::IoStore::HTTP::FEventLoop::Throttle(uint32 KiBPerSec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423541)

<a id="sym-1423169"></a>

## UE::IoStore::HTTP::FEventLoop::SetFailTimeout

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 281 · prototype

```
UE_API void UE::IoStore::HTTP::FEventLoop::SetFailTimeout(int32 TimeoutMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423542)

<a id="sym-1423170"></a>

## UE::IoStore::HTTP::FEventLoop::IsIdle

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 282 · prototype

```
UE_API bool UE::IoStore::HTTP::FEventLoop::IsIdle() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423539)

<a id="sym-1423171"></a>

## UE::IoStore::HTTP::FEventLoop::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 283 · prototype

```
UE_API void UE::IoStore::HTTP::FEventLoop::Cancel(FTicket Ticket)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423540)

<a id="sym-1423172"></a>

## UE::IoStore::HTTP::FEventLoop::Request

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 284 · prototype

```
UE_API FRequest UE::IoStore::HTTP::FEventLoop::Request(FAnsiStringView Method,FAnsiStringView Url,const FRequestParams * Params=nullptr)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423543)

<a id="sym-1423173"></a>

## UE::IoStore::HTTP::FEventLoop::Request

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 285 · prototype

```
UE_API FRequest UE::IoStore::HTTP::FEventLoop::Request(FAnsiStringView Method,FAnsiStringView Path,FConnectionPool & Pool,const FRequestParams * Params=nullptr)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423544)

<a id="sym-1423174"></a>

## UE::IoStore::HTTP::FEventLoop::Send

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 286 · prototype

```
UE_API FTicket UE::IoStore::HTTP::FEventLoop::Send(FRequest && Request,FTicketSink Sink,UPTRINT SinkParam=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423547)

<a id="sym-1423175"></a>

## UE::IoStore::HTTP::FEventLoop::Redirect

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 289 · prototype

```
bool UE::IoStore::HTTP::FEventLoop::Redirect(const FTicketStatus & Status,FTicketSink & OuterSink)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423545)

<a id="sym-1423176"></a>

## UE::IoStore::HTTP::FEventLoop::FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 293 · prototype

```
UE::IoStore::HTTP::FEventLoop::FEventLoop(const FEventLoop &)
```

Явное объявление · строки 293–293

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423177"></a>

## UE::IoStore::HTTP::FEventLoop::FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 294 · prototype

```
UE::IoStore::HTTP::FEventLoop::FEventLoop(FEventLoop &&)
```

Явное объявление · строки 294–294

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423178"></a>

## UE::IoStore::HTTP::FEventLoop::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 295 · prototype

```
FEventLoop & UE::IoStore::HTTP::FEventLoop::operator =(const FEventLoop &)
```

Явное объявление · строки 295–295

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423179"></a>

## UE::IoStore::HTTP::FEventLoop::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/Client.h, строка 296 · prototype

```
FEventLoop & UE::IoStore::HTTP::FEventLoop::operator =(FEventLoop &&)
```

Явное объявление · строки 296–296

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423180"></a>

## trace::LaneTrace_New

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 44 · prototype

```
UE_API FLaneTrace * trace::LaneTrace_New(const FLaneTraceSpec & Spec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423392)

<a id="sym-1423181"></a>

## trace::LaneTrace_Delete

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 45 · prototype

```
UE_API void trace::LaneTrace_Delete(FLaneTrace * Lane)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423393)

<a id="sym-1423182"></a>

## trace::LaneTrace_NewScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 46 · prototype

```
UE_API uint32 trace::LaneTrace_NewScope(const FAnsiStringView & Name)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423394)

<a id="sym-1423183"></a>

## trace::LaneTrace_Enter

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 47 · prototype

```
UE_API void trace::LaneTrace_Enter(FLaneTrace * Lane,uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423395)

<a id="sym-1423184"></a>

## trace::LaneTrace_Change

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 48 · prototype

```
UE_API void trace::LaneTrace_Change(FLaneTrace * Lane,uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423396)

<a id="sym-1423185"></a>

## trace::LaneTrace_Leave

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 49 · prototype

```
UE_API void trace::LaneTrace_Leave(FLaneTrace * Lane)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423397)

<a id="sym-1423186"></a>

## trace::LaneTrace_LeaveAll

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 50 · prototype

```
UE_API void trace::LaneTrace_LeaveAll(FLaneTrace * Lane)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423398)

<a id="sym-1423187"></a>

## trace::FLanePostcode::FLanePostcode

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 57 · function

```
trace::FLanePostcode::FLanePostcode(const void * In)
```

AST · строки 57–57

```
57 Инициализирует — : Value(UPTRINT(In))
57 Пустое тело функции.
```

<a id="sym-1423188"></a>

## trace::FLanePostcode::FLanePostcode

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 58 · function

```
trace::FLanePostcode::FLanePostcode(UPTRINT In)
```

AST · строки 58–58

```
58 Инициализирует — : Value(In)
58 Пустое тело функции.
```

<a id="sym-1423189"></a>

## trace::LaneEstate_New

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 63 · prototype

```
UE_API FLaneEstate * trace::LaneEstate_New(const FLaneTraceSpec & Spec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423410)

<a id="sym-1423190"></a>

## trace::LaneEstate_Delete

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 64 · prototype

```
UE_API void trace::LaneEstate_Delete(FLaneEstate * Estate)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423411)

<a id="sym-1423191"></a>

## trace::LaneEstate_Build

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 65 · prototype

```
UE_API FLaneTrace * trace::LaneEstate_Build(FLaneEstate * Estate,FLanePostcode Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423412)

<a id="sym-1423192"></a>

## trace::LaneEstate_Lookup

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 66 · prototype

```
UE_API FLaneTrace * trace::LaneEstate_Lookup(FLaneEstate * Estate,FLanePostcode Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423413)

<a id="sym-1423193"></a>

## trace::LaneEstate_Demolish

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 67 · prototype

```
UE_API void trace::LaneEstate_Demolish(FLaneEstate * Estate,FLanePostcode Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423414)

<a id="sym-1423194"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 80 · prototype

```
trace::FLaneTraceScope::FLaneTraceScope(FLaneTrace * InLane,uint32 Scope)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423202)

<a id="sym-1423195"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 81 · prototype

```
trace::FLaneTraceScope::FLaneTraceScope()
```

Явное объявление · строки 81–81

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423196"></a>

## trace::FLaneTraceScope::~FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 82 · prototype

```
trace::FLaneTraceScope::~FLaneTraceScope()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423203)

<a id="sym-1423197"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 83 · prototype

```
trace::FLaneTraceScope::FLaneTraceScope(FLaneTraceScope && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423204)

<a id="sym-1423198"></a>

## trace::FLaneTraceScope::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 84 · prototype

```
FLaneTraceScope & trace::FLaneTraceScope::operator =(FLaneTraceScope && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423205)

<a id="sym-1423199"></a>

## trace::FLaneTraceScope::Change

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 85 · prototype

```
void trace::FLaneTraceScope::Change(uint32 Scope) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423206)

<a id="sym-1423200"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 88 · prototype

```
trace::FLaneTraceScope::FLaneTraceScope(const FLaneTraceScope &)
```

Явное объявление · строки 88–88

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423201"></a>

## trace::FLaneTraceScope::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 89 · prototype

```
FLaneTraceScope & trace::FLaneTraceScope::operator =(const FLaneTraceScope &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423202"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 94 · function

```
trace::FLaneTraceScope::FLaneTraceScope(FLaneTrace * InLane,uint32 Scope)
```

AST · строки 94–98

```
95 Инициализирует — : Lane(InLane)
97 Вызывает LaneTrace_Enter(Lane, Scope)
```

<a id="sym-1423203"></a>

## trace::FLaneTraceScope::~FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 101 · function

```
trace::FLaneTraceScope::~FLaneTraceScope()
```

AST · строки 101–107

```
103 Если (Lane)
105   Вызывает LaneTrace_Leave(Lane)
```

<a id="sym-1423204"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 110 · function

```
trace::FLaneTraceScope::FLaneTraceScope(FLaneTraceScope && Rhs)
```

Передаёт управление Swap с аргументами Rhs.Lane, Lane. Сам вызов записан как отдельная инструкция.

AST · строки 110–113

```
112 Вызывает Swap(Rhs.Lane, Lane)
```

<a id="sym-1423205"></a>

## trace::FLaneTraceScope::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 116 · function

```
FLaneTraceScope & trace::FLaneTraceScope::operator =(FLaneTraceScope && Rhs)
```

Границы Ctags · строки 116–120

```
118 Вызывает Swap(Rhs.Lane, Lane)
119 Возвращает *this
```

<a id="sym-1423206"></a>

## trace::FLaneTraceScope::Change

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 123 · function

```
void trace::FLaneTraceScope::Change(uint32 Scope) const
```

Передаёт управление LaneTrace_Change с аргументами Lane, Scope. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает LaneTrace_Change(Lane, Scope)
```

<a id="sym-1423207"></a>

## trace::FLaneTraceScope::FLaneTraceScope

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 133 · function

```
trace::FLaneTraceScope::FLaneTraceScope(...)
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-1423208"></a>

## trace::FLaneTraceScope::Change

Source/Runtime/Experimental/IoStore/HttpClient/Internal/IO/Http/LaneTrace.h, строка 134 · function

```
void trace::FLaneTraceScope::Change(uint32) const
```

AST · строки 134–134

```
134 Пустое тело функции.
```

<a id="sym-1423209"></a>

## UE::IoStore::HTTP::FStopwatch::GetInterval

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 14 · prototype

```
uint64 UE::IoStore::HTTP::FStopwatch::GetInterval(uint32 i) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423215)

<a id="sym-1423210"></a>

## UE::IoStore::HTTP::FStopwatch::SendStart

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 15 · function

```
void UE::IoStore::HTTP::FStopwatch::SendStart()
```

Передаёт управление Impl с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 15–15

```
15 Вызывает Impl(0)
```

<a id="sym-1423211"></a>

## UE::IoStore::HTTP::FStopwatch::SendEnd

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 16 · function

```
void UE::IoStore::HTTP::FStopwatch::SendEnd()
```

Передаёт управление Impl с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 16–16

```
16 Вызывает Impl(1)
```

<a id="sym-1423212"></a>

## UE::IoStore::HTTP::FStopwatch::RecvStart

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 17 · function

```
void UE::IoStore::HTTP::FStopwatch::RecvStart()
```

Передаёт управление Impl с аргументами 2. Сам вызов записан как отдельная инструкция.

AST · строки 17–17

```
17 Вызывает Impl(2)
```

<a id="sym-1423213"></a>

## UE::IoStore::HTTP::FStopwatch::RecvEnd

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 18 · function

```
void UE::IoStore::HTTP::FStopwatch::RecvEnd()
```

Передаёт управление Impl с аргументами 3. Сам вызов записан как отдельная инструкция.

AST · строки 18–18

```
18 Вызывает Impl(3)
```

<a id="sym-1423214"></a>

## UE::IoStore::HTTP::FStopwatch::Impl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 21 · prototype

```
void UE::IoStore::HTTP::FStopwatch::Impl(uint32 Index)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423216)

<a id="sym-1423215"></a>

## UE::IoStore::HTTP::FStopwatch::GetInterval

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 27 · function

```
uint64 UE::IoStore::HTTP::FStopwatch::GetInterval(uint32 i) const
```

AST · строки 27–34

```
29 Если (i >= UE_ARRAY_COUNT(Samples) - 1)
31   Возвращает 0
33 Возвращает Samples[i + 1] - Samples[i]
```

<a id="sym-1423216"></a>

## UE::IoStore::HTTP::FStopwatch::Impl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 37 · function

```
void UE::IoStore::HTTP::FStopwatch::Impl(uint32 Index)
```

AST · строки 37–44

```
39 Если (uint64& Out = Samples[Index]; Out == 0)
41   Записывает в Out значение FPlatformTime::Cycles64()
43 Обновляет Counts[Index >> 1] операцией += с !(Index & 1)
```

<a id="sym-1423217"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 51 · prototype

```
void UE::IoStore::HTTP::Trace(const struct FActivity *,ETrace,uint32)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423279)

<a id="sym-1423218"></a>

## UE::IoStore::HTTP::FActivity::FActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 88 · prototype

```
UE::IoStore::HTTP::FActivity::FActivity(const FParams & Params)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423248)

<a id="sym-1423219"></a>

## UE::IoStore::HTTP::FActivity::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 89 · prototype

```
void UE::IoStore::HTTP::FActivity::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423250)

<a id="sym-1423220"></a>

## UE::IoStore::HTTP::FActivity::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 90 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::Tick(FHttpPeer & Peer,int32 * MaxRecvSize=nullptr)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423278)

<a id="sym-1423221"></a>

## UE::IoStore::HTTP::FActivity::SetSink

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 91 · prototype

```
void UE::IoStore::HTTP::FActivity::SetSink(FTicketSink && InSink,UPTRINT Param)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423251)

<a id="sym-1423222"></a>

## UE::IoStore::HTTP::FActivity::SetDestination

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 92 · prototype

```
void UE::IoStore::HTTP::FActivity::SetDestination(FIoBuffer * InDest)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423252)

<a id="sym-1423223"></a>

## UE::IoStore::HTTP::FActivity::CancelTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 93 · prototype

```
bool UE::IoStore::HTTP::FActivity::CancelTransaction(FHttpPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423253)

<a id="sym-1423224"></a>

## UE::IoStore::HTTP::FActivity::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 94 · prototype

```
void UE::IoStore::HTTP::FActivity::Cancel()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423254)

<a id="sym-1423225"></a>

## UE::IoStore::HTTP::FActivity::Done

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 95 · prototype

```
void UE::IoStore::HTTP::FActivity::Done()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423255)

<a id="sym-1423226"></a>

## UE::IoStore::HTTP::FActivity::Fail

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 96 · prototype

```
void UE::IoStore::HTTP::FActivity::Fail(const FOutcome & Outcome)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423256)

<a id="sym-1423227"></a>

## UE::IoStore::HTTP::FActivity::GetStage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 97 · prototype

```
EStage UE::IoStore::HTTP::FActivity::GetStage() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423259)

<a id="sym-1423228"></a>

## UE::IoStore::HTTP::FActivity::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 98 · prototype

```
FTransactId UE::IoStore::HTTP::FActivity::GetTransactId() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423260)

<a id="sym-1423229"></a>

## UE::IoStore::HTTP::FActivity::GetTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 99 · prototype

```
const FTransactRef & UE::IoStore::HTTP::FActivity::GetTransaction() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423261)

<a id="sym-1423230"></a>

## UE::IoStore::HTTP::FActivity::GetMethod

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 100 · prototype

```
FAnsiStringView UE::IoStore::HTTP::FActivity::GetMethod() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423262)

<a id="sym-1423231"></a>

## UE::IoStore::HTTP::FActivity::GetPath

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 101 · prototype

```
FAnsiStringView UE::IoStore::HTTP::FActivity::GetPath() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423263)

<a id="sym-1423232"></a>

## UE::IoStore::HTTP::FActivity::GetHost

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 102 · prototype

```
FHost * UE::IoStore::HTTP::FActivity::GetHost() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423264)

<a id="sym-1423233"></a>

## UE::IoStore::HTTP::FActivity::EnumerateHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 103 · prototype

```
void UE::IoStore::HTTP::FActivity::EnumerateHeaders(FResponse::FHeaderSink HeaderSink) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423265)

<a id="sym-1423234"></a>

## UE::IoStore::HTTP::FActivity::GetSinkParam

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 104 · prototype

```
UPTRINT UE::IoStore::HTTP::FActivity::GetSinkParam() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423266)

<a id="sym-1423235"></a>

## UE::IoStore::HTTP::FActivity::GetContent

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 105 · prototype

```
FIoBuffer & UE::IoStore::HTTP::FActivity::GetContent() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423267)

<a id="sym-1423236"></a>

## UE::IoStore::HTTP::FActivity::GetRemainingKiB

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 106 · prototype

```
uint32 UE::IoStore::HTTP::FActivity::GetRemainingKiB() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423268)

<a id="sym-1423237"></a>

## UE::IoStore::HTTP::FActivity::GetError

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 107 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::GetError() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423269)

<a id="sym-1423238"></a>

## UE::IoStore::HTTP::FActivity::GetStopwatch

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 110 · prototype

```
const FStopwatch & UE::IoStore::HTTP::FActivity::GetStopwatch() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423270)

<a id="sym-1423239"></a>

## UE::IoStore::HTTP::FActivity::CallSink

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 128 · prototype

```
void UE::IoStore::HTTP::FActivity::CallSink()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423258)

<a id="sym-1423240"></a>

## UE::IoStore::HTTP::FActivity::ChangeState

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 129 · prototype

```
void UE::IoStore::HTTP::FActivity::ChangeState(EState InState)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423257)

<a id="sym-1423241"></a>

## UE::IoStore::HTTP::FActivity::Transact

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 130 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::Transact(FHttpPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423271)

<a id="sym-1423242"></a>

## UE::IoStore::HTTP::FActivity::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 131 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::Send(FHttpPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423273)

<a id="sym-1423243"></a>

## UE::IoStore::HTTP::FActivity::RecvMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 132 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::RecvMessage(FHttpPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423274)

<a id="sym-1423244"></a>

## UE::IoStore::HTTP::FActivity::RecvContent

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 133 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::RecvContent(FHttpPeer & Peer,int32 & MaxRecvSize)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423275)

<a id="sym-1423245"></a>

## UE::IoStore::HTTP::FActivity::RecvStream

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 134 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::RecvStream(FHttpPeer & Peer,int32 & MaxRecvSize)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423276)

<a id="sym-1423246"></a>

## UE::IoStore::HTTP::FActivity::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 135 · prototype

```
FOutcome UE::IoStore::HTTP::FActivity::Recv(FHttpPeer & Peer,int32 & MaxRecvSize)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423277)

<a id="sym-1423247"></a>

## UE::IoStore::HTTP::FActivity::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 168 · prototype

```
UE::IoStore::HTTP::FActivity::UE_NONCOPYABLE(FActivity)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423248"></a>

## UE::IoStore::HTTP::FActivity::FActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 172 · function

```
UE::IoStore::HTTP::FActivity::FActivity(const FParams & Params)
```

AST · строки 172–202

```
173 Инициализирует — : bAllowChunked(Params.bAllowChunked) , Host(Params.Host) , Buffer(Params.Buffer, Params.BufferSize)
177 Вызывает check(Host != nullptr)
180 Объявляет — FAnsiStringView Path = Params.Path.IsEmpty() ? "/" : Params.Path;
181 Вызывает check(Path[0] == '/')
183 Объявляет — auto Copy = [this] (FAnsiStringView Value) { uint32 Length = uint32(Value.Len()); char* Ptr = Buffer.Alloc<char>(Length); std::memcpy(Ptr, Value.GetData(), Length); uint32 Ret = uint32(ptrdiff_t(Ptr - Buffer.GetData())); check(Ret <= 255); return uint8(Ret); };
193 Записывает в MethodOffset значение Copy(Params.Method)
194 Записывает в PathOffset значение Copy(Path)
195 Записывает в PathLength значение uint16(Path.Len())
198 Объявляет — uint32 ContentEstKiB = (Params.ContentSizeEst + 1023) >> 10;
199 Объявляет — uint32 Pow2 = FMath::FloorLog2(uint32(ContentEstKiB));
200 Записывает в Pow2 значение FMath::Min(Pow2, 15u)
201 Записывает в LengthScore значение uint8(Pow2)
```

<a id="sym-1423249"></a>

## UE::IoStore::HTTP::FActivity::FActivity::__anonf2d8113f0202

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 184 · function

```
UE::IoStore::HTTP::FActivity::FActivity::__anonf2d8113f0202(FAnsiStringView Value)
```

Лямбда AST · строки 184–191

```
183 Захват лямбды — [this]
185 Объявляет — uint32 Length = uint32(Value.Len());
186 Объявляет — char* Ptr = Buffer.Alloc<char>(Length);
187 Вызывает std::memcpy(Ptr, Value.GetData(), Length)
188 Объявляет — uint32 Ret = uint32(ptrdiff_t(Ptr - Buffer.GetData()));
189 Вызывает check(Ret <= 255)
190 Возвращает uint8(Ret)
```

<a id="sym-1423250"></a>

## UE::IoStore::HTTP::FActivity::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 205 · function

```
void UE::IoStore::HTTP::FActivity::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

AST · строки 205–223

```
207 Вызывает check(State == EState::Build)
209 Вызывает check(HeaderCount < 0xffff)
210 Операция — HeaderCount++
212 Операция — static_assert(alignof(FHeaderRecord) == alignof(uint16));
213 Объявляет — uint32 Count = sizeof(FHeaderRecord) + Key.Len() + Value.Len();
214 Записывает в Count значение (Count + sizeof(uint16) - 1) / sizeof(uint16)
215 Объявляет — auto* Record = (FHeaderRecord*)(Buffer.Alloc<uint16>(Count));
217 Записывает в Record->Key значение int16(Key.Len())
218 Записывает в Record->ValueLength значение int16(Value.Len())
220 Объявляет — char* Cursor = Record->Data;
221 Вызывает std::memcpy(Cursor, Key.GetData(), Key.Len())
222 Вызывает std::memcpy(Cursor + Key.Len(), Value.GetData(), Value.Len())
```

<a id="sym-1423251"></a>

## UE::IoStore::HTTP::FActivity::SetSink

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 226 · function

```
void UE::IoStore::HTTP::FActivity::SetSink(FTicketSink && InSink,UPTRINT Param)
```

AST · строки 226–230

```
228 Записывает в Sink значение MoveTemp(InSink)
229 Записывает в SinkParam значение Param
```

<a id="sym-1423252"></a>

## UE::IoStore::HTTP::FActivity::SetDestination

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 233 · function

```
void UE::IoStore::HTTP::FActivity::SetDestination(FIoBuffer * InDest)
```

Выполняет присваивание Dest из InDest. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 233–236

```
235 Записывает в Dest значение InDest
```

<a id="sym-1423253"></a>

## UE::IoStore::HTTP::FActivity::CancelTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 239 · function

```
bool UE::IoStore::HTTP::FActivity::CancelTransaction(FHttpPeer & Peer)
```

AST · строки 239–248

```
241 Если (TransactId == 0)
243   Возвращает true
246 Объявляет — bool Result = Peer.Cancel(TransactId);
247 Возвращает Result
```

<a id="sym-1423254"></a>

## UE::IoStore::HTTP::FActivity::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 251 · function

```
void UE::IoStore::HTTP::FActivity::Cancel()
```

AST · строки 251–260

```
253 Если (State >= EState::Completed)
255   Завершает вызов без значения
258 Вызывает ChangeState(EState::Cancelled)
259 Вызывает CallSink()
```

<a id="sym-1423255"></a>

## UE::IoStore::HTTP::FActivity::Done

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 263 · function

```
void UE::IoStore::HTTP::FActivity::Done()
```

AST · строки 263–268

```
265 Вызывает ChangeState(EState::RecvDone)
266 Вызывает CallSink()
267 Вызывает ChangeState(EState::Completed)
```

<a id="sym-1423256"></a>

## UE::IoStore::HTTP::FActivity::Fail

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 271 · function

```
void UE::IoStore::HTTP::FActivity::Fail(const FOutcome & Outcome)
```

AST · строки 271–283

```
273 Если (State == EState::Failed)
275   Завершает вызов без значения
278 Операция — static_assert(sizeof(Outcome) == sizeof(Error));
279 Вызывает std::memcpy(&Error, &Outcome, sizeof(Error))
281 Вызывает ChangeState(EState::Failed)
282 Вызывает CallSink()
```

<a id="sym-1423257"></a>

## UE::IoStore::HTTP::FActivity::ChangeState

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 286 · function

```
void UE::IoStore::HTTP::FActivity::ChangeState(EState InState)
```

AST · строки 286–292

```
288 Вызывает Trace(this, ETrace::StateChange, uint32(InState))
290 Вызывает check(State != InState)
291 Записывает в State значение InState
```

<a id="sym-1423258"></a>

## UE::IoStore::HTTP::FActivity::CallSink

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 295 · function

```
void UE::IoStore::HTTP::FActivity::CallSink()
```

AST · строки 295–303

```
297 Объявляет — static uint32 Scope = LaneTrace_NewScope("Iax/Sink");
298 Объявляет — FLaneTrace* Lane = LaneEstate_Lookup(GActivityTraceEstate, this);
299 Объявляет — FLaneTraceScope _(Lane, Scope);
301 Объявляет — FTicketStatus& SinkArg = *(FTicketStatus*)this;
302 Вызывает Sink(SinkArg)
```

<a id="sym-1423259"></a>

## UE::IoStore::HTTP::FActivity::GetStage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 306 · function

```
FActivity::EStage UE::IoStore::HTTP::FActivity::GetStage() const
```

AST · строки 306–322

```
308 Выбор ветви — switch (State)
310   Ветка EState::Build
310     Возвращает EStage::Build
311   Ветка EState::Send
312   Ветка EState::RecvMessage
312     Возвращает EStage::Response
313   Ветка EState::RecvContent
314   Ветка EState::RecvStream
315   Ветка EState::RecvDone
315     Возвращает EStage::Content
316   Ветка EState::Completed
316     Возвращает EStage::Done
317   Ветка EState::Cancelled
317     Возвращает EStage::Cancelled
318   Ветка EState::Failed
318     Возвращает EStage::Failed
319   Ветка default
319     Выходит из ближайшего цикла или switch — break;
321 Возвращает EStage::Failed
```

<a id="sym-1423260"></a>

## UE::IoStore::HTTP::FActivity::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 325 · function

```
FTransactId UE::IoStore::HTTP::FActivity::GetTransactId() const
```

AST · строки 325–329

```
327 Вызывает check(TransactId != 0)
328 Возвращает TransactId
```

<a id="sym-1423261"></a>

## UE::IoStore::HTTP::FActivity::GetTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 332 · function

```
const FTransactRef & UE::IoStore::HTTP::FActivity::GetTransaction() const
```

Границы Ctags · строки 332–337

```
334 Вызывает check(State >= EState::Send && State <= EState::Completed)
335 Вызывает check(Transaction.IsValid())
336 Возвращает Transaction
```

<a id="sym-1423262"></a>

## UE::IoStore::HTTP::FActivity::GetMethod

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 340 · function

```
FAnsiStringView UE::IoStore::HTTP::FActivity::GetMethod() const
```

AST · строки 340–343

```
342 Возвращает { Buffer.GetData() + MethodOffset, PathOffset - MethodOffset }
```

<a id="sym-1423263"></a>

## UE::IoStore::HTTP::FActivity::GetPath

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 346 · function

```
FAnsiStringView UE::IoStore::HTTP::FActivity::GetPath() const
```

AST · строки 346–349

```
348 Возвращает { Buffer.GetData() + PathOffset, PathLength }
```

<a id="sym-1423264"></a>

## UE::IoStore::HTTP::FActivity::GetHost

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 352 · function

```
FHost * UE::IoStore::HTTP::FActivity::GetHost() const
```

AST · строки 352–356

```
354 Вызывает check(State <= EState::RecvMessage)
355 Возвращает Host
```

<a id="sym-1423265"></a>

## UE::IoStore::HTTP::FActivity::EnumerateHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 359 · function

```
void UE::IoStore::HTTP::FActivity::EnumerateHeaders(FResponse::FHeaderSink HeaderSink) const
```

AST · строки 359–373

```
361 Объявляет — UPTRINT RecordAddr = uint32(PathOffset) + uint32(PathLength);
362 Цикл — for (uint32 i = 0, n = HeaderCount; i < n; ++i)
364   Записывает в RecordAddr значение (RecordAddr + alignof(FHeaderRecord) - 1) & ~(alignof(FHeaderRecord) - 1)
365   Объявляет — const auto* Record = (FHeaderRecord*)(Buffer.GetData() + RecordAddr);
367   Объявляет — FAnsiStringView Key(Record->Data, Record->Key);
368   Объявляет — FAnsiStringView Value(Record->Data + Record->Key, Record->ValueLength);
369   Вызывает HeaderSink(Key, Value)
371   Обновляет RecordAddr операцией += с sizeof(FHeaderRecord) + Record->Key + Record->ValueLength
```

<a id="sym-1423266"></a>

## UE::IoStore::HTTP::FActivity::GetSinkParam

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 376 · function

```
UPTRINT UE::IoStore::HTTP::FActivity::GetSinkParam() const
```

AST · строки 376–379

```
378 Возвращает SinkParam
```

<a id="sym-1423267"></a>

## UE::IoStore::HTTP::FActivity::GetContent

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 382 · function

```
FIoBuffer & UE::IoStore::HTTP::FActivity::GetContent() const
```

Границы Ctags · строки 382–386

```
384 Вызывает check(State == EState::RecvContent || State == EState::RecvStream || State == EState::RecvDone)
385 Возвращает *Dest
```

<a id="sym-1423268"></a>

## UE::IoStore::HTTP::FActivity::GetRemainingKiB

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 389 · function

```
uint32 UE::IoStore::HTTP::FActivity::GetRemainingKiB() const
```

AST · строки 389–394

```
391 Если (State <= EState::RecvStream)
391   Возвращает MAX_uint32
392 Если (State > EState::RecvContent)
392   Возвращает 0
393 Возвращает uint32(GetTransaction()->GetRemaining() >> 10)
```

<a id="sym-1423269"></a>

## UE::IoStore::HTTP::FActivity::GetError

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 397 · function

```
FOutcome UE::IoStore::HTTP::FActivity::GetError() const
```

AST · строки 397–403

```
399 Объявляет — FOutcome Outcome = FOutcome::None();
400 Объявляет — void* Ptr = &Outcome;
401 Вызывает std::memcpy(Ptr, &Error, sizeof(Outcome))
402 Возвращает Outcome
```

<a id="sym-1423270"></a>

## UE::IoStore::HTTP::FActivity::GetStopwatch

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 407 · function

```
const FStopwatch & UE::IoStore::HTTP::FActivity::GetStopwatch() const
```

Границы Ctags · строки 407–410

```
409 Возвращает Stopwatch
```

<a id="sym-1423271"></a>

## UE::IoStore::HTTP::FActivity::Transact

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 414 · function

```
FOutcome UE::IoStore::HTTP::FActivity::Transact(FHttpPeer & Peer)
```

AST · строки 414–435

```
416 Записывает в Transaction значение Peer.Transact()
417 Если (!Transaction.IsValid())
419   Возвращает FOutcome::Error("Unable to create a suitable transaction")
422 Объявляет — const FHost* TheHost = GetHost();
423 Объявляет — bool bKeepAlive = TheHost->IsPooled();
425 Вызывает Transaction->Begin(TheHost->GetHostName(), GetMethod(), GetPath())
426 Вызывает EnumerateHeaders([this] (FAnsiStringView Key, FAnsiStringView Value) { Transaction->AddHeader(Key, Value); return true; })
431 Записывает в TransactId значение Transaction->End(bKeepAlive)
433 Вызывает ChangeState(EState::Send)
434 Возвращает FOutcome::Ok()
```

<a id="sym-1423272"></a>

## UE::IoStore::HTTP::FActivity::Transact::__anonf2d8113f0302

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 427 · function

```
UE::IoStore::HTTP::FActivity::Transact::__anonf2d8113f0302(FAnsiStringView Key, FAnsiStringView Value)
```

Лямбда AST · строки 427–430

```
426 Захват лямбды — [this]
428 Вызывает Transaction->AddHeader(Key, Value)
429 Возвращает true
```

<a id="sym-1423273"></a>

## UE::IoStore::HTTP::FActivity::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 438 · function

```
FOutcome UE::IoStore::HTTP::FActivity::Send(FHttpPeer & Peer)
```

AST · строки 438–466

```
440 Ветка препроцессора — #if IAS_HTTP_WITH_PERF
441   Вызывает Stopwatch.SendStart()
444 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::DoSend)
446 Объявляет — FOutcome Outcome = Transaction->TrySendRequest(Peer);
447 Если (Outcome.IsError())
449   Вызывает Fail(Outcome)
450   Возвращает Outcome
453 Если (Outcome.IsWaiting())
455   Возвращает Outcome
458 Вызывает check(Outcome.IsOk())
460 Ветка препроцессора — #if IAS_HTTP_WITH_PERF
461   Вызывает Stopwatch.SendEnd()
464 Вызывает ChangeState(EState::RecvMessage)
465 Возвращает FOutcome::Ok(int32(EStage::Request))
```

<a id="sym-1423274"></a>

## UE::IoStore::HTTP::FActivity::RecvMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 469 · function

```
FOutcome UE::IoStore::HTTP::FActivity::RecvMessage(FHttpPeer & Peer)
```

AST с фрагментами · строки 469–556

```
471 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::DoRecvMessage)
472 Вызывает Trace(this, ETrace::StateChange, uint32(State))
474 Ветка препроцессора — #if IAS_HTTP_WITH_PERF
475   Вызывает Stopwatch.RecvStart()
478 Объявляет — FOutcome Outcome = Transaction->TryRecvResponse(Peer);
479 Если (Outcome.IsError())
481   Вызывает Fail(Outcome)
482   Возвращает Outcome
485 Если (Outcome.IsWaiting())
487   Возвращает Outcome
490 Вызывает check(Outcome.IsOk())
492 Объявляет — bool bChunked = Transaction->IsChunked();
493 Объявляет — int64 ContentLength = Transaction->GetContentLength();
496 Если (bChunked)
498   Если (bAllowChunked == 0)
500     Записывает в Outcome значение FOutcome::Error("Chunked transfer encoding disabled (ERRNOCHUNK)")
501     Вызывает Fail(Outcome)
502     Возвращает Outcome
505 Иначе
505   Если (ContentLength < 0)
507     Записывает в Outcome значение FOutcome::Error("Invalid content length")
508     Вызывает Fail(Outcome)
509     Возвращает Outcome
513 Объявляет — FIoBuffer* PriorDest = Dest;
514 Вызывает CallSink()
517 Объявляет — bool bHasBody = !GetMethod().Equals("HEAD", ESearchCase::IgnoreCase);
518 Обновляет bHasBody операцией &= с ((ContentLength > 0) | int32(Transaction->IsChunked())) == true
519 Если (!bHasBody)
521   Вызывает ChangeState(EState::RecvDone)
522   Возвращает FOutcome::Ok(int32(EStage::Content))
526 Если (Dest == PriorDest)
528   Записывает в Outcome значение FOutcome::Error("User did not provide a destination buffer")
529   Вызывает Fail(Outcome)
530   Возвращает Outcome
534 Если (int32 DestSize = int32(Dest->GetSize()); DestSize == 0)
536   Объявляет — static const uint32 DefaultChunkSize = 4 << 10;
537   Объявляет — uint32 Size = bChunked ? DefaultChunkSize : uint32(ContentLength);
538   Записывает в *Dest значение FIoBuffer(Size)
540 Иначе
540   Если (!bChunked && DestSize < ContentLength)
544     Записывает в bChunked значение true
546   Иначе
546     Если (enum { MinStreamBuf = 256 }; bChunked && DestSize < MinStreamBuf)
548       Записывает в *Dest значение FIoBuffer(MinStreamBuf)
552 Вызывает check(Dest != nullptr)
553 Объявляет — auto NextState = bChunked ? EState::RecvStream : EState::RecvContent;
554 Вызывает ChangeState(NextState)
555 Возвращает FOutcome::Ok(int32(EStage::Response))
```

<a id="sym-1423275"></a>

## UE::IoStore::HTTP::FActivity::RecvContent

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 559 · function

```
FOutcome UE::IoStore::HTTP::FActivity::RecvContent(FHttpPeer & Peer,int32 & MaxRecvSize)
```

AST · строки 559–588

```
561 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::DoRecvContent)
563 Объявляет — int64 Remaining = Transaction->GetRemaining();
565 Объявляет — FMutableMemoryView View = Dest->GetMutableView();
566 Записывает в View значение View.Right(Remaining).Left(MaxRecvSize)
568 Объявляет — FOutcome Outcome = Transaction->TryRecv(View, Peer);
569 Если (Outcome.IsError())
571   Вызывает Fail(Outcome)
572   Возвращает Outcome
575 Обновляет MaxRecvSize операцией -= с Outcome.GetResult()
577 Если (Outcome.IsWaiting())
579   Возвращает Outcome
582 Ветка препроцессора — #if IAS_HTTP_WITH_PERF
583   Вызывает Stopwatch.RecvEnd()
586 Вызывает Done()
587 Возвращает FOutcome::Ok(int32(EStage::Content))
```

<a id="sym-1423276"></a>

## UE::IoStore::HTTP::FActivity::RecvStream

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 591 · function

```
FOutcome UE::IoStore::HTTP::FActivity::RecvStream(FHttpPeer & Peer,int32 & MaxRecvSize)
```

AST · строки 591–637

```
593 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::DoRecvStream)
595 Объявляет — FMutableMemoryView View = Dest->GetMutableView();
596 Записывает в View значение View.Left(MaxRecvSize)
597 Обновляет MaxRecvSize операцией -= с int32(View.GetSize())
599 Объявляет — FOutcome Outcome = Transaction->TryRecv(View, Peer);
600 Если (Outcome.IsError())
602   Вызывает Fail(Outcome)
603   Возвращает Outcome
606 Объявляет — int32 Result = Outcome.GetResult();
608 Если (Result != 0)
612   Объявляет — FIoBuffer& Outer = *Dest;
614   Объявляет — FMemoryView SliceView = Outer.GetView();
615   Записывает в SliceView значение SliceView.Left(Result)
616   Объявляет — FIoBuffer Slice(SliceView, Outer);
618   Вызывает Swap(Outer, Slice)
619   Вызывает CallSink()
620   Вызывает Swap(Outer, Slice)
623 Если (!Outcome.IsOk())
625   Вызывает check(Outcome.IsWaiting())
626   Возвращает Outcome
629 Ветка препроцессора — #if IAS_HTTP_WITH_PERF
630   Вызывает Stopwatch.RecvEnd()
633 Записывает в *Dest значение FIoBuffer()
635 Вызывает Done()
636 Возвращает FOutcome::Ok(int32(EStage::Content))
```

<a id="sym-1423277"></a>

## UE::IoStore::HTTP::FActivity::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 640 · function

```
FOutcome UE::IoStore::HTTP::FActivity::Recv(FHttpPeer & Peer,int32 & MaxRecvSize)
```

AST · строки 640–650

```
642 Вызывает check(State >= EState::RecvMessage && State < EState::RecvDone)
644 Если (State == EState::RecvMessage)
644   Возвращает RecvMessage(Peer)
645 Если (State == EState::RecvContent)
645   Возвращает RecvContent(Peer, MaxRecvSize)
646 Если (State == EState::RecvStream)
646   Возвращает RecvStream(Peer, MaxRecvSize)
648 Вызывает check(false)
649 Возвращает FOutcome::Error("unreachable")
```

<a id="sym-1423278"></a>

## UE::IoStore::HTTP::FActivity::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 653 · function

```
FOutcome UE::IoStore::HTTP::FActivity::Tick(FHttpPeer & Peer,int32 * MaxRecvSize)
```

AST · строки 653–672

```
655 Если (State == EState::Build)
657   Объявляет — FOutcome Outcome = Transact(Peer);
658   Если (!Outcome.IsOk())
660     Возвращает Outcome
664 Если (State == EState::Send)
666   Возвращает Send(Peer)
669 Вызывает check(State > EState::Send && State < EState::RecvDone)
670 Вызывает check(MaxRecvSize != nullptr)
671 Возвращает Recv(Peer, *MaxRecvSize)
```

<a id="sym-1423279"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Activity.inl, строка 677 · function

```
void UE::IoStore::HTTP::Trace(const struct FActivity * Activity,ETrace Action,uint32 Param)
```

AST · строки 677–744

```
679 Если (Action == ETrace::ActivityCreate)
681   Объявляет — static uint32 ActScopes[16] = {};
682   Если (ActScopes[0] == 0)
684     Записывает в ActScopes[0] значение LaneTrace_NewScope("Iax/Activity")
686     Объявляет — TAnsiStringBuilder<32> Builder;
687     Цикл — for (int32 i = 1, n = UE_ARRAY_COUNT(ActScopes); i < n; ++i)
689       Вызывает Builder.Reset()
690       Операция — Builder << "Iax/Activity_"
691       Операция — Builder << (1ull << (i - 1))
692       Записывает в ActScopes[i] значение LaneTrace_NewScope(Builder)
696   Объявляет — FLaneTrace* Lane = LaneEstate_Build(GActivityTraceEstate, Activity);
697   Вызывает LaneTrace_Enter(Lane, ActScopes[Activity->LengthScore])
698   Завершает вызов без значения
701 Если (Action == ETrace::ActivityDestroy)
703   Вызывает LaneEstate_Demolish(GActivityTraceEstate, Activity)
704   Завершает вызов без значения
707 Объявляет — FLaneTrace* Lane = LaneEstate_Lookup(GActivityTraceEstate, Activity);
709 Если (Action == ETrace::StateChange)
711   Объявляет — static constexpr FAnsiStringView StateNames[] = { "Iax/Build", "Iax/WaitForSocket", "Iax/WaitResponse", "Iax/RecvStream", "Iax/RecvContent", "Iax/RecvDone", "Iax/Completed", "Iax/Cancelled", "Iax/Failed", };
722   Операция — static_assert(UE_ARRAY_COUNT(StateNames) == uint32(FActivity::EState::_Num));
723   Объявляет — static uint32 StateScopes[UE_ARRAY_COUNT(StateNames)] = {};
724   Если (StateScopes[0] == 0)
726     Перебор — for (int32 i = 0; FAnsiStringView Name : StateNames)
728       Записывает в StateScopes[i++] значение LaneTrace_NewScope(Name)
732   Объявляет — uint32 Scope = StateScopes[Param];
733   Если (Param == uint32(FActivity::EState::Build))
735     Вызывает LaneTrace_Enter(Lane, Scope)
737   Иначе
739     Вызывает LaneTrace_Change(Lane, Scope)
742   Завершает вызов без значения
```

<a id="sym-1423280"></a>

## UE::IoStore::HTTP::MimeTypeToString

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 11 · function

```
FAnsiStringView UE::IoStore::HTTP::MimeTypeToString(EMimeType MimeType)
```

AST · строки 11–24

```
13 Выбор ветви — switch (MimeType)
15   Ветка EMimeType::Text
15     Возвращает "text/html"
16   Ветка EMimeType::Binary
16     Возвращает "application/octet-stream"
17   Ветка EMimeType::Json
17     Возвращает "application/json"
18   Ветка EMimeType::Xml
18     Возвращает "application/xml"
19   Ветка EMimeType::CbObject
19     Возвращает "application/x-ue-cb"
20   Ветка EMimeType::CbPackage
20     Возвращает "application/x-ue-pkg"
21   Ветка EMimeType::CompressedBuffer
21     Возвращает "application/x-ue-comp"
23 Возвращает {}
```

<a id="sym-1423281"></a>

## UE::IoStore::HTTP::FRequest::FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 27 · function

```
UE::IoStore::HTTP::FRequest::FRequest(FRequest && Rhs)
```

Передаёт управление Swap с аргументами Ptr, Rhs.Ptr. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Swap(Ptr, Rhs.Ptr)
```

<a id="sym-1423282"></a>

## UE::IoStore::HTTP::FRequest::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 33 · function

```
FRequest & UE::IoStore::HTTP::FRequest::operator =(FRequest && Rhs)
```

Границы Ctags · строки 33–37

```
35 Вызывает Swap(Ptr, Rhs.Ptr)
36 Возвращает *this
```

<a id="sym-1423283"></a>

## UE::IoStore::HTTP::FRequest::~FRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 40 · function

```
UE::IoStore::HTTP::FRequest::~FRequest()
```

AST · строки 40–48

```
42 Если (Ptr == nullptr)
44   Завершает вызов без значения
47 Вызывает FActivityNode::Destroy(Ptr)
```

<a id="sym-1423284"></a>

## UE::IoStore::HTTP::FRequest::Accept

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 51 · function

```
void UE::IoStore::HTTP::FRequest::Accept(EMimeType MimeType)
```

AST · строки 51–55

```
53 Объявляет — FAnsiStringView AsString = MimeTypeToString(MimeType);
54 Вызывает Accept(AsString)
```

<a id="sym-1423285"></a>

## UE::IoStore::HTTP::FRequest::Accept

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 58 · function

```
void UE::IoStore::HTTP::FRequest::Accept(FAnsiStringView MimeType)
```

AST · строки 58–64

```
60 Если (!MimeType.IsEmpty())
62   Вызывает Header("Accept", MimeType)
```

<a id="sym-1423286"></a>

## UE::IoStore::HTTP::FRequest::Header

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 67 · function

```
void UE::IoStore::HTTP::FRequest::Header(FAnsiStringView Key,FAnsiStringView Value)
```

Передаёт управление Ptr->AddHeader с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Ptr->AddHeader(Key, Value)
```

<a id="sym-1423287"></a>

## UE::IoStore::HTTP::FResponse::GetStatus

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 77 · function

```
EStatusCodeClass UE::IoStore::HTTP::FResponse::GetStatus() const
```

AST · строки 77–86

```
79 Объявляет — uint32 Code = GetStatusCode();
80 Если (Code <= 199)
80   Возвращает EStatusCodeClass::Informational
81 Если (Code <= 299)
81   Возвращает EStatusCodeClass::Successful
82 Если (Code <= 399)
82   Возвращает EStatusCodeClass::Redirection
83 Если (Code <= 499)
83   Возвращает EStatusCodeClass::ClientError
84 Если (Code <= 599)
84   Возвращает EStatusCodeClass::ServerError
85 Возвращает EStatusCodeClass::Unknown
```

<a id="sym-1423288"></a>

## UE::IoStore::HTTP::FResponse::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 89 · function

```
uint32 UE::IoStore::HTTP::FResponse::GetStatusCode() const
```

AST · строки 89–93

```
91 Объявляет — const auto* Activity = (const FActivity*)this;
92 Возвращает Activity->GetTransaction()->GetStatusCode()
```

<a id="sym-1423289"></a>

## UE::IoStore::HTTP::FResponse::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 96 · function

```
FAnsiStringView UE::IoStore::HTTP::FResponse::GetStatusMessage() const
```

AST · строки 96–100

```
98 Объявляет — const auto* Activity = (const FActivity*)this;
99 Возвращает Activity->GetTransaction()->GetStatusMessage()
```

<a id="sym-1423290"></a>

## UE::IoStore::HTTP::FResponse::GetContentStatus

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 103 · function

```
EContentStatus UE::IoStore::HTTP::FResponse::GetContentStatus() const
```

AST · строки 103–111

```
105 Выбор ветви — switch (GetContentLength())
107   Ветка -1
107     Возвращает EContentStatus::UnknownSize
108   Ветка 0
108     Возвращает EContentStatus::NoContent
109   Ветка default
109     Возвращает EContentStatus::KnownSize
```

<a id="sym-1423291"></a>

## UE::IoStore::HTTP::FResponse::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 114 · function

```
int64 UE::IoStore::HTTP::FResponse::GetContentLength() const
```

AST · строки 114–118

```
116 Объявляет — const auto* Activity = (const FActivity*)this;
117 Возвращает Activity->GetTransaction()->GetContentLength()
```

<a id="sym-1423292"></a>

## UE::IoStore::HTTP::FResponse::GetContentType

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 121 · function

```
EMimeType UE::IoStore::HTTP::FResponse::GetContentType() const
```

AST · строки 121–135

```
123 Объявляет — FAnsiStringView Value;
124 Вызывает GetContentType(Value)
126 Если (Value == "text/html")
126   Возвращает EMimeType::Text
127 Если (Value == "application/octet-stream")
127   Возвращает EMimeType::Binary
128 Если (Value == "application/json")
128   Возвращает EMimeType::Json
129 Если (Value == "application/xml")
129   Возвращает EMimeType::Xml
130 Если (Value == "application/x-ue-cb")
130   Возвращает EMimeType::CbObject
131 Если (Value == "application/x-ue-pkg")
131   Возвращает EMimeType::CbPackage
132 Если (Value == "application/x-ue-comp")
132   Возвращает EMimeType::CompressedBuffer
134 Возвращает EMimeType::Unknown
```

<a id="sym-1423293"></a>

## UE::IoStore::HTTP::FResponse::GetContentType

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 138 · function

```
void UE::IoStore::HTTP::FResponse::GetContentType(FAnsiStringView & Out) const
```

AST · строки 138–146

```
140 Записывает в Out значение GetHeader("Content-Type")
142 Если (int32 SemiColon; Out.FindChar(';', SemiColon))
144   Записывает в Out значение Out.Left(SemiColon).TrimEnd()
```

<a id="sym-1423294"></a>

## UE::IoStore::HTTP::FResponse::GetHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 149 · function

```
FAnsiStringView UE::IoStore::HTTP::FResponse::GetHeader(FAnsiStringView Name) const
```

AST · строки 149–163

```
151 Объявляет — FAnsiStringView Result;
152 Вызывает ReadHeaders([&Result, Name] (FAnsiStringView Candidate, FAnsiStringView Value) { if (Candidate != Name) { return true; } Result = Value; return false; })
162 Возвращает Result
```

<a id="sym-1423295"></a>

## UE::IoStore::HTTP::FResponse::GetHeader::__anon7fb0d60c0102

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 153 · function

```
UE::IoStore::HTTP::FResponse::GetHeader::__anon7fb0d60c0102(FAnsiStringView Candidate, FAnsiStringView Value)
```

Лямбда AST · строки 153–161

```
152 Захват лямбды — [&Result, Name]
154 Если (Candidate != Name)
156   Возвращает true
159 Записывает в Result значение Value
160 Возвращает false
```

<a id="sym-1423296"></a>

## UE::IoStore::HTTP::FResponse::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 166 · function

```
void UE::IoStore::HTTP::FResponse::ReadHeaders(FHeaderSink Sink) const
```

AST · строки 166–170

```
168 Объявляет — const auto* Activity = (const FActivity*)this;
169 Вызывает Activity->GetTransaction()->ReadHeaders(Sink)
```

<a id="sym-1423297"></a>

## UE::IoStore::HTTP::FResponse::SetDestination

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 173 · function

```
void UE::IoStore::HTTP::FResponse::SetDestination(FIoBuffer * Buffer)
```

AST · строки 173–177

```
175 Объявляет — auto* Activity = (FActivity*)this;
176 Вызывает Activity->SetDestination(Buffer)
```

<a id="sym-1423298"></a>

## UE::IoStore::HTTP::FTicketStatus::GetId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 184 · function

```
FTicketStatus::EId UE::IoStore::HTTP::FTicketStatus::GetId() const
```

AST · строки 184–196

```
186 Объявляет — const auto* Activity = (FActivity*)this;
187 Выбор ветви — switch (Activity->GetStage())
189   Ветка FActivity::EStage::Response
189     Возвращает EId::Response
190   Ветка FActivity::EStage::Content
190     Возвращает EId::Content
191   Ветка FActivity::EStage::Cancelled
191     Возвращает EId::Cancelled
192   Ветка FActivity::EStage::Failed
192     Возвращает EId::Error
193   Ветка default
193     Выходит из ближайшего цикла или switch — break;
195 Возвращает EId::Error
```

<a id="sym-1423299"></a>

## UE::IoStore::HTTP::FTicketStatus::GetParam

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 199 · function

```
UPTRINT UE::IoStore::HTTP::FTicketStatus::GetParam() const
```

AST · строки 199–203

```
201 Объявляет — const auto* Activity = (FActivity*)this;
202 Возвращает Activity->GetSinkParam()
```

<a id="sym-1423300"></a>

## UE::IoStore::HTTP::FTicketStatus::GetTicket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 206 · function

```
FTicket UE::IoStore::HTTP::FTicketStatus::GetTicket() const
```

AST · строки 206–210

```
208 Объявляет — const auto* Activity = (FActivityNode*)this;
209 Возвращает 1ull << Activity->Slot
```

<a id="sym-1423301"></a>

## UE::IoStore::HTTP::FTicketStatus::GetIndex

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 213 · function

```
uint32 UE::IoStore::HTTP::FTicketStatus::GetIndex() const
```

AST · строки 213–217

```
215 Объявляет — const auto* Activity = (FActivityNode*)this;
216 Возвращает Activity->Slot
```

<a id="sym-1423302"></a>

## UE::IoStore::HTTP::FTicketStatus::IsComplete

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 220 · function

```
bool UE::IoStore::HTTP::FTicketStatus::IsComplete() const
```

AST · строки 220–242

```
222 Объявляет — EId Id = GetId();
223 Если (Id == EId::Response)
226   Возвращает GetResponse().GetContentStatus() == EContentStatus::NoContent
229 Если (Id == EId::Content)
231   Объявляет — const auto* Activity = (FActivity*)this;
236   Объявляет — int64 ContentLength = Activity->GetTransaction()->GetContentLength();
237   Записывает в ContentLength значение FMath::Max(ContentLength, 0ll)
238   Возвращает GetContent().GetSize() == ContentLength
241 Возвращает true
```

<a id="sym-1423303"></a>

## UE::IoStore::HTTP::FTicketStatus::GetResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 245 · function

```
FResponse & UE::IoStore::HTTP::FTicketStatus::GetResponse() const
```

Границы Ctags · строки 245–250

```
247 Вызывает check(GetId() < EId::Content)
248 Объявляет — const auto* Activity = (FActivity*)this;
249 Возвращает *(FResponse*)Activity
```

<a id="sym-1423304"></a>

## UE::IoStore::HTTP::FTicketStatus::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 253 · function

```
uint32 UE::IoStore::HTTP::FTicketStatus::GetContentLength() const
```

AST · строки 253–258

```
255 Вызывает check(GetId() <= EId::Content)
256 Объявляет — const auto* Activity = (FActivity*)this;
257 Возвращает uint32(Activity->GetTransaction()->GetContentLength())
```

<a id="sym-1423305"></a>

## UE::IoStore::HTTP::FTicketStatus::GetPerf

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 261 · function

```
const FTicketPerf & UE::IoStore::HTTP::FTicketStatus::GetPerf() const
```

Границы Ctags · строки 261–266

```
263 Вызывает check(GetId() == EId::Content)
264 Объявляет — const auto* Activity = (FActivity*)this;
265 Возвращает *(FTicketPerf*)Activity
```

<a id="sym-1423306"></a>

## UE::IoStore::HTTP::FTicketStatus::GetContent

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 269 · function

```
const FIoBuffer & UE::IoStore::HTTP::FTicketStatus::GetContent() const
```

Границы Ctags · строки 269–274

```
271 Вызывает check(GetId() == EId::Content)
272 Объявляет — const auto* Activity = (FActivity*)this;
273 Возвращает Activity->GetContent()
```

<a id="sym-1423307"></a>

## UE::IoStore::HTTP::FTicketStatus::GetError

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 277 · function

```
FTicketStatus::FError UE::IoStore::HTTP::FTicketStatus::GetError() const
```

AST · строки 277–283

```
279 Вызывает check(GetId() == EId::Error)
280 Объявляет — const auto* Activity = (FActivity*)this;
281 Объявляет — FOutcome Error = Activity->GetError();
282 Возвращает { Error.GetMessage().GetData(), uint32(Error.GetErrorCode()) }
```

<a id="sym-1423308"></a>

## UE::IoStore::HTTP::FTicketPerf::GetSample

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 292 · function

```
FTicketPerf::FSample UE::IoStore::HTTP::FTicketPerf::GetSample() const
```

Внешние ветви препроцессора по исходному тексту

```
#if IAS_HTTP_WITH_PERF
```

AST · строки 292–320

```
294 Объявляет — const auto& Activity = *(FActivity*)this;
296 Объявляет — static uint64 Freq;
297 Если (Freq == 0)
299   Записывает в Freq значение uint64(1.0 / FPlatformTime::GetSecondsPerCycle64())
302 Объявляет — auto Clamp = [] (auto Value) { return uint16(FMath::Min(uint32(Value), 0xffffu)); };
303 Объявляет — auto ToMs = [&] (uint64 Value) { return Clamp((Value * 1000ull) / Freq); };
305 Объявляет — const FStopwatch& Stopwatch = Activity.GetStopwatch();
306 Объявляет — FSample Sample = { ToMs(Stopwatch.GetInterval(0)), ToMs(Stopwatch.GetInterval(1)), ToMs(Stopwatch.GetInterval(2)), };
312 Объявляет — uint32 Bps = ~0u;
313 Если (Sample.RecvMs)
315   Записывает в Bps значение uint32((Activity.GetTransaction()->GetContentLength() * 1000ull) / Sample.RecvMs)
317 Записывает в Sample.RecvKiBps значение Clamp(Bps >> 10)
319 Возвращает Sample
```

<a id="sym-1423309"></a>

## UE::IoStore::HTTP::FTicketPerf::GetSample::__anon7fb0d60c0202

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 302 · function

```
UE::IoStore::HTTP::FTicketPerf::GetSample::__anon7fb0d60c0202(auto Value)
```

Лямбда AST · строки 302–302

```
302 Захват лямбды — []
302 Возвращает uint16(FMath::Min(uint32(Value), 0xffffu))
```

<a id="sym-1423310"></a>

## UE::IoStore::HTTP::FTicketPerf::GetSample::__anon7fb0d60c0302

Source/Runtime/Experimental/IoStore/HttpClient/Private/Api.inl, строка 303 · function

```
UE::IoStore::HTTP::FTicketPerf::GetSample::__anon7fb0d60c0302(uint64 Value)
```

Лямбда AST · строки 303–303

```
303 Захват лямбды — [&]
303 Возвращает Clamp((Value * 1000ull) / Freq)
```

<a id="sym-1423311"></a>

## UE::IoStore::HTTP::FHost::FHost

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 26 · prototype

```
UE::IoStore::HTTP::FHost::FHost(const FParams & Params)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423325)

<a id="sym-1423312"></a>

## UE::IoStore::HTTP::FHost::SetBufferSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 27 · prototype

```
void UE::IoStore::HTTP::FHost::SetBufferSize(EDirection Dir,int32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423326)

<a id="sym-1423313"></a>

## UE::IoStore::HTTP::FHost::GetBufferSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 28 · prototype

```
int32 UE::IoStore::HTTP::FHost::GetBufferSize(EDirection Dir) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423327)

<a id="sym-1423314"></a>

## UE::IoStore::HTTP::FHost::Connect

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 29 · prototype

```
FOutcome UE::IoStore::HTTP::FHost::Connect(FSocket & Socket)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423330)

<a id="sym-1423315"></a>

## UE::IoStore::HTTP::FHost::IsResolved

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 30 · prototype

```
int32 UE::IoStore::HTTP::FHost::IsResolved() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423329)

<a id="sym-1423316"></a>

## UE::IoStore::HTTP::FHost::ResolveHostName

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 31 · prototype

```
FOutcome UE::IoStore::HTTP::FHost::ResolveHostName()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423328)

<a id="sym-1423317"></a>

## UE::IoStore::HTTP::FHost::GetVerifyCert

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 32 · function

```
FCertRootsRef UE::IoStore::HTTP::FHost::GetVerifyCert() const
```

AST · строки 32–32

```
32 Возвращает VerifyCert
```

<a id="sym-1423318"></a>

## UE::IoStore::HTTP::FHost::GetMaxConnections

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 33 · function

```
uint32 UE::IoStore::HTTP::FHost::GetMaxConnections() const
```

AST · строки 33–33

```
33 Возвращает MaxConnections
```

<a id="sym-1423319"></a>

## UE::IoStore::HTTP::FHost::GetMaxInflight

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 34 · function

```
uint32 UE::IoStore::HTTP::FHost::GetMaxInflight() const
```

AST · строки 34–34

```
34 Возвращает MaxInflight
```

<a id="sym-1423320"></a>

## UE::IoStore::HTTP::FHost::GetHttpVersion

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 35 · function

```
EHttpVersion UE::IoStore::HTTP::FHost::GetHttpVersion() const
```

AST · строки 35–35

```
35 Возвращает HttpVersion
```

<a id="sym-1423321"></a>

## UE::IoStore::HTTP::FHost::IsPooled

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 36 · function

```
bool UE::IoStore::HTTP::FHost::IsPooled() const
```

AST · строки 36–36

```
36 Возвращает bPooled
```

<a id="sym-1423322"></a>

## UE::IoStore::HTTP::FHost::GetIpAddress

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 37 · function

```
uint32 UE::IoStore::HTTP::FHost::GetIpAddress() const
```

Возвращает результат индексирования IpAddresses значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа IpAddresses.

AST · строки 37–37

```
37 Возвращает IpAddresses[0]
```

<a id="sym-1423323"></a>

## UE::IoStore::HTTP::FHost::GetHostName

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 38 · function

```
FAnsiStringView UE::IoStore::HTTP::FHost::GetHostName() const
```

AST · строки 38–38

```
38 Возвращает HostName
```

<a id="sym-1423324"></a>

## UE::IoStore::HTTP::FHost::GetPort

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 39 · function

```
uint32 UE::IoStore::HTTP::FHost::GetPort() const
```

AST · строки 39–39

```
39 Возвращает Port
```

<a id="sym-1423325"></a>

## UE::IoStore::HTTP::FHost::FHost

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 55 · function

```
UE::IoStore::HTTP::FHost::FHost(const FParams & Params)
```

AST · строки 55–70

```
56 Инициализирует — : VerifyCert(Params.VerifyCert) , HostName(Params.HostName) , Port(uint16(Params.Port)) , MaxConnections(uint8(Params.MaxConnections)) , MaxInflight(Params.MaxInflight) , HttpVersion(Params.HttpVersion) , bPooled(Params.bPooled)
64 Вызывает check(MaxConnections && MaxConnections == Params.MaxConnections)
66 Если (Port == 0)
68   Записывает в Port значение (VerifyCert == ECertRootsRefType::None) ? 80 : 443
```

<a id="sym-1423326"></a>

## UE::IoStore::HTTP::FHost::SetBufferSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 73 · function

```
void UE::IoStore::HTTP::FHost::SetBufferSize(EDirection Dir,int32 Size)
```

AST · строки 73–76

```
75 Записывает в (Dir == EDirection::Send ? SendBufKb : RecvBufKb) значение uint16(Size >> 10)
```

<a id="sym-1423327"></a>

## UE::IoStore::HTTP::FHost::GetBufferSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 79 · function

```
int32 UE::IoStore::HTTP::FHost::GetBufferSize(EDirection Dir) const
```

AST · строки 79–82

```
81 Возвращает int32((Dir == EDirection::Send) ? SendBufKb : RecvBufKb) << 10
```

<a id="sym-1423328"></a>

## UE::IoStore::HTTP::FHost::ResolveHostName

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 85 · function

```
FOutcome UE::IoStore::HTTP::FHost::ResolveHostName()
```

AST с фрагментами · строки 85–141

```
89 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::PoolResolve)
91 Записывает в IpAddresses[0] значение 1
93 Объявляет — addrinfo* Info = nullptr;
94 Операция — ON_SCOPE_EXIT { if (Info != nullptr) Socket_FreeAddrInfo(Info); }
96 Объявляет — addrinfo Hints = {};
97 Записывает в Hints.ai_family значение AF_INET
98 Записывает в Hints.ai_socktype значение SOCK_STREAM
99 Записывает в Hints.ai_protocol значение IPPROTO_TCP
100 Объявляет — auto Result = Socket_GetAddrInfo(HostName, nullptr, &Hints, &Info);
101 Если (uint32(Result) || Info == nullptr)
103   Возвращает FOutcome::Error("Error encountered resolving")
106 Если (Info->ai_family != AF_INET)
108   Возвращает FOutcome::Error("Unexpected address family during resolve")
111 Объявляет — uint32 AddressCount = 0;
112 Цикл — for (const addrinfo* Cursor = Info; Cursor != nullptr; Cursor = Cursor->ai_next)
114   Объявляет — const auto* AddrInet = (sockaddr_in*)(Cursor->ai_addr);
115   Если (AddrInet->sin_family != AF_INET)
117     Переходит к следующей итерации — continue;
120   Объявляет — uint32 IpAddress = 0;
121   Вызывает memcpy(&IpAddress, &(AddrInet->sin_addr), sizeof(uint32))
123   Если (IpAddress == 0)
125     Выходит из ближайшего цикла или switch — break;
128   Записывает в IpAddresses[AddressCount] значение Socket_HtoNl(IpAddress)
129   Если (++AddressCount >= UE_ARRAY_COUNT(IpAddresses))
131     Выходит из ближайшего цикла или switch — break;
135 Если (AddressCount > 0)
137   Возвращает FOutcome::Ok(AddressCount)
140 Возвращает FOutcome::Error("Unable to resolve host")
```

<a id="sym-1423329"></a>

## UE::IoStore::HTTP::FHost::IsResolved

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 144 · function

```
int32 UE::IoStore::HTTP::FHost::IsResolved() const
```

AST · строки 144–152

```
146 Выбор ветви — switch (IpAddresses[0])
148   Ветка 0
148     Возвращает 0
149   Ветка 1
149     Возвращает -1
150   Ветка default
150     Возвращает 1
```

<a id="sym-1423330"></a>

## UE::IoStore::HTTP::FHost::Connect

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 155 · function

```
FOutcome UE::IoStore::HTTP::FHost::Connect(FSocket & Socket)
```

AST · строки 155–211

```
157 Вызывает check(Socket.IsValid())
159 Объявляет — FOutcome Outcome = FOutcome::None();
161 Если (IsResolved() <= 0)
163   Если (Outcome = ResolveHostName(); Outcome.IsError())
165     Возвращает Outcome
169 Вызывает check(IsResolved() > 0)
171 Объявляет — uint32 IpAddress = GetIpAddress();
174 Записывает в Outcome значение MaybeConnectSocks(Socket, IpAddress, Port)
175 Если (Outcome.IsError())
177   Возвращает Outcome
179 Вызывает check(Outcome.IsOk())
180 Объявляет — bool bSocksConnected = (Outcome.GetResult() == 1);
183 Если (!Socket.SetBlocking(false))
185   Возвращает FOutcome::Error("Unable to set socket non-blocking")
188 Если (int32 OptValue = GetBufferSize(FHost::EDirection::Send); OptValue >= 0)
190   Вызывает Socket.SetSendBufSize(OptValue)
193 Если (int32 OptValue = GetBufferSize(FHost::EDirection::Recv); OptValue >= 0)
195   Вызывает Socket.SetRecvBufSize(OptValue)
199 Если (bSocksConnected)
201   Возвращает FOutcome::Ok()
205 Если (Outcome = Socket.Connect(IpAddress, Port); Outcome.IsError())
207   Возвращает Outcome
210 Возвращает Outcome
```

<a id="sym-1423331"></a>

## UE::IoStore::HTTP::FConnectionPool::FParams::SetHostFromUrl

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 216 · function

```
int32 UE::IoStore::HTTP::FConnectionPool::FParams::SetHostFromUrl(FAnsiStringView Url)
```

Границы Ctags · строки 216–239

```
218 Объявляет — FUrlOffsets Offsets;
219 Если (ParseUrl(Url, Offsets) < 0)
221   Возвращает -1
224 Записывает в HostName значение Offsets.HostName.Get(Url)
226 Записывает в VerifyCert значение FCertRoots::NoTls()
227 Если (Offsets.SchemeLength == 5)
229   Записывает в VerifyCert значение FCertRoots::Default()
232 Если (Offsets.Port)
234   Объявляет — FAnsiStringView PortView = Offsets.Port.Get(Url);
235   Записывает в Port значение uint16(CrudeToInt(PortView))
238 Возвращает Offsets.Path
```

<a id="sym-1423332"></a>

## UE::IoStore::HTTP::FConnectionPool::FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 242 · function

```
UE::IoStore::HTTP::FConnectionPool::FConnectionPool(const FParams & Params)
```

AST · строки 242–272

```
244 Вызывает check(Params.ConnectionCount - 1u <= 63u)
245 Вызывает check(Params.Port <= 0xffffu)
246 Вызывает check(Params.HttpVersion != EHttpVersion::Two || Params.ConnectionCount == 1)
249 Объявляет — uint32 HostNameLen = Params.HostName.Len();
250 Объявляет — uint32 AllocSize = sizeof(FHost) + (HostNameLen + 1);
251 Объявляет — auto* Internal = (FHost*)FMemory::Malloc(AllocSize, alignof(FHost));
254 Объявляет — char* HostDest = (char*)(Internal + 1);
255 Вызывает memcpy(HostDest, Params.HostName.GetData(), HostNameLen)
256 Записывает в HostDest[HostNameLen] значение '\0'
259 Операция — new (Internal) FHost({ .HostName = HostDest, .Port = Params.Port, .MaxConnections = Params.ConnectionCount, .bPooled = true, .MaxInflight = Params.MaxInflight, .HttpVersion = Params.HttpVersion, .VerifyCert = Params.VerifyCert, })
268 Вызывает Internal->SetBufferSize(FHost::EDirection::Send, Params.SendBufSize)
269 Вызывает Internal->SetBufferSize(FHost::EDirection::Recv, Params.RecvBufSize)
271 Записывает в Ptr значение Internal
```

<a id="sym-1423333"></a>

## UE::IoStore::HTTP::FConnectionPool::~FConnectionPool

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 275 · function

```
UE::IoStore::HTTP::FConnectionPool::~FConnectionPool()
```

AST · строки 275–281

```
277 Если (Ptr != nullptr)
279   Вызывает FMemory::Free(Ptr)
```

<a id="sym-1423334"></a>

## UE::IoStore::HTTP::FConnectionPool::Resolve

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 284 · function

```
bool UE::IoStore::HTTP::FConnectionPool::Resolve()
```

AST · строки 284–287

```
286 Возвращает Ptr->ResolveHostName().IsOk()
```

<a id="sym-1423335"></a>

## UE::IoStore::HTTP::FConnectionPool::GetIps

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 290 · function

```
uint32 UE::IoStore::HTTP::FConnectionPool::GetIps(uint32 * Out,uint32 Count) const
```

AST · строки 290–305

```
292 Если (Ptr == nullptr)
294   Возвращает 0
297 Объявляет — uint32 IpAddress = Ptr->GetIpAddress();
298 Если (IpAddress == 0)
300   Возвращает 0
303 Записывает в *Out значение IpAddress
304 Возвращает 1
```

<a id="sym-1423336"></a>

## UE::IoStore::HTTP::FConnectionPool::Describe

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 308 · function

```
void UE::IoStore::HTTP::FConnectionPool::Describe(FAnsiStringBuilderBase & OutString) const
```

AST · строки 308–331

```
310 Если (Ptr == nullptr)
312   Завершает вызов без значения
315 Объявляет — const FAnsiStringView HostName = Ptr->GetHostName();
316 Вызывает OutString.Appendf("%.*s", HostName.Len(), HostName.GetData())
317 Если (!!Ptr->IsResolved())
319   Объявляет — const auto IpAddress = Ptr->GetIpAddress();
320   Вызывает OutString.Appendf(" (%u.%u.%u.%u)", (IpAddress >> 24) & 0xff, (IpAddress >> 16) & 0xff, (IpAddress >> 8) & 0xff, IpAddress & 0xff )
327 Иначе
329   Вызывает OutString.Append(" (unresolved)")
```

<a id="sym-1423337"></a>

## UE::IoStore::HTTP::FConnectionPool::IsValidHostUrl

Source/Runtime/Experimental/IoStore/HttpClient/Private/ConnectionPool.inl, строка 334 · function

```
bool UE::IoStore::HTTP::FConnectionPool::IsValidHostUrl(FAnsiStringView Url)
```

AST · строки 334–338

```
336 Объявляет — FUrlOffsets Tmp;
337 Возвращает ParseUrl(Url, Tmp) >= 0
```

<a id="sym-1423338"></a>

## FCriticalSection::Lock

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 24 · function

```
void FCriticalSection::Lock()
```

Передаёт управление Inner.lock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 24–24

```
24 Вызывает Inner.lock()
```

<a id="sym-1423339"></a>

## FCriticalSection::Unlock

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 25 · function

```
void FCriticalSection::Unlock()
```

Передаёт управление Inner.unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–25

```
25 Вызывает Inner.unlock()
```

<a id="sym-1423340"></a>

## FScopeLock::FScopeLock

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 31 · function

```
FScopeLock::FScopeLock(FCriticalSection * Lock)
```

AST · строки 31–31

```
31 Инициализирует — : Inner(Lock->Inner)
31 Пустое тело функции.
```

<a id="sym-1423341"></a>

## trace::LaneTraceDetail::UE_TRACE_EVENT_FIELD

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 46 · function

```
$Trace,ThreadInfo,NoSync|Important trace::LaneTraceDetail::UE_TRACE_EVENT_FIELD(uint32,ThreadId)
```

Границы Ctags · строки 46–86

```
67 Объявляет — int32 Length = 1;
69 Обновляет Length операцией += с (Value >= (1 << 7))
70 Обновляет Length операцией += с (Value >= (1 << 14))
71 Обновляет Length операцией += с (Value >= (1 << 21))
74 Объявляет — int32 Ret = Value;
75 Записывает в Ret значение (Ret & 0x0000'3fff) | ((Ret & 0x0fff'c000) << 2)
76 Записывает в Ret значение (Ret & 0x007f'007f) | ((Ret & 0x3f80'3f80) << 1)
79 Объявляет — int32 Continuations = 0x0080'8080;
80 Обновляет Continuations операцией >>= с (sizeof(Value) - Length) * 8
81 Обновляет Ret операцией |= с Continuations
83 Вызывает ::memcpy(Out, &Ret, sizeof(Value))
85 Возвращает Length
```

<a id="sym-1423342"></a>

## trace::LaneTraceDetail::Encode64_7bit

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 89 · function

```
int32 trace::LaneTraceDetail::Encode64_7bit(int64 Value,void * __restrict Out)
```

AST · строки 89–115

```
92 Объявляет — uint32 Length = 1;
93 Обновляет Length операцией += с (Value >= (1ll << 7))
94 Обновляет Length операцией += с (Value >= (1ll << 14))
95 Обновляет Length операцией += с (Value >= (1ll << 21))
96 Обновляет Length операцией += с (Value >= (1ll << 28))
97 Обновляет Length операцией += с (Value >= (1ll << 35))
98 Обновляет Length операцией += с (Value >= (1ll << 42))
99 Обновляет Length операцией += с (Value >= (1ll << 49))
102 Объявляет — int64 Ret = Value;
103 Записывает в Ret значение (Ret & 0x0000'0000'0fff'ffffull) | ((Ret & 0x00ff'ffff'f000'0000ull) << 4)
104 Записывает в Ret значение (Ret & 0x0000'3fff'0000'3fffull) | ((Ret & 0x0fff'c000'0fff'c000ull) << 2)
105 Записывает в Ret значение (Ret & 0x007f'007f'007f'007full) | ((Ret & 0x3f80'3f80'3f80'3f80ull) << 1)
108 Объявляет — int64 Continuations = 0x0080'8080'8080'8080ull;
109 Обновляет Continuations операцией >>= с (sizeof(Value) - Length) * 8
110 Обновляет Ret операцией |= с Continuations
112 Вызывает ::memcpy(Out, &Ret, sizeof(Value))
114 Возвращает Length
```

<a id="sym-1423343"></a>

## trace::LaneTraceDetail::TimeGetTimestamp

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 118 · function

```
uint64 trace::LaneTraceDetail::TimeGetTimestamp()
```

AST · строки 118–125

```
120 Ветка препроцессора — #if UE_LANETRACE_ENABLED != 2
121   Возвращает FPlatformTime::Cycles64()
122   Ветка препроцессора — #else
123     Возвращает trace::detail::TimeGetTimestamp()
```

<a id="sym-1423344"></a>

## trace::LaneTraceDetail::FScopeBuffer::FScopeBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 133 · prototype

```
trace::LaneTraceDetail::FScopeBuffer::FScopeBuffer(UE::Trace::FChannel & InChannel)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423351)

<a id="sym-1423345"></a>

## trace::LaneTraceDetail::FScopeBuffer::SetThreadId

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 134 · prototype

```
void trace::LaneTraceDetail::FScopeBuffer::SetThreadId(uint32 Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423352)

<a id="sym-1423346"></a>

## trace::LaneTraceDetail::FScopeBuffer::IsInScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 135 · prototype

```
bool trace::LaneTraceDetail::FScopeBuffer::IsInScope() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423353)

<a id="sym-1423347"></a>

## trace::LaneTraceDetail::FScopeBuffer::GetDepth

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 136 · prototype

```
uint32 trace::LaneTraceDetail::FScopeBuffer::GetDepth() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423354)

<a id="sym-1423348"></a>

## trace::LaneTraceDetail::FScopeBuffer::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 137 · prototype

```
void trace::LaneTraceDetail::FScopeBuffer::Flush(bool Force=false)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423355)

<a id="sym-1423349"></a>

## trace::LaneTraceDetail::FScopeBuffer::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 138 · prototype

```
void trace::LaneTraceDetail::FScopeBuffer::Enter(uint64 Timestamp,uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423356)

<a id="sym-1423350"></a>

## trace::LaneTraceDetail::FScopeBuffer::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 139 · prototype

```
void trace::LaneTraceDetail::FScopeBuffer::Leave(uint64 Timestamp)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423357)

<a id="sym-1423351"></a>

## trace::LaneTraceDetail::FScopeBuffer::FScopeBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 160 · function

```
trace::LaneTraceDetail::FScopeBuffer::FScopeBuffer(UE::Trace::FChannel & InChannel)
```

AST · строки 160–163

```
161 Инициализирует — : Channel(InChannel)
162 Пустое тело функции.
```

<a id="sym-1423352"></a>

## trace::LaneTraceDetail::FScopeBuffer::SetThreadId

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 166 · function

```
void trace::LaneTraceDetail::FScopeBuffer::SetThreadId(uint32 Value)
```

Выполняет присваивание ThreadIdOverride из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 166–169

```
168 Записывает в ThreadIdOverride значение Value
```

<a id="sym-1423353"></a>

## trace::LaneTraceDetail::FScopeBuffer::IsInScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 172 · function

```
bool trace::LaneTraceDetail::FScopeBuffer::IsInScope() const
```

AST · строки 172–175

```
174 Возвращает GetDepth() > 0
```

<a id="sym-1423354"></a>

## trace::LaneTraceDetail::FScopeBuffer::GetDepth

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 178 · function

```
uint32 trace::LaneTraceDetail::FScopeBuffer::GetDepth() const
```

AST · строки 178–181

```
180 Возвращает Depth
```

<a id="sym-1423355"></a>

## trace::LaneTraceDetail::FScopeBuffer::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 184 · function

```
void trace::LaneTraceDetail::FScopeBuffer::Flush(bool Force)
```

AST с фрагментами · строки 184–219

```
186 Если (Cursor == Buffer)
188   Завершает вызов без значения
191 Если (Depth > 0 && !Force && (Cursor <= (Buffer + BufferSize - Overflow)))
193   Завершает вызов без значения
196 Если (TraceEventBatchVer == 1)
198   Операция — UE_TRACE_LOG(CpuProfiler, EventBatch, Channel) << EventBatch.ThreadId(uint16(ThreadIdOverride)) << EventBatch.Data(Buffer, uint32(ptrdiff_t(Cursor - Buffer)))
202 Ветка препроцессора — #if LANETRACE_USE_V2_EVENTS
203   Операция — else { UE_TRACE_LOG(CpuProfiler, EventBatchV2, Channel) << EventBatchV2.ThreadId(uint16(ThreadIdOverride)) << EventBatchV2.Data(Buffer, uint32(ptrdiff_t(Cursor - Buffer)))
211   Записывает в PrevTimestamp значение 0
212   Фрагмент с неоднозначным синтаксисом — }
215 Записывает в LastTimestamp значение 0
216 Записывает в PrevTimestamp значение 0
218 Записывает в Cursor значение Buffer
```

<a id="sym-1423356"></a>

## trace::LaneTraceDetail::FScopeBuffer::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 222 · function

```
void trace::LaneTraceDetail::FScopeBuffer::Enter(uint64 Timestamp,uint32 ScopeId)
```

AST · строки 222–232

```
224 Вызывает check(Timestamp >= LastTimestamp)
225 Записывает в LastTimestamp значение Timestamp
227 Обновляет PrevTimestamp операцией += с (Timestamp -= PrevTimestamp)
228 Операция — enum { Shift = (TraceEventBatchVer == 1) ? 1 : 2 }
229 Обновляет Cursor операцией += с Encode64_7bit((Timestamp << Shift) | EnterLsb, Cursor)
230 Обновляет Cursor операцией += с Encode32_7bit(ScopeId, Cursor)
231 Операция — Depth++
```

<a id="sym-1423357"></a>

## trace::LaneTraceDetail::FScopeBuffer::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 235 · function

```
void trace::LaneTraceDetail::FScopeBuffer::Leave(uint64 Timestamp)
```

AST · строки 235–249

```
237 Вызывает check(Timestamp >= LastTimestamp)
238 Записывает в LastTimestamp значение Timestamp
240 Если (Depth == 0)
242   Завершает вызов без значения
245 Обновляет PrevTimestamp операцией += с (Timestamp -= PrevTimestamp)
246 Операция — enum { Shift = (TraceEventBatchVer == 1) ? 1 : 2 }
247 Обновляет Cursor операцией += с Encode64_7bit((Timestamp << Shift) | LeaveLsb, Cursor)
248 Операция — Depth--
```

<a id="sym-1423358"></a>

## trace::LaneTraceDetail::FLoctight::FScope::FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 258 · prototype

```
trace::LaneTraceDetail::FLoctight::FScope::FScope()
```

Явное объявление · строки 258–258

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423359"></a>

## trace::LaneTraceDetail::FLoctight::FScope::~FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 259 · prototype

```
trace::LaneTraceDetail::FLoctight::FScope::~FScope()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423365)

<a id="sym-1423360"></a>

## trace::LaneTraceDetail::FLoctight::FScope::FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 260 · prototype

```
trace::LaneTraceDetail::FLoctight::FScope::FScope(FScope && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423366)

<a id="sym-1423361"></a>

## trace::LaneTraceDetail::FLoctight::FScope::FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 261 · prototype

```
trace::LaneTraceDetail::FLoctight::FScope::FScope(const FScope &)
```

Явное объявление · строки 261–261

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423362"></a>

## trace::LaneTraceDetail::FLoctight::FScope::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 262 · prototype

```
FScope & trace::LaneTraceDetail::FLoctight::FScope::operator =(const FScope &)
```

Явное объявление · строки 262–262

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423363"></a>

## trace::LaneTraceDetail::FLoctight::FScope::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 263 · prototype

```
FScope & trace::LaneTraceDetail::FLoctight::FScope::operator =(FScope &&)
```

Явное объявление · строки 263–263

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423364"></a>

## trace::LaneTraceDetail::FLoctight::Scope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 266 · prototype

```
FScope trace::LaneTraceDetail::FLoctight::Scope() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423367)

<a id="sym-1423365"></a>

## trace::LaneTraceDetail::FLoctight::FScope::~FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 271 · function

```
trace::LaneTraceDetail::FLoctight::FScope::~FScope()
```

Границы Ctags · строки 271–277

```
273 Если (Outer)
275   Вызывает Outer->Unlock()
```

<a id="sym-1423366"></a>

## trace::LaneTraceDetail::FLoctight::FScope::FScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 280 · function

```
trace::LaneTraceDetail::FLoctight::FScope::FScope(FScope && Rhs)
```

Передаёт управление Swap с аргументами Outer, Rhs.Outer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 280–283

```
282 Вызывает Swap(Outer, Rhs.Outer)
```

<a id="sym-1423367"></a>

## trace::LaneTraceDetail::FLoctight::Scope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 286 · function

```
FLoctight::FScope trace::LaneTraceDetail::FLoctight::Scope() const
```

AST · строки 286–292

```
288 Вызывает Loch.Lock()
289 Объявляет — FScope Ret;
290 Записывает в Ret.Outer значение &Loch
291 Возвращает Ret
```

<a id="sym-1423368"></a>

## trace::LaneTraceDetail::FScopeBufferTs::SetThreadId

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 302 · prototype

```
void trace::LaneTraceDetail::FScopeBufferTs::SetThreadId(uint32 Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423373)

<a id="sym-1423369"></a>

## trace::LaneTraceDetail::FScopeBufferTs::IsInScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 303 · prototype

```
bool trace::LaneTraceDetail::FScopeBufferTs::IsInScope() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423374)

<a id="sym-1423370"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 304 · prototype

```
void trace::LaneTraceDetail::FScopeBufferTs::Flush(bool Force=false)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423375)

<a id="sym-1423371"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 305 · prototype

```
void trace::LaneTraceDetail::FScopeBufferTs::Enter(uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423376)

<a id="sym-1423372"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 306 · prototype

```
void trace::LaneTraceDetail::FScopeBufferTs::Leave()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423377)

<a id="sym-1423373"></a>

## trace::LaneTraceDetail::FScopeBufferTs::SetThreadId

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 310 · function

```
void trace::LaneTraceDetail::FScopeBufferTs::SetThreadId(uint32 Value)
```

AST · строки 310–314

```
312 Объявляет — FScope _ = Scope();
313 Вызывает FScopeBuffer::SetThreadId(Value)
```

<a id="sym-1423374"></a>

## trace::LaneTraceDetail::FScopeBufferTs::IsInScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 317 · function

```
bool trace::LaneTraceDetail::FScopeBufferTs::IsInScope() const
```

AST · строки 317–321

```
319 Объявляет — FScope _ = Scope();
320 Возвращает FScopeBuffer::IsInScope()
```

<a id="sym-1423375"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 324 · function

```
void trace::LaneTraceDetail::FScopeBufferTs::Flush(bool Force)
```

AST · строки 324–328

```
326 Объявляет — FScope _ = Scope();
327 Вызывает FScopeBuffer::Flush(Force)
```

<a id="sym-1423376"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 331 · function

```
void trace::LaneTraceDetail::FScopeBufferTs::Enter(uint32 ScopeId)
```

AST · строки 331–336

```
333 Объявляет — uint64 Timestamp = TimeGetTimestamp();
334 Объявляет — FScope _ = Scope();
335 Вызывает FScopeBuffer::Enter(Timestamp, ScopeId)
```

<a id="sym-1423377"></a>

## trace::LaneTraceDetail::FScopeBufferTs::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 339 · function

```
void trace::LaneTraceDetail::FScopeBufferTs::Leave()
```

AST · строки 339–344

```
341 Объявляет — uint64 Timestamp = TimeGetTimestamp();
342 Объявляет — FScope _ = Scope();
343 Вызывает FScopeBuffer::Leave(Timestamp)
```

<a id="sym-1423378"></a>

## trace::LaneTraceDetail::FLane::FLane

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 352 · prototype

```
trace::LaneTraceDetail::FLane::FLane(const FLaneTraceSpec & Spec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423385)

<a id="sym-1423379"></a>

## trace::LaneTraceDetail::FLane::~FLane

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 353 · prototype

```
trace::LaneTraceDetail::FLane::~FLane()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423386)

<a id="sym-1423380"></a>

## trace::LaneTraceDetail::FLane::NewScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 354 · prototype

```
uint32 trace::LaneTraceDetail::FLane::NewScope(const FAnsiStringView & Name)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423387)

<a id="sym-1423381"></a>

## trace::LaneTraceDetail::FLane::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 355 · prototype

```
void trace::LaneTraceDetail::FLane::Enter(uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423388)

<a id="sym-1423382"></a>

## trace::LaneTraceDetail::FLane::Change

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 356 · prototype

```
void trace::LaneTraceDetail::FLane::Change(uint32 ScopeId)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423389)

<a id="sym-1423383"></a>

## trace::LaneTraceDetail::FLane::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 357 · prototype

```
void trace::LaneTraceDetail::FLane::Leave()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423390)

<a id="sym-1423384"></a>

## trace::LaneTraceDetail::FLane::LeaveAll

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 358 · prototype

```
void trace::LaneTraceDetail::FLane::LeaveAll()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423391)

<a id="sym-1423385"></a>

## trace::LaneTraceDetail::FLane::FLane

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 365 · function

```
trace::LaneTraceDetail::FLane::FLane(const FLaneTraceSpec & Spec)
```

AST · строки 365–379

```
366 Инициализирует — : Buffer(*(UE::Trace::FChannel*)(Spec.Channel))
368 Объявляет — static uint32 volatile NextId = 0;
369 Объявляет — uint32 Id = UE::Trace::Private::AtomicAddRelaxed(&NextId, 1u) + 1;
370 Обновляет Id операцией += с 2 << 10
372 Объявляет — uint32 NameSize = uint32(Spec.Name.Len());
373 Операция — UE_TRACE_LOG($Trace, ThreadInfo, true, NameSize) << ThreadInfo.ThreadId(Id) << ThreadInfo.SortHint(Spec.Weight) << ThreadInfo.Name(Spec.Name.GetData(), NameSize)
378 Вызывает Buffer.SetThreadId(Id)
```

<a id="sym-1423386"></a>

## trace::LaneTraceDetail::FLane::~FLane

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 382 · function

```
trace::LaneTraceDetail::FLane::~FLane()
```

Передаёт управление Buffer.Flush с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает Buffer.Flush(true)
```

<a id="sym-1423387"></a>

## trace::LaneTraceDetail::FLane::NewScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 388 · function

```
uint32 trace::LaneTraceDetail::FLane::NewScope(const FAnsiStringView & Name)
```

AST · строки 388–395

```
390 Ветка препроцессора — #if UE_LANETRACE_ENABLED != 2
391   Возвращает FCpuProfilerTrace::OutputEventType(Name.GetData(), "", 0u)
392   Ветка препроцессора — #else
393     Возвращает uint32(ScopeNew(Name))
```

<a id="sym-1423388"></a>

## trace::LaneTraceDetail::FLane::Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 398 · function

```
void trace::LaneTraceDetail::FLane::Enter(uint32 ScopeId)
```

AST · строки 398–403

```
400 Объявляет — uint64 Timestamp = TimeGetTimestamp();
401 Вызывает Buffer.Enter(Timestamp, ScopeId)
402 Вызывает Buffer.Flush(false)
```

<a id="sym-1423389"></a>

## trace::LaneTraceDetail::FLane::Change

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 406 · function

```
void trace::LaneTraceDetail::FLane::Change(uint32 ScopeId)
```

AST · строки 406–412

```
408 Объявляет — uint64 Timestamp = TimeGetTimestamp();
409 Вызывает Buffer.Leave(Timestamp)
410 Вызывает Buffer.Enter(Timestamp, ScopeId)
411 Вызывает Buffer.Flush(false)
```

<a id="sym-1423390"></a>

## trace::LaneTraceDetail::FLane::Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 415 · function

```
void trace::LaneTraceDetail::FLane::Leave()
```

AST · строки 415–420

```
417 Объявляет — uint64 Timestamp = TimeGetTimestamp();
418 Вызывает Buffer.Leave(Timestamp)
419 Вызывает Buffer.Flush(false)
```

<a id="sym-1423391"></a>

## trace::LaneTraceDetail::FLane::LeaveAll

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 423 · function

```
void trace::LaneTraceDetail::FLane::LeaveAll()
```

AST · строки 423–431

```
425 Объявляет — uint64 Timestamp = TimeGetTimestamp();
426 Цикл с условием — while (Buffer.IsInScope())
428   Вызывает Buffer.Leave(Timestamp)
430 Вызывает Buffer.Flush(true)
```

<a id="sym-1423392"></a>

## trace::LaneTrace_New

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 445 · function

```
FLaneTrace * trace::LaneTrace_New(const FLaneTraceSpec & Spec)
```

AST · строки 445–448

```
447 Возвращает new FLaneTrace(Spec)
```

<a id="sym-1423393"></a>

## trace::LaneTrace_Delete

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 451 · function

```
void trace::LaneTrace_Delete(FLaneTrace * Lane)
```

AST · строки 451–454

```
453 Операция — delete Lane
```

<a id="sym-1423394"></a>

## trace::LaneTrace_NewScope

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 457 · function

```
uint32 trace::LaneTrace_NewScope(const FAnsiStringView & Name)
```

Возвращает результат FLaneTrace::NewScope с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 457–460

```
459 Возвращает FLaneTrace::NewScope(Name)
```

<a id="sym-1423395"></a>

## trace::LaneTrace_Enter

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 463 · function

```
void trace::LaneTrace_Enter(FLaneTrace * Lane,uint32 ScopeId)
```

Передаёт управление Lane->Enter с аргументами ScopeId. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает Lane->Enter(ScopeId)
```

<a id="sym-1423396"></a>

## trace::LaneTrace_Change

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 469 · function

```
void trace::LaneTrace_Change(FLaneTrace * Lane,uint32 ScopeId)
```

Передаёт управление Lane->Change с аргументами ScopeId. Сам вызов записан как отдельная инструкция.

AST · строки 469–472

```
471 Вызывает Lane->Change(ScopeId)
```

<a id="sym-1423397"></a>

## trace::LaneTrace_Leave

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 475 · function

```
void trace::LaneTrace_Leave(FLaneTrace * Lane)
```

Передаёт управление Lane->Leave без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 475–478

```
477 Вызывает Lane->Leave()
```

<a id="sym-1423398"></a>

## trace::LaneTrace_LeaveAll

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 481 · function

```
void trace::LaneTrace_LeaveAll(FLaneTrace * Lane)
```

Передаёт управление Lane->LeaveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 481–484

```
483 Вызывает Lane->LeaveAll()
```

<a id="sym-1423399"></a>

## trace::LaneTraceDetail::FEstate::FEstate

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 495 · prototype

```
trace::LaneTraceDetail::FEstate::FEstate(const FLaneTraceSpec & Spec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423404)

<a id="sym-1423400"></a>

## trace::LaneTraceDetail::FEstate::~FEstate

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 496 · prototype

```
trace::LaneTraceDetail::FEstate::~FEstate()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423405)

<a id="sym-1423401"></a>

## trace::LaneTraceDetail::FEstate::Build

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 497 · prototype

```
FLaneTrace * trace::LaneTraceDetail::FEstate::Build(UPTRINT Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423406)

<a id="sym-1423402"></a>

## trace::LaneTraceDetail::FEstate::Lookup

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 498 · prototype

```
FLaneTrace * trace::LaneTraceDetail::FEstate::Lookup(UPTRINT Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423408)

<a id="sym-1423403"></a>

## trace::LaneTraceDetail::FEstate::Demolish

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 499 · prototype

```
void trace::LaneTraceDetail::FEstate::Demolish(UPTRINT Postcode)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423409)

<a id="sym-1423404"></a>

## trace::LaneTraceDetail::FEstate::FEstate

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 516 · function

```
trace::LaneTraceDetail::FEstate::FEstate(const FLaneTraceSpec & InSpec)
```

AST · строки 516–520

```
517 Инициализирует — : LaneSpec(InSpec)
519 Вызывает Directory.SetNumZeroed(GROWTH_SIZE)
```

<a id="sym-1423405"></a>

## trace::LaneTraceDetail::FEstate::~FEstate

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 523 · function

```
trace::LaneTraceDetail::FEstate::~FEstate()
```

AST · строки 523–532

```
525 Перебор — for (FEntry& Entry : Directory)
527   Если (Entry.Lane != nullptr)
529     Вызывает LaneTrace_Delete(Entry.Lane)
```

<a id="sym-1423406"></a>

## trace::LaneTraceDetail::FEstate::Build

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 535 · function

```
FLaneTrace * trace::LaneTraceDetail::FEstate::Build(UPTRINT Postcode)
```

AST · строки 535–561

```
537 Объявляет — auto UseEstate = [this] (UPTRINT Postcode, FEntry& Entry) { Entry.Postcode = Postcode; if (Entry.Lane == nullptr) { Entry.Lane = LaneTrace_New(LaneSpec); } return Entry.Lane; };
548 Объявляет — FScopeLock _(&Lock);
550 Перебор — for (FEntry& Entry : Directory)
552   Если (Entry.Postcode == 0)
554     Возвращает UseEstate(Postcode, Entry)
558 Объявляет — int32 NextSize = Directory.Num() + GROWTH_SIZE;
559 Вызывает Directory.SetNum(NextSize)
560 Возвращает UseEstate(Postcode, Directory[NextSize - GROWTH_SIZE])
```

<a id="sym-1423407"></a>

## trace::LaneTraceDetail::FEstate::Build::__anon145a98010502

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 538 · function

```
trace::LaneTraceDetail::FEstate::Build::__anon145a98010502(UPTRINT Postcode, FEntry& Entry)
```

Лямбда AST · строки 538–546

```
537 Захват лямбды — [this]
539 Записывает в Entry.Postcode значение Postcode
540 Если (Entry.Lane == nullptr)
542   Записывает в Entry.Lane значение LaneTrace_New(LaneSpec)
545 Возвращает Entry.Lane
```

<a id="sym-1423408"></a>

## trace::LaneTraceDetail::FEstate::Lookup

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 564 · function

```
FLaneTrace * trace::LaneTraceDetail::FEstate::Lookup(UPTRINT Postcode)
```

AST · строки 564–578

```
566 Объявляет — FScopeLock _(&Lock);
568 Перебор — for (const FEntry& Entry : Directory)
570   Если (Entry.Postcode == Postcode)
572     Возвращает Entry.Lane
576 Вызывает checkf(false, TEXT("Invalid/unknown postcode given, unable to find estate: %llx"), Postcode)
577 Возвращает nullptr
```

<a id="sym-1423409"></a>

## trace::LaneTraceDetail::FEstate::Demolish

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 581 · function

```
void trace::LaneTraceDetail::FEstate::Demolish(UPTRINT Postcode)
```

AST · строки 581–596

```
583 Объявляет — FScopeLock _(&Lock);
585 Перебор — for (FEntry& Entry : Directory)
587   Если (Entry.Postcode == Postcode)
589     Вызывает LaneTrace_LeaveAll(Entry.Lane)
590     Записывает в Entry.Postcode значение 0
591     Завершает вызов без значения
595 Вызывает checkf(false, TEXT("Invalid/unknown postcode given, unable to demolish estate: %llx"), Postcode)
```

<a id="sym-1423410"></a>

## trace::LaneEstate_New

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 611 · function

```
FLaneEstate * trace::LaneEstate_New(const FLaneTraceSpec & Spec)
```

AST · строки 611–614

```
613 Возвращает new FLaneEstate(Spec)
```

<a id="sym-1423411"></a>

## trace::LaneEstate_Delete

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 617 · function

```
void trace::LaneEstate_Delete(FLaneEstate * Estate)
```

AST · строки 617–620

```
619 Операция — delete Estate
```

<a id="sym-1423412"></a>

## trace::LaneEstate_Build

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 623 · function

```
FLaneTrace * trace::LaneEstate_Build(FLaneEstate * Estate,FLanePostcode Postcode)
```

Возвращает результат Estate->Build с аргументами Postcode.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 623–626

```
625 Возвращает Estate->Build(Postcode.Value)
```

<a id="sym-1423413"></a>

## trace::LaneEstate_Lookup

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 629 · function

```
FLaneTrace * trace::LaneEstate_Lookup(FLaneEstate * Estate,FLanePostcode Postcode)
```

Возвращает результат Estate->Lookup с аргументами Postcode.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–632

```
631 Возвращает Estate->Lookup(Postcode.Value)
```

<a id="sym-1423414"></a>

## trace::LaneEstate_Demolish

Source/Runtime/Experimental/IoStore/HttpClient/Private/LaneTrace.cpp, строка 635 · function

```
void trace::LaneEstate_Demolish(FLaneEstate * Estate,FLanePostcode Postcode)
```

Возвращает результат Estate->Demolish с аргументами Postcode.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 635–638

```
637 Возвращает Estate->Demolish(Postcode.Value)
```

<a id="sym-1423415"></a>

## UE::IoStore::HTTP::FRecvStats::FRecvStats

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 22 · prototype

```
UE::IoStore::HTTP::FRecvStats::FRecvStats()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423416"></a>

## UE::IoStore::HTTP::FRecvStats::Update

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 23 · prototype

```
void UE::IoStore::HTTP::FRecvStats::Update(uint32 NowMs,uint32 RecvSizeKiB,uint32 TtfbMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423421)

<a id="sym-1423417"></a>

## UE::IoStore::HTTP::FRecvStats::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 24 · prototype

```
void UE::IoStore::HTTP::FRecvStats::Flush()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423424)

<a id="sym-1423418"></a>

## UE::IoStore::HTTP::FRecvStats::Sample

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 25 · prototype

```
void UE::IoStore::HTTP::FRecvStats::Sample(uint32 NowMs,FLoopPerf & Out) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423425)

<a id="sym-1423419"></a>

## UE::IoStore::HTTP::FRecvStats::UpdateRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 43 · prototype

```
void UE::IoStore::HTTP::FRecvStats::UpdateRecv(uint32 NowMs,uint32 RecvSizeKiB)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423422)

<a id="sym-1423420"></a>

## UE::IoStore::HTTP::FRecvStats::UpdateTtfb

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 44 · prototype

```
void UE::IoStore::HTTP::FRecvStats::UpdateTtfb(uint32 TtfbMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423423)

<a id="sym-1423421"></a>

## UE::IoStore::HTTP::FRecvStats::Update

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 54 · function

```
void UE::IoStore::HTTP::FRecvStats::Update(uint32 NowMs,uint32 RecvSizeKiB,uint32 TtfbMs)
```

AST · строки 54–58

```
56 Вызывает UpdateRecv(NowMs, RecvSizeKiB)
57 Вызывает UpdateTtfb(TtfbMs)
```

<a id="sym-1423422"></a>

## UE::IoStore::HTTP::FRecvStats::UpdateRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 61 · function

```
void UE::IoStore::HTTP::FRecvStats::UpdateRecv(uint32 NowMs,uint32 RecvSizeKiB)
```

AST · строки 61–109

```
63 Если (RecvSizeKiB == 0)
65   Завершает вызов без значения
68 Вызывает TotalRecvKiB.fetch_add(RecvSizeKiB, std::memory_order_relaxed)
71 Объявляет — uint32 NowQuantMs = NowMs - (NowMs % BucketMs);
73 Объявляет — uint32 DeltaMs = NowQuantMs - LastMs;
74 Записывает в LastMs значение NowQuantMs
76 Обновляет Accumulator.TimeMs операцией += с DeltaMs
77 Если (Accumulator.TimeMs < BucketMs)
79   Обновляет Accumulator.RecvKiB операцией += с RecvSizeKiB
80   Завершает вызов без значения
83 Объявляет — uint32 RecvKiB = Accumulator.RecvKiB;
84 Объявляет — uint32 TimeMs = NowQuantMs - DeltaMs;
85 Если (Accumulator.TimeMs > BucketMs)
87   Записывает в Accumulator значение { .RecvKiB = RecvSizeKiB, .TimeMs = 0, }
92 Иначе
94   Объявляет — uint32 Partial = ((NowMs - NowQuantMs) * RecvSizeKiB) / BucketMs;
96   Операция — RecvKiB += RecvSizeKiB - Partial, Accumulator = { .RecvKiB = Partial, .TimeMs = BucketMs - Accumulator.TimeMs, }
101   Записывает в TimeMs значение NowQuantMs - Accumulator.TimeMs
104 Объявляет — uint64 Value = (uint64(TimeMs) << 32u) + RecvKiB;
106 Обновляет Cursor операцией += с 1
107 Объявляет — uint32 Index = (Cursor - 1) % UE_ARRAY_COUNT(Buckets);
108 Вызывает Buckets[Index].Value.store(Value, std::memory_order_release)
```

<a id="sym-1423423"></a>

## UE::IoStore::HTTP::FRecvStats::UpdateTtfb

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 112 · function

```
void UE::IoStore::HTTP::FRecvStats::UpdateTtfb(uint32 TtfbMs)
```

AST · строки 112–122

```
114 Если (TtfbMs == 0)
116   Завершает вызов без значения
119 Объявляет — uint64 Current = TtfbSamples.load(std::memory_order_relaxed);
120 Записывает в Current значение (Current << 8ull) | uint64(TtfbMs & 0xff)
121 Вызывает TtfbSamples.store(Current, std::memory_order_relaxed)
```

<a id="sym-1423424"></a>

## UE::IoStore::HTTP::FRecvStats::Flush

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 125 · function

```
void UE::IoStore::HTTP::FRecvStats::Flush()
```

AST · строки 125–135

```
127 Если (Accumulator.RecvKiB == 0)
129   Завершает вызов без значения
132 Объявляет — uint64 Value = (uint64(LastMs) << 32u) + Accumulator.RecvKiB;
133 Объявляет — uint32 Index = Cursor % UE_ARRAY_COUNT(Buckets);
134 Вызывает Buckets[Index].Value.store(Value, std::memory_order_release)
```

<a id="sym-1423425"></a>

## UE::IoStore::HTTP::FRecvStats::Sample

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 138 · function

```
void UE::IoStore::HTTP::FRecvStats::Sample(uint32 NowMs,FLoopPerf & Out) const
```

AST · строки 138–192

```
140 Операция — static_assert((BucketMs * UE_ARRAY_COUNT(Buckets)) / 1000 == UE_ARRAY_COUNT(Out.RecvKiBps));
142 Объявляет — uint32 NowQuantMs = NowMs - (NowMs % BucketMs);
144 Операция — union FData { FBucket::FData Data; uint64 Value; }
151 Объявляет — FData Datas[UE_ARRAY_COUNT(Buckets)];
152 Цикл — for (uint32 i = UE_ARRAY_COUNT(Buckets); i--;)
154   Записывает в Datas[i].Value значение Buckets[i].Value.load(std::memory_order_acquire)
158 Объявляет — int32 Index = -1;
159 Перебор — for (uint32 i = 0, PrevMs = 0u; const FData& Data : Datas)
161   Если (uint32 TimeMs = Data.Data.TimeMs; TimeMs >= PrevMs)
163     Записывает в Index значение int32(i)
164     Записывает в PrevMs значение TimeMs
166   Операция — ++i
170 Цикл — for (uint32 i = 0, n = UE_ARRAY_COUNT(Out.RecvKiBps), TimeMs = NowQuantMs; i < n; ++i)
172   Объявляет — const FBucket::FData& Data = Datas[Index].Data;
174   Обновляет TimeMs операцией -= с BucketMs
175   Если (TimeMs > Data.TimeMs)
177     Записывает в Out.RecvKiBps[i] значение 0
178     Переходит к следующей итерации — continue;
181   Объявляет — uint32 Value = Data.RecvKiB;
182   Записывает в Value значение (Value > 0xffff) ? 0xffff : Value
183   Записывает в Out.RecvKiBps[i] значение uint16(Value)
185   Записывает в Index значение (Index - 1) % UE_ARRAY_COUNT(Buckets)
188 Записывает в Out.RecvKiB значение TotalRecvKiB.load(std::memory_order_relaxed)
191 Записывает в Out.TtfbSamples значение TtfbSamples.load(std::memory_order_relaxed)
```

<a id="sym-1423426"></a>

## UE::IoStore::HTTP::FLoopPerf::GetTotalRecvKiB

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 197 · function

```
uint32 UE::IoStore::HTTP::FLoopPerf::GetTotalRecvKiB() const
```

AST · строки 197–200

```
199 Возвращает RecvKiB
```

<a id="sym-1423427"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBpsCount

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 203 · function

```
uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBpsCount() const
```

Возвращает результат UE_ARRAY_COUNT с аргументами RecvKiBps. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает UE_ARRAY_COUNT(RecvKiBps)
```

<a id="sym-1423428"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 209 · function

```
uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps(uint32 Index) const
```

AST · строки 209–213

```
211 Вызывает check(Index < GetRecvKiBpsCount())
212 Возвращает RecvKiBps[Index]
```

<a id="sym-1423429"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 216 · function

```
void UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps(uint32 (& Out)[RecvBucketCount]) const
```

AST · строки 216–225

```
218 Операция — static_assert(UE_ARRAY_COUNT(Out) == UE_ARRAY_COUNT(RecvKiBps));
220 Перебор — for (uint32 i = 0; uint32& Item : Out)
222   Записывает в Item значение GetRecvKiBps(i)
223   Операция — ++i
```

<a id="sym-1423430"></a>

## UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 228 · function

```
uint32 UE::IoStore::HTTP::FLoopPerf::GetRecvKiBps() const
```

AST · строки 228–245

```
232 Объявляет — uint32 Denom = 0;
233 Объявляет — uint32 Numer = 0;
234 Перебор — for (uint32 i = RecvBucketCount; uint32 Sample : RecvKiBps)
236   Обновляет Numer операцией += с Sample * i
237   Обновляет Denom операцией += с i
238   Если (i >>= 1; i == 0)
240     Выходит из ближайшего цикла или switch — break;
244 Возвращает Numer / Denom
```

<a id="sym-1423431"></a>

## UE::IoStore::HTTP::FLoopPerf::GetTimeToFirstByteMs

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 248 · function

```
uint32 UE::IoStore::HTTP::FLoopPerf::GetTimeToFirstByteMs() const
```

AST · строки 248–264

```
250 Объявляет — uint64 Samples = TtfbSamples;
251 Объявляет — uint32 Accumulator = 0;
252 Объявляет — uint32 Prev = 0;
253 Цикл — for (uint32 i = 0, n = 8; i < n; ++i, Samples >>= 8)
255   Объявляет — uint32 Value = Samples & 0xff;
256   Если (Value == 0)
258     Записывает в Value значение Prev
260   Обновляет Accumulator операцией += с Value
261   Записывает в Prev значение Value
263 Возвращает Accumulator >> 3
```

<a id="sym-1423432"></a>

## UE::IoStore::HTTP::FActivityNode::Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 298 · prototype

```
FActivityNode * UE::IoStore::HTTP::FActivityNode::Create(FParams & Params,FAnsiStringView Url={},FCertRootsRef VerifyCert={})
```

[Разбор связанной реализации](symbols-1424.md#sym-1423437)

<a id="sym-1423433"></a>

## UE::IoStore::HTTP::FActivityNode::Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 299 · prototype

```
void UE::IoStore::HTTP::FActivityNode::Destroy(FActivityNode * Activity)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423438)

<a id="sym-1423434"></a>

## UE::IoStore::HTTP::FActivityNode::FActivityNode

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 305 · prototype

```
UE::IoStore::HTTP::FActivityNode::FActivityNode(const FParams & Params)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423436)

<a id="sym-1423435"></a>

## UE::IoStore::HTTP::FActivityNode::~FActivityNode

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 306 · prototype

```
UE::IoStore::HTTP::FActivityNode::~FActivityNode()
```

Явное объявление · строки 306–306

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423436"></a>

## UE::IoStore::HTTP::FActivityNode::FActivityNode

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 310 · function

```
UE::IoStore::HTTP::FActivityNode::FActivityNode(const FParams & Params)
```

AST · строки 310–314

```
311 Инициализирует — : FActivity(Params) , bFollow30x(Params.bFollow30x)
313 Пустое тело функции.
```

<a id="sym-1423437"></a>

## UE::IoStore::HTTP::FActivityNode::Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 317 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityNode::Create(FParams & Params,FAnsiStringView Url,FCertRootsRef VerifyCert)
```

AST с фрагментами · строки 317–413

```
319 Операция — static_assert(alignof(FActivityNode) <= 16);
320 Операция — static_assert(alignof(FHost) <= alignof(FActivityNode));
322 Вызывает check(!Params.Method.IsEmpty())
324 Если (Url.IsEmpty())
326   Объявляет — uint32 BufferSize = Params.BufferSize;
327   Записывает в BufferSize значение (BufferSize >= 128) ? BufferSize : 128
328   Записывает в BufferSize значение (BufferSize + 15) & ~15
330   Объявляет — uint32 AllocSize = sizeof(FActivityNode) + BufferSize;
331   Объявляет — auto* Ptr = (FActivityNode*)FMemory::Malloc(AllocSize, alignof(FActivityNode));
333   Вызывает check(Params.Host != nullptr)
334   Вызывает check(Params.Host->IsPooled())
336   Записывает в Params.Buffer значение (char*)(Ptr + 1)
337   Записывает в Params.BufferSize значение uint16(BufferSize)
338   Записывает в Params.bIsKeepAlive значение true
339   Возвращает new (Ptr) FActivityNode(Params)
343 Объявляет — FUrlOffsets UrlOffsets;
344 Если (ParseUrl(Url, UrlOffsets) < 0)
346   Возвращает nullptr
349 Объявляет — FAnsiStringView HostName = UrlOffsets.HostName.Get(Url);
351 Объявляет — uint32 Port = 0;
352 Если (UrlOffsets.Port)
354   Объявляет — FAnsiStringView PortView = UrlOffsets.Port.Get(Url);
355   Записывает в Port значение uint32(CrudeToInt(PortView))
358 Объявляет — FAnsiStringView Path;
359 Если (UrlOffsets.Path > 0)
361   Записывает в Path значение Url.Mid(UrlOffsets.Path)
364 Объявляет — uint32 BufferSize = Params.BufferSize;
365 Записывает в BufferSize значение (BufferSize >= 128) ? BufferSize : 128
366 Обновляет BufferSize операцией += с sizeof(FHost)
367 Обновляет BufferSize операцией += с HostName.Len() + 1
368 Записывает в BufferSize значение (BufferSize + 15) & ~15
370 Объявляет — uint32 AllocSize = sizeof(FActivityNode) + BufferSize;
371 Объявляет — auto* Ptr = (FActivityNode*)FMemory::Malloc(AllocSize, alignof(FActivityNode));
374 Если (UrlOffsets.SchemeLength == 5)
376   Если (VerifyCert == ECertRootsRefType::None)
378     Записывает в VerifyCert значение FCertRoots::Default()
380   Вызывает check(VerifyCert != ECertRootsRefType::None)
382 Иначе
384   Записывает в VerifyCert значение FCertRoots::NoTls()
387 Объявляет — FHost* Host = (FHost*)(Ptr + 1);
389 Объявляет — char* HostNamePtr = (char*)(Host + 1);
390 Объявляет — uint32 HostNameLength = HostName.Len();
391 Вызывает memcpy(HostNamePtr, HostName.GetData(), HostNameLength)
392 Записывает в HostNamePtr[HostNameLength] значение '\0'
394 Объявляет — EHttpVersion Version = Params.HttpVersion;
395 Записывает в Version значение (Version != EHttpVersion::Two) ? EHttpVersion::One : Version
397 Операция — new (Host) FHost({ .HostName = HostNamePtr, .Port = Port, .HttpVersion= Version, .VerifyCert = VerifyCert, })
404 Записывает в HostNameLength значение (HostNameLength + 8) & ~7
406 Вызывает check(Params.Host == nullptr)
407 Записывает в Params.Path значение Path
408 Записывает в Params.Host значение Host
409 Записывает в Params.Buffer значение HostNamePtr + HostNameLength
410 Записывает в Params.BufferSize значение uint16(AllocSize - ptrdiff_t(Params.Buffer - (char*)Ptr))
411 Записывает в Params.bIsKeepAlive значение false
412 Возвращает new (Ptr) (FActivityNode)(Params)
```

<a id="sym-1423438"></a>

## UE::IoStore::HTTP::FActivityNode::Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 416 · function

```
void UE::IoStore::HTTP::FActivityNode::Destroy(FActivityNode * Ptr)
```

AST · строки 416–421

```
418 Вызывает Trace(Ptr, ETrace::ActivityDestroy, 0)
419 Вызывает Ptr->~FActivityNode()
420 Вызывает FMemory::Free(Ptr)
```

<a id="sym-1423439"></a>

## UE::IoStore::HTTP::FActivityList::FActivityList

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 429 · prototype

```
UE::IoStore::HTTP::FActivityList::FActivityList()
```

Явное объявление · строки 429–429

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423440"></a>

## UE::IoStore::HTTP::FActivityList::~FActivityList

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 430 · prototype

```
UE::IoStore::HTTP::FActivityList::~FActivityList()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423457)

<a id="sym-1423441"></a>

## UE::IoStore::HTTP::FActivityList::FActivityList

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 431 · function

```
UE::IoStore::HTTP::FActivityList::FActivityList(FActivityList && Rhs)
```

Передаёт управление Swap с аргументами Head, Rhs.Head. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает Swap(Head, Rhs.Head)
```

<a id="sym-1423442"></a>

## UE::IoStore::HTTP::FActivityList::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 432 · function

```
void UE::IoStore::HTTP::FActivityList::operator =(FActivityList && Rhs)
```

Передаёт управление Swap с аргументами Head, Rhs.Head. Сам вызов записан как отдельная инструкция.

AST · строки 432–432

```
432 Вызывает Swap(Head, Rhs.Head)
```

<a id="sym-1423443"></a>

## UE::IoStore::HTTP::FActivityList::FActivityList

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 433 · prototype

```
UE::IoStore::HTTP::FActivityList::FActivityList(const FActivityList &)
```

Явное объявление · строки 433–433

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423444"></a>

## UE::IoStore::HTTP::FActivityList::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 434 · prototype

```
void UE::IoStore::HTTP::FActivityList::operator =(const FActivityList &)
```

Явное объявление · строки 434–434

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423445"></a>

## UE::IoStore::HTTP::FActivityList::IsEmpty

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 435 · function

```
int32 UE::IoStore::HTTP::FActivityList::IsEmpty() const
```

Результат определяет оператор == для левого операнда Head и правого операнда nullptr.

AST · строки 435–435

```
435 Возвращает Head == nullptr
```

<a id="sym-1423446"></a>

## UE::IoStore::HTTP::FActivityList::GetHead

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 436 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityList::GetHead() const
```

AST · строки 436–436

```
436 Возвращает Head
```

<a id="sym-1423447"></a>

## UE::IoStore::HTTP::FActivityList::Detach

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 437 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityList::Detach()
```

AST · строки 437–437

```
437 Объявляет — FActivityNode* Ret = Head;
437 Записывает в Head значение nullptr
437 Возвращает Ret
```

<a id="sym-1423448"></a>

## UE::IoStore::HTTP::FActivityList::Reverse

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 438 · prototype

```
void UE::IoStore::HTTP::FActivityList::Reverse()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423459)

<a id="sym-1423449"></a>

## UE::IoStore::HTTP::FActivityList::Join

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 439 · prototype

```
void UE::IoStore::HTTP::FActivityList::Join(FActivityList & Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423460)

<a id="sym-1423450"></a>

## UE::IoStore::HTTP::FActivityList::Prepend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 440 · prototype

```
void UE::IoStore::HTTP::FActivityList::Prepend(FActivityNode * Node)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423461)

<a id="sym-1423451"></a>

## UE::IoStore::HTTP::FActivityList::Append

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 441 · prototype

```
void UE::IoStore::HTTP::FActivityList::Append(FActivityNode * Node)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423462)

<a id="sym-1423452"></a>

## UE::IoStore::HTTP::FActivityList::Pop

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 442 · prototype

```
FActivityNode * UE::IoStore::HTTP::FActivityList::Pop()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423463)

<a id="sym-1423453"></a>

## UE::IoStore::HTTP::FActivityList::PopPrepend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 443 · prototype

```
void UE::IoStore::HTTP::FActivityList::PopPrepend(FActivityList & ToList)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423465)

<a id="sym-1423454"></a>

## UE::IoStore::HTTP::FActivityList::PopAppend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 444 · prototype

```
void UE::IoStore::HTTP::FActivityList::PopAppend(FActivityList & ToList)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423466)

<a id="sym-1423455"></a>

## UE::IoStore::HTTP::FActivityList::MoveToHead

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 447 · prototype

```
FActivityNode * UE::IoStore::HTTP::FActivityList::MoveToHead(LAMBDA && Predicate)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423458)

<a id="sym-1423456"></a>

## UE::IoStore::HTTP::FActivityList::PopImpl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 450 · prototype

```
FActivityNode * UE::IoStore::HTTP::FActivityList::PopImpl()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423464)

<a id="sym-1423457"></a>

## UE::IoStore::HTTP::FActivityList::~FActivityList

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 455 · function

```
UE::IoStore::HTTP::FActivityList::~FActivityList()
```

Передаёт управление check с аргументами Head == nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 455–458

```
457 Вызывает check(Head == nullptr)
```

<a id="sym-1423458"></a>

## UE::IoStore::HTTP::FActivityList::MoveToHead

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 462 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityList::MoveToHead(LAMBDA && Predicate)
```

AST · строки 462–486

```
464 Объявляет — FActivityNode* Node = Head;
465 Объявляет — FActivityNode* Prev = nullptr;
466 Цикл — for (; Node != nullptr; Prev = Node, Node = Node->Next)
468   Если (!Predicate(Node))
470     Переходит к следующей итерации — continue;
473   Если (Prev == nullptr)
475     Вызывает check(Head == Node)
476     Возвращает Node
479   Записывает в Prev->Next значение Node->Next
480   Записывает в Node->Next значение Head
481   Записывает в Head значение Node
482   Возвращает Node
485 Возвращает nullptr
```

<a id="sym-1423459"></a>

## UE::IoStore::HTTP::FActivityList::Reverse

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 489 · function

```
void UE::IoStore::HTTP::FActivityList::Reverse()
```

AST · строки 489–499

```
491 Объявляет — FActivityNode* Reverse = nullptr;
492 Цикл — for (FActivityNode* Next; Head != nullptr; Head = Next)
494   Записывает в Next значение Head->Next
495   Записывает в Head->Next значение Reverse
496   Записывает в Reverse значение Head
498 Записывает в Head значение Reverse
```

<a id="sym-1423460"></a>

## UE::IoStore::HTTP::FActivityList::Join

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 502 · function

```
void UE::IoStore::HTTP::FActivityList::Join(FActivityList & Rhs)
```

AST · строки 502–513

```
504 Если (Head == nullptr)
506   Вызывает Swap(Head, Rhs.Head)
507   Завершает вызов без значения
510 Объявляет — FActivityNode* Tail = Head;
511 Цикл — for (; Tail->Next != nullptr; Tail = Tail->Next)
511   Операция — ;
512 Вызывает Swap(Tail->Next, Rhs.Head)
```

<a id="sym-1423461"></a>

## UE::IoStore::HTTP::FActivityList::Prepend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 516 · function

```
void UE::IoStore::HTTP::FActivityList::Prepend(FActivityNode * Node)
```

AST · строки 516–521

```
518 Вызывает check(Node->Next == nullptr)
519 Записывает в Node->Next значение Head
520 Записывает в Head значение Node
```

<a id="sym-1423462"></a>

## UE::IoStore::HTTP::FActivityList::Append

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 524 · function

```
void UE::IoStore::HTTP::FActivityList::Append(FActivityNode * Node)
```

AST · строки 524–536

```
526 Вызывает check(Node->Next == nullptr)
527 Если (Head == nullptr)
529   Записывает в Head значение Node
530   Завершает вызов без значения
533 Объявляет — FActivityNode* Tail = Head;
534 Цикл — for (; Tail->Next != nullptr; Tail = Tail->Next)
534   Операция — ;
535 Записывает в Tail->Next значение Node
```

<a id="sym-1423463"></a>

## UE::IoStore::HTTP::FActivityList::Pop

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 539 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityList::Pop()
```

AST · строки 539–546

```
541 Если (Head == nullptr)
543   Возвращает Head
545 Возвращает PopImpl()
```

<a id="sym-1423464"></a>

## UE::IoStore::HTTP::FActivityList::PopImpl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 549 · function

```
FActivityNode * UE::IoStore::HTTP::FActivityList::PopImpl()
```

AST · строки 549–555

```
551 Объявляет — FActivityNode* Node = Head;
552 Записывает в Head значение Node->Next
553 Записывает в Node->Next значение nullptr
554 Возвращает Node
```

<a id="sym-1423465"></a>

## UE::IoStore::HTTP::FActivityList::PopPrepend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 558 · function

```
void UE::IoStore::HTTP::FActivityList::PopPrepend(FActivityList & ToList)
```

AST · строки 558–563

```
560 Вызывает check(Head != nullptr)
561 Объявляет — FActivityNode* Node = PopImpl();
562 Вызывает ToList.Prepend(Node)
```

<a id="sym-1423466"></a>

## UE::IoStore::HTTP::FActivityList::PopAppend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 566 · function

```
void UE::IoStore::HTTP::FActivityList::PopAppend(FActivityList & ToList)
```

AST · строки 566–571

```
568 Вызывает check(Head != nullptr)
569 Объявляет — FActivityNode* Node = PopImpl();
570 Вызывает ToList.Append(Node)
```

<a id="sym-1423467"></a>

## UE::IoStore::HTTP::FWorkQueue::FWorkQueue

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 595 · prototype

```
UE::IoStore::HTTP::FWorkQueue::FWorkQueue()
```

Явное объявление · строки 595–595

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423468"></a>

## UE::IoStore::HTTP::FWorkQueue::HasWork

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 596 · function

```
bool UE::IoStore::HTTP::FWorkQueue::HasWork() const
```

AST · строки 596–596

```
596 Возвращает !List.IsEmpty()
```

<a id="sym-1423469"></a>

## UE::IoStore::HTTP::FWorkQueue::AddActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 597 · prototype

```
void UE::IoStore::HTTP::FWorkQueue::AddActivity(FActivityNode * Activity)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423473)

<a id="sym-1423470"></a>

## UE::IoStore::HTTP::FWorkQueue::PopActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 598 · prototype

```
FActivityNode * UE::IoStore::HTTP::FWorkQueue::PopActivity()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423474)

<a id="sym-1423471"></a>

## UE::IoStore::HTTP::FWorkQueue::TickCancels

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 599 · prototype

```
void UE::IoStore::HTTP::FWorkQueue::TickCancels(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423475)

<a id="sym-1423472"></a>

## UE::IoStore::HTTP::FWorkQueue::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 605 · prototype

```
UE::IoStore::HTTP::FWorkQueue::UE_NONCOPYABLE(FWorkQueue)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423473"></a>

## UE::IoStore::HTTP::FWorkQueue::AddActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 609 · function

```
void UE::IoStore::HTTP::FWorkQueue::AddActivity(FActivityNode * Activity)
```

AST · строки 609–615

```
611 Вызывает check(Activity->Next == nullptr)
612 Вызывает List.Append(Activity)
614 Обновляет ActiveSlots операцией |= с (1ull << Activity->Slot)
```

<a id="sym-1423474"></a>

## UE::IoStore::HTTP::FWorkQueue::PopActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 618 · function

```
FActivityNode * UE::IoStore::HTTP::FWorkQueue::PopActivity()
```

AST · строки 618–631

```
620 Объявляет — FActivityNode* Activity = List.Pop();
621 Если (Activity == nullptr)
623   Возвращает nullptr
626 Вызывает check(ActiveSlots & (1ull << Activity->Slot))
627 Обновляет ActiveSlots операцией ^= с (1ull << Activity->Slot)
629 Вызывает check(Activity->Next == nullptr)
630 Возвращает Activity
```

<a id="sym-1423475"></a>

## UE::IoStore::HTTP::FWorkQueue::TickCancels

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 634 · function

```
void UE::IoStore::HTTP::FWorkQueue::TickCancels(FTickState & State)
```

AST · строки 634–663

```
636 Если (State.Cancels == 0 || (State.Cancels & ActiveSlots) == 0)
638   Завершает вызов без значения
644 Вызывает check(!List.IsEmpty())
645 Записывает в ActiveSlots значение 0
647 Объявляет — FActivityNode* Activity = List.Detach();
648 Цикл — for (FActivityNode* Next; Activity != nullptr; Activity = Next)
650   Записывает в Next значение Activity->Next
651   Записывает в Activity->Next значение nullptr
653   Если (uint64 Slot = (1ull << Activity->Slot); (State.Cancels & Slot) == 0)
655     Вызывает AddActivity(Activity)
656     Переходит к следующей итерации — continue;
659   Вызывает Activity->Cancel()
661   Вызывает State.DoneList.Prepend(Activity)
```

<a id="sym-1423476"></a>

## UE::IoStore::HTTP::FPeerGroup::FPeerGroup

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 673 · prototype

```
UE::IoStore::HTTP::FPeerGroup::FPeerGroup()
```

Явное объявление · строки 673–673

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423477"></a>

## UE::IoStore::HTTP::FPeerGroup::CollectRecvSizeKiB

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 674 · prototype

```
uint32 UE::IoStore::HTTP::FPeerGroup::CollectRecvSizeKiB()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423490)

<a id="sym-1423478"></a>

## UE::IoStore::HTTP::FPeerGroup::SetMaxInflight

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 675 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::SetMaxInflight(uint32 Maximum)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423491)

<a id="sym-1423479"></a>

## UE::IoStore::HTTP::FPeerGroup::Unwait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 676 · function

```
void UE::IoStore::HTTP::FPeerGroup::Unwait()
```

AST · строки 676–676

```
676 Вызывает check(bWaiting)
676 Записывает в bWaiting значение false
```

<a id="sym-1423480"></a>

## UE::IoStore::HTTP::FPeerGroup::GetWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 677 · prototype

```
FWaiter UE::IoStore::HTTP::FPeerGroup::GetWaiter() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423492)

<a id="sym-1423481"></a>

## UE::IoStore::HTTP::FPeerGroup::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 678 · prototype

```
bool UE::IoStore::HTTP::FPeerGroup::Tick(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423499)

<a id="sym-1423482"></a>

## UE::IoStore::HTTP::FPeerGroup::TickSend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 679 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::TickSend(FTickState & State,FHost & Host,FPoller & Poller)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423500)

<a id="sym-1423483"></a>

## UE::IoStore::HTTP::FPeerGroup::Fail

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 680 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::Fail(FTickState & State,FOutcome Reason)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423493)

<a id="sym-1423484"></a>

## UE::IoStore::HTTP::FPeerGroup::MaybeStartNewWork

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 683 · prototype

```
bool UE::IoStore::HTTP::FPeerGroup::MaybeStartNewWork(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423494)

<a id="sym-1423485"></a>

## UE::IoStore::HTTP::FPeerGroup::TickCancels

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 684 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::TickCancels(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423501)

<a id="sym-1423486"></a>

## UE::IoStore::HTTP::FPeerGroup::Negotiate

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 685 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::Negotiate(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423495)

<a id="sym-1423487"></a>

## UE::IoStore::HTTP::FPeerGroup::RecvInternal

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 686 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::RecvInternal(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423496)

<a id="sym-1423488"></a>

## UE::IoStore::HTTP::FPeerGroup::SendInternal

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 687 · prototype

```
void UE::IoStore::HTTP::FPeerGroup::SendInternal(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423498)

<a id="sym-1423489"></a>

## UE::IoStore::HTTP::FPeerGroup::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 699 · prototype

```
UE::IoStore::HTTP::FPeerGroup::UE_NONCOPYABLE(FPeerGroup)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423490"></a>

## UE::IoStore::HTTP::FPeerGroup::CollectRecvSizeKiB

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 703 · function

```
uint32 UE::IoStore::HTTP::FPeerGroup::CollectRecvSizeKiB()
```

AST · строки 703–715

```
705 Если (!Peer.IsValid())
707   Возвращает 0
710 Объявляет — uint64 Size = Peer.GetRecvSize();
711 Объявляет — uint32 Ret = uint32(Size - LastRecvSize) >> 10;
713 Записывает в LastRecvSize значение Size & ~1023
714 Возвращает Ret
```

<a id="sym-1423491"></a>

## UE::IoStore::HTTP::FPeerGroup::SetMaxInflight

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 718 · function

```
void UE::IoStore::HTTP::FPeerGroup::SetMaxInflight(uint32 Maximum)
```

AST · строки 718–721

```
720 Записывает в InflightMax значение uint8(FMath::Min(uint32(Maximum), 127u))
```

<a id="sym-1423492"></a>

## UE::IoStore::HTTP::FPeerGroup::GetWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 724 · function

```
FWaiter UE::IoStore::HTTP::FPeerGroup::GetWaiter() const
```

AST · строки 724–736

```
726 Если (!bWaiting)
728   Возвращает FWaiter()
731 Объявляет — FWaitable Waitable = Peer.GetWaitable();
733 Объявляет — FWaiter Waiter(MoveTemp(Waitable));
734 Вызывает Waiter.WaitFor((!Recv.IsEmpty()) ? FWaiter::EWhat::Recv : FWaiter::EWhat::Send)
735 Возвращает Waiter
```

<a id="sym-1423493"></a>

## UE::IoStore::HTTP::FPeerGroup::Fail

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 739 · function

```
void UE::IoStore::HTTP::FPeerGroup::Fail(FTickState & State,FOutcome Reason)
```

AST · строки 739–759

```
742 Вызывает Send.Join(Recv)
743 Записывает в Recv значение MoveTemp(Send)
746 Цикл с условием — while (FActivityNode* Activity = Recv.Pop())
748   Вызывает Activity->Fail(Reason)
749   Вызывает State.DoneList.Prepend(Activity)
752 Записывает в Peer значение FHttpPeer()
753 Записывает в Send значение FActivityList()
754 Записывает в Recv значение FActivityList()
755 Записывает в bWaiting значение false
756 Записывает в IsKeepAlive значение 0
757 Записывает в InflightNum значение 0
758 Записывает в bNegotiating значение false
```

<a id="sym-1423494"></a>

## UE::IoStore::HTTP::FPeerGroup::MaybeStartNewWork

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 762 · function

```
bool UE::IoStore::HTTP::FPeerGroup::MaybeStartNewWork(FTickState & State)
```

AST · строки 762–795

```
764 Если (InflightNum >= InflightMax)
764   Возвращает false
765 Если (IsKeepAlive == 0)
765   Возвращает false
767 Если (!State.Work->HasWork())
769   Если (InflightNum == 0)
771     Записывает в LastUseMs значение State.NowMs
773   Возвращает false
776 Объявляет — FActivityNode* Activity = State.Work->PopActivity();
777 Тело цикла — do
779   Вызывает Trace(Activity, ETrace::StartWork)
781   Вызывает check(Activity->GetHost()->IsPooled())
783   Вызывает Send.Append(Activity)
784   Операция — InflightNum++
785   Если (InflightNum == InflightMax)
787     Выходит из ближайшего цикла или switch — break;
790   Записывает в Activity значение State.Work->PopActivity()
777 Условие продолжения — (Activity != nullptr)
794 Возвращает true
```

<a id="sym-1423495"></a>

## UE::IoStore::HTTP::FPeerGroup::Negotiate

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 798 · function

```
void UE::IoStore::HTTP::FPeerGroup::Negotiate(FTickState & State)
```

AST · строки 798–820

```
800 Вызывает check(bNegotiating)
801 Вызывает check(!Send.IsEmpty())
802 Вызывает check(Peer.IsValid())
804 Объявляет — FOutcome Outcome = Peer.Handshake();
805 Если (Outcome.IsError())
807   Вызывает Fail(State, Outcome)
808   Завершает вызов без значения
811 Если (Outcome.IsWaiting())
813   Записывает в bWaiting значение true
814   Завершает вызов без значения
817 Записывает в LastUseMs значение GetNowMs()
818 Записывает в bNegotiating значение false
819 Возвращает SendInternal(State)
```

<a id="sym-1423496"></a>

## UE::IoStore::HTTP::FPeerGroup::RecvInternal

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 823 · function

```
void UE::IoStore::HTTP::FPeerGroup::RecvInternal(FTickState & State)
```

AST · строки 823–920

```
825 Вызывает check(bNegotiating == false)
826 Вызывает check(!Recv.IsEmpty())
828 Объявляет — FActivityNode* Activity = nullptr;
830 Объявляет — FOutcome Outcome = Peer.GetPendingTransactId();
831 Если (Outcome.IsWaiting())
833   Обновляет bWaiting операцией |= с true
834   Завершает вызов без значения
837 Цикл с условием — while (Outcome.IsOk())
839   Объявляет — uint32 TransactId = Outcome.GetResult();
840   Записывает в Activity значение Recv.MoveToHead( [TransactId] (FActivityNode* Activity) { return Activity->GetTransactId() == TransactId; } )
847   Если (Activity == nullptr)
854     Если (GInflightCancels)
856       Вызывает Peer.SkipPendingTransactId()
857       Возвращает RecvInternal(State)
860     Записывает в Outcome значение FOutcome::Error("could not find work for transact id", TransactId)
861     Выходит из ближайшего цикла или switch — break;
864   Записывает в Outcome значение Activity->Tick(Peer, &State.RecvAllowance)
865   Выходит из ближайшего цикла или switch — break;
869 Если (Outcome.IsError())
871   Вызывает Fail(State, Outcome)
872   Завершает вызов без значения
875 Вызывает check(Activity != nullptr)
877 Обновляет IsKeepAlive операцией &= с uint8(Activity->GetTransaction()->IsKeepAlive() == true)
878 Обновляет bWaiting операцией |= с (Outcome.IsWaiting() && Outcome.IsWaitData())
881 Если (Outcome.IsWaiting())
883   Завершает вызов без значения
887 Если (LastUseMs != 0)
889   Объявляет — uint32 TtfbMs = GetNowMs() - LastUseMs;
890   Записывает в TtfbMs значение (TtfbMs <= 0xff) ? TtfbMs : 0xff
891   Записывает в State.TtfbMs значение (State.TtfbMs << 8) | TtfbMs
892   Записывает в LastUseMs значение 0
897 Если (Outcome.GetResult() == uint32(FActivity::EStage::Response))
899   Возвращает RecvInternal(State)
902 Вызывает check(Outcome.GetResult() == uint32(FActivity::EStage::Content))
904 Вызывает check(Recv.GetHead() == Activity)
905 Вызывает Recv.PopPrepend(State.DoneList)
907 Вызывает check(InflightNum > 0)
908 Операция — InflightNum--
910 Если (MaybeStartNewWork(State))
912   Вызывает SendInternal(State)
916 Если (IsKeepAlive == 0)
918   Записывает в Peer значение FHttpPeer()
```

<a id="sym-1423497"></a>

## UE::IoStore::HTTP::FPeerGroup::RecvInternal::__anon622e568c0202

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 842 · function

```
UE::IoStore::HTTP::FPeerGroup::RecvInternal::__anon622e568c0202(FActivityNode* Activity)
```

Лямбда AST · строки 842–844

```
841 Захват лямбды — [TransactId]
843 Возвращает Activity->GetTransactId() == TransactId
```

<a id="sym-1423498"></a>

## UE::IoStore::HTTP::FPeerGroup::SendInternal

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 923 · function

```
void UE::IoStore::HTTP::FPeerGroup::SendInternal(FTickState & State)
```

AST · строки 923–953

```
925 Вызывает check(bNegotiating == false)
926 Вызывает check(IsKeepAlive == 1)
927 Вызывает check(!Send.IsEmpty())
929 Объявляет — FActivityNode* Activity = Send.GetHead();
931 Объявляет — FOutcome Outcome = Activity->Tick(Peer);
933 Если (Outcome.IsWaiting())
935   Записывает в bWaiting значение true
936   Завершает вызов без значения
939 Если (Outcome.IsError())
941   Вызывает Fail(State, Outcome)
942   Завершает вызов без значения
945 Вызывает check(Outcome.GetResult() == uint32(FActivity::EStage::Request))
947 Вызывает Send.PopAppend(Recv)
949 Если (!Send.IsEmpty())
951   Возвращает SendInternal(State)
```

<a id="sym-1423499"></a>

## UE::IoStore::HTTP::FPeerGroup::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 956 · function

```
bool UE::IoStore::HTTP::FPeerGroup::Tick(FTickState & State)
```

AST · строки 956–979

```
958 Если (bNegotiating)
960   Вызывает Negotiate(State)
963 Иначе
963   Если (!Send.IsEmpty())
965     Вызывает SendInternal(State)
968 Если (!Recv.IsEmpty() && State.RecvAllowance)
970   Вызывает RecvInternal(State)
973 Если (!bNegotiating)
975   Вызывает TickCancels(State)
978 Возвращает !!IsKeepAlive | !(Send.IsEmpty() & Recv.IsEmpty())
```

<a id="sym-1423500"></a>

## UE::IoStore::HTTP::FPeerGroup::TickSend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 982 · function

```
void UE::IoStore::HTTP::FPeerGroup::TickSend(FTickState & State,FHost & Host,FPoller & Poller)
```

AST · строки 982–1069

```
985 Если (InflightNum >= InflightMax)
987   Завершает вызов без значения
991 Объявляет — FActivityNode* Pending = State.Work->PopActivity();
992 Вызывает check(Pending != nullptr)
995 Если (uint32 TimeoutMs = LastUseMs + GIdleMs; LastUseMs && TimeoutMs < State.NowMs)
997   Если (InflightNum == 0)
999     Записывает в LastUseMs значение 0
1000     Записывает в Peer значение FHttpPeer()
1006 Объявляет — bool bWillBlock = false;
1007 Если (!Peer.IsValid())
1009   Объявляет — FOutcome Outcome = FOutcome::None();
1011   Объявляет — FSocket Socket;
1012   Если (Socket.Create())
1014     Объявляет — FWaitable Waitable = Socket.GetWaitable();
1015     Вызывает Poller.Register(Waitable)
1017     Записывает в Outcome значение Host.Connect(Socket)
1019   Иначе
1021     Записывает в Outcome значение FOutcome::Error("Failed to create socket")
1024   Если (Outcome.IsError())
1027     Вызывает Recv.Prepend(Pending)
1028     Вызывает Fail(State, Outcome)
1029     Завершает вызов без значения
1032   Записывает в IsKeepAlive значение 1
1033   Записывает в bNegotiating значение true
1034   Записывает в bWillBlock значение Outcome.IsWaiting()
1035   Записывает в InflightNum значение 0
1036   Записывает в LastRecvSize значение 0
1038   Объявляет — FHttpPeer::FParams Params = { .Socket = MoveTemp(Socket), .Certs = Host.GetVerifyCert(), .HostName = Host.GetHostName().GetData(), .HttpVersion = Host.GetHttpVersion(), };
1044   Записывает в Peer значение FHttpPeer(MoveTemp(Params))
1048 Если (!bNegotiating && (InflightNum == 0) && Recv.IsEmpty())
1050   Записывает в LastUseMs значение GetNowMs()
1053 Вызывает Send.Append(Pending)
1054 Операция — InflightNum++
1056 Вызывает MaybeStartNewWork(State)
1058 Если (!bWillBlock)
1060   Если (bNegotiating)
1062     Возвращает Negotiate(State)
1064   Возвращает SendInternal(State)
1068 Записывает в bWaiting значение true
```

<a id="sym-1423501"></a>

## UE::IoStore::HTTP::FPeerGroup::TickCancels

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1072 · function

```
void UE::IoStore::HTTP::FPeerGroup::TickCancels(FTickState & State)
```

AST · строки 1072–1113

```
1074 Если (State.Cancels == 0 || !GInflightCancels)
1076   Завершает вызов без значения
1079 Объявляет — auto Impl = [this, &State] (FActivityList& List) { if (List.IsEmpty()) { return; } for (FActivityNode* Next, *Activity = List.Detach(); Activity != nullptr; Activity = Next) { Next = Activity->Next; Activity->Next = nullptr; bool bCancelled = false; if (uint64 Slot = (1ull << Activity->Slot); (State.Cancels & Slot) != 0) { bCancelled = Activity->CancelTransaction(Peer); } if (!bCancelled) { List.Prepend(Activity); continue; } Activity->Cancel(); State.DoneList.Prepend(Activity); --InflightNum; } List.Reverse(); };
1111 Вызывает Impl(Send)
1112 Вызывает Impl(Recv)
```

<a id="sym-1423502"></a>

## UE::IoStore::HTTP::FPeerGroup::TickCancels::__anon622e568c0302

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1080 · function

```
UE::IoStore::HTTP::FPeerGroup::TickCancels::__anon622e568c0302(FActivityList& List)
```

Лямбда AST · строки 1080–1109

```
1079 Захват лямбды — [this, &State]
1081 Если (List.IsEmpty())
1083   Завершает вызов без значения
1086 Цикл — for (FActivityNode* Next, *Activity = List.Detach(); Activity != nullptr; Activity = Next)
1088   Записывает в Next значение Activity->Next
1089   Записывает в Activity->Next значение nullptr
1091   Объявляет — bool bCancelled = false;
1092   Если (uint64 Slot = (1ull << Activity->Slot); (State.Cancels & Slot) != 0)
1094     Записывает в bCancelled значение Activity->CancelTransaction(Peer)
1097   Если (!bCancelled)
1099     Вызывает List.Prepend(Activity)
1100     Переходит к следующей итерации — continue;
1103   Вызывает Activity->Cancel()
1104   Вызывает State.DoneList.Prepend(Activity)
1105   Операция — --InflightNum
1108 Вызывает List.Reverse()
```

<a id="sym-1423503"></a>

## UE::IoStore::HTTP::FHostGroup::FHostGroup

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1123 · prototype

```
UE::IoStore::HTTP::FHostGroup::FHostGroup(FHost & InHost)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423510)

<a id="sym-1423504"></a>

## UE::IoStore::HTTP::FHostGroup::IsBusy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1124 · function

```
bool UE::IoStore::HTTP::FHostGroup::IsBusy() const
```

Результат определяет оператор != для левого операнда BusyCount и правого операнда 0.

AST · строки 1124–1124

```
1124 Возвращает BusyCount != 0
```

<a id="sym-1423505"></a>

## UE::IoStore::HTTP::FHostGroup::GetHost

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1125 · function

```
const FHost & UE::IoStore::HTTP::FHostGroup::GetHost() const
```

Границы Ctags · строки 1125–1125

```
1125 Возвращает Host
```

<a id="sym-1423506"></a>

## UE::IoStore::HTTP::FHostGroup::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1126 · prototype

```
void UE::IoStore::HTTP::FHostGroup::Tick(FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423512)

<a id="sym-1423507"></a>

## UE::IoStore::HTTP::FHostGroup::AddActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1127 · prototype

```
void UE::IoStore::HTTP::FHostGroup::AddActivity(FActivityNode * Activity)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423513)

<a id="sym-1423508"></a>

## UE::IoStore::HTTP::FHostGroup::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1130 · prototype

```
int32 UE::IoStore::HTTP::FHostGroup::Wait(const FTickState & State)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423511)

<a id="sym-1423509"></a>

## UE::IoStore::HTTP::FHostGroup::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1138 · prototype

```
UE::IoStore::HTTP::FHostGroup::UE_NONCOPYABLE(FHostGroup)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423510"></a>

## UE::IoStore::HTTP::FHostGroup::FHostGroup

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1142 · function

```
UE::IoStore::HTTP::FHostGroup::FHostGroup(FHost & InHost)
```

AST · строки 1142–1152

```
1143 Инициализирует — : Host(InHost)
1145 Объявляет — uint32 Num = InHost.GetMaxConnections();
1146 Вызывает PeerGroups.SetNum(Num)
1148 Перебор — for (uint32 Inflight = Host.GetMaxInflight(); FPeerGroup& Group : PeerGroups)
1150   Вызывает Group.SetMaxInflight(Inflight)
```

<a id="sym-1423511"></a>

## UE::IoStore::HTTP::FHostGroup::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1155 · function

```
int32 UE::IoStore::HTTP::FHostGroup::Wait(const FTickState & State)
```

AST с фрагментами · строки 1155–1224

```
1158 Объявляет — TArray<FWaiter, TFixedAllocator<64>> Waiters;
1159 Цикл — for (uint32 i = 0, n = PeerGroups.Num(); i < n; ++i)
1161   Объявляет — FWaiter Waiter = PeerGroups[i].GetWaiter();
1162   Если (!Waiter.IsValid())
1164     Переходит к следующей итерации — continue;
1167   Вызывает Waiter.SetIndex(i)
1168   Вызывает Waiters.Add(MoveTemp(Waiter))
1171 Если (Waiters.IsEmpty())
1173   Возвращает 0
1176 Вызывает Trace(ETrace::Wait)
1177 Операция — ON_SCOPE_EXIT { Trace(ETrace::Unwait); }
1180 Вызывает check(State.FailTimeoutMs)
1181 Объявляет — int32 PollTimeoutMs = State.PollTimeoutMs;
1182 Если (PollTimeoutMs < 0)
1184   Записывает в PollTimeoutMs значение State.FailTimeoutMs
1188 Объявляет — int32 Result = FWaiter::Wait(Waiters, Poller, PollTimeoutMs);
1189 Если (Result <= 0)
1193   Обновляет WaitTimeAccum операцией += с PollTimeoutMs
1195   Если (State.PollTimeoutMs < 0 || WaitTimeAccum >= State.FailTimeoutMs)
1197     Возвращает MIN_int32
1200   Возвращает Result
1203 Записывает в WaitTimeAccum значение 0
1206 Объявляет — int32 Count = 0;
1207 Цикл — for (int32 i = 0, n = Waiters.Num(); i < n; ++i)
1209   Если (!Waiters[i].IsReady())
1211     Переходит к следующей итерации — continue;
1214   Объявляет — uint32 Index = Waiters[i].GetIndex();
1215   Вызывает check(Index < uint32(PeerGroups.Num()))
1216   Вызывает PeerGroups[Index].Unwait()
1218   Вызывает Waiters.RemoveAtSwap(i, EAllowShrinking::No)
1219   Операция — --n, --i, ++Count
1221 Вызывает check(Count == Result)
1223 Возвращает Result
```

<a id="sym-1423512"></a>

## UE::IoStore::HTTP::FHostGroup::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1227 · function

```
void UE::IoStore::HTTP::FHostGroup::Tick(FTickState & State)
```

AST · строки 1227–1273

```
1229 Записывает в State.Work значение &Work
1231 Если (BusyCount = Work.HasWork(); BusyCount)
1233   Вызывает Work.TickCancels(State)
1236   Перебор — for (FPeerGroup& Group : PeerGroups)
1238     Если (!Work.HasWork())
1240       Выходит из ближайшего цикла или switch — break;
1243     Вызывает Group.TickSend(State, Host, Poller)
1248 Если (int32 Result = Wait(State); Result < 0)
1250   Объявляет — FOutcome Reason = (Result == MIN_int32) ? FOutcome::Error("FailTimeout hit") : FOutcome::Error("poll() returned an unexpected error");
1254   Перебор — for (FPeerGroup& Group : PeerGroups)
1256     Вызывает Group.Fail(State, Reason)
1259   Завершает вызов без значения
1263 Перебор — for (FPeerGroup& Group : PeerGroups)
1265   Обновляет BusyCount операцией += с (Group.Tick(State) == true)
1269 Перебор — for (FPeerGroup& Group : PeerGroups)
1271   Обновляет State.RecvSizeKiB операцией += с Group.CollectRecvSizeKiB()
```

<a id="sym-1423513"></a>

## UE::IoStore::HTTP::FHostGroup::AddActivity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1276 · function

```
void UE::IoStore::HTTP::FHostGroup::AddActivity(FActivityNode * Activity)
```

Передаёт управление Work.AddActivity с аргументами Activity. Сам вызов записан как отдельная инструкция.

AST · строки 1276–1279

```
1278 Вызывает Work.AddActivity(Activity)
```

<a id="sym-1423514"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::~FImpl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1292 · prototype

```
UE::IoStore::HTTP::FEventLoop::FImpl::~FImpl()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423524)

<a id="sym-1423515"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::SamplePerf

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1293 · prototype

```
void UE::IoStore::HTTP::FEventLoop::FImpl::SamplePerf(FLoopPerf & Perf) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423525)

<a id="sym-1423516"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1294 · prototype

```
uint32 UE::IoStore::HTTP::FEventLoop::FImpl::Tick(int32 PollTimeoutMs=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423534)

<a id="sym-1423517"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::IsIdle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1295 · prototype

```
bool UE::IoStore::HTTP::FEventLoop::FImpl::IsIdle() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423528)

<a id="sym-1423518"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Throttle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1296 · prototype

```
void UE::IoStore::HTTP::FEventLoop::FImpl::Throttle(uint32 KiBPerSec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423529)

<a id="sym-1423519"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::SetFailTimeout

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1297 · prototype

```
void UE::IoStore::HTTP::FEventLoop::FImpl::SetFailTimeout(int32 TimeoutMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423530)

<a id="sym-1423520"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1298 · prototype

```
void UE::IoStore::HTTP::FEventLoop::FImpl::Cancel(FTicket Ticket)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423531)

<a id="sym-1423521"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Request

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1299 · prototype

```
FRequest UE::IoStore::HTTP::FEventLoop::FImpl::Request(FActivityNode * Activity)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423526)

<a id="sym-1423522"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1300 · prototype

```
FTicket UE::IoStore::HTTP::FEventLoop::FImpl::Send(FActivityNode * Activity)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423527)

<a id="sym-1423523"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1303 · prototype

```
void UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423532)

<a id="sym-1423524"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::~FImpl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1317 · function

```
UE::IoStore::HTTP::FEventLoop::FImpl::~FImpl()
```

Передаёт управление check с аргументами BusyCount == 0. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1317–1320

```
1319 Вызывает check(BusyCount == 0)
```

<a id="sym-1423525"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::SamplePerf

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1323 · function

```
void UE::IoStore::HTTP::FEventLoop::FImpl::SamplePerf(FLoopPerf & Out) const
```

Границы Ctags · строки 1323–1327

```
1325 Объявляет — uint32 NowMs = GetNowMs();
1326 Вызывает RecvStats.Sample(NowMs, Out)
```

<a id="sym-1423526"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Request

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1330 · function

```
FRequest UE::IoStore::HTTP::FEventLoop::FImpl::Request(FActivityNode * Activity)
```

Границы Ctags · строки 1330–1337

```
1332 Вызывает Trace(Activity, ETrace::ActivityCreate, 0)
1334 Объявляет — FRequest Ret;
1335 Записывает в Ret.Ptr значение Activity
1336 Возвращает Ret
```

<a id="sym-1423527"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1340 · function

```
FTicket UE::IoStore::HTTP::FEventLoop::FImpl::Send(FActivityNode * Activity)
```

Границы Ctags · строки 1340–1371

```
1342 Вызывает Trace(Activity, ETrace::RequestBegin)
1344 Объявляет — uint64 Slot;
1346 Объявляет — FScopeLock _(&Lock);
1348 Цикл — for (;; FPlatformProcess::SleepNoStats(0.0f))
1350   Объявляет — uint64 FreeSlotsLoad = FreeSlots.load(std::memory_order_relaxed);
1351   Если (!FreeSlotsLoad)
1355     Вызывает check(false)
1357   Записывает в Slot значение -int64(FreeSlotsLoad) & FreeSlotsLoad
1358   Если (FreeSlots.compare_exchange_weak(FreeSlotsLoad, FreeSlotsLoad - Slot, std::memory_order_relaxed))
1360     Выходит из ближайшего цикла или switch — break;
1363 Записывает в Activity->Slot значение int8(63 - FMath::CountLeadingZeros64(Slot))
1367 Вызывает Pending.Prepend(Activity)
1370 Возвращает Slot
```

<a id="sym-1423528"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::IsIdle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1374 · function

```
bool UE::IoStore::HTTP::FEventLoop::FImpl::IsIdle() const
```

Границы Ctags · строки 1374–1377

```
1376 Возвращает FreeSlots.load(std::memory_order_relaxed) == ~0ull
```

<a id="sym-1423529"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Throttle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1380 · function

```
void UE::IoStore::HTTP::FEventLoop::FImpl::Throttle(uint32 KiBPerSec)
```

Передаёт управление Throttler.SetLimit с аргументами KiBPerSec. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1380–1383

```
1382 Вызывает Throttler.SetLimit(KiBPerSec)
```

<a id="sym-1423530"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::SetFailTimeout

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1386 · function

```
void UE::IoStore::HTTP::FEventLoop::FImpl::SetFailTimeout(int32 TimeoutMs)
```

Границы Ctags · строки 1386–1396

```
1388 Если (TimeoutMs > 0)
1390   Записывает в FailTimeoutMs значение TimeoutMs
1392 Иначе
1394   Записывает в FailTimeoutMs значение GIdleMs
```

<a id="sym-1423531"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1399 · function

```
void UE::IoStore::HTTP::FEventLoop::FImpl::Cancel(FTicket Ticket)
```

Передаёт управление Cancels.fetch_or с аргументами Ticket, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1399–1402

```
1401 Вызывает Cancels.fetch_or(Ticket, std::memory_order_relaxed)
```

<a id="sym-1423532"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1405 · function

```
void UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork()
```

Границы Ctags · строки 1405–1440

```
1407 Объявляет — uint64 FreeSlotsLoad = FreeSlots.load(std::memory_order_relaxed);
1408 Если (FreeSlotsLoad == PrevFreeSlots)
1410   Завершает вызов без значения
1412 Записывает в PrevFreeSlots значение FreeSlotsLoad
1415 Объявляет — FActivityList Collected;
1417 Объявляет — FScopeLock _(&Lock);
1418 Вызывает Swap(Collected, Pending)
1420 Вызывает Collected.Reverse()
1423 Объявляет — FActivityNode* Activity = Collected.Detach();
1424 Цикл — for (FActivityNode* Next; Activity != nullptr; Activity = Next)
1426   Записывает в Next значение Activity->Next
1427   Записывает в Activity->Next значение nullptr
1429   Объявляет — FHost& Host = *(Activity->GetHost());
1430   Объявляет — auto Pred = [&Host] (const FHostGroup& Lhs) { return &Lhs.GetHost() == &Host; };
1431   Объявляет — FHostGroup* Group = Groups.FindByPredicate(Pred);
1432   Если (Group == nullptr)
1434     Записывает в Group значение &(Groups.Emplace_GetRef(Host))
1437   Вызывает Group->AddActivity(Activity)
1438   Операция — ++BusyCount
```

<a id="sym-1423533"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork::__anon622e568c0402

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1430 · function

```
UE::IoStore::HTTP::FEventLoop::FImpl::ReceiveWork::__anon622e568c0402(const FHostGroup& Lhs)
```

Лямбда AST · строки 1430–1430

```
1430 Захват лямбды — [&Host]
1430 Возвращает &Lhs.GetHost() == &Host
```

<a id="sym-1423534"></a>

## UE::IoStore::HTTP::FEventLoop::FImpl::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1443 · function

```
uint32 UE::IoStore::HTTP::FEventLoop::FImpl::Tick(int32 PollTimeoutMs)
```

Границы Ctags · строки 1443–1542

```
1445 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(IasHttp::Tick)
1447 Вызывает ReceiveWork()
1450 Объявляет — int32 RecvAllowance = Throttler.GetAllowance();
1451 Если (RecvAllowance <= 0)
1453   Если (PollTimeoutMs == 0)
1455     Возвращает BusyCount
1458   Объявляет — int32 ThrottleWaitMs = -RecvAllowance;
1459   Если (PollTimeoutMs > 0)
1461     Записывает в ThrottleWaitMs значение FMath::Min(ThrottleWaitMs, PollTimeoutMs)
1463   Вызывает FPlatformProcess::SleepNoStats(float(ThrottleWaitMs) / 1000.0f)
1465   Записывает в RecvAllowance значение Throttler.GetAllowance()
1466   Если (RecvAllowance <= 0)
1468     Возвращает BusyCount
1472 Объявляет — uint64 CancelsLoad = Cancels.load(std::memory_order_relaxed);
1475 Объявляет — FTickState TickState = { .Cancels = CancelsLoad, .RecvAllowance = RecvAllowance, .PollTimeoutMs = PollTimeoutMs, .FailTimeoutMs = FailTimeoutMs, .NowMs = GetNowMs(), };
1482 Перебор — for (FHostGroup& Group : Groups)
1484   Вызывает Group.Tick(TickState)
1488 Вызывает RecvStats.Update(TickState.NowMs, TickState.RecvSizeKiB, TickState.TtfbMs)
1491 Цикл — for (uint32 i = 0, n = Groups.Num(); i < n; ++i)
1493   Объявляет — FHostGroup& Group = Groups[i];
1494   Если (Group.IsBusy())
1496     Переходит к следующей итерации — continue;
1499   Вызывает Groups.RemoveAtSwap(i, EAllowShrinking::No)
1500   Операция — --n, --i
1503 Вызывает Throttler.ReturnUnused(RecvAllowance)
1505 Объявляет — uint64 ReturnedSlots = 0;
1506 Цикл — for (FActivityNode* Activity = TickState.DoneList.Detach(); Activity != nullptr;)
1508   Объявляет — FActivityNode* Next = Activity->Next;
1509   Обновляет ReturnedSlots операцией |= с (1ull << Activity->Slot)
1511   Вызывает FActivityNode::Destroy(Activity)
1513   Операция — --BusyCount
1514   Записывает в Activity значение Next
1517 Объявляет — uint32 BusyBias = 0;
1518 Если (ReturnedSlots)
1520   Объявляет — uint64 LatestFree = FreeSlots.fetch_add(ReturnedSlots, std::memory_order_relaxed);
1521   Обновляет BusyBias операцией += с (LatestFree != PrevFreeSlots)
1522   Обновляет PrevFreeSlots операцией += с ReturnedSlots
1528 Если (uint64 Mask = CancelsLoad | ReturnedSlots; Mask)
1530   Вызывает Cancels.fetch_and(~Mask, std::memory_order_relaxed)
1535 Объявляет — uint32 Result = BusyCount + BusyBias;
1536 Если (Result == 0)
1538   Вызывает RecvStats.Flush()
1541 Возвращает Result
```

<a id="sym-1423535"></a>

## UE::IoStore::HTTP::FEventLoop::FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1547 · function

```
UE::IoStore::HTTP::FEventLoop::FEventLoop()
```

AST · строки 1547–1547

```
1547 Записывает в Impl значение new FEventLoop::FImpl()
1547 Вызывает Trace(Impl, ETrace::LoopCreate)
```

<a id="sym-1423536"></a>

## UE::IoStore::HTTP::FEventLoop::~FEventLoop

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1548 · function

```
UE::IoStore::HTTP::FEventLoop::~FEventLoop()
```

AST · строки 1548–1548

```
1548 Вызывает Trace(Impl, ETrace::LoopDestroy)
1548 Операция — delete Impl
```

<a id="sym-1423537"></a>

## UE::IoStore::HTTP::FEventLoop::SamplePerf

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1549 · function

```
void UE::IoStore::HTTP::FEventLoop::SamplePerf(FLoopPerf & Out) const
```

Возвращает результат Impl->SamplePerf с аргументами Out. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1549–1549

```
1549 Возвращает Impl->SamplePerf(Out)
```

<a id="sym-1423538"></a>

## UE::IoStore::HTTP::FEventLoop::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1550 · function

```
uint32 UE::IoStore::HTTP::FEventLoop::Tick(int32 PollTimeoutMs)
```

Возвращает результат Impl->Tick с аргументами PollTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1550–1550

```
1550 Возвращает Impl->Tick(PollTimeoutMs)
```

<a id="sym-1423539"></a>

## UE::IoStore::HTTP::FEventLoop::IsIdle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1551 · function

```
bool UE::IoStore::HTTP::FEventLoop::IsIdle() const
```

Возвращает результат Impl->IsIdle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1551–1551

```
1551 Возвращает Impl->IsIdle()
```

<a id="sym-1423540"></a>

## UE::IoStore::HTTP::FEventLoop::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1552 · function

```
void UE::IoStore::HTTP::FEventLoop::Cancel(FTicket Ticket)
```

Возвращает результат Impl->Cancel с аргументами Ticket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1552–1552

```
1552 Возвращает Impl->Cancel(Ticket)
```

<a id="sym-1423541"></a>

## UE::IoStore::HTTP::FEventLoop::Throttle

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1553 · function

```
void UE::IoStore::HTTP::FEventLoop::Throttle(uint32 KiBPerSec)
```

Возвращает результат Impl->Throttle с аргументами KiBPerSec. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1553–1553

```
1553 Возвращает Impl->Throttle(KiBPerSec)
```

<a id="sym-1423542"></a>

## UE::IoStore::HTTP::FEventLoop::SetFailTimeout

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1554 · function

```
void UE::IoStore::HTTP::FEventLoop::SetFailTimeout(int32 Ms)
```

Возвращает результат Impl->SetFailTimeout с аргументами Ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1554–1554

```
1554 Возвращает Impl->SetFailTimeout(Ms)
```

<a id="sym-1423543"></a>

## UE::IoStore::HTTP::FEventLoop::Request

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1557 · function

```
FRequest UE::IoStore::HTTP::FEventLoop::Request(FAnsiStringView Method,FAnsiStringView Url,const FRequestParams * Params)
```

AST · строки 1557–1579

```
1562 Записывает в Params значение (Params != nullptr) ? Params : &GDefaultParams
1564 Объявляет — FActivityNode::FParams ActivityParams;
1565 Записывает в ActivityParams.Method значение Method
1566 Записывает в ActivityParams.BufferSize значение Params->BufferSize
1567 Записывает в ActivityParams.bFollow30x значение (Params->bAutoRedirect == true)
1568 Записывает в ActivityParams.bAllowChunked значение (Params->bAllowChunked == true)
1569 Записывает в ActivityParams.ContentSizeEst значение Params->ContentSizeEst
1570 Записывает в ActivityParams.HttpVersion значение Params->HttpVersion
1572 Объявляет — FActivityNode* Activity = FActivityNode::Create(ActivityParams, Url, Params->VerifyCert);
1573 Если (Activity == nullptr)
1575   Возвращает FRequest()
1578 Возвращает Impl->Request(Activity)
```

<a id="sym-1423544"></a>

## UE::IoStore::HTTP::FEventLoop::Request

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1582 · function

```
FRequest UE::IoStore::HTTP::FEventLoop::Request(FAnsiStringView Method,FAnsiStringView Path,FConnectionPool & Pool,const FRequestParams * Params)
```

AST · строки 1582–1605

```
1588 Вызывает check(Pool.Ptr != nullptr)
1589 Вызывает check(Params == nullptr || Params->VerifyCert == ECertRootsRefType::None)
1590 Вызывает check(Params == nullptr || Params->HttpVersion == EHttpVersion::Default)
1592 Записывает в Params значение (Params != nullptr) ? Params : &GDefaultParams
1594 Объявляет — FActivityNode::FParams ActivityParams;
1595 Записывает в ActivityParams.Method значение Method
1596 Записывает в ActivityParams.Path значение Path
1597 Записывает в ActivityParams.Host значение Pool.Ptr
1598 Записывает в ActivityParams.bFollow30x значение (Params->bAutoRedirect == true)
1599 Записывает в ActivityParams.bAllowChunked значение (Params->bAllowChunked == true)
1600 Записывает в ActivityParams.ContentSizeEst значение Params->ContentSizeEst
1601 Объявляет — FActivityNode* Activity = FActivityNode::Create(ActivityParams);
1602 Вызывает check(Activity != nullptr)
1604 Возвращает Impl->Request(Activity)
```

<a id="sym-1423545"></a>

## UE::IoStore::HTTP::FEventLoop::Redirect

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1608 · function

```
bool UE::IoStore::HTTP::FEventLoop::Redirect(const FTicketStatus & Status,FTicketSink & OuterSink)
```

AST · строки 1608–1679

```
1610 Объявляет — const FResponse& Response = Status.GetResponse();
1612 Выбор ветви — switch (Response.GetStatusCode())
1614   Ветка 301
1615   Ветка 302
1616   Ветка 307
1617   Ветка 308
1617     Выходит из ближайшего цикла или switch — break;
1618   Ветка default
1618     Возвращает false
1621 Объявляет — FAnsiStringView Location = Response.GetHeader("Location");
1622 Если (Location.IsEmpty())
1625   Возвращает false
1628 Объявляет — const auto& Activity = (FActivity&)Response;
1631 Вызывает check(Activity.GetMethod().Equals("HEAD", ESearchCase::IgnoreCase) || Response.GetContentLength() == 0)
1634 Объявляет — FAnsiStringView Method = Activity.GetMethod();
1635 Вызывает check(!Method.IsEmpty())
1637 Объявляет — FRequestParams RequestParams = { .bAutoRedirect = true, };
1641 Объявляет — FRequest ForwardRequest;
1642 Если (!Location.StartsWith("http://") && !Location.StartsWith("https://"))
1644   Если (Location[0] != '/')
1646     Возвращает false
1649   Объявляет — const FHost& Host = *(Activity.GetHost());
1651   Объявляет — TAnsiStringBuilder<256> Url;
1652   Операция — Url << ((Host.GetVerifyCert() != ECertRootsRefType::None) ? "https" : "http")
1653   Операция — Url << "://"
1654   Операция — Url << Host.GetHostName()
1655   Операция — Url << ":" << Host.GetPort()
1656   Операция — Url << Location
1658   Записывает в RequestParams.VerifyCert значение Host.GetVerifyCert()
1659   Операция — new (&ForwardRequest) FRequest(Request(Method, Url, &RequestParams))
1661 Иначе
1663   Операция — new (&ForwardRequest) FRequest(Request(Method, Location, &RequestParams))
1667 Вызывает Activity.EnumerateHeaders([&ForwardRequest] (FAnsiStringView Name, FAnsiStringView Value) { ForwardRequest.Header(Name, Value); return true; })
1674 Вызывает Send(MoveTemp(ForwardRequest), MoveTemp(OuterSink), Status.GetParam())
1678 Возвращает true
```

<a id="sym-1423546"></a>

## UE::IoStore::HTTP::FEventLoop::Redirect::__anon622e568c0502

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1668 · function

```
UE::IoStore::HTTP::FEventLoop::Redirect::__anon622e568c0502(FAnsiStringView Name, FAnsiStringView Value)
```

Лямбда AST · строки 1668–1671

```
1667 Захват лямбды — [&ForwardRequest]
1669 Вызывает ForwardRequest.Header(Name, Value)
1670 Возвращает true
```

<a id="sym-1423547"></a>

## UE::IoStore::HTTP::FEventLoop::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1682 · function

```
FTicket UE::IoStore::HTTP::FEventLoop::Send(FRequest && Request,FTicketSink Sink,UPTRINT SinkParam)
```

AST · строки 1682–1713

```
1684 Объявляет — FActivityNode* Activity = nullptr;
1685 Вызывает Swap(Activity, Request.Ptr)
1688 Если (Activity->bFollow30x)
1690   Объявляет — auto RedirectSink = [ this, OuterSink=MoveTemp(Sink) ] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { if (Redirect(Status, OuterSink)) { return; } } if (OuterSink) { return OuterSink(Status); } };
1708   Записывает в Sink значение MoveTemp(RedirectSink)
1711 Вызывает Activity->SetSink(MoveTemp(Sink), SinkParam)
1712 Возвращает Impl->Send(Activity)
```

<a id="sym-1423548"></a>

## UE::IoStore::HTTP::FEventLoop::Send::__anon622e568c0602

Source/Runtime/Experimental/IoStore/HttpClient/Private/Loop.inl, строка 1694 · function

```
UE::IoStore::HTTP::FEventLoop::Send::__anon622e568c0602(const FTicketStatus& Status)
```

Лямбда AST · строки 1694–1707

```
1690 Захват лямбды — [ this, OuterSink=MoveTemp(Sink) ]
1695 Если (Status.GetId() == FTicketStatus::EId::Response)
1697   Если (Redirect(Status, OuterSink))
1699     Завершает вызов без значения
1703 Если (OuterSink)
1705   Возвращает OuterSink(Status)
```

<a id="sym-1423549"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 33 · prototype

```
void UE::IoStore::HTTP::Trace(const struct FActivity *,ETrace,uint32)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423279)

<a id="sym-1423550"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 34 · prototype

```
void UE::IoStore::HTTP::Trace(UPTRINT,ETrace Action,const class FOutcome * =nullptr)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423783)

<a id="sym-1423551"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 36 · function

```
void UE::IoStore::HTTP::Trace(ETrace Action)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1423552"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 37 · function

```
void UE::IoStore::HTTP::Trace(const void *,ETrace Action,...)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1423553"></a>

## UE::IoStore::HTTP::GetIaxTraceChannel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 40 · function

```
const void * UE::IoStore::HTTP::GetIaxTraceChannel()
```

AST · строки 40–44

```
42 Вызывает UE_TRACE_CHANNEL(Iax)
43 Возвращает &Iax
```

<a id="sym-1423554"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 48 · function

```
void UE::IoStore::HTTP::Trace(...)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1423555"></a>

## UE::IoStore::HTTP::GetIaxTraceChannel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 49 · function

```
const void * UE::IoStore::HTTP::GetIaxTraceChannel()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 49–49

```
49 Возвращает nullptr
```

<a id="sym-1423556"></a>

## UE::IoStore::HTTP::GetNowMs

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 73 · function

```
uint32 UE::IoStore::HTTP::GetNowMs()
```

AST · строки 73–88

```
76 Объявляет — static uint64 Freq = 0;
77 Объявляет — static uint64 Base = 0;
78 Если (Freq == 0)
80   Записывает в Freq значение uint64(1.0 / FPlatformTime::GetSecondsPerCycle64())
81   Записывает в Base значение FPlatformTime::Cycles64()
83 Объявляет — uint64 NowBig = ((FPlatformTime::Cycles64() - Base) * 1000) / Freq;
84 Объявляет — uint32 NowMs = uint32(NowBig);
85 Вызывает check(NowMs == NowBig)
86 Возвращает NowMs + 1
```

<a id="sym-1423557"></a>

## UE::IoStore::HTTP::FOutcome::Ok

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 96 · prototype

```
FOutcome UE::IoStore::HTTP::FOutcome::Ok(int32 Result=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423573)

<a id="sym-1423558"></a>

## UE::IoStore::HTTP::FOutcome::Waiting

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 97 · prototype

```
FOutcome UE::IoStore::HTTP::FOutcome::Waiting(int32 Result=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423574)

<a id="sym-1423559"></a>

## UE::IoStore::HTTP::FOutcome::WaitBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 98 · prototype

```
FOutcome UE::IoStore::HTTP::FOutcome::WaitBuffer(int32 Result=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423575)

<a id="sym-1423560"></a>

## UE::IoStore::HTTP::FOutcome::WaitStream

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 99 · prototype

```
FOutcome UE::IoStore::HTTP::FOutcome::WaitStream(int32 Result=0)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423576)

<a id="sym-1423561"></a>

## UE::IoStore::HTTP::FOutcome::Error

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 100 · prototype

```
FOutcome UE::IoStore::HTTP::FOutcome::Error(const char * Message,int32 Code=-1)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423577)

<a id="sym-1423562"></a>

## UE::IoStore::HTTP::FOutcome::None

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 101 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::None()
```

Возвращает результат Error с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–101

```
101 Возвращает Error("")
```

<a id="sym-1423563"></a>

## UE::IoStore::HTTP::FOutcome::IsError

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 102 · function

```
bool UE::IoStore::HTTP::FOutcome::IsError() const
```

AST · строки 102–102

```
102 Возвращает Message < 0x8000'0000'0000
```

<a id="sym-1423564"></a>

## UE::IoStore::HTTP::FOutcome::IsWaiting

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 103 · function

```
bool UE::IoStore::HTTP::FOutcome::IsWaiting() const
```

AST · строки 103–103

```
103 Возвращает (Tag & WaitTag) == WaitTag
```

<a id="sym-1423565"></a>

## UE::IoStore::HTTP::FOutcome::IsWaitData

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 104 · function

```
bool UE::IoStore::HTTP::FOutcome::IsWaitData() const
```

AST · строки 104–104

```
104 Вызывает check(IsWaiting())
104 Возвращает (Tag & ~WaitTag) == 0
```

<a id="sym-1423566"></a>

## UE::IoStore::HTTP::FOutcome::IsWaitBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 105 · function

```
bool UE::IoStore::HTTP::FOutcome::IsWaitBuffer() const
```

AST · строки 105–105

```
105 Вызывает check(IsWaiting())
105 Возвращает (Tag & BufferTag) != 0
```

<a id="sym-1423567"></a>

## UE::IoStore::HTTP::FOutcome::IsWaitStream

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 106 · function

```
bool UE::IoStore::HTTP::FOutcome::IsWaitStream() const
```

AST · строки 106–106

```
106 Вызывает check(IsWaiting())
106 Возвращает (Tag & StreamTag) != 0
```

<a id="sym-1423568"></a>

## UE::IoStore::HTTP::FOutcome::IsOk

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 107 · function

```
bool UE::IoStore::HTTP::FOutcome::IsOk() const
```

Результат определяет оператор == для левого операнда Tag и правого операнда OkTag.

AST · строки 107–107

```
107 Возвращает Tag == OkTag
```

<a id="sym-1423569"></a>

## UE::IoStore::HTTP::FOutcome::GetMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 108 · function

```
FAnsiStringView UE::IoStore::HTTP::FOutcome::GetMessage() const
```

AST · строки 108–108

```
108 Вызывает check(IsError())
108 Возвращает (const char*)UPTRINT(Message)
```

<a id="sym-1423570"></a>

## UE::IoStore::HTTP::FOutcome::GetErrorCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 109 · function

```
int32 UE::IoStore::HTTP::FOutcome::GetErrorCode() const
```

AST · строки 109–109

```
109 Вызывает check(IsError())
109 Возвращает int32(Code)
```

<a id="sym-1423571"></a>

## UE::IoStore::HTTP::FOutcome::GetResult

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 110 · function

```
uint32 UE::IoStore::HTTP::FOutcome::GetResult() const
```

AST · строки 110–110

```
110 Вызывает check(!IsError())
110 Возвращает Result
```

<a id="sym-1423572"></a>

## UE::IoStore::HTTP::FOutcome::FOutcome

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 113 · prototype

```
UE::IoStore::HTTP::FOutcome::FOutcome()
```

Явное объявление · строки 113–113

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423573"></a>

## UE::IoStore::HTTP::FOutcome::Ok

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 134 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::Ok(int32 Result)
```

AST · строки 134–140

```
136 Объявляет — FOutcome Outcome;
137 Записывает в Outcome.Tag значение OkTag
138 Записывает в Outcome.Result значение Result
139 Возвращает Outcome
```

<a id="sym-1423574"></a>

## UE::IoStore::HTTP::FOutcome::Waiting

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 143 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::Waiting(int32 Result)
```

AST · строки 143–149

```
145 Объявляет — FOutcome Outcome;
146 Записывает в Outcome.Tag значение WaitTag
147 Записывает в Outcome.Result значение Result
148 Возвращает Outcome
```

<a id="sym-1423575"></a>

## UE::IoStore::HTTP::FOutcome::WaitBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 152 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::WaitBuffer(int32 Result)
```

AST · строки 152–159

```
155 Объявляет — FOutcome Outcome;
156 Записывает в Outcome.Tag значение WaitTag|BufferTag
157 Записывает в Outcome.Result значение Result
158 Возвращает Outcome
```

<a id="sym-1423576"></a>

## UE::IoStore::HTTP::FOutcome::WaitStream

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 162 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::WaitStream(int32 Result)
```

AST · строки 162–169

```
165 Объявляет — FOutcome Outcome;
166 Записывает в Outcome.Tag значение WaitTag|StreamTag
167 Записывает в Outcome.Result значение Result
168 Возвращает Outcome
```

<a id="sym-1423577"></a>

## UE::IoStore::HTTP::FOutcome::Error

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 172 · function

```
FOutcome UE::IoStore::HTTP::FOutcome::Error(const char * Message,int32 Code)
```

AST · строки 172–181

```
174 Вызывает check(Message != nullptr)
175 Вызывает check(Code <= 0xffff && Code >= -0xffff)
177 Объявляет — FOutcome Outcome;
178 Записывает в Outcome.Message значение UPTRINT(Message)
179 Записывает в Outcome.Code значение int16(Code)
180 Возвращает Outcome
```

<a id="sym-1423578"></a>

## UE::IoStore::HTTP::CrudeToInt

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 187 · function

```
int64 UE::IoStore::HTTP::CrudeToInt(FAnsiStringView View)
```

AST · строки 187–218

```
189 Операция — static_assert(Base == 10 || Base == 16);
194 Объявляет — int64 Value = 0x8000'0000'0000'0000ll;
195 Перебор — for (int32 c : View)
197   Объявляет — uint32 Digit = c - '0';
198   Если (Digit > 9u)
200     Если (Base != 16)
202       Выходит из ближайшего цикла или switch — break;
204     Иначе
206       Записывает в Digit значение (c | 0x20) - 'a'
207       Если (Digit > uint32('f' - 'a'))
209         Выходит из ближайшего цикла или switch — break;
211       Обновляет Digit операцией += с 10
214   Обновляет Value операцией *= с Base
215   Обновляет Value операцией += с Digit
217 Возвращает Value
```

<a id="sym-1423579"></a>

## UE::IoStore::HTTP::CrudeToInt

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 220 · prototype

```
int64 UE::IoStore::HTTP::CrudeToInt(const char *)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423580"></a>

## UE::IoStore::HTTP::FUrlOffsets::Slice::Slice

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 227 · prototype

```
UE::IoStore::HTTP::FUrlOffsets::Slice::Slice()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423581"></a>

## UE::IoStore::HTTP::FUrlOffsets::Slice::Slice

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 228 · function

```
UE::IoStore::HTTP::FUrlOffsets::Slice::Slice(int32 l,int32 r)
```

AST · строки 228–228

```
228 Инициализирует — : Left(uint8(l)), Right(uint8(r))
228 Пустое тело функции.
```

<a id="sym-1423582"></a>

## UE::IoStore::HTTP::FUrlOffsets::Slice::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 229 · function

```
FAnsiStringView UE::IoStore::HTTP::FUrlOffsets::Slice::Get(FAnsiStringView Url) const
```

Возвращает результат Url.Mid с аргументами Left, Right - Left. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает Url.Mid(Left, Right - Left)
```

<a id="sym-1423583"></a>

## UE::IoStore::HTTP::FUrlOffsets::Slice::operator bool

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 230 · function

```
UE::IoStore::HTTP::FUrlOffsets::Slice::operator bool() const
```

Результат определяет оператор > для левого операнда Left и правого операнда 0.

Границы Ctags · строки 230–230

```
230 Возвращает Left > 0
```

<a id="sym-1423584"></a>

## UE::IoStore::HTTP::FUrlOffsets::Slice::Len

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 231 · function

```
int32 UE::IoStore::HTTP::FUrlOffsets::Slice::Len() const
```

AST · строки 231–231

```
231 Возвращает Right - Left
```

<a id="sym-1423585"></a>

## UE::IoStore::HTTP::ParseUrl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 242 · function

```
int32 UE::IoStore::HTTP::ParseUrl(FAnsiStringView Url,FUrlOffsets & Out)
```

AST · строки 242–355

```
244 Если (Url.Len() < 5)
246   Возвращает -1
249 Записывает в Out значение {}
251 Объявляет — const char* Start = Url.GetData();
252 Объявляет — const char* Cursor = Start;
255 Объявляет — int32 i = 0;
256 Цикл — for (; i < 5; ++i)
258   Если (uint32(Cursor[i] - 'a') > uint32('z' - 'a'))
260     Выходит из ближайшего цикла или switch — break;
264 Записывает в Out.SchemeLength значение uint8(i)
265 Объявляет — FAnsiStringView Scheme = Url.Left(i);
266 Если (Scheme != "http" && Scheme != "https")
268   Возвращает -1
272 Если (Cursor[i] != ':' || Cursor[i + 1] != '/' || Cursor[i + 2] != '/')
274   Возвращает -1
276 Обновляет i операцией += с 3
278 Объявляет — struct { int32 c; int32 i; } Seps[2];
279 Объявляет — int32 SepCount = 0;
280 Цикл — for (; i < Url.Len(); ++i)
282   Объявляет — int32 c = Cursor[i];
283   Если (c < '-')
283     Выходит из ближайшего цикла или switch — break;
284   Если (c != ':' && c != '@' && c != '/')
284     Переходит к следующей итерации — continue;
285   Если (c == '/' || SepCount >= 2)
285     Выходит из ближайшего цикла или switch — break;
287   Если (c == '@' && SepCount)
289     Обновляет SepCount операцией -= с (Seps[SepCount - 1].c == ':')
291   Записывает в Seps[SepCount++] значение { c, i }
294 Если (i > 0xff || i <= Scheme.Len() + 3)
296   Возвращает -1
299 Если (i < Url.Len())
301   Записывает в Out.Path значение uint8(i)
304 Записывает в Out.HostName значение { uint8(Scheme.Len() + 3), uint8(i) }
306 Выбор ветви — switch (SepCount)
308   Ветка 0
309     Выходит из ближайшего цикла или switch — break;
311   Ветка 1
312     Если (Seps[0].c == ':')
314       Записывает в Out.Port значение { Seps[0].i + 1, i }
315       Записывает в Out.HostName.Right значение uint8(Seps[0].i)
317     Иначе
319       Записывает в Out.UserInfo значение { Out.HostName.Left, Seps[0].i }
320       Обновляет Out.HostName.Left операцией += с uint8(Seps[0].i + 1)
321       Обновляет Out.HostName.Right операцией += с uint8(Seps[0].i + 1)
323     Выходит из ближайшего цикла или switch — break;
325   Ветка 2
326     Если ((Seps[0].c != '@') | (Seps[1].c != ':'))
328       Возвращает -1
330     Записывает в Out.UserInfo значение { Out.HostName.Left, Seps[0].i }
331     Записывает в Out.Port.Left значение uint8(Seps[1].i + 1)
332     Записывает в Out.Port.Right значение Out.HostName.Right
333     Записывает в Out.HostName.Left значение Out.UserInfo.Right + 1
334     Записывает в Out.HostName.Right значение Out.Port.Left - 1
335     Выходит из ближайшего цикла или switch — break;
337   Ветка default
338     Возвращает -1
341 Объявляет — bool Bad = false;
342 Обновляет Bad операцией |= с (Out.HostName.Len() == 0)
343 Обновляет Bad операцией |= с bool(int32(Out.UserInfo) & (Out.UserInfo.Len() == 0))
345 Если (Out.Port.Left)
347   Обновляет Bad операцией |= с (Out.Port.Len() == 0)
348   Цикл — for (int32 j = 0, n = Out.Port.Len(); j < n; ++j)
350     Обновляет Bad операцией |= с (uint32(Start[Out.Port.Left + j] - '0') > 9)
354 Возвращает Bad ? -1 : 1
```

<a id="sym-1423586"></a>

## UE::IoStore::HTTP::FBuffer::FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 371 · prototype

```
UE::IoStore::HTTP::FBuffer::FBuffer()
```

Явное объявление · строки 371–371

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423587"></a>

## UE::IoStore::HTTP::FBuffer::FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 372 · prototype

```
UE::IoStore::HTTP::FBuffer::FBuffer(char * InData,uint32 InMax)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423602)

<a id="sym-1423588"></a>

## UE::IoStore::HTTP::FBuffer::~FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 373 · prototype

```
UE::IoStore::HTTP::FBuffer::~FBuffer()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423603)

<a id="sym-1423589"></a>

## UE::IoStore::HTTP::FBuffer::Resize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 374 · prototype

```
void UE::IoStore::HTTP::FBuffer::Resize(uint32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423604)

<a id="sym-1423590"></a>

## UE::IoStore::HTTP::FBuffer::GetData

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 375 · prototype

```
const char * UE::IoStore::HTTP::FBuffer::GetData() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423606)

<a id="sym-1423591"></a>

## UE::IoStore::HTTP::FBuffer::GetSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 376 · prototype

```
uint32 UE::IoStore::HTTP::FBuffer::GetSize() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423607)

<a id="sym-1423592"></a>

## UE::IoStore::HTTP::FBuffer::Alloc

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 377 · prototype

```
T * UE::IoStore::HTTP::FBuffer::Alloc(uint32 Count=1)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423609)

<a id="sym-1423593"></a>

## UE::IoStore::HTTP::FBuffer::GetMutableFree

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 378 · prototype

```
FMutableSection UE::IoStore::HTTP::FBuffer::GetMutableFree(uint32 MinSize,uint32 PageSize=256)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423610)

<a id="sym-1423594"></a>

## UE::IoStore::HTTP::FBuffer::AdvanceUsed

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 379 · prototype

```
void UE::IoStore::HTTP::FBuffer::AdvanceUsed(uint32 Delta)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423611)

<a id="sym-1423595"></a>

## UE::IoStore::HTTP::FBuffer::GetCapacity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 382 · prototype

```
uint32 UE::IoStore::HTTP::FBuffer::GetCapacity() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423608)

<a id="sym-1423596"></a>

## UE::IoStore::HTTP::FBuffer::GetDataPtr

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 383 · prototype

```
char * UE::IoStore::HTTP::FBuffer::GetDataPtr()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423605)

<a id="sym-1423597"></a>

## UE::IoStore::HTTP::FBuffer::Extend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 384 · prototype

```
void UE::IoStore::HTTP::FBuffer::Extend(uint32 AtLeast,uint32 PageSize)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423612)

<a id="sym-1423598"></a>

## UE::IoStore::HTTP::FBuffer::FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 398 · prototype

```
UE::IoStore::HTTP::FBuffer::FBuffer(FBuffer &&)
```

Явное объявление · строки 398–398

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423599"></a>

## UE::IoStore::HTTP::FBuffer::FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 399 · prototype

```
UE::IoStore::HTTP::FBuffer::FBuffer(const FBuffer &)
```

Явное объявление · строки 399–399

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423600"></a>

## UE::IoStore::HTTP::FBuffer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 400 · prototype

```
FBuffer & UE::IoStore::HTTP::FBuffer::operator =(const FBuffer &)
```

Явное объявление · строки 400–400

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423601"></a>

## UE::IoStore::HTTP::FBuffer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 401 · prototype

```
FBuffer & UE::IoStore::HTTP::FBuffer::operator =(FBuffer && Rhs)
```

Явное объявление · строки 401–401

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423602"></a>

## UE::IoStore::HTTP::FBuffer::FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 405 · function

```
UE::IoStore::HTTP::FBuffer::FBuffer(char * InData,uint32 InMax)
```

AST · строки 405–410

```
406 Инициализирует — : Data(UPTRINT(InData)) , Max(InMax)
409 Записывает в Inline значение 1
```

<a id="sym-1423603"></a>

## UE::IoStore::HTTP::FBuffer::~FBuffer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 413 · function

```
UE::IoStore::HTTP::FBuffer::~FBuffer()
```

AST · строки 413–419

```
415 Если (Data && !Inline)
417   Вызывает FMemory::Free(GetDataPtr())
```

<a id="sym-1423604"></a>

## UE::IoStore::HTTP::FBuffer::Resize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 422 · function

```
void UE::IoStore::HTTP::FBuffer::Resize(uint32 Size)
```

AST · строки 422–426

```
424 Вызывает check(Size <= Max)
425 Записывает в Used значение Size
```

<a id="sym-1423605"></a>

## UE::IoStore::HTTP::FBuffer::GetDataPtr

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 429 · function

```
char * UE::IoStore::HTTP::FBuffer::GetDataPtr()
```

AST · строки 429–432

```
431 Возвращает (char*)Data
```

<a id="sym-1423606"></a>

## UE::IoStore::HTTP::FBuffer::GetData

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 435 · function

```
const char * UE::IoStore::HTTP::FBuffer::GetData() const
```

AST · строки 435–438

```
437 Возвращает (char*)Data
```

<a id="sym-1423607"></a>

## UE::IoStore::HTTP::FBuffer::GetSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 441 · function

```
uint32 UE::IoStore::HTTP::FBuffer::GetSize() const
```

AST · строки 441–444

```
443 Возвращает Used
```

<a id="sym-1423608"></a>

## UE::IoStore::HTTP::FBuffer::GetCapacity

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 447 · function

```
uint32 UE::IoStore::HTTP::FBuffer::GetCapacity() const
```

AST · строки 447–450

```
449 Возвращает Max
```

<a id="sym-1423609"></a>

## UE::IoStore::HTTP::FBuffer::Alloc

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 454 · function

```
T * UE::IoStore::HTTP::FBuffer::Alloc(uint32 Count)
```

AST · строки 454–471

```
456 Объявляет — uint32 AlignBias = uint32(Data + Used) & (alignof(T) - 1);
457 Если (AlignBias)
459   Записывает в AlignBias значение alignof(T) - AlignBias
462 Объявляет — uint32 PotentialUsed = Used + AlignBias + (sizeof(T) * Count);
463 Если (PotentialUsed > Max)
465   Вызывает Extend(PotentialUsed, 256)
468 Объявляет — void* Ret = GetDataPtr() + Used + AlignBias;
469 Записывает в Used значение PotentialUsed
470 Возвращает (T*)Ret
```

<a id="sym-1423610"></a>

## UE::IoStore::HTTP::FBuffer::GetMutableFree

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 474 · function

```
FBuffer::FMutableSection UE::IoStore::HTTP::FBuffer::GetMutableFree(uint32 MinSize,uint32 PageSize)
```

AST · строки 474–485

```
476 Записывает в MinSize значение (MinSize == 0 && Used == Max) ? PageSize : MinSize
478 Объявляет — uint32 PotentialUsed = Used + MinSize;
479 Если (PotentialUsed > Max)
481   Вызывает Extend(PotentialUsed, PageSize)
484 Возвращает FMutableSection{ GetDataPtr() + Used, Max - Used }
```

<a id="sym-1423611"></a>

## UE::IoStore::HTTP::FBuffer::AdvanceUsed

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 488 · function

```
void UE::IoStore::HTTP::FBuffer::AdvanceUsed(uint32 Delta)
```

AST · строки 488–492

```
490 Обновляет Used операцией += с Delta
491 Вызывает check(Used <= Max)
```

<a id="sym-1423612"></a>

## UE::IoStore::HTTP::FBuffer::Extend

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 495 · function

```
void UE::IoStore::HTTP::FBuffer::Extend(uint32 AtLeast,uint32 PageSize)
```

AST · строки 495–512

```
497 Вызывает checkSlow(((PageSize - 1) & PageSize) == 0)
499 Операция — --PageSize
500 Записывает в Max значение (AtLeast + PageSize) & ~PageSize
502 Если (!Inline)
504   Записывает в Data значение UPTRINT(FMemory::Realloc(GetDataPtr(), Max, alignof(FBuffer)))
505   Завершает вызов без значения
508 Объявляет — const char* PrevData = GetDataPtr();
509 Записывает в Data значение UPTRINT(FMemory::Malloc(Max, alignof(FBuffer)))
510 Вызывает ::memcpy(GetDataPtr(), PrevData, Used)
511 Записывает в Inline значение 0
```

<a id="sym-1423613"></a>

## UE::IoStore::HTTP::ThrottleTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 519 · prototype

```
void UE::IoStore::HTTP::ThrottleTest(FAnsiStringView)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423791)

<a id="sym-1423614"></a>

## UE::IoStore::HTTP::FThrottler::FThrottler

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 525 · prototype

```
UE::IoStore::HTTP::FThrottler::FThrottler()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423619)

<a id="sym-1423615"></a>

## UE::IoStore::HTTP::FThrottler::SetLimit

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 526 · prototype

```
void UE::IoStore::HTTP::FThrottler::SetLimit(uint32 KiBPerSec)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423620)

<a id="sym-1423616"></a>

## UE::IoStore::HTTP::FThrottler::GetAllowance

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 527 · prototype

```
int32 UE::IoStore::HTTP::FThrottler::GetAllowance()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423621)

<a id="sym-1423617"></a>

## UE::IoStore::HTTP::FThrottler::ReturnUnused

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 528 · prototype

```
void UE::IoStore::HTTP::FThrottler::ReturnUnused(int32 Unused)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423623)

<a id="sym-1423618"></a>

## UE::IoStore::HTTP::FThrottler::GetAllowance

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 532 · prototype

```
int32 UE::IoStore::HTTP::FThrottler::GetAllowance(int64 CycleDelta)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423622)

<a id="sym-1423619"></a>

## UE::IoStore::HTTP::FThrottler::FThrottler

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 545 · function

```
UE::IoStore::HTTP::FThrottler::FThrottler()
```

AST · строки 545–549

```
547 Записывает в CycleFreq значение int64(1.0 / FPlatformTime::GetSecondsPerCycle64())
548 Вызывает check(CycleFreq >> SLICES_POW2)
```

<a id="sym-1423620"></a>

## UE::IoStore::HTTP::FThrottler::SetLimit

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 552 · function

```
void UE::IoStore::HTTP::FThrottler::SetLimit(uint32 KiBPerSec)
```

AST · строки 552–561

```
555 Записывает в KiBPerSec значение (KiBPerSec < (512 << 10)) ? KiBPerSec : 0
556 Если (KiBPerSec)
558   Записывает в KiBPerSec значение FMath::Max(KiBPerSec, 1u << SLICES_POW2)
560 Записывает в Limit значение KiBPerSec << 10
```

<a id="sym-1423621"></a>

## UE::IoStore::HTTP::FThrottler::GetAllowance

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 564 · function

```
int32 UE::IoStore::HTTP::FThrottler::GetAllowance()
```

AST · строки 564–570

```
566 Объявляет — int64 Cycle = FPlatformTime::Cycles64();
567 Объявляет — int64 CycleDelta = Cycle - CycleLast;
568 Записывает в CycleLast значение Cycle
569 Возвращает GetAllowance(CycleDelta)
```

<a id="sym-1423622"></a>

## UE::IoStore::HTTP::FThrottler::GetAllowance

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 573 · function

```
int32 UE::IoStore::HTTP::FThrottler::GetAllowance(int64 CycleDelta)
```

AST · строки 573–591

```
575 Если (Limit == 0)
577   Возвращает LIMITLESS
580 Объявляет — int64 CycleSlice = CycleFreq >> SLICES_POW2;
581 Записывает в CycleDelta значение FMath::Min(CycleDelta, CycleSlice)
582 Обновляет CyclePeriod операцией -= с CycleDelta
583 Если (CyclePeriod > 0)
585   Возвращает 0 - int32((CyclePeriod * 1000ll) / CycleFreq)
587 Обновляет CyclePeriod операцией += с CycleSlice
589 Объявляет — int32 Released = Limit >> SLICES_POW2;
590 Возвращает Released
```

<a id="sym-1423623"></a>

## UE::IoStore::HTTP::FThrottler::ReturnUnused

Source/Runtime/Experimental/IoStore/HttpClient/Private/Misc.inl, строка 594 · function

```
void UE::IoStore::HTTP::FThrottler::ReturnUnused(int32 Unused)
```

AST · строки 594–603

```
596 Если (Limit == 0 || Unused == 0)
598   Завершает вызов без значения
601 Объявляет — int64 CycleReturn = (CycleFreq * Unused) / Limit;
602 Обновляет CycleLast операцией -= с CycleReturn
```

<a id="sym-1423624"></a>

## UE::IoStore::HTTP::FPeer::FPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 47 · prototype

```
UE::IoStore::HTTP::FPeer::FPeer()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423625"></a>

## UE::IoStore::HTTP::FPeer::FPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 48 · prototype

```
UE::IoStore::HTTP::FPeer::FPeer(FSocket InSocket)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423631)

<a id="sym-1423626"></a>

## UE::IoStore::HTTP::FPeer::GetRecvSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 49 · function

```
uint64 UE::IoStore::HTTP::FPeer::GetRecvSize() const
```

Возвращает результат Socket.GetRecvSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–49

```
49 Возвращает Socket.GetRecvSize()
```

<a id="sym-1423627"></a>

## UE::IoStore::HTTP::FPeer::GetWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 50 · function

```
FWaitable UE::IoStore::HTTP::FPeer::GetWaitable() const
```

Возвращает результат Socket.GetWaitable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает Socket.GetWaitable()
```

<a id="sym-1423628"></a>

## UE::IoStore::HTTP::FPeer::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 51 · function

```
FOutcome UE::IoStore::HTTP::FPeer::Send(const char * Data,int32 Size)
```

Возвращает результат Socket.Send с аргументами Data, Size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает Socket.Send(Data, Size)
```

<a id="sym-1423629"></a>

## UE::IoStore::HTTP::FPeer::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 52 · function

```
FOutcome UE::IoStore::HTTP::FPeer::Recv(char * Out,int32 MaxSize)
```

Возвращает результат Socket.Recv с аргументами Out, MaxSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает Socket.Recv(Out, MaxSize)
```

<a id="sym-1423630"></a>

## UE::IoStore::HTTP::FPeer::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 53 · function

```
bool UE::IoStore::HTTP::FPeer::IsValid() const
```

Возвращает результат Socket.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–53

```
53 Возвращает Socket.IsValid()
```

<a id="sym-1423631"></a>

## UE::IoStore::HTTP::FPeer::FPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 60 · function

```
UE::IoStore::HTTP::FPeer::FPeer(FSocket InSocket)
```

AST · строки 60–63

```
61 Инициализирует — : Socket(MoveTemp(InSocket))
62 Пустое тело функции.
```

<a id="sym-1423632"></a>

## UE::IoStore::HTTP::Ssl_ContextDestroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 70 · function

```
void UE::IoStore::HTTP::Ssl_ContextDestroy(UPTRINT Handle)
```

AST · строки 70–74

```
72 Объявляет — auto* Context = (SSL_CTX*)Handle;
73 Вызывает SSL_CTX_free(Context)
```

<a id="sym-1423633"></a>

## UE::IoStore::HTTP::Ssl_ContextProvision

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 77 · function

```
uint32 UE::IoStore::HTTP::Ssl_ContextProvision(SSL_CTX * Context)
```

AST · строки 77–115

```
79 Объявляет — uint32 NumAdded = 0;
81 Ветка препроцессора — #if PLATFORM_WINDOWS
82   Объявляет — HANDLE StoreHandle = CertOpenSystemStoreW(0, L"ROOT");
83   Цикл — for (PCCERT_CONTEXT CertContext = nullptr;;)
85     Записывает в CertContext значение CertEnumCertificatesInStore(StoreHandle, CertContext)
86     Если (CertContext == nullptr)
88       Выходит из ближайшего цикла или switch — break;
91     Если ((CertContext->dwCertEncodingType & X509_ASN_ENCODING) == 0)
93       Переходит к следующей итерации — continue;
96     Объявляет — const uint8* CertData = (uint8*)(CertContext->pbCertEncoded);
97     Объявляет — uint32 CertSize = CertContext->cbCertEncoded;
98     Объявляет — X509* FiveOhNine = d2i_X509(nullptr, &CertData, CertSize);
99     Если (FiveOhNine == nullptr)
101       Переходит к следующей итерации — continue;
104     Объявляет — X509_STORE* Store = SSL_CTX_get_cert_store(Context);
105     Объявляет — int32 Result = X509_STORE_add_cert(Store, FiveOhNine);
106     Обновляет NumAdded операцией += с (Result == 1)
108     Вызывает X509_free(FiveOhNine)
111   Вызывает CertCloseStore(StoreHandle, 0)
114 Возвращает NumAdded
```

<a id="sym-1423634"></a>

## UE::IoStore::HTTP::Ssl_ContextProvision

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 118 · function

```
uint32 UE::IoStore::HTTP::Ssl_ContextProvision(SSL_CTX * Context,FMemoryView PemData)
```

AST · строки 118–142

```
120 Объявляет — const void* Data = PemData.GetData();
121 Объявляет — uint32 Size = uint32(PemData.GetSize());
122 Объявляет — BIO* Bio = BIO_new_mem_buf(Data, Size);
124 Объявляет — uint32 NumAdded = 0;
125 Цикл с условием — while (true)
127   Объявляет — X509* FiveOhNine = PEM_read_bio_X509(Bio, nullptr, 0, nullptr);
128   Если (FiveOhNine == nullptr)
130     Выходит из ближайшего цикла или switch — break;
133   Объявляет — X509_STORE* Store = SSL_CTX_get_cert_store(Context);
134   Объявляет — int32 Result = X509_STORE_add_cert(Store, FiveOhNine);
135   Обновляет NumAdded операцией += с (Result == 1)
137   Вызывает X509_free(FiveOhNine)
140 Вызывает BIO_free(Bio)
141 Возвращает NumAdded
```

<a id="sym-1423635"></a>

## UE::IoStore::HTTP::Ssl_ContextCreate

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 145 · function

```
UPTRINT UE::IoStore::HTTP::Ssl_ContextCreate(FMemoryView PemData)
```

AST · строки 145–201

```
147 Если (static bool InitOnce = false; !InitOnce)
152   Объявляет — uint64 InitOpts = OPENSSL_INIT_NO_ATEXIT;
153   Вызывает OPENSSL_init_ssl(InitOpts, nullptr)
154   Записывает в InitOnce значение true
157 Объявляет — auto* Method = TLS_client_method();
158 Объявляет — SSL_CTX* Context = SSL_CTX_new(Method);
159 Вызывает checkf(Context != nullptr, TEXT("ERR_get_error() == %ld"), ERR_get_error())
161 Вызывает SSL_CTX_set_options(Context, SSL_OP_NO_SSLv2|SSL_OP_NO_SSLv3)
163 Объявляет — uint32 NumAdded;
164 Если (!PemData.IsEmpty())
166   Записывает в NumAdded значение Ssl_ContextProvision(Context, PemData)
168 Иначе
170   Записывает в NumAdded значение Ssl_ContextProvision(Context)
173 Если (NumAdded == 0)
175   Вызывает SSL_CTX_free(Context)
176   Возвращает 0
179 Ветка препроцессора — #if defined(IAS_HTTP_EXPLICIT_VERIFY_TIME)
180   Если (X509_VERIFY_PARAM* VerifyParam = SSL_CTX_get0_param(Context); VerifyParam != nullptr)
182     Объявляет — int32 AliasTown;
183     Объявляет — std::tm Utc = {};
184     Вызывает FPlatformTime::UtcTime( Utc.tm_year, Utc.tm_mon, AliasTown, Utc.tm_mday, Utc.tm_hour, Utc.tm_min, AliasTown, AliasTown )
191     Обновляет Utc.tm_year операцией -= с 1900
192     Обновляет Utc.tm_mon операцией -= с 1
194     Объявляет — time_t Now = std::mktime(&Utc);
196     Вызывает X509_VERIFY_PARAM_set_time(VerifyParam, Now)
200 Возвращает UPTRINT(Context)
```

<a id="sym-1423636"></a>

## UE::IoStore::HTTP::Ssl_ContextCertNum

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 204 · function

```
int32 UE::IoStore::HTTP::Ssl_ContextCertNum(UPTRINT Handle)
```

AST · строки 204–210

```
206 Объявляет — auto* Context = (SSL_CTX*)Handle;
207 Объявляет — X509_STORE* Store = SSL_CTX_get_cert_store(Context);
208 Операция — STACK_OF(X509_OBJECT)* Objects = X509_STORE_get0_objects(Store)
209 Возвращает sk_X509_OBJECT_num(Objects)
```

<a id="sym-1423637"></a>

## UE::IoStore::HTTP::Ssl_BioWrite

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 213 · function

```
int32 UE::IoStore::HTTP::Ssl_BioWrite(BIO * Bio,const char * Data,size_t Size,size_t * BytesWritten)
```

AST · строки 213–233

```
215 Записывает в *BytesWritten значение 0
216 Вызывает BIO_clear_retry_flags(Bio)
218 Объявляет — auto* Peer = (FPeer*)BIO_get_data(Bio);
219 Объявляет — FOutcome Outcome = Peer->Send(Data, int32(Size));
220 Если (Outcome.IsWaiting())
222   Вызывает BIO_set_retry_write(Bio)
223   Возвращает 0
226 Если (Outcome.IsError())
228   Возвращает -1
231 Записывает в *BytesWritten значение Outcome.GetResult()
232 Возвращает 1
```

<a id="sym-1423638"></a>

## UE::IoStore::HTTP::Ssl_BioRead

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 236 · function

```
int32 UE::IoStore::HTTP::Ssl_BioRead(BIO * Bio,char * Data,size_t Size,size_t * BytesRead)
```

AST · строки 236–256

```
238 Записывает в *BytesRead значение 0
239 Вызывает BIO_clear_retry_flags(Bio)
241 Объявляет — auto* Peer = (FPeer*)BIO_get_data(Bio);
242 Объявляет — FOutcome Outcome = Peer->Recv(Data, int32(Size));
243 Если (Outcome.IsWaiting())
245   Вызывает BIO_set_retry_read(Bio)
246   Возвращает 0
249 Если (Outcome.IsError())
251   Возвращает -1
254 Записывает в *BytesRead значение Outcome.GetResult()
255 Возвращает 1
```

<a id="sym-1423639"></a>

## UE::IoStore::HTTP::Ssl_BioControl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 259 · function

```
long UE::IoStore::HTTP::Ssl_BioControl(BIO *,int Cmd,long,void *)
```

AST · строки 259–262

```
261 Возвращает (Cmd == BIO_CTRL_FLUSH) ? 1 : 0
```

<a id="sym-1423640"></a>

## UE::IoStore::HTTP::Ssl_Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 265 · function

```
SSL * UE::IoStore::HTTP::Ssl_Create(FCertRootsRef Certs,const char * HostName=nullptr)
```

AST · строки 265–302

```
267 Операция — static_assert(OPENSSL_VERSION_NUMBER >= 0x10100000L, "version supporting autoinit required");
269 Если (Certs == ECertRootsRefType::Default)
271   Записывает в Certs значение FCertRoots::Explicit(GDefaultCertRoots)
272   Вызывает check(Certs != 0)
274 Объявляет — auto* Context = (SSL_CTX*)Certs;
276 Объявляет — static BIO_METHOD* BioMethod = nullptr;
277 Если (BioMethod == nullptr)
279   Объявляет — int32 BioId = BIO_get_new_index() | BIO_TYPE_SOURCE_SINK;
280   Записывает в BioMethod значение BIO_meth_new(BioId, "IasBIO")
281   Вызывает BIO_meth_set_write_ex(BioMethod, Ssl_BioWrite)
282   Вызывает BIO_meth_set_read_ex(BioMethod, Ssl_BioRead)
283   Вызывает BIO_meth_set_ctrl(BioMethod, Ssl_BioControl)
286 Объявляет — BIO* Bio = BIO_new(BioMethod);
290 Объявляет — SSL* Ssl = SSL_new(Context);
291 Вызывает SSL_set_connect_state(Ssl)
292 Вызывает SSL_set0_rbio(Ssl, Bio)
293 Вызывает SSL_set0_wbio(Ssl, Bio)
294 Вызывает BIO_up_ref(Bio)
296 Если (HostName != nullptr)
298   Вызывает SSL_set_tlsext_host_name(Ssl, HostName)
301 Возвращает Ssl
```

<a id="sym-1423641"></a>

## UE::IoStore::HTTP::Ssl_Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 305 · function

```
void UE::IoStore::HTTP::Ssl_Destroy(SSL * Ssl)
```

Передаёт управление SSL_free с аргументами Ssl. Сам вызов записан как отдельная инструкция.

AST · строки 305–308

```
307 Вызывает SSL_free(Ssl)
```

<a id="sym-1423642"></a>

## UE::IoStore::HTTP::Ssl_AssociatePeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 311 · function

```
void UE::IoStore::HTTP::Ssl_AssociatePeer(SSL * Ssl,FPeer * Peer)
```

AST · строки 311–316

```
313 Объявляет — BIO* Bio = SSL_get_rbio(Ssl);
314 Вызывает check(Bio == SSL_get_wbio(Ssl))
315 Вызывает BIO_set_data(Bio, Peer)
```

<a id="sym-1423643"></a>

## UE::IoStore::HTTP::Ssl_SetupAlpn

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 319 · function

```
void UE::IoStore::HTTP::Ssl_SetupAlpn(SSL * Ssl,int32 HttpVersion)
```

AST · строки 319–331

```
321 Объявляет — FAnsiStringView AlpnProtos;
322 Выбор ветви — switch (HttpVersion)
324   Ветка 1
324     Записывает в AlpnProtos значение "\x08" "http/1.1"
324     Выходит из ближайшего цикла или switch — break;
325   Ветка 2
325     Записывает в AlpnProtos значение "\x02" "h2"
325     Выходит из ближайшего цикла или switch — break;
326   Ветка default
326     Выходит из ближайшего цикла или switch — break;
329 Вызывает check(!AlpnProtos.IsEmpty())
330 Вызывает SSL_set_alpn_protos(Ssl, (uint8*)(AlpnProtos.GetData()), int32(AlpnProtos.Len()))
```

<a id="sym-1423644"></a>

## UE::IoStore::HTTP::Ssl_GetProtocolVersion

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 334 · function

```
int32 UE::IoStore::HTTP::Ssl_GetProtocolVersion(SSL * Ssl)
```

AST · строки 334–369

```
336 Объявляет — int32 Proto = 1;
338 Объявляет — const char* AlpnProto = nullptr;
339 Объявляет — uint32 AlpnProtoLen;
340 Вызывает SSL_get0_alpn_selected(Ssl, &(const uint8*&)AlpnProto, &AlpnProtoLen)
341 Если (AlpnProto == nullptr)
343   Возвращает Proto
346 Объявляет — FAnsiStringView Needle(AlpnProto, AlpnProtoLen);
347 Объявляет — FAnsiStringView Candidates[] = { "http/1.1", "h2", };
351 Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(Candidates); ++i)
353   Объявляет — const FAnsiStringView& Candidate = Candidates[i];
354   Если (AlpnProtoLen != uint32(Candidate.Len()))
356     Переходит к следующей итерации — continue;
359   Если (Candidate != Needle)
361     Переходит к следующей итерации — continue;
364   Записывает в Proto значение i + 1
365   Выходит из ближайшего цикла или switch — break;
368 Возвращает Proto
```

<a id="sym-1423645"></a>

## UE::IoStore::HTTP::Ssl_GetOutcome

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 372 · function

```
FOutcome UE::IoStore::HTTP::Ssl_GetOutcome(SSL * Ssl,int32 SslResult,const char * Message="tls error")
```

AST · строки 372–380

```
374 Объявляет — int32 Error = SSL_get_error(Ssl, SslResult);
375 Если (Error != SSL_ERROR_WANT_READ && Error != SSL_ERROR_WANT_WRITE)
377   Возвращает FOutcome::Error(Message, Error)
379 Возвращает FOutcome::Waiting()
```

<a id="sym-1423646"></a>

## UE::IoStore::HTTP::Ssl_Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 383 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Handshake(SSL * Ssl)
```

AST · строки 383–405

```
385 Объявляет — int32 Result = SSL_do_handshake(Ssl);
386 Если (Result == 0)
386   Возвращает FOutcome::Error("unsuccessful tls handshake")
387 Если (Result != 1)
387   Возвращает Ssl_GetOutcome(Ssl, Result, "tls handshake error")
389 Записывает в Result значение SSL_get_verify_result(Ssl)
390 Если (Result == X509_V_OK)
392   Возвращает FOutcome::Ok()
395 Объявляет — const char* Msg;
396 Выбор ветви — switch (Result)
398   Ветка X509_V_ERR_CERT_HAS_EXPIRED
398     Записывает в Msg значение "certificate has expired (check local date)"
398     Выходит из ближайшего цикла или switch — break;
399   Ветка X509_V_ERR_CERT_NOT_YET_VALID
399     Записывает в Msg значение "certificate not yet valid (check local date)"
399     Выходит из ближайшего цикла или switch — break;
400   Ветка X509_V_ERR_DEPTH_ZERO_SELF_SIGNED_CERT
400     Записывает в Msg значение "self-signed certificate"
400     Выходит из ближайшего цикла или switch — break;
401   Ветка X509_V_ERR_SELF_SIGNED_CERT_IN_CHAIN
401     Записывает в Msg значение "self-signed certificate in chain"
401     Выходит из ближайшего цикла или switch — break;
402   Ветка default
402     Записывает в Msg значение "x509 verification error"
402     Выходит из ближайшего цикла или switch — break;
404 Возвращает FOutcome::Error(Msg, Result)
```

<a id="sym-1423647"></a>

## UE::IoStore::HTTP::Ssl_Write

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 408 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Write(SSL * Ssl,const char * Data,int32 Size)
```

AST · строки 408–412

```
410 Объявляет — int32 Result = SSL_write(Ssl, Data, Size);
411 Возвращает (Result > 0) ? FOutcome::Ok(Result) : Ssl_GetOutcome(Ssl, Result)
```

<a id="sym-1423648"></a>

## UE::IoStore::HTTP::Ssl_Read

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 415 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Read(SSL * Ssl,char * Out,int32 MaxSize)
```

AST · строки 415–419

```
417 Объявляет — int32 Result = SSL_read(Ssl, Out, MaxSize);
418 Возвращает (Result > 0) ? FOutcome::Ok(Result) : Ssl_GetOutcome(Ssl, Result)
```

<a id="sym-1423649"></a>

## UE::IoStore::HTTP::Ssl_ContextDestroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 424 · function

```
void UE::IoStore::HTTP::Ssl_ContextDestroy(...)
```

AST · строки 424–424

```
424 Пустое тело функции.
```

<a id="sym-1423650"></a>

## UE::IoStore::HTTP::Ssl_ContextCreate

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 425 · function

```
UPTRINT UE::IoStore::HTTP::Ssl_ContextCreate(...)
```

AST · строки 425–425

```
425 Возвращает 0
```

<a id="sym-1423651"></a>

## UE::IoStore::HTTP::Ssl_ContextCertNum

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 426 · function

```
int32 UE::IoStore::HTTP::Ssl_ContextCertNum(...)
```

AST · строки 426–426

```
426 Возвращает 0
```

<a id="sym-1423652"></a>

## UE::IoStore::HTTP::Ssl_Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 427 · function

```
SSL * UE::IoStore::HTTP::Ssl_Create(...)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 427–427

```
427 Возвращает nullptr
```

<a id="sym-1423653"></a>

## UE::IoStore::HTTP::Ssl_Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 428 · function

```
void UE::IoStore::HTTP::Ssl_Destroy(...)
```

AST · строки 428–428

```
428 Пустое тело функции.
```

<a id="sym-1423654"></a>

## UE::IoStore::HTTP::Ssl_AssociatePeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 429 · function

```
void UE::IoStore::HTTP::Ssl_AssociatePeer(...)
```

AST · строки 429–429

```
429 Пустое тело функции.
```

<a id="sym-1423655"></a>

## UE::IoStore::HTTP::Ssl_SetupAlpn

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 430 · function

```
void UE::IoStore::HTTP::Ssl_SetupAlpn(...)
```

AST · строки 430–430

```
430 Пустое тело функции.
```

<a id="sym-1423656"></a>

## UE::IoStore::HTTP::Ssl_GetProtocolVersion

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 431 · function

```
int32 UE::IoStore::HTTP::Ssl_GetProtocolVersion(...)
```

AST · строки 431–431

```
431 Возвращает 1
```

<a id="sym-1423657"></a>

## UE::IoStore::HTTP::Ssl_Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 432 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Handshake(...)
```

Возвращает результат FOutcome::Error с аргументами "!impl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 432–432

```
432 Возвращает FOutcome::Error("!impl")
```

<a id="sym-1423658"></a>

## UE::IoStore::HTTP::Ssl_Write

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 433 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Write(...)
```

Возвращает результат FOutcome::Error с аргументами "!impl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 433–433

```
433 Возвращает FOutcome::Error("!impl")
```

<a id="sym-1423659"></a>

## UE::IoStore::HTTP::Ssl_Read

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 434 · function

```
FOutcome UE::IoStore::HTTP::Ssl_Read(...)
```

Возвращает результат FOutcome::Error с аргументами "!impl". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–434

```
434 Возвращает FOutcome::Error("!impl")
```

<a id="sym-1423660"></a>

## UE::IoStore::HTTP::FCertRoots::~FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 441 · function

```
UE::IoStore::HTTP::FCertRoots::~FCertRoots()
```

AST · строки 441–447

```
443 Если (Handle != 0)
445   Вызывает Ssl_ContextDestroy(Handle)
```

<a id="sym-1423661"></a>

## UE::IoStore::HTTP::FCertRoots::FCertRoots

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 450 · function

```
UE::IoStore::HTTP::FCertRoots::FCertRoots(FMemoryView PemData)
```

AST · строки 450–453

```
452 Записывает в Handle значение Ssl_ContextCreate(PemData)
```

<a id="sym-1423662"></a>

## UE::IoStore::HTTP::FCertRoots::Num

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 456 · function

```
int32 UE::IoStore::HTTP::FCertRoots::Num() const
```

AST · строки 456–464

```
458 Если (Handle == 0)
460   Возвращает -1
463 Возвращает Ssl_ContextCertNum(Handle)
```

<a id="sym-1423663"></a>

## UE::IoStore::HTTP::FCertRoots::SetDefault

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 467 · function

```
void UE::IoStore::HTTP::FCertRoots::SetDefault(FCertRoots && CertRoots)
```

AST · строки 467–471

```
469 Вызывает check(GDefaultCertRoots.IsValid() != CertRoots.IsValid())
470 Записывает в GDefaultCertRoots значение MoveTemp(CertRoots)
```

<a id="sym-1423664"></a>

## UE::IoStore::HTTP::FCertRoots::NoTls

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 474 · function

```
FCertRootsRef UE::IoStore::HTTP::FCertRoots::NoTls()
```

AST · строки 474–477

```
476 Возвращает ECertRootsRefType::None
```

<a id="sym-1423665"></a>

## UE::IoStore::HTTP::FCertRoots::Default

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 480 · function

```
FCertRootsRef UE::IoStore::HTTP::FCertRoots::Default()
```

AST · строки 480–483

```
482 Возвращает ECertRootsRefType::Default
```

<a id="sym-1423666"></a>

## UE::IoStore::HTTP::FCertRoots::Explicit

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 486 · function

```
FCertRootsRef UE::IoStore::HTTP::FCertRoots::Explicit(const FCertRoots & CertRoots)
```

AST · строки 486–490

```
488 Вызывает check(CertRoots.IsValid())
489 Возвращает CertRoots.Handle
```

<a id="sym-1423667"></a>

## UE::IoStore::HTTP::FTlsPeer::FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 499 · prototype

```
UE::IoStore::HTTP::FTlsPeer::FTlsPeer()
```

Явное объявление · строки 499–499

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423668"></a>

## UE::IoStore::HTTP::FTlsPeer::~FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 500 · prototype

```
UE::IoStore::HTTP::FTlsPeer::~FTlsPeer()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423678)

<a id="sym-1423669"></a>

## UE::IoStore::HTTP::FTlsPeer::FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 501 · function

```
UE::IoStore::HTTP::FTlsPeer::FTlsPeer(FTlsPeer && Rhs)
```

AST · строки 501–501

```
501 Вызывает Move(MoveTemp(Rhs))
```

<a id="sym-1423670"></a>

## UE::IoStore::HTTP::FTlsPeer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 502 · function

```
FTlsPeer & UE::IoStore::HTTP::FTlsPeer::operator =(FTlsPeer && Rhs)
```

Границы Ctags · строки 502–502

```
502 Возвращает Move(MoveTemp(Rhs))
```

<a id="sym-1423671"></a>

## UE::IoStore::HTTP::FTlsPeer::FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 503 · prototype

```
UE::IoStore::HTTP::FTlsPeer::FTlsPeer(FSocket InSocket,FCertRootsRef Certs=ECertRootsRefType::None,const char * HostName=nullptr)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423677)

<a id="sym-1423672"></a>

## UE::IoStore::HTTP::FTlsPeer::IsUsingTls

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 504 · prototype

```
bool UE::IoStore::HTTP::FTlsPeer::IsUsingTls() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423679)

<a id="sym-1423673"></a>

## UE::IoStore::HTTP::FTlsPeer::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 505 · prototype

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Handshake()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423681)

<a id="sym-1423674"></a>

## UE::IoStore::HTTP::FTlsPeer::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 506 · prototype

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Send(const char * Data,int32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423682)

<a id="sym-1423675"></a>

## UE::IoStore::HTTP::FTlsPeer::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 507 · prototype

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Recv(char * Out,int32 MaxSize)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423683)

<a id="sym-1423676"></a>

## UE::IoStore::HTTP::FTlsPeer::Move

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 510 · prototype

```
FTlsPeer & UE::IoStore::HTTP::FTlsPeer::Move(FTlsPeer && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423680)

<a id="sym-1423677"></a>

## UE::IoStore::HTTP::FTlsPeer::FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 515 · function

```
UE::IoStore::HTTP::FTlsPeer::FTlsPeer(FSocket InSocket,FCertRootsRef Certs,const char * HostName)
```

AST · строки 515–525

```
516 Инициализирует — : FPeer(MoveTemp(InSocket))
518 Если (Certs == ECertRootsRefType::None)
520   Завершает вызов без значения
523 Записывает в Ssl значение Ssl_Create(Certs, HostName)
524 Вызывает Ssl_AssociatePeer(Ssl, this)
```

<a id="sym-1423678"></a>

## UE::IoStore::HTTP::FTlsPeer::~FTlsPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 528 · function

```
UE::IoStore::HTTP::FTlsPeer::~FTlsPeer()
```

AST · строки 528–534

```
530 Если (Ssl != nullptr)
532   Вызывает Ssl_Destroy(Ssl)
```

<a id="sym-1423679"></a>

## UE::IoStore::HTTP::FTlsPeer::IsUsingTls

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 537 · function

```
bool UE::IoStore::HTTP::FTlsPeer::IsUsingTls() const
```

AST · строки 537–540

```
539 Возвращает (Ssl != nullptr)
```

<a id="sym-1423680"></a>

## UE::IoStore::HTTP::FTlsPeer::Move

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 543 · function

```
FTlsPeer & UE::IoStore::HTTP::FTlsPeer::Move(FTlsPeer && Rhs)
```

Границы Ctags · строки 543–552

```
545 Вызывает Swap(Ssl, Rhs.Ssl)
546 Если (Ssl != nullptr)
546   Вызывает Ssl_AssociatePeer(Ssl, this)
547 Если (Rhs.Ssl != nullptr)
547   Вызывает Ssl_AssociatePeer(Rhs.Ssl, &Rhs)
549 Вызывает FPeer::operator = (MoveTemp(Rhs))
551 Возвращает *this
```

<a id="sym-1423681"></a>

## UE::IoStore::HTTP::FTlsPeer::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 555 · function

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Handshake()
```

AST · строки 555–563

```
557 Если (Ssl == nullptr)
559   Возвращает FOutcome::Ok()
562 Возвращает Ssl_Handshake(Ssl)
```

<a id="sym-1423682"></a>

## UE::IoStore::HTTP::FTlsPeer::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 566 · function

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Send(const char * Data,int32 Size)
```

AST · строки 566–574

```
568 Если (Ssl == nullptr)
570   Возвращает FPeer::Send(Data, Size)
573 Возвращает Ssl_Write(Ssl, Data, Size)
```

<a id="sym-1423683"></a>

## UE::IoStore::HTTP::FTlsPeer::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 577 · function

```
FOutcome UE::IoStore::HTTP::FTlsPeer::Recv(char * Out,int32 MaxSize)
```

AST · строки 577–585

```
579 Если (Ssl == nullptr)
581   Возвращает FPeer::Recv(Out, MaxSize)
584 Возвращает Ssl_Read(Ssl, Out, MaxSize)
```

<a id="sym-1423684"></a>

## UE::IoStore::HTTP::FHttpPeer::FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 611 · prototype

```
UE::IoStore::HTTP::FHttpPeer::FHttpPeer()
```

Явное объявление · строки 611–611

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423685"></a>

## UE::IoStore::HTTP::FHttpPeer::~FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 612 · prototype

```
UE::IoStore::HTTP::FHttpPeer::~FHttpPeer()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423698)

<a id="sym-1423686"></a>

## UE::IoStore::HTTP::FHttpPeer::FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 613 · prototype

```
UE::IoStore::HTTP::FHttpPeer::FHttpPeer(FHttpPeer && Rhs)
```

Явное объявление · строки 613–613

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423687"></a>

## UE::IoStore::HTTP::FHttpPeer::FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 614 · prototype

```
UE::IoStore::HTTP::FHttpPeer::FHttpPeer(const FHttpPeer & Rhs)
```

Явное объявление · строки 614–614

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423688"></a>

## UE::IoStore::HTTP::FHttpPeer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 615 · prototype

```
FHttpPeer & UE::IoStore::HTTP::FHttpPeer::operator =(FHttpPeer && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423699)

<a id="sym-1423689"></a>

## UE::IoStore::HTTP::FHttpPeer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 616 · prototype

```
FHttpPeer & UE::IoStore::HTTP::FHttpPeer::operator =(const FHttpPeer & Rhs)
```

Явное объявление · строки 616–616

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423690"></a>

## UE::IoStore::HTTP::FHttpPeer::FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 617 · prototype

```
UE::IoStore::HTTP::FHttpPeer::FHttpPeer(FParams && Params)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423697)

<a id="sym-1423691"></a>

## UE::IoStore::HTTP::FHttpPeer::GetVersion

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 618 · prototype

```
uint32 UE::IoStore::HTTP::FHttpPeer::GetVersion() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423700)

<a id="sym-1423692"></a>

## UE::IoStore::HTTP::FHttpPeer::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 619 · prototype

```
FOutcome UE::IoStore::HTTP::FHttpPeer::Handshake()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423701)

<a id="sym-1423693"></a>

## UE::IoStore::HTTP::FHttpPeer::Transact

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 620 · prototype

```
FTransactRef UE::IoStore::HTTP::FHttpPeer::Transact()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423702)

<a id="sym-1423694"></a>

## UE::IoStore::HTTP::FHttpPeer::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 621 · prototype

```
bool UE::IoStore::HTTP::FHttpPeer::Cancel(FTransactId Id)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423703)

<a id="sym-1423695"></a>

## UE::IoStore::HTTP::FHttpPeer::GetPendingTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 622 · prototype

```
FOutcome UE::IoStore::HTTP::FHttpPeer::GetPendingTransactId()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423705)

<a id="sym-1423696"></a>

## UE::IoStore::HTTP::FHttpPeer::SkipPendingTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 623 · prototype

```
void UE::IoStore::HTTP::FHttpPeer::SkipPendingTransactId()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423704)

<a id="sym-1423697"></a>

## UE::IoStore::HTTP::FHttpPeer::FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 631 · function

```
UE::IoStore::HTTP::FHttpPeer::FHttpPeer(FParams && Params)
```

AST · строки 631–639

```
632 Инициализирует — : FTlsPeer(MoveTemp(Params.Socket), Params.Certs, Params.HostName) , Proto(uint8(Params.HttpVersion))
635 Если (Ssl != nullptr)
637   Вызывает Ssl_SetupAlpn(Ssl, Proto)
```

<a id="sym-1423698"></a>

## UE::IoStore::HTTP::FHttpPeer::~FHttpPeer

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 642 · function

```
UE::IoStore::HTTP::FHttpPeer::~FHttpPeer()
```

AST · строки 642–650

```
644 Выбор ветви — switch (Proto)
646   Ветка 1
646     Вызывает GoAwayOne(*this, PeerData)
646     Выходит из ближайшего цикла или switch — break;
647   Ветка 2
647     Вызывает GoAwayTwo(*this, PeerData)
647     Выходит из ближайшего цикла или switch — break;
648   Ветка default
648     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1423699"></a>

## UE::IoStore::HTTP::FHttpPeer::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 653 · function

```
FHttpPeer & UE::IoStore::HTTP::FHttpPeer::operator =(FHttpPeer && Rhs)
```

Границы Ctags · строки 653–661

```
655 Вызывает Swap(PeerData, Rhs.PeerData)
656 Вызывает Swap(Proto, Rhs.Proto)
658 Вызывает FTlsPeer::operator = (MoveTemp(Rhs))
660 Возвращает *this
```

<a id="sym-1423700"></a>

## UE::IoStore::HTTP::FHttpPeer::GetVersion

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 664 · function

```
uint32 UE::IoStore::HTTP::FHttpPeer::GetVersion() const
```

AST · строки 664–667

```
666 Возвращает Proto
```

<a id="sym-1423701"></a>

## UE::IoStore::HTTP::FHttpPeer::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 670 · function

```
FOutcome UE::IoStore::HTTP::FHttpPeer::Handshake()
```

AST · строки 670–703

```
672 Если (Ssl != nullptr)
674   Если (FOutcome Outcome = FTlsPeer::Handshake(); !Outcome.IsOk())
676     Возвращает Outcome
679   Объявляет — int32 Negotiated = Ssl_GetProtocolVersion(Ssl);
680   Если (Negotiated != 1 && Negotiated != 2)
682     Возвращает FOutcome::Error("Unexpected negotiated protocol version", Negotiated)
684   Записывает в Proto значение uint8(Negotiated)
689 Объявляет — FOutcome Outcome = FOutcome::None();
690 Выбор ветви — switch (Proto)
692   Ветка 1
692     Записывает в Outcome значение HandshakeOne(*this, PeerData)
692     Выходит из ближайшего цикла или switch — break;
693   Ветка 2
693     Записывает в Outcome значение HandshakeTwo(*this, PeerData)
693     Выходит из ближайшего цикла или switch — break;
694   Ветка default
694     Возвращает FOutcome::Error("Unsupported")
697 Если (!Outcome.IsOk())
699   Возвращает Outcome
702 Возвращает FOutcome::Ok(Proto)
```

<a id="sym-1423702"></a>

## UE::IoStore::HTTP::FHttpPeer::Transact

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 706 · function

```
FTransactRef UE::IoStore::HTTP::FHttpPeer::Transact()
```

AST · строки 706–714

```
708 Выбор ветви — switch (Proto)
710   Ветка 1
710     Возвращает CreateTransactOne(PeerData)
711   Ветка 2
711     Возвращает CreateTransactTwo(PeerData)
712   Ветка default
712     Возвращает FTransactRef()
```

<a id="sym-1423703"></a>

## UE::IoStore::HTTP::FHttpPeer::Cancel

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 717 · function

```
bool UE::IoStore::HTTP::FHttpPeer::Cancel(FTransactId Id)
```

AST · строки 717–725

```
719 Выбор ветви — switch (Proto)
721   Ветка 1
721     Возвращает false
722   Ветка 2
722     Возвращает CancelTwo(*this, PeerData, Id)
723   Ветка default
723     Возвращает false
```

<a id="sym-1423704"></a>

## UE::IoStore::HTTP::FHttpPeer::SkipPendingTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 728 · function

```
void UE::IoStore::HTTP::FHttpPeer::SkipPendingTransactId()
```

AST · строки 728–736

```
730 Выбор ветви — switch (Proto)
732   Ветка 1
732     Завершает вызов без значения
733   Ветка 2
733     Возвращает SkipPendingTransactTwo(*this, PeerData)
734   Ветка default
734     Завершает вызов без значения
```

<a id="sym-1423705"></a>

## UE::IoStore::HTTP::FHttpPeer::GetPendingTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/Peer.inl, строка 739 · function

```
FOutcome UE::IoStore::HTTP::FHttpPeer::GetPendingTransactId()
```

AST · строки 739–747

```
741 Выбор ветви — switch (Proto)
743   Ветка 1
743     Возвращает TickOne(*this, PeerData)
744   Ветка 2
744     Возвращает TickTwo(*this, PeerData)
745   Ветка default
745     Возвращает FOutcome::Error("Unsupported")
```

<a id="sym-1423706"></a>

## UE::IoStore::HTTP::poll

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 43 · function

```
auto UE::IoStore::HTTP::poll(ArgTypes &&...Args)
```

AST · строки 43–46

```
45 Возвращает WSAPoll(Forward<ArgTypes>(Args)...)
```

<a id="sym-1423707"></a>

## UE::IoStore::HTTP::closesocket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 62 · function

```
int32 UE::IoStore::HTTP::closesocket(int32 Socket)
```

Возвращает результат close с аргументами Socket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает close(Socket)
```

<a id="sym-1423708"></a>

## UE::IoStore::HTTP::Poll_CreateContext

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 84 · function

```
PollType UE::IoStore::HTTP::Poll_CreateContext()
```

AST · строки 84–84

```
84 Возвращает 0
```

<a id="sym-1423709"></a>

## UE::IoStore::HTTP::Poll_DestroyContext

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 85 · function

```
void UE::IoStore::HTTP::Poll_DestroyContext(PollType)
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1423710"></a>

## UE::IoStore::HTTP::Poll_Register

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 86 · function

```
bool UE::IoStore::HTTP::Poll_Register(...)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1423711"></a>

## UE::IoStore::HTTP::Poll_Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 90 · function

```
auto UE::IoStore::HTTP::Poll_Wait(PollType,ArgTypes &&...Args)
```

AST · строки 90–93

```
92 Возвращает poll(Forward<ArgTypes>(Args)...)
```

<a id="sym-1423712"></a>

## UE::IoStore::HTTP::LastSocketResult

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 106 · function

```
int32 UE::IoStore::HTTP::LastSocketResult()
```

Возвращает результат WSAGetLastError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает WSAGetLastError()
```

<a id="sym-1423713"></a>

## UE::IoStore::HTTP::LastSocketResult

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 109 · function

```
int32 UE::IoStore::HTTP::LastSocketResult()
```

AST · строки 109–109

```
109 Возвращает errno
```

<a id="sym-1423714"></a>

## UE::IoStore::HTTP::Socket_HtoNl

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 116 · function

```
uint32 UE::IoStore::HTTP::Socket_HtoNl(uint32 v)
```

Возвращает результат ByteSwap с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает ByteSwap(v)
```

<a id="sym-1423715"></a>

## UE::IoStore::HTTP::Socket_HtoNs

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 117 · function

```
uint16 UE::IoStore::HTTP::Socket_HtoNs(uint16 v)
```

Возвращает результат ByteSwap с аргументами v. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает ByteSwap(v)
```

<a id="sym-1423716"></a>

## UE::IoStore::HTTP::FWaitable::FWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 132 · prototype

```
UE::IoStore::HTTP::FWaitable::FWaitable()
```

Явное объявление · строки 132–132

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423717"></a>

## UE::IoStore::HTTP::FWaitable::FWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 133 · prototype

```
UE::IoStore::HTTP::FWaitable::FWaitable(FWaitable &&)
```

Явное объявление · строки 133–133

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423718"></a>

## UE::IoStore::HTTP::FWaitable::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 134 · prototype

```
FWaitable & UE::IoStore::HTTP::FWaitable::operator =(FWaitable &&)
```

Явное объявление · строки 134–134

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423719"></a>

## UE::IoStore::HTTP::FWaitable::FWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 140 · prototype

```
UE::IoStore::HTTP::FWaitable::FWaitable(SocketType InSocket)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423722)

<a id="sym-1423720"></a>

## UE::IoStore::HTTP::FWaitable::FWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 144 · prototype

```
UE::IoStore::HTTP::FWaitable::FWaitable(const FWaitable &)
```

Явное объявление · строки 144–144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423721"></a>

## UE::IoStore::HTTP::FWaitable::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 145 · prototype

```
FWaitable & UE::IoStore::HTTP::FWaitable::operator =(const FWaitable &)
```

Явное объявление · строки 145–145

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423722"></a>

## UE::IoStore::HTTP::FWaitable::FWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 149 · function

```
UE::IoStore::HTTP::FWaitable::FWaitable(SocketType InSocket)
```

AST · строки 149–152

```
150 Инициализирует — : Socket(InSocket)
151 Пустое тело функции.
```

<a id="sym-1423723"></a>

## UE::IoStore::HTTP::FPollFd::FPollFd

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 186 · function

```
UE::IoStore::HTTP::FPollFd::FPollFd(SocketType Socket,int16 Events)
```

AST · строки 186–191

```
188 Записывает в fd значение FdType(Socket)
189 Записывает в events значение EventType(Events)
190 Записывает в revents значение EventType(0)
```

<a id="sym-1423724"></a>

## UE::IoStore::HTTP::FPollFd::HasTrigger

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 193 · function

```
bool UE::IoStore::HTTP::FPollFd::HasTrigger() const
```

AST · строки 193–193

```
193 Возвращает !!revents
```

<a id="sym-1423725"></a>

## UE::IoStore::HTTP::FPollFd::HasSendTrigger

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 194 · function

```
bool UE::IoStore::HTTP::FPollFd::HasSendTrigger() const
```

AST · строки 194–194

```
194 Возвращает !!(revents & EventType(PollOut))
```

<a id="sym-1423726"></a>

## UE::IoStore::HTTP::FPollFd::HasRecvTrigger

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 195 · function

```
bool UE::IoStore::HTTP::FPollFd::HasRecvTrigger() const
```

AST · строки 195–195

```
195 Возвращает !!(revents & EventType(PollIn))
```

<a id="sym-1423727"></a>

## UE::IoStore::HTTP::FPoller::FPoller

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 209 · function

```
UE::IoStore::HTTP::FPoller::FPoller()
```

AST · строки 209–209

```
209 Записывает в Handle значение Poll_CreateContext()
```

<a id="sym-1423728"></a>

## UE::IoStore::HTTP::FPoller::FPoller

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 210 · function

```
UE::IoStore::HTTP::FPoller::FPoller(FPoller && Rhs)
```

Передаёт управление Swap с аргументами Handle, Rhs.Handle. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает Swap(Handle, Rhs.Handle)
```

<a id="sym-1423729"></a>

## UE::IoStore::HTTP::FPoller::~FPoller

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 211 · function

```
UE::IoStore::HTTP::FPoller::~FPoller()
```

Передаёт управление Poll_DestroyContext с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает Poll_DestroyContext(Handle)
```

<a id="sym-1423730"></a>

## UE::IoStore::HTTP::FPoller::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 212 · function

```
FPoller & UE::IoStore::HTTP::FPoller::operator =(FPoller && Rhs)
```

Границы Ctags · строки 212–212

```
212 Вызывает Swap(Handle, Rhs.Handle)
212 Возвращает *this
```

<a id="sym-1423731"></a>

## UE::IoStore::HTTP::FPoller::Register

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 213 · function

```
bool UE::IoStore::HTTP::FPoller::Register(const FWaitable & Waitable)
```

Возвращает результат Poll_Register с аргументами Handle, Waitable.Socket. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 213–213

```
213 Возвращает Poll_Register(Handle, Waitable.Socket)
```

<a id="sym-1423732"></a>

## UE::IoStore::HTTP::FPoller::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 214 · prototype

```
int32 UE::IoStore::HTTP::FPoller::Wait(FPollFd * Polls,int32 Num,int32 TimeOutMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423735)

<a id="sym-1423733"></a>

## UE::IoStore::HTTP::FPoller::FPoller

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 217 · prototype

```
UE::IoStore::HTTP::FPoller::FPoller(const FPoller &)
```

Явное объявление · строки 217–217

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423734"></a>

## UE::IoStore::HTTP::FPoller::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 218 · prototype

```
FPoller & UE::IoStore::HTTP::FPoller::operator =(const FPoller &)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423735"></a>

## UE::IoStore::HTTP::FPoller::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 223 · function

```
int32 UE::IoStore::HTTP::FPoller::Wait(FPollFd * Polls,int32 Num,int32 TimeOutMs)
```

AST · строки 223–273

```
225 Ветка препроцессора — #if defined(IAS_HTTP_USE_POLL)
226   Операция — static_assert(sizeof(FPollFd) == sizeof(pollfd));
227   Возвращает Poll_Wait(Handle, Polls, Num, TimeOutMs)
228   Ветка препроцессора — #else
229     Объявляет — timeval TimeVal = {};
230     Объявляет — timeval* TimeValPtr = (TimeOutMs >= 0 ) ? &TimeVal : nullptr;
231     Если (TimeOutMs > 0)
233       Объявляет — int32 TimeoutUs = TimeOutMs << 10;
234       Записывает в TimeVal значение { TimeOutMs >> 10, TimeoutUs & ((1 << 20) - 1) }
237     Объявляет — fd_set FdSetRead;
237     Вызывает FD_ZERO(&FdSetRead)
238     Объявляет — fd_set FdSetWrite;
238     Вызывает FD_ZERO(&FdSetWrite)
239     Объявляет — fd_set FdSetExcept;
239     Вызывает FD_ZERO(&FdSetExcept)
241     Объявляет — SocketType MaxFd = 0;
242     Перебор — for (FPollFd& Poll : MakeArrayView(Polls, Num))
244       Объявляет — fd_set* RwSet = (Poll.events & FPollFd::PollIn) ? &FdSetRead : &FdSetWrite;
245       Вызывает FD_SET(Poll.fd, RwSet)
246       Вызывает FD_SET(Poll.fd, &FdSetExcept)
247       Записывает в MaxFd значение FMath::Max(Poll.fd, MaxFd)
250     Объявляет — int32 Result = Socket_Select(int32(MaxFd + 1), &FdSetRead, &FdSetWrite, &FdSetExcept, TimeValPtr);
251     Если (Result <= 0)
253       Возвращает Result
256     Перебор — for (FPollFd& Poll : MakeArrayView(Polls, Num))
258       Если (FD_ISSET(Poll.fd, &FdSetExcept))
260         Записывает в Poll.revents значение FPollFd::PollErr
261         Переходит к следующей итерации — continue;
264       Объявляет — fd_set* RwSet = (Poll.events & FPollFd::PollIn) ? &FdSetRead : &FdSetWrite;
265       Если (FD_ISSET(Poll.fd, RwSet))
267         Записывает в Poll.revents значение Poll.events
271     Возвращает Result
```

<a id="sym-1423736"></a>

## UE::IoStore::HTTP::FWaiter::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 291 · prototype

```
int32 UE::IoStore::HTTP::FWaiter::Wait(TArrayView<FWaiter> Waiters,FPoller & Poller,int32 TimeoutMs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423749)

<a id="sym-1423737"></a>

## UE::IoStore::HTTP::FWaiter::FWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 293 · prototype

```
UE::IoStore::HTTP::FWaiter::FWaiter()
```

Явное объявление · строки 293–293

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423738"></a>

## UE::IoStore::HTTP::FWaiter::FWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 294 · prototype

```
UE::IoStore::HTTP::FWaiter::FWaiter(FWaitable && Waitable)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423748)

<a id="sym-1423739"></a>

## UE::IoStore::HTTP::FWaiter::FWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 295 · prototype

```
UE::IoStore::HTTP::FWaiter::FWaiter(FWaiter &&)
```

Явное объявление · строки 295–295

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423740"></a>

## UE::IoStore::HTTP::FWaiter::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 296 · prototype

```
FWaiter & UE::IoStore::HTTP::FWaiter::operator =(FWaiter &&)
```

Явное объявление · строки 296–296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423741"></a>

## UE::IoStore::HTTP::FWaiter::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 297 · function

```
bool UE::IoStore::HTTP::FWaiter::IsValid() const
```

Результат определяет оператор != для левого операнда Socket и правого операнда InvalidSocket.

AST · строки 297–297

```
297 Возвращает Socket != InvalidSocket
```

<a id="sym-1423742"></a>

## UE::IoStore::HTTP::FWaiter::IsReady

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 298 · function

```
bool UE::IoStore::HTTP::FWaiter::IsReady() const
```

Результат определяет оператор != для левого операнда Ready и правого операнда 0.

AST · строки 298–298

```
298 Возвращает Ready != 0
```

<a id="sym-1423743"></a>

## UE::IoStore::HTTP::FWaiter::WaitFor

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 299 · function

```
void UE::IoStore::HTTP::FWaiter::WaitFor(EWhat What)
```

Выполняет присваивание WaitOn из What. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–299

```
299 Записывает в WaitOn значение What
```

<a id="sym-1423744"></a>

## UE::IoStore::HTTP::FWaiter::SetIndex

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 300 · function

```
void UE::IoStore::HTTP::FWaiter::SetIndex(uint32 InIndex)
```

AST · строки 300–300

```
300 Записывает в Index значение uint16(InIndex)
```

<a id="sym-1423745"></a>

## UE::IoStore::HTTP::FWaiter::GetIndex

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 301 · function

```
uint32 UE::IoStore::HTTP::FWaiter::GetIndex() const
```

AST · строки 301–301

```
301 Возвращает Index
```

<a id="sym-1423746"></a>

## UE::IoStore::HTTP::FWaiter::FWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 310 · prototype

```
UE::IoStore::HTTP::FWaiter::FWaiter(const FWaiter &)
```

Явное объявление · строки 310–310

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423747"></a>

## UE::IoStore::HTTP::FWaiter::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 311 · prototype

```
FWaiter & UE::IoStore::HTTP::FWaiter::operator =(const FWaiter &)
```

Явное объявление · строки 311–311

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423748"></a>

## UE::IoStore::HTTP::FWaiter::FWaiter

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 315 · function

```
UE::IoStore::HTTP::FWaiter::FWaiter(FWaitable && Waitable)
```

AST · строки 315–318

```
316 Инициализирует — : Socket(Waitable.Socket)
317 Пустое тело функции.
```

<a id="sym-1423749"></a>

## UE::IoStore::HTTP::FWaiter::Wait

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 321 · function

```
int32 UE::IoStore::HTTP::FWaiter::Wait(TArrayView<FWaiter> Waiters,FPoller & Poller,int32 TimeoutMs)
```

AST · строки 321–359

```
323 Объявляет — uint16 Events[] = { FPollFd::PollErr, FPollFd::PollOut, FPollFd::PollIn, FPollFd::PollIn | FPollFd::PollOut, };
329 Объявляет — TArray<FPollFd, TFixedAllocator<64>> Polls;
330 Перебор — for (FWaiter& Waiter : Waiters)
332   Вызывает Polls.Emplace(Waiter.Socket, Events[uint32(Waiter.WaitOn)])
336 Объявляет — int32 Result = Poller.Wait(Polls.GetData(), Polls.Num(), TimeoutMs);
337 Если (Result <= 0)
339   Возвращает Result
344 Цикл — for (uint32 i = 0, n = Waiters.Num(); i < n; ++i)
346   Объявляет — const FPollFd& Poll = Polls[i];
347   Если (!Poll.HasTrigger())
349     Переходит к следующей итерации — continue;
352   Объявляет — uint8 Value = 0;
353   Если (Poll.HasSendTrigger())
353     Обновляет Value операцией |= с uint8(EWhat::Send)
354   Если (Poll.HasRecvTrigger())
354     Обновляет Value операцией |= с uint8(EWhat::Recv)
355   Записывает в Waiters[i].Ready значение Value ? Value : uint8(EWhat::Both)
358 Возвращает Result
```

<a id="sym-1423750"></a>

## UE::IoStore::HTTP::FSocket::FSocket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 369 · prototype

```
UE::IoStore::HTTP::FSocket::FSocket()
```

Явное объявление · строки 369–369

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423751"></a>

## UE::IoStore::HTTP::FSocket::~FSocket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 370 · function

```
UE::IoStore::HTTP::FSocket::~FSocket()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–370

```
370 Вызывает Destroy()
```

<a id="sym-1423752"></a>

## UE::IoStore::HTTP::FSocket::FSocket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 371 · function

```
UE::IoStore::HTTP::FSocket::FSocket(FSocket && Rhs)
```

AST · строки 371–371

```
371 Вызывает Move(MoveTemp(Rhs))
```

<a id="sym-1423753"></a>

## UE::IoStore::HTTP::FSocket::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 372 · function

```
FSocket & UE::IoStore::HTTP::FSocket::operator =(FSocket && Rhs)
```

Границы Ctags · строки 372–372

```
372 Вызывает Move(MoveTemp(Rhs))
372 Возвращает *this
```

<a id="sym-1423754"></a>

## UE::IoStore::HTTP::FSocket::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 373 · function

```
bool UE::IoStore::HTTP::FSocket::IsValid() const
```

Результат определяет оператор != для левого операнда Socket и правого операнда InvalidSocket.

AST · строки 373–373

```
373 Возвращает Socket != InvalidSocket
```

<a id="sym-1423755"></a>

## UE::IoStore::HTTP::FSocket::GetWaitable

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 374 · function

```
FWaitable UE::IoStore::HTTP::FSocket::GetWaitable() const
```

AST · строки 374–374

```
374 Возвращает { Socket }
```

<a id="sym-1423756"></a>

## UE::IoStore::HTTP::FSocket::GetRecvSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 375 · prototype

```
uint64 UE::IoStore::HTTP::FSocket::GetRecvSize() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423770)

<a id="sym-1423757"></a>

## UE::IoStore::HTTP::FSocket::Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 376 · prototype

```
bool UE::IoStore::HTTP::FSocket::Create()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423771)

<a id="sym-1423758"></a>

## UE::IoStore::HTTP::FSocket::Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 377 · prototype

```
void UE::IoStore::HTTP::FSocket::Destroy()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423772)

<a id="sym-1423759"></a>

## UE::IoStore::HTTP::FSocket::Connect

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 378 · prototype

```
FOutcome UE::IoStore::HTTP::FSocket::Connect(uint32 Ip,uint32 Port)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423773)

<a id="sym-1423760"></a>

## UE::IoStore::HTTP::FSocket::Disconnect

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 379 · prototype

```
void UE::IoStore::HTTP::FSocket::Disconnect()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423775)

<a id="sym-1423761"></a>

## UE::IoStore::HTTP::FSocket::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 380 · prototype

```
FOutcome UE::IoStore::HTTP::FSocket::Send(const char * Data,uint32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423776)

<a id="sym-1423762"></a>

## UE::IoStore::HTTP::FSocket::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 381 · prototype

```
FOutcome UE::IoStore::HTTP::FSocket::Recv(char * Dest,uint32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423778)

<a id="sym-1423763"></a>

## UE::IoStore::HTTP::FSocket::SetBlocking

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 382 · prototype

```
bool UE::IoStore::HTTP::FSocket::SetBlocking(bool bBlocking)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423780)

<a id="sym-1423764"></a>

## UE::IoStore::HTTP::FSocket::SetSendBufSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 383 · prototype

```
bool UE::IoStore::HTTP::FSocket::SetSendBufSize(int32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423781)

<a id="sym-1423765"></a>

## UE::IoStore::HTTP::FSocket::SetRecvBufSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 384 · prototype

```
bool UE::IoStore::HTTP::FSocket::SetRecvBufSize(int32 Size)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423782)

<a id="sym-1423766"></a>

## UE::IoStore::HTTP::FSocket::Move

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 387 · prototype

```
void UE::IoStore::HTTP::FSocket::Move(FSocket && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423769)

<a id="sym-1423767"></a>

## UE::IoStore::HTTP::FSocket::FSocket

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 391 · prototype

```
UE::IoStore::HTTP::FSocket::FSocket(const FSocket &)
```

Явное объявление · строки 391–391

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423768"></a>

## UE::IoStore::HTTP::FSocket::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 392 · prototype

```
FSocket & UE::IoStore::HTTP::FSocket::operator =(const FSocket &)
```

Явное объявление · строки 392–392

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423769"></a>

## UE::IoStore::HTTP::FSocket::Move

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 396 · function

```
void UE::IoStore::HTTP::FSocket::Move(FSocket && Rhs)
```

AST · строки 396–401

```
398 Вызывает check(!IsValid() || !Rhs.IsValid())
399 Вызывает Swap(Socket, Rhs.Socket)
400 Записывает в RecvSize значение 0
```

<a id="sym-1423770"></a>

## UE::IoStore::HTTP::FSocket::GetRecvSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 404 · function

```
uint64 UE::IoStore::HTTP::FSocket::GetRecvSize() const
```

AST · строки 404–407

```
406 Возвращает RecvSize
```

<a id="sym-1423771"></a>

## UE::IoStore::HTTP::FSocket::Create

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 410 · function

```
bool UE::IoStore::HTTP::FSocket::Create()
```

AST · строки 410–425

```
412 Вызывает check(!IsValid())
413 Записывает в Socket значение Socket_Socket(AF_INET, SOCK_STREAM, IPPROTO_TCP)
415 Если (!IsValid())
417   Возвращает false
420 Объявляет — int32 Yes = 1;
421 Вызывает Socket_SetSockOpt(Socket, IPPROTO_TCP, TCP_NODELAY, &(char&)(Yes), int32(sizeof(Yes)))
423 Вызывает Trace(Socket, ETrace::SocketCreate)
424 Возвращает true
```

<a id="sym-1423772"></a>

## UE::IoStore::HTTP::FSocket::Destroy

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 428 · function

```
void UE::IoStore::HTTP::FSocket::Destroy()
```

AST · строки 428–439

```
430 Если (Socket == InvalidSocket)
432   Завершает вызов без значения
435 Вызывает Trace(Socket, ETrace::SocketDestroy)
437 Вызывает Socket_Close(Socket)
438 Записывает в Socket значение InvalidSocket
```

<a id="sym-1423773"></a>

## UE::IoStore::HTTP::FSocket::Connect

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 442 · function

```
FOutcome UE::IoStore::HTTP::FSocket::Connect(uint32 IpAddress,uint32 Port)
```

AST · строки 442–472

```
444 Вызывает check(IsValid())
446 Вызывает Trace(Socket, ETrace::Connect)
447 Объявляет — auto Return = [this] (FOutcome Outcome) { Trace(Socket, ETrace::Connect, &Outcome); return Outcome; };
452 Записывает в IpAddress значение Socket_HtoNl(IpAddress)
454 Объявляет — sockaddr_in AddrInet = { sizeof(sockaddr_in) };
455 Записывает в AddrInet.sin_family значение AF_INET
456 Записывает в AddrInet.sin_port значение Socket_HtoNs(uint16(Port))
457 Вызывает memcpy(&(AddrInet.sin_addr), &IpAddress, sizeof(IpAddress))
459 Объявляет — int32 Result = Socket_Connect(Socket, &(sockaddr&)AddrInet, uint32(sizeof(AddrInet)));
461 Если (IsSocketResult(EWOULDBLOCK) | IsSocketResult(EINPROGRESS))
463   Возвращает Return(FOutcome::Waiting())
466 Если (Result < 0)
468   Возвращает Return(FOutcome::Error("Socket connect failed", Result))
471 Возвращает Return(FOutcome::Ok())
```

<a id="sym-1423774"></a>

## UE::IoStore::HTTP::FSocket::Connect::__anonb05ea8db0202

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 447 · function

```
UE::IoStore::HTTP::FSocket::Connect::__anonb05ea8db0202(FOutcome Outcome)
```

Лямбда AST · строки 447–450

```
447 Захват лямбды — [this]
448 Вызывает Trace(Socket, ETrace::Connect, &Outcome)
449 Возвращает Outcome
```

<a id="sym-1423775"></a>

## UE::IoStore::HTTP::FSocket::Disconnect

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 475 · function

```
void UE::IoStore::HTTP::FSocket::Disconnect()
```

AST · строки 475–479

```
477 Вызывает check(IsValid())
478 Вызывает Socket_Shutdown(Socket, SHUT_RDWR)
```

<a id="sym-1423776"></a>

## UE::IoStore::HTTP::FSocket::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 482 · function

```
FOutcome UE::IoStore::HTTP::FSocket::Send(const char * Data,uint32 Size)
```

AST · строки 482–512

```
484 Вызывает Trace(Socket, ETrace::Send)
485 Объявляет — int32 Result = Socket_Send(Socket, Data, Size, MsgFlagType(MSG_NOSIGNAL));
487 Объявляет — auto Return = [this] (FOutcome Outcome) { Trace(Socket, ETrace::Send, &Outcome); return Outcome; };
492 Если (Result > 0)
492   Возвращает Return(FOutcome::Ok(Result))
493 Если (Result == 0)
493   Возвращает Return(FOutcome::Error("Send ATH0"))
494 Если (IsSocketResult(EWOULDBLOCK))
494   Возвращает Return(FOutcome::Waiting())
496 Если (IsSocketResult(ENOTCONN))
498   Объявляет — int32 Error = 0;
499   Объявляет — socklen_t ErrorSize = sizeof(Error);
500   Записывает в Result значение Socket_GetSockOpt(Socket, SOL_SOCKET, SO_ERROR, (char*)&Error, &ErrorSize)
501   Если (Result < 0 || Error != 0)
503     Записывает в Result значение (Result < 0) ? LastSocketResult() : Error
504     Возвращает Return(FOutcome::Error("Error while connecting", Result))
507   Возвращает Return(FOutcome::Waiting())
510 Записывает в Result значение LastSocketResult()
511 Возвращает Return(FOutcome::Error("Send", Result))
```

<a id="sym-1423777"></a>

## UE::IoStore::HTTP::FSocket::Send::__anonb05ea8db0302

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 487 · function

```
UE::IoStore::HTTP::FSocket::Send::__anonb05ea8db0302(FOutcome Outcome)
```

Лямбда AST · строки 487–490

```
487 Захват лямбды — [this]
488 Вызывает Trace(Socket, ETrace::Send, &Outcome)
489 Возвращает Outcome
```

<a id="sym-1423778"></a>

## UE::IoStore::HTTP::FSocket::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 515 · function

```
FOutcome UE::IoStore::HTTP::FSocket::Recv(char * Dest,uint32 Size)
```

AST · строки 515–536

```
517 Вызывает Trace(Socket, ETrace::Recv)
518 Объявляет — int32 Result = Socket_Recv(Socket, Dest, Size, MsgFlagType(0));
520 Объявляет — auto Return = [this] (FOutcome Outcome) { Trace(Socket, ETrace::Recv, &Outcome); return Outcome; };
525 Если (Result > 0)
527   Обновляет RecvSize операцией += с Result
530 Если (Result > 0)
530   Возвращает Return(FOutcome::Ok(Result))
531 Если (Result == 0)
531   Возвращает Return(FOutcome::Error("Recv ATH0"))
532 Если (IsSocketResult(EWOULDBLOCK))
532   Возвращает Return(FOutcome::Waiting())
534 Записывает в Result значение LastSocketResult()
535 Возвращает Return(FOutcome::Error("Recv", Result))
```

<a id="sym-1423779"></a>

## UE::IoStore::HTTP::FSocket::Recv::__anonb05ea8db0402

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 520 · function

```
UE::IoStore::HTTP::FSocket::Recv::__anonb05ea8db0402(FOutcome Outcome)
```

Лямбда AST · строки 520–523

```
520 Захват лямбды — [this]
521 Вызывает Trace(Socket, ETrace::Recv, &Outcome)
522 Возвращает Outcome
```

<a id="sym-1423780"></a>

## UE::IoStore::HTTP::FSocket::SetBlocking

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 539 · function

```
bool UE::IoStore::HTTP::FSocket::SetBlocking(bool bBlocking)
```

AST · строки 539–558

```
541 Ветка препроцессора — #if defined(IAS_HTTP_HAS_NONBLOCK_IMPL)
542   Возвращает SetNonBlockingSocket(Socket, !bBlocking)
543   Ветка препроцессора — #elif PLATFORM_MICROSOFT
544     Объявляет — unsigned long NonBlockingMode = (bBlocking != true);
545     Возвращает (ioctlsocket(Socket, FIONBIO, &NonBlockingMode) != SOCKET_ERROR)
546     Ветка препроцессора — #else
547       Объявляет — int32 Flags = fcntl(Socket, F_GETFL, 0);
548       Если (Flags == -1)
550         Возвращает false
553       Объявляет — int32 NewFlags = bBlocking ? (Flags & ~int32(O_NONBLOCK)) : (Flags | int32(O_NONBLOCK));
556       Возвращает (Flags == NewFlags) || (fcntl(Socket, F_SETFL, NewFlags) >= 0)
```

<a id="sym-1423781"></a>

## UE::IoStore::HTTP::FSocket::SetSendBufSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 561 · function

```
bool UE::IoStore::HTTP::FSocket::SetSendBufSize(int32 Size)
```

AST · строки 561–564

```
563 Возвращает 0 == Socket_SetSockOpt(Socket, SOL_SOCKET, SO_SNDBUF, &(char&)Size, int32(sizeof(Size)))
```

<a id="sym-1423782"></a>

## UE::IoStore::HTTP::FSocket::SetRecvBufSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 567 · function

```
bool UE::IoStore::HTTP::FSocket::SetRecvBufSize(int32 Size)
```

AST · строки 567–570

```
569 Возвращает 0 == Socket_SetSockOpt(Socket, SOL_SOCKET, SO_RCVBUF, &(char&)Size, int32(sizeof(Size)))
```

<a id="sym-1423783"></a>

## UE::IoStore::HTTP::Trace

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socket.inl, строка 583 · function

```
void UE::IoStore::HTTP::Trace(UPTRINT Socket,ETrace Action,const FOutcome * Outcome)
```

AST · строки 583–642

```
585 Объявляет — static uint32 SockScopeId = LaneTrace_NewScope("Iax/Socket");
586 Объявляет — static uint32 ConnScopeId = LaneTrace_NewScope("Iax/Connect");
587 Объявляет — static uint32 SendScopeId = LaneTrace_NewScope("Iax/Send");
588 Объявляет — static uint32 RecvScopeId = LaneTrace_NewScope("Iax/Recv");
589 Объявляет — static uint32 WaitScopeId = LaneTrace_NewScope("Iax/Wait");
590 Объявляет — static uint32 IdleScopeId = LaneTrace_NewScope("Iax/Idle");
592 Если (Action == ETrace::SocketCreate)
594   Объявляет — FLaneTrace* Lane = LaneEstate_Build(GSocketLaneEstate, Socket);
595   Вызывает LaneTrace_Enter(Lane, SockScopeId)
596   Вызывает LaneTrace_Enter(Lane, IdleScopeId)
597   Завершает вызов без значения
600 Если (Action == ETrace::SocketDestroy)
602   Вызывает LaneEstate_Demolish(GSocketLaneEstate, Socket)
603   Завершает вызов без значения
606 Объявляет — FLaneTrace* Lane = LaneEstate_Lookup(GSocketLaneEstate, Socket);
608 Если (Action == ETrace::Send)
610   Операция — (Outcome == nullptr) ? LaneTrace_Enter(Lane, SendScopeId) : LaneTrace_Leave(Lane)
613   Завершает вызов без значения
616 Если (Action == ETrace::Connect)
618   Если (Outcome == nullptr)
620     Вызывает LaneTrace_Change(Lane, ConnScopeId)
622   Иначе
622     Если (!Outcome->IsWaiting())
624       Вызывает LaneTrace_Change(Lane, IdleScopeId)
626   Завершает вызов без значения
629 Если (Outcome == nullptr)
631   Вызывает LaneTrace_Change(Lane, RecvScopeId)
632   Завершает вызов без значения
635 Если (Outcome->IsWaiting())
637   Вызывает LaneTrace_Change(Lane, WaitScopeId)
638   Завершает вызов без значения
641 Вызывает LaneTrace_Change(Lane, IdleScopeId)
```

<a id="sym-1423784"></a>

## UE::IoStore::HTTP::GetSocksIpAddress

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socks.inl, строка 16 · function

```
uint32 UE::IoStore::HTTP::GetSocksIpAddress()
```

AST · строки 16–47

```
18 Объявляет — const TCHAR* Value = *GSocksIp;
19 Объявляет — uint32 IpAddress = 0;
20 Объявляет — uint32 Accumulator = 0;
21 Цикл с условием — while (true)
23   Объявляет — uint32 c = *Value++;
25   Если (c - '0' <= '9' - '0')
27     Обновляет Accumulator операцией *= с 10
28     Обновляет Accumulator операцией += с (c - '0')
29     Переходит к следующей итерации — continue;
32   Если (c == '.' || c == '\0')
34     Обновляет IpAddress операцией <<= с 8
35     Обновляет IpAddress операцией |= с Accumulator
36     Записывает в Accumulator значение 0
37     Если (c == '\0')
39       Выходит из ближайшего цикла или switch — break;
41     Переходит к следующей итерации — continue;
44   Возвращает 0
46 Возвращает IpAddress
```

<a id="sym-1423785"></a>

## UE::IoStore::HTTP::ConnectSocks4

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socks.inl, строка 50 · function

```
FOutcome UE::IoStore::HTTP::ConnectSocks4(FSocket & Socket,uint32 IpAddress,uint32 Port)
```

AST · строки 50–97

```
52 Операция — struct FSocks4Request { uint8 Version = 4; uint8 Command = 1; uint16 Port; uint32 IpAddress; }
60 Операция — struct FSocks4Reply { uint8 Version; uint8 Code; uint16 Port; uint32 IpAddress; }
68 Объявляет — uint32 SocksIpAddress = GetSocksIpAddress();
69 Если (!SocksIpAddress)
71   Возвращает FOutcome::Error("Invalid socks IP address")
74 Объявляет — FOutcome Outcome = FOutcome::None();
76 Если (Outcome = Socket.Connect(SocksIpAddress, GSocksPort); Outcome.IsError())
78   Возвращает Outcome
81 Объявляет — FSocks4Request Request = { .Port = Socket_HtoNs(uint16(Port)), .IpAddress = Socket_HtoNl(IpAddress), };
85 Если (Outcome = Socket.Send((const char*)&Request, sizeof(Request)); Outcome.IsError())
87   Возвращает Outcome
90 Объявляет — FSocks4Reply Reply;
91 Если (Outcome = Socket.Recv((char*)&Reply, sizeof(Reply)); Outcome.IsError())
93   Возвращает Outcome
96 Возвращает FOutcome::Ok(1)
```

<a id="sym-1423786"></a>

## UE::IoStore::HTTP::ConnectSocks5

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socks.inl, строка 100 · function

```
FOutcome UE::IoStore::HTTP::ConnectSocks5(FSocket & Socket,uint32 IpAddress,uint32 Port)
```

AST · строки 100–157

```
102 Ветка препроцессора — #ifdef _MSC_VER
105   Операция — #pragma warning(push)
106   Операция — #pragma warning(disable : 6385)
109 Объявляет — uint32 SocksIpAddress = GetSocksIpAddress();
110 Если (!SocksIpAddress)
112   Возвращает FOutcome::Error("Invalid socks5 IP address")
115 Объявляет — FOutcome Outcome = FOutcome::None();
117 Если (Outcome = Socket.Connect(SocksIpAddress, GSocksPort); Outcome.IsError())
119   Возвращает Outcome
123 Объявляет — const char Greeting[] = { 5, 1, 0 };
124 Записывает в Outcome значение Socket.Send(Greeting, sizeof(Greeting))
125 Если (!Outcome.IsOk())
125   Возвращает Outcome
126 Если (Outcome.GetResult() != sizeof(Greeting))
126   Возвращает FOutcome::Error("Could not send socks5 greeting")
129 Объявляет — char Choice[1 + 1];
130 Записывает в Outcome значение Socket.Recv(Choice, sizeof(Choice))
131 Если (!Outcome.IsOk())
131   Возвращает Outcome
132 Если (Outcome.GetResult() != sizeof(Choice))
132   Возвращает FOutcome::Error("Recv too short from socks5 server")
133 Если (Choice[0] != 0x05 || Choice[1] != 0x00)
133   Возвращает FOutcome::Error("Got unexpected socks5 version from server")
136 Записывает в IpAddress значение htonl(IpAddress)
137 Объявляет — uint16 NsPort = htons(uint16(Port));
138 Объявляет — char Request[] = { 5, 1, 0, 1, 0x11,0x11,0x11,0x11, 0x22,0x22 };
139 Вызывает std::memcpy(Request + 4, &IpAddress, sizeof(IpAddress))
140 Вызывает std::memcpy(Request + 8, &NsPort, sizeof(NsPort))
141 Записывает в Outcome значение Socket.Send(Request, sizeof(Request))
142 Если (!Outcome.IsOk())
142   Возвращает Outcome
143 Если (Outcome.GetResult() != sizeof(Request))
143   Возвращает FOutcome::Error("Sent too little to socks5 server")
146 Объявляет — char Reply[3 + (1 + 4) + 2];
147 Записывает в Outcome значение Socket.Recv(Reply, sizeof(Reply))
148 Если (!Outcome.IsOk())
148   Возвращает Outcome
149 Если (Outcome.GetResult() != sizeof(Reply))
149   Возвращает FOutcome::Error("Socks5 reply too short")
150 Если (Reply[0] != 0x05 || Reply[1] != 0x00)
150   Возвращает FOutcome::Error("Reply has unexpected socks5 version")
152 Возвращает FOutcome::Ok(1)
154 Ветка препроцессора — #ifdef _MSC_VER
155   Операция — #pragma warning(pop)
```

<a id="sym-1423787"></a>

## UE::IoStore::HTTP::MaybeConnectSocks

Source/Runtime/Experimental/IoStore/HttpClient/Private/Socks.inl, строка 162 · function

```
FOutcome UE::IoStore::HTTP::MaybeConnectSocks(FSocket & Socket,uint32 IpAddress,uint32 Port)
```

AST · строки 162–182

```
164 Ветка препроцессора — #if UE_BUILD_SHIPPING
165   Возвращает FOutcome::Ok()
166   Ветка препроцессора — #else
167     Если (GSocksIp.IsEmpty())
169       Возвращает FOutcome::Ok()
172     Вызывает Socket.SetBlocking(true)
174     Выбор ветви — switch (GSocksVersion)
176       Ветка 4
176         Возвращает ConnectSocks4(Socket, IpAddress, Port)
177       Ветка 5
177         Возвращает ConnectSocks5(Socket, IpAddress, Port)
180     Возвращает FOutcome::Error("Unsupported socks version")
```

<a id="sym-1423788"></a>

## UE::IoStore::HTTP::MiscTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 16 · function

```
void UE::IoStore::HTTP::MiscTest()
```

AST с фрагментами · строки 16–168

```
18 Операция — #define CRLF "\r\n"
19 Ветка препроцессора — #if 0
20   Объявляет — struct { FAnsiStringView Input; int32 Output; } FmtTestCases[] = { { "", -1 }, { "abcd", -1 }, { "abcd\r", -1 }, { CRLF "\r\r", -1 }, { CRLF CRLF, 4 }, { "abc" CRLF CRLF, 7 }, };
31   Перебор — for (const auto [Input, Output] : FmtTestCases)
33     Вызывает check(FindMessageTerminal(Input.GetData(), Input.Len()) == Output)
37 Объявляет — FMessageOffsets MsgOut;
38 Вызывает check(ParseMessage("", MsgOut) == -1)
39 Вызывает check(ParseMessage("MR", MsgOut) == -1)
40 Вызывает check(ParseMessage("HTTP/1.1", MsgOut) == -1)
41 Вызывает check(ParseMessage("HTTP/1.1 ", MsgOut) == -1)
42 Вызывает check(ParseMessage("HTTP/1.1 1" CRLF, MsgOut) > 0)
43 Вызывает check(ParseMessage("HTTP/1.1    1" CRLF, MsgOut) > 0)
44 Вызывает check(ParseMessage("HTTP/1.1 100 " CRLF, MsgOut) > 0)
45 Вызывает check(ParseMessage("HTTP/1.1 100  Message of some sort    " CRLF, MsgOut) > 0)
46 Вызывает check(ParseMessage("HTTP/1.1 100 _Message with a \r in it" CRLF, MsgOut) == -1)
48 Объявляет — bool AllIsWell = true;
49 Объявляет — auto NotExpectedToBeCalled = [&AllIsWell] (auto, auto) { AllIsWell = false; return false; };
55 Вызывает EnumerateHeaders("", NotExpectedToBeCalled)
55 Вызывает check(AllIsWell)
56 Вызывает EnumerateHeaders(CRLF, NotExpectedToBeCalled)
56 Вызывает check(AllIsWell)
57 Вызывает EnumerateHeaders("foo", NotExpectedToBeCalled)
57 Вызывает check(AllIsWell)
58 Вызывает EnumerateHeaders(" foo", NotExpectedToBeCalled)
58 Вызывает check(AllIsWell)
59 Вызывает EnumerateHeaders(" foo ", NotExpectedToBeCalled)
59 Вызывает check(AllIsWell)
60 Вызывает EnumerateHeaders("foo:bar", NotExpectedToBeCalled)
60 Вызывает check(AllIsWell)
62 Объявляет — auto IsBar = [&] (auto, auto Value) { return AllIsWell = (Value == "bar"); };
63 Вызывает EnumerateHeaders("foo: bar" CRLF, IsBar)
63 Вызывает check(AllIsWell)
64 Вызывает EnumerateHeaders("foo: bar \t" CRLF, IsBar)
64 Вызывает check(AllIsWell)
65 Вызывает EnumerateHeaders("foo:\tbar " CRLF, IsBar)
65 Вызывает check(AllIsWell)
66 Вызывает EnumerateHeaders("foo:bar " CRLF, IsBar)
66 Вызывает check(AllIsWell)
67 Вызывает EnumerateHeaders("foo:bar" CRLF "!", IsBar)
67 Вызывает check(AllIsWell)
68 Вызывает EnumerateHeaders("foo:bar" CRLF " ", IsBar)
68 Вызывает check(AllIsWell)
69 Вызывает EnumerateHeaders("foo:bar" CRLF "n:ej", IsBar)
69 Вызывает check(AllIsWell)
71 Вызывает check(CrudeToInt(FAnsiStringView("")) < 0)
72 Вызывает check(CrudeToInt(FAnsiStringView("X")) < 0)
73 Вызывает check(CrudeToInt(FAnsiStringView("/")) < 0)
74 Вызывает check(CrudeToInt(FAnsiStringView(":")) < 0)
75 Вызывает check(CrudeToInt(FAnsiStringView("-1")) < -1)
76 Вызывает check(CrudeToInt(FAnsiStringView("0")) == 0)
77 Вызывает check(CrudeToInt(FAnsiStringView("9")) == 9)
78 Вызывает check(CrudeToInt(FAnsiStringView("493")) == 493)
80 Вызывает check(CrudeToInt<16>(FAnsiStringView("56")) == 0x56)
81 Вызывает check(CrudeToInt<16>(FAnsiStringView("1")) == 0x01)
82 Вызывает check(CrudeToInt<16>(FAnsiStringView("9")) == 0x09)
83 Вызывает check(CrudeToInt<16>(FAnsiStringView("a")) == 0x0a)
84 Вызывает check(CrudeToInt<16>(FAnsiStringView("A")) == 0x0a)
85 Вызывает check(CrudeToInt<16>(FAnsiStringView("f")) == 0x0f)
86 Вызывает check(CrudeToInt<16>(FAnsiStringView("F")) == 0x0f)
87 Вызывает check(CrudeToInt<16>(FAnsiStringView("g")) < 0)
88 Вызывает check(CrudeToInt<16>(FAnsiStringView("49e")) == 0x49e)
89 Вызывает check(CrudeToInt<16>(FAnsiStringView("aBcD")) == 0xabcd)
90 Вызывает check(CrudeToInt<16>(FAnsiStringView("eEeE")) == 0xeeee)
92 Объявляет — FUrlOffsets UrlOut;
94 Вызывает check(ParseUrl("", UrlOut) == -1)
95 Вызывает check(ParseUrl("abc://asd/", UrlOut) == -1)
96 Вызывает check(ParseUrl("http://", UrlOut) == -1)
97 Вызывает check(ParseUrl("http://:/", UrlOut) == -1)
98 Вызывает check(ParseUrl("http://@:/", UrlOut) == -1)
99 Вызывает check(ParseUrl("http://foo:ba:r/", UrlOut) == -1)
100 Вызывает check(ParseUrl("http://foo@ba:r/", UrlOut) == -1)
101 Вызывает check(ParseUrl("http://foo@ba:r", UrlOut) == -1)
102 Вызывает check(ParseUrl("http://foo@ba:/", UrlOut) == -1)
103 Вызывает check(ParseUrl("http://foo@ba@9/", UrlOut) == -1)
104 Вызывает check(ParseUrl("http://@ba:9/", UrlOut) == -1)
105 Вызывает check(ParseUrl( "http://zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz" "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz.com", UrlOut) == -1)
113 Вызывает check(ParseUrl("http://ab-c.com/", UrlOut) > 0)
114 Вызывает check(ParseUrl("http://a@bc.com/", UrlOut) > 0)
115 Вызывает check(ParseUrl("https://abc.com", UrlOut) > 0)
116 Вызывает check(ParseUrl("https://abc.com:999", UrlOut) > 0)
117 Вызывает check(ParseUrl("https://abc.com:999/", UrlOut) > 0)
118 Вызывает check(ParseUrl("https://foo:bar@abc.com:999", UrlOut) > 0)
119 Вызывает check(ParseUrl("https://foo:bar@abc.com:999/", UrlOut) > 0)
120 Вызывает check(ParseUrl("https://foo_bar@abc.com:999", UrlOut) > 0)
121 Вызывает check(ParseUrl("https://foo_bar@abc.com:999/", UrlOut) > 0)
123 Перебор — for (int32 i : { 0x10, 0x20, 0x40, 0x7f, 0xff })
125   Объявляет — char Url[] = "http://sweden.denmark.finland.norway.iceland:123";
126   Объявляет — char Buffer[512];
127   Вызывает std::memset(Buffer, i, sizeof(Buffer))
128   Вызывает std::memcpy(Buffer, Url, sizeof(Url) - 1)
129   Вызывает check(ParseUrl(FAnsiStringView(Buffer, sizeof(Url) - 1), UrlOut) > 0)
130   Вызывает check(UrlOut.Port.Get(Url) == "123")
133 Объявляет — FAnsiStringView Url = "http://abc:123@bc.com:999/";
134 Вызывает check(ParseUrl(Url, UrlOut) > 0)
135 Вызывает check(UrlOut.SchemeLength == 4)
136 Вызывает check(UrlOut.UserInfo.Get(Url) == "abc:123")
137 Вызывает check(UrlOut.HostName.Get(Url) == "bc.com")
138 Вызывает check(UrlOut.Port.Get(Url) == "999")
139 Вызывает check(UrlOut.Path == 25)
140 Операция — #undef CRLF
142 Объявляет — static const char* OutcomeMsg = "\x4d\x52";
143 Вызывает check(FOutcome::Error(OutcomeMsg, -5).IsOk() == false)
144 Вызывает check(FOutcome::Error(OutcomeMsg, -5).IsWaiting() == false)
145 Вызывает check(FOutcome::Error(OutcomeMsg, -5).IsError())
146 Вызывает check(FOutcome::Error(OutcomeMsg, -5).GetErrorCode() == -5)
147 Вызывает check(FOutcome::Error(OutcomeMsg, 5).GetErrorCode() == 5)
148 Вызывает check(FOutcome::Error(OutcomeMsg, -5).GetMessage() == OutcomeMsg)
150 Вызывает check(FOutcome::Ok( 0).IsOk())
151 Вызывает check(FOutcome::Ok(-13).IsWaiting() == false)
152 Вызывает check(FOutcome::Ok( 13).IsError() == false)
154 Вызывает check(FOutcome::Waiting().IsOk() == false)
155 Вызывает check(FOutcome::Waiting().IsWaiting())
156 Вызывает check(FOutcome::Waiting().IsError() == false)
157 Вызывает check(FOutcome::Waiting().IsWaitData() == true)
158 Вызывает check(FOutcome::Waiting().IsWaitBuffer() == false)
159 Вызывает check(FOutcome::Waiting().IsWaitStream() == false)
161 Вызывает check(FOutcome::WaitBuffer().IsWaitData() == false)
162 Вызывает check(FOutcome::WaitBuffer().IsWaitBuffer() == true)
163 Вызывает check(FOutcome::WaitBuffer().IsWaitStream() == false)
165 Вызывает check(FOutcome::WaitStream().IsWaitData() == false)
166 Вызывает check(FOutcome::WaitStream().IsWaitBuffer() == false)
167 Вызывает check(FOutcome::WaitStream().IsWaitStream() == true)
```

<a id="sym-1423789"></a>

## UE::IoStore::HTTP::MiscTest::__anoncc13a2920102

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 50 · function

```
UE::IoStore::HTTP::MiscTest::__anoncc13a2920102(auto, auto)
```

Лямбда AST · строки 50–53

```
49 Захват лямбды — [&AllIsWell]
51 Записывает в AllIsWell значение false
52 Возвращает false
```

<a id="sym-1423790"></a>

## UE::IoStore::HTTP::MiscTest::__anoncc13a2920202

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 62 · function

```
UE::IoStore::HTTP::MiscTest::__anoncc13a2920202(auto, auto Value)
```

Лямбда AST · строки 62–62

```
62 Захват лямбды — [&]
62 Возвращает AllIsWell = (Value == "bar")
```

<a id="sym-1423791"></a>

## UE::IoStore::HTTP::ThrottleTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 171 · function

```
void UE::IoStore::HTTP::ThrottleTest(FAnsiStringView TestUrl)
```

AST · строки 171–219

```
173 Операция — enum { TheMax = 0x7fff'fffful }
174 Вызывает check(FThrottler().GetAllowance() >= TheMax)
176 Объявляет — FThrottler Throttler;
177 Объявляет — uint64 OneSecond = Throttler.CycleFreq;
180 Объявляет — FIoBuffer RecvData;
181 Перебор — for (uint32 SizeKiB : { 64, 128, 192 })
183   Объявляет — const uint32 ThrottleKiB = 64;
185   Объявляет — TAnsiStringBuilder<128> Url;
186   Операция — Url << TestUrl
187   Операция — Url << (SizeKiB << 10)
189   Объявляет — FEventLoop Loop;
190   Вызывает Loop.Throttle(ThrottleKiB)
192   Объявляет — FRequest Request = Loop.Request("GET", Url);
193   Вызывает Request.Accept("*/*")
194   Вызывает Loop.Send(MoveTemp(Request), [&] (const FTicketStatus& Status) { check(Status.GetId() != FTicketStatus::EId::Error); if (Status.GetId() == FTicketStatus::EId::Response) { Status.GetResponse().SetDestination(&RecvData); } })
202   Объявляет — int32 Timeout = -1;
203   Если (SizeKiB < 128)
203     Записывает в Timeout значение 123
204   Если (SizeKiB > 128)
204     Записывает в Timeout значение 4567
206   Объявляет — uint64 Time = FPlatformTime::Cycles64();
207   Цикл с условием — while (Loop.Tick(Timeout))
207     Операция — ;
208   Записывает в Time значение FPlatformTime::Cycles64() - Time
209   Обновляет Time операцией /= с OneSecond
213   Ветка препроцессора — #if PLATFORM_WINDOWS
214     Вызывает check(Time + 1 == (SizeKiB / ThrottleKiB))
217   Записывает в RecvData значение FIoBuffer()
```

<a id="sym-1423792"></a>

## UE::IoStore::HTTP::ThrottleTest::__anoncc13a2920402

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 194 · function

```
UE::IoStore::HTTP::ThrottleTest::__anoncc13a2920402(const FTicketStatus& Status)
```

Лямбда AST · строки 194–200

```
194 Захват лямбды — [&]
195 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
196 Если (Status.GetId() == FTicketStatus::EId::Response)
198   Вызывает Status.GetResponse().SetDestination(&RecvData)
```

<a id="sym-1423793"></a>

## UE::IoStore::HTTP::TlsLoadRootCerts

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 224 · function

```
void UE::IoStore::HTTP::TlsLoadRootCerts()
```

AST · строки 224–241

```
226 Ветка препроцессора — #if !defined(NO_UE_INCLUDES)
227   Объявляет — IFileManager& Ifm = IFileManager::Get();
228   Объявляет — FString PemPath = FPaths::EngineDir() / TEXT("Content/Certificates/ThirdParty/cacert.pem");
229   Объявляет — FArchive* Reader = Ifm.CreateFileReader(*PemPath);
231   Объявляет — uint32 Size = uint32(Reader->TotalSize());
232   Объявляет — FIoBuffer PemData(Size);
233   Объявляет — FMutableMemoryView PemView = PemData.GetMutableView();
234   Вызывает Reader->Serialize(PemView.GetData(), Size)
236   Объявляет — FCertRoots CaRoots(PemData.GetView());
237   Вызывает FCertRoots::SetDefault(MoveTemp(CaRoots))
239   Операция — delete Reader
```

<a id="sym-1423794"></a>

## UE::IoStore::HTTP::TlsTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 244 · function

```
void UE::IoStore::HTTP::TlsTest()
```

AST · строки 244–277

```
246 Объявляет — FEventLoop Loop;
248 Объявляет — auto WaitForLoopIdle = [&] { for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f)); };
252 Объявляет — auto OkSink = [Dest=FIoBuffer()] (const FTicketStatus& Status) mutable { check(Status.GetId() != FTicketStatus::EId::Error); if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); check(Response.GetStatus() == EStatusCodeClass::Successful); Response.SetDestination(&Dest); return; } check(Status.GetId() == FTicketStatus::EId::Content); };
264 Объявляет — static const ANSICHAR* Url = "http://epicgames.com";
267 Объявляет — FEventLoop::FRequestParams RequestParams = { .bAutoRedirect = true };
268 Объявляет — FRequest Request = Loop.Request("HEAD", Url, &RequestParams);
269 Вызывает Loop.Send(MoveTemp(Request), OkSink)
270 Вызывает WaitForLoopIdle()
274 Объявляет — FCertRoots NotACert(FMemoryView("493", 3));
275 Вызывает check(NotACert.IsValid() == false)
```

<a id="sym-1423795"></a>

## UE::IoStore::HTTP::TlsTest::__anoncc13a2920502

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 248 · function

```
UE::IoStore::HTTP::TlsTest::__anoncc13a2920502
```

Лямбда AST · строки 248–250

```
248 Захват лямбды — [&]
249 Цикл — for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f))
249   Операция — ;
```

<a id="sym-1423796"></a>

## UE::IoStore::HTTP::TlsTest::__anoncc13a2920602

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 252 · function

```
UE::IoStore::HTTP::TlsTest::__anoncc13a2920602(const FTicketStatus& Status)
```

Лямбда AST · строки 252–262

```
252 Захват лямбды — [Dest=FIoBuffer()]
253 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
254 Если (Status.GetId() == FTicketStatus::EId::Response)
256   Объявляет — FResponse& Response = Status.GetResponse();
257   Вызывает check(Response.GetStatus() == EStatusCodeClass::Successful)
258   Вызывает Response.SetDestination(&Dest)
259   Завершает вызов без значения
261 Вызывает check(Status.GetId() == FTicketStatus::EId::Content)
```

<a id="sym-1423797"></a>

## UE::IoStore::HTTP::RedirectTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 282 · function

```
void UE::IoStore::HTTP::RedirectTest(const ANSICHAR * TestHost,FCertRootsRef VerifyCert)
```

AST · строки 282–386

```
284 Объявляет — FEventLoop Loop;
286 Объявляет — auto WaitForLoopIdle = [&] { for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f)); };
290 Объявляет — FEventLoop::FRequestParams RequestParams = { .bAutoRedirect = true, };
294 Операция — enum ReTyp { ReAbs, ReAbsTls, ReRel, ReRelTls }
295 Операция — enum { RecvDataSize = 48 }
297 Объявляет — TAnsiStringBuilder<64> Builder;
298 Объявляет — auto BuildUrl = [&] (ReTyp Typ, uint32 Code) -> const auto& { bool bTls = (Typ & 1); Builder.Reset(); Builder << ((bTls) ? "https://" : "http://"); Builder << TestHost; Builder << ":" << (bTls ? 4939 : 9493); Builder << "/redirect"; Builder << ((Typ <= ReAbsTls) ? "/abs/" : "/rel/"); Builder << Code; Builder << "/data/" << uint32(RecvDataSize); return Builder; };
312 Объявляет — UPTRINT SinkParam = 0xaa'493'493'493'493'bbull;
314 Объявляет — uint32 RecvCount;
315 Объявляет — auto OkSink = [Dest=FIoBuffer(), SinkParam, &RecvCount] (const FTicketStatus& Status) mutable { check(Status.GetParam() == SinkParam); check(Status.GetId() != FTicketStatus::EId::Error); if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); check(Response.GetStatusCode() == 200); Response.SetDestination(&Dest); return; } check(Status.GetId() == FTicketStatus::EId::Content); RecvCount += uint32(Dest.GetSize()); };
329 Объявляет — uint32 TestCodes[] = { 301, 302, 307, 308 };
331 Перебор — for (auto ReTest : { ReAbs, ReAbsTls, ReRel, ReRelTls })
333   Ветка препроцессора — #if !IAS_HTTP_HAS_OPENSSL
334     Если (ReTest & 1)
336       Переходит к следующей итерации — continue;
340   Записывает в RequestParams.VerifyCert значение (ReTest & 1) ? VerifyCert : 0
341   Записывает в RecvCount значение 0
342   Перебор — for (uint32 Code : TestCodes)
344     Объявляет — FRequest Request = Loop.Get(BuildUrl(ReTest, Code), &RequestParams);
345     Если (Code > TestCodes[1])
347       Вызывает Request.Header("TestCodeHeader", "Header-Of-Test-Codes")
349     Вызывает Loop.Send(MoveTemp(Request), OkSink, SinkParam)
351   Вызывает WaitForLoopIdle()
352   Вызывает check(RecvCount == RecvDataSize * UE_ARRAY_COUNT(TestCodes))
355 Записывает в RequestParams значение FEventLoop::FRequestParams()
356 Записывает в RequestParams.bAutoRedirect значение true
358 Перебор — for (auto ReTest : { ReAbs, ReAbsTls, ReRel, ReRelTls })
360   Ветка препроцессора — #if !IAS_HTTP_HAS_OPENSSL
361     Если (ReTest & 1)
363       Переходит к следующей итерации — continue;
367   Объявляет — FConnectionPool::FParams Params;
368   Вызывает Params.SetHostFromUrl(BuildUrl(ReTest, 0))
369   Записывает в Params.VerifyCert значение (ReTest & 1) ? VerifyCert : 0
370   Записывает в Params.ConnectionCount значение 4
371   Объявляет — FConnectionPool Pool(Params);
373   Записывает в RecvCount значение 0
374   Объявляет — uint32 ExpectCount = 0;
375   Перебор — for (uint32 TestCount : { 4, 267, 55, 17, 1024, 13, 26, 39, 52, 493 })
377     Обновляет ExpectCount операцией += с TestCount
378     Объявляет — TAnsiStringBuilder<64> Path;
379     Операция — Path << "/redirect/abs/307/data/"
380     Операция — Path << TestCount
381     Вызывает Loop.Send(Loop.Get(Path.ToString(), Pool, &RequestParams), OkSink, SinkParam)
383   Вызывает WaitForLoopIdle()
384   Вызывает check(RecvCount == ExpectCount)
```

<a id="sym-1423798"></a>

## UE::IoStore::HTTP::RedirectTest::__anoncc13a2920702

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 286 · function

```
UE::IoStore::HTTP::RedirectTest::__anoncc13a2920702
```

Лямбда AST · строки 286–288

```
286 Захват лямбды — [&]
287 Цикл — for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f))
287   Операция — ;
```

<a id="sym-1423799"></a>

## UE::IoStore::HTTP::RedirectTest::__anoncc13a2920902

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 299 · function

```
const auto & UE::IoStore::HTTP::RedirectTest::__anoncc13a2920902(ReTyp Typ, uint32 Code)
```

Лямбда AST · строки 299–310

```
298 Захват лямбды — [&]
300 Объявляет — bool bTls = (Typ & 1);
301 Вызывает Builder.Reset()
302 Операция — Builder << ((bTls) ? "https://" : "http://")
303 Операция — Builder << TestHost
304 Операция — Builder << ":" << (bTls ? 4939 : 9493)
305 Операция — Builder << "/redirect"
306 Операция — Builder << ((Typ <= ReAbsTls) ? "/abs/" : "/rel/")
307 Операция — Builder << Code
308 Операция — Builder << "/data/" << uint32(RecvDataSize)
309 Возвращает Builder
```

<a id="sym-1423800"></a>

## UE::IoStore::HTTP::RedirectTest::__anoncc13a2920a02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 315 · function

```
UE::IoStore::HTTP::RedirectTest::__anoncc13a2920a02(const FTicketStatus& Status)
```

Лямбда AST · строки 315–327

```
315 Захват лямбды — [Dest=FIoBuffer(), SinkParam, &RecvCount]
316 Вызывает check(Status.GetParam() == SinkParam)
317 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
318 Если (Status.GetId() == FTicketStatus::EId::Response)
320   Объявляет — FResponse& Response = Status.GetResponse();
321   Вызывает check(Response.GetStatusCode() == 200)
322   Вызывает Response.SetDestination(&Dest)
323   Завершает вызов без значения
325 Вызывает check(Status.GetId() == FTicketStatus::EId::Content)
326 Обновляет RecvCount операцией += с uint32(Dest.GetSize())
```

<a id="sym-1423801"></a>

## UE::IoStore::HTTP::ChunkedTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 389 · function

```
void UE::IoStore::HTTP::ChunkedTest(const ANSICHAR * TestHost)
```

AST · строки 389–537

```
391 Объявляет — FEventLoop Loop;
393 Объявляет — auto WaitForLoopIdle = [&] { while (Loop.Tick(0)) ; };
399 Объявляет — TAnsiStringBuilder<64> Url;
402 Объявляет — int32 HttpdPort = -1;
403 Операция — Url << "http://" << TestHost << ":9493/port"
404 Вызывает Loop.Send(Loop.Get(Url), [&HttpdPort, Dest=FIoBuffer()] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { Status.GetResponse().SetDestination(&Dest); return; } check(Status.GetId() == FTicketStatus::EId::Content); HttpdPort = int32(CrudeToInt({ (char*)Dest.GetView().GetData(), int32(Dest.GetSize()) })); })
415 Вызывает WaitForLoopIdle()
416 Вызывает check(HttpdPort > -1)
418 Объявляет — auto BuildUrl = [&Url, TestHost, HttpdPort] (int32 PayloadSize, FAnsiStringView UrlSuffix) -> FAnsiStringView { Url.Reset(); Url << "http://" << TestHost << ":" << HttpdPort << "/chunked/" << PayloadSize << UrlSuffix; return Url; };
425 Операция — struct FTestState { int32 Size = 0; uint32 Hash = 0x493; uint32 ExpectedHash = 0; int32 ExpectedSize = -1; }
432 Объявляет — auto ChunkedSink = [State=FTestState(), Dest=FIoBuffer()] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); check(Response.GetStatus() == EStatusCodeClass::Successful); check(Response.GetStatusCode() == 200); check(Response.GetContentStatus() == EContentStatus::UnknownSize); State.ExpectedHash = uint32(CrudeToInt(Response.GetHeader("X-TestServer-Hash"))); State.ExpectedSize = uint32(CrudeToInt(Response.GetHeader("X-TestServer-Size"))); uint32 DestSize = ((State.ExpectedHash & 0x3f) / 7) * 67; Dest = FIoBuffer(DestSize); Response.SetDestination(&Dest); return; } check(Status.GetId() == FTicketStatus::EId::Content); check(Status.GetContent().GetSize() == Dest.GetSize()); bool IsTheEnd = (Status.GetContent().GetSize() == 0); check(Status.IsComplete() == IsTheEnd); FMemoryView View = Dest.GetView(); State.Size += uint32(View.GetSize()); for (uint32 i = 0, n = uint32(View.GetSize()); i < n; ++i) { uint8 c = ((const uint8*)(View.GetData()))[i]; State.Hash = (State.Hash + c) * 0x493; } if (View.GetSize() == 0) { check(State.Hash == State.ExpectedHash); check(State.Size == State.ExpectedSize); } };
474 Объявляет — FAnsiStringView UrlSuffices[] = { "", // "/ext", /* chunk-ext support was removed */ };
478 Перебор — for (FAnsiStringView UrlSuffix : UrlSuffices)
480   Перебор — for (uint32 Mixer : { 1, 2, 3, 17, 71, 4931, 0xa9e })
482     Перебор — for (uint32 SizeToGet : { 4,8,32,64,1,2,3,5,7,11,13,17,19,41,43,47,59,67,71,83,89,103,109 })
484       Вызывает BuildUrl(SizeToGet * Mixer, UrlSuffix)
485       Объявляет — FRequest Request = Loop.Get(Url);
486       Вызывает Loop.Send(MoveTemp(Request), ChunkedSink)
488     Вызывает WaitForLoopIdle()
493 Объявляет — uint32 ErrorMarks;
494 Объявляет — auto ExpectError = [&ErrorMarks, Dest=FIoBuffer()] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); Response.SetDestination(&Dest); return; } if (Status.GetId() != FTicketStatus::EId::Error) { return; } FAnsiStringView Reason = Status.GetError().Reason; ErrorMarks |= Reason.Contains("ERRTRAIL", ESearchCase::CaseSensitive) ? 1 : 0; ErrorMarks |= Reason.Contains("ERRNOCHUNK", ESearchCase::CaseSensitive) ? 2 : 0; ErrorMarks |= Reason.Contains("ERREXT", ESearchCase::CaseSensitive) ? 4 : 0; };
513 Записывает в ErrorMarks значение 0
514 Вызывает BuildUrl(16 << 10, "/trailer")
515 Вызывает Loop.Send(Loop.Get(Url), ExpectError)
516 Вызывает WaitForLoopIdle()
517 Вызывает check(ErrorMarks == 1)
521 Записывает в ErrorMarks значение 0
522 Вызывает BuildUrl(493, "/ext")
523 Вызывает Loop.Send(Loop.Get(Url), ExpectError)
524 Вызывает WaitForLoopIdle()
525 Вызывает check(ErrorMarks == 4)
530 Записывает в ErrorMarks значение 0
531 Объявляет — FEventLoop::FRequestParams RequestParams = { .bAllowChunked = false };
532 Вызывает BuildUrl(16 << 10, "")
533 Вызывает Loop.Send(Loop.Get(Url, &RequestParams), ExpectError)
534 Вызывает WaitForLoopIdle()
535 Вызывает check(ErrorMarks == 2)
```

<a id="sym-1423802"></a>

## UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920b02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 394 · function

```
UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920b02
```

Лямбда AST · строки 394–397

```
393 Захват лямбды — [&]
395 Цикл с условием — while (Loop.Tick(0))
396   Операция — ;
```

<a id="sym-1423803"></a>

## UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920c02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 405 · function

```
UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920c02(const FTicketStatus& Status)
```

Лямбда AST · строки 405–414

```
404 Захват лямбды — [&HttpdPort, Dest=FIoBuffer()]
406 Если (Status.GetId() == FTicketStatus::EId::Response)
408   Вызывает Status.GetResponse().SetDestination(&Dest)
409   Завершает вызов без значения
412 Вызывает check(Status.GetId() == FTicketStatus::EId::Content)
413 Записывает в HttpdPort значение int32(CrudeToInt({ (char*)Dest.GetView().GetData(), int32(Dest.GetSize()) }))
```

<a id="sym-1423804"></a>

## UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920d02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 419 · function

```
FAnsiStringView UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920d02(int32 PayloadSize, FAnsiStringView UrlSuffix)
```

Лямбда AST · строки 419–423

```
418 Захват лямбды — [&Url, TestHost, HttpdPort]
420 Вызывает Url.Reset()
421 Операция — Url << "http://" << TestHost << ":" << HttpdPort << "/chunked/" << PayloadSize << UrlSuffix
422 Возвращает Url
```

<a id="sym-1423805"></a>

## UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920e02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 433 · function

```
UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920e02(const FTicketStatus& Status)
```

Лямбда AST · строки 433–471

```
432 Захват лямбды — [State=FTestState(), Dest=FIoBuffer()]
434 Если (Status.GetId() == FTicketStatus::EId::Response)
436   Объявляет — FResponse& Response = Status.GetResponse();
437   Вызывает check(Response.GetStatus() == EStatusCodeClass::Successful)
438   Вызывает check(Response.GetStatusCode() == 200)
439   Вызывает check(Response.GetContentStatus() == EContentStatus::UnknownSize)
441   Записывает в State.ExpectedHash значение uint32(CrudeToInt(Response.GetHeader("X-TestServer-Hash")))
442   Записывает в State.ExpectedSize значение uint32(CrudeToInt(Response.GetHeader("X-TestServer-Size")))
444   Объявляет — uint32 DestSize = ((State.ExpectedHash & 0x3f) / 7) * 67;
445   Записывает в Dest значение FIoBuffer(DestSize)
447   Вызывает Response.SetDestination(&Dest)
448   Завершает вызов без значения
451 Вызывает check(Status.GetId() == FTicketStatus::EId::Content)
453 Вызывает check(Status.GetContent().GetSize() == Dest.GetSize())
455 Объявляет — bool IsTheEnd = (Status.GetContent().GetSize() == 0);
456 Вызывает check(Status.IsComplete() == IsTheEnd)
458 Объявляет — FMemoryView View = Dest.GetView();
459 Обновляет State.Size операцией += с uint32(View.GetSize())
460 Цикл — for (uint32 i = 0, n = uint32(View.GetSize()); i < n; ++i)
462   Объявляет — uint8 c = ((const uint8*)(View.GetData()))[i];
463   Записывает в State.Hash значение (State.Hash + c) * 0x493
466 Если (View.GetSize() == 0)
468   Вызывает check(State.Hash == State.ExpectedHash)
469   Вызывает check(State.Size == State.ExpectedSize)
```

<a id="sym-1423806"></a>

## UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920f02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 495 · function

```
UE::IoStore::HTTP::ChunkedTest::__anoncc13a2920f02(const FTicketStatus& Status)
```

Лямбда AST · строки 495–512

```
494 Захват лямбды — [&ErrorMarks, Dest=FIoBuffer()]
496 Если (Status.GetId() == FTicketStatus::EId::Response)
498   Объявляет — FResponse& Response = Status.GetResponse();
499   Вызывает Response.SetDestination(&Dest)
500   Завершает вызов без значения
503 Если (Status.GetId() != FTicketStatus::EId::Error)
505   Завершает вызов без значения
508 Объявляет — FAnsiStringView Reason = Status.GetError().Reason;
509 Обновляет ErrorMarks операцией |= с Reason.Contains("ERRTRAIL", ESearchCase::CaseSensitive) ? 1 : 0
510 Обновляет ErrorMarks операцией |= с Reason.Contains("ERRNOCHUNK", ESearchCase::CaseSensitive) ? 2 : 0
511 Обновляет ErrorMarks операцией |= с Reason.Contains("ERREXT", ESearchCase::CaseSensitive) ? 4 : 0
```

<a id="sym-1423807"></a>

## UE::IoStore::HTTP::SeedHttp

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 540 · function

```
void UE::IoStore::HTTP::SeedHttp(const ANSICHAR * TestHost,uint32 Seed)
```

AST · строки 540–548

```
542 Объявляет — TAnsiStringBuilder<64> Url;
543 Операция — Url << "http://" << TestHost << ":9493/seed/" << Seed
544 Объявляет — FEventLoop Loop;
545 Объявляет — FRequest Request = Loop.Request("GET", Url, nullptr);
546 Вызывает Loop.Send(MoveTemp(Request), [] (const FTicketStatus&) {})
547 Цикл — for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f))
547   Операция — ;
```

<a id="sym-1423808"></a>

## UE::IoStore::HTTP::SeedHttp::__anoncc13a2921002

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 546 · function

```
UE::IoStore::HTTP::SeedHttp::__anoncc13a2921002(const FTicketStatus&)
```

Лямбда AST · строки 546–546

```
546 Захват лямбды — []
546 Пустое тело функции.
```

<a id="sym-1423809"></a>

## UE::IoStore::HTTP::HttpTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 551 · function

```
void UE::IoStore::HTTP::HttpTest(const ANSICHAR * TestHost,FCertRootsRef VerifyCert)
```

AST · строки 551–964

```
553 Объявляет — const uint32 DefaultPort = (VerifyCert != 0) ? 4939 : 9493;
555 Объявляет — TAnsiStringBuilder<64> Ret;
556 Объявляет — auto BuildUrl = [&] (const ANSICHAR* Suffix=nullptr, uint32 Port=0) -> const auto& { Port = Port ? Port : DefaultPort; Ret.Reset(); Ret << ((Port == 4939) ? "https://" : "http://"); Ret << TestHost; Ret << ":" << Port; return (Suffix != nullptr) ? (Ret << Suffix) : Ret; };
566 Объявляет — struct { FIoBuffer Dest; uint64 Hash = 0; } Content[64];
572 Объявляет — auto HashSink = [&] (const FTicketStatus& Status) -> FIoBuffer* { check(Status.GetId() != FTicketStatus::EId::Error); uint32 Index = Status.GetIndex(); if (Status.GetId() == FTicketStatus::EId::Response) { check(Status.IsComplete() == false); FResponse& Response = Status.GetResponse(); check(Response.GetStatus() == EStatusCodeClass::Successful); check(Response.GetStatusCode() == 200); check(Response.GetContentLength() == Status.GetContentLength()); check(Response.GetContentStatus() == EContentStatus::KnownSize); FAnsiStringView HashView = Response.GetHeader("X-TestServer-Hash"); Content[Index].Hash = CrudeToInt(HashView); check(int64(Content[Index].Hash) > 0); Content[Index].Dest = FIoBuffer(); Response.SetDestination(&(Content[Index].Dest)); return nullptr; } check(Status.IsComplete()); uint32 ReceivedHash = 0x493; FMemoryView ContentView = Content[Index].Dest.GetView(); check(ContentView.GetSize() == Status.GetContentLength()); for (uint32 i = 0; i < Status.GetContentLength(); ++i) { uint8 c = ((const uint8*)(ContentView.GetData()))[i]; ReceivedHash = (ReceivedHash + c) * 0x493; } check(Content[Index].Hash == ReceivedHash); Content[Index].Hash = 0; return nullptr; };
613 Объявляет — auto NullSink = [] (const FTicketStatus&) {};
615 Объявляет — auto NoErrorSink = [&] (const FTicketStatus& Status) { check(Status.GetId() != FTicketStatus::EId::Error); if (Status.GetId() != FTicketStatus::EId::Response) { return; } uint32 Index = Status.GetIndex(); FResponse& Response = Status.GetResponse(); Content[Index].Dest = FIoBuffer(); Response.SetDestination(&(Content[Index].Dest)); };
630 Объявляет — FEventLoop Loop;
631 Объявляет — volatile bool LoopStop = false;
632 Объявляет — volatile bool LoopTickDelay = false;
633 Объявляет — auto LoopTask = UE::Tasks::Launch(TEXT("IasHttpTest.Loop"), [&] () { uint32 DelaySeed = 493; while (!LoopStop) { while (Loop.Tick()) { if (!LoopTickDelay) { continue; } float DelayFloat = float(DelaySeed % 75) / 1000.0f; FPlatformProcess::SleepNoStats(DelayFloat); DelaySeed *= 0xa93; } FPlatformProcess::SleepNoStats(0.005f); } });
653 Объявляет — auto WaitForLoopIdle = [&Loop] () { FPlatformProcess::SleepNoStats(0.25f); while (!Loop.IsIdle()) { FPlatformProcess::SleepNoStats(0.03f); } };
662 Объявляет — FEventLoop::FRequestParams ReqParamObj = { .VerifyCert = VerifyCert };
663 Объявляет — const FEventLoop::FRequestParams* ReqParams = nullptr;
664 Если (VerifyCert != 0)
666   Записывает в ReqParams значение &ReqParamObj
671 Объявляет — FRequest Request = Loop.Request("GET", BuildUrl("/data"));
676 Объявляет — FRequest Request = Loop.Request("GET", BuildUrl("/data/67"), ReqParams);
677 Вызывает Request.Accept(EMimeType::Json)
678 Вызывает Loop.Send(MoveTemp(Request), HashSink)
679 Вызывает WaitForLoopIdle()
683 Цикл — for (uint16 i = 1; i < 64; ++i)
685   Объявляет — FConnectionPool::FParams Params;
686   Вызывает Params.SetHostFromUrl(BuildUrl())
687   Записывает в Params.VerifyCert значение VerifyCert
688   Записывает в Params.ConnectionCount значение (i % 2) + 1
689   Объявляет — FConnectionPool Pool(Params);
690   Цикл — for (int32 j = 0; j < i; ++j)
692     Объявляет — TAnsiStringBuilder<16> Path;
693     Операция — Path << "/data?pool=" << i << "x" << j
694     Объявляет — FRequest Request = Loop.Get(Path, Pool);
695     Вызывает Loop.Send(MoveTemp(Request), HashSink)
697   Вызывает WaitForLoopIdle()
702 Объявляет — auto HeadSink = [] (const FTicketStatus& Status) { if (Status.GetId() != FTicketStatus::EId::Response) { return; } check(Status.GetResponse().GetContentStatus() == EContentStatus::NoContent); check(Status.IsComplete()); };
713 Объявляет — FConnectionPool::FParams Params;
714 Вызывает Params.SetHostFromUrl(BuildUrl())
715 Записывает в Params.VerifyCert значение VerifyCert
716 Записывает в Params.ConnectionCount значение 1
717 Объявляет — FConnectionPool Pool(Params);
718 Цикл — for (int32 i = 0; i < 61; ++i)
720   Объявляет — TAnsiStringBuilder<16> Path;
721   Операция — Path << "/data?head"
722   Объявляет — FRequest Request = Loop.Request("HEAD", Path, Pool);
723   Вызывает Loop.Send(MoveTemp(Request), HeadSink)
725 Вызывает WaitForLoopIdle()
729 Цикл — for (int32 i = 0; i < 14; ++i)
731   Объявляет — bool bExpectFailTimeout = !!(i & 1);
732   Объявляет — auto Sink = [bExpectFailTimeout, Dest=FIoBuffer()] (const FTicketStatus& Status) mutable { if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); Response.SetDestination(&Dest); return; } check(Status.GetId() == FTicketStatus::EId::Error); const char* Reason = Status.GetError().Reason; bool IsFailTimeout = (FCStringAnsi::Strstr(Reason, "FailTimeout") != nullptr); check(IsFailTimeout == bExpectFailTimeout); };
748   Объявляет — auto ErrorSink = [] (const FTicketStatus& Status) { check(Status.GetId() == FTicketStatus::EId::Error); };
753   Объявляет — FConnectionPool::FParams Params;
754   Вызывает Params.SetHostFromUrl(BuildUrl())
755   Записывает в Params.VerifyCert значение VerifyCert
756   Записывает в Params.MaxInflight значение 2
757   Объявляет — FConnectionPool Pool(Params);
759   Объявляет — FEventLoop Loop2;
760   Вызывает Loop2.Send(Loop2.Get("/data?stall=1", Pool), Sink)
764   Вызывает Loop2.Send(Loop2.Get("/data", Pool), ErrorSink)
765   Вызывает Loop2.Send(Loop2.Get("/data", Pool), HashSink)
766   Вызывает Loop2.Send(Loop2.Get("/data", Pool), HashSink)
768   Объявляет — int32 PollTimeoutMs = -1;
769   Если (bExpectFailTimeout)
771     Вызывает Loop2.SetFailTimeout(1000)
773     Если ((i & 3) == 1)
775       Записывает в PollTimeoutMs значение 1000
778   Цикл с условием — while (Loop2.Tick(PollTimeoutMs))
778     Операция — ;
780   Вызывает Loop2.Send(Loop2.Get("/data/23", Pool), NoErrorSink)
781   Цикл с условием — while (Loop2.Tick(PollTimeoutMs))
781     Операция — ;
786 Объявляет — FRequest Requests[] = { Loop.Request("GET", BuildUrl(nullptr, 10930)), Loop.Request("GET", "http://thisdoesnotexistihope/"), };
790 Вызывает Loop.Send(MoveTemp(Requests[0]), NullSink)
791 Вызывает Loop.Send(MoveTemp(Requests[1]), NullSink)
792 Вызывает WaitForLoopIdle()
797 Объявляет — auto MixTh = [Th=uint32(0)] () mutable { return (Th = (Th * 75) + 74) & 255; };
799 Объявляет — char AsciiData[257];
800 Перебор — for (char& c : AsciiData)
802   Записывает в c значение 0x41 + (MixTh() % 26)
803   Обновляет c операцией += с (MixTh() & 2) ? 0x20 : 0
806 Цикл — for (int32 i = 0; (i += 69493) < 2 << 20;)
808   Объявляет — FRequest Request = Loop.Request("HEAD", BuildUrl("/data"), ReqParams);
809   Цикл — for (int32 j = i; j > 0;)
811     Объявляет — FAnsiStringView Name(AsciiData, MixTh() + 1);
812     Объявляет — FAnsiStringView Value(AsciiData, MixTh() + 1);
813     Вызывает Request.Header(Name, Value)
814     Обновляет j операцией -= с Name.Len() + Value.Len()
818   Вызывает Loop.Send(MoveTemp(Request), [] (const FTicketStatus& Status) { if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); check(Response.GetStatusCode() == 431); // "too many headers" } })
826   Вызывает WaitForLoopIdle()
832 Объявляет — const uint32 StressLoad = 32;
834 Объявляет — struct { const ANSICHAR* Uri; bool Disconnect; } StressUrls[] = { { "/data?slowly=1", false }, { "/data?disconnect=1", true }, };
842 Объявляет — uint64 Errors = 0;
843 Объявляет — auto ErrorSink = [&] (const FTicketStatus& Status) { FTicket Ticket = Status.GetTicket(); uint32 Index = uint32(63 - FMath::CountLeadingZeros64(uint64(Ticket))); if (Status.GetId() == FTicketStatus::EId::Error) { Errors |= 1ull << Index; return; } else if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); Content[Index].Dest = FIoBuffer(); Response.SetDestination(&(Content[Index].Dest)); return; } check(false); };
865 Перебор — for (const auto& [StressUri, ExpectDisconnect] : StressUrls)
867   Объявляет — FTicketSink Sink = ExpectDisconnect ? FTicketSink(ErrorSink) : FTicketSink(HashSink);
869   Объявляет — const auto& StressUrl = BuildUrl(StressUri);
870   Перебор — for (bool AddDelay : {false, true})
872     Объявляет — FTicket Tickets[StressLoad];
873     Перебор — for (FTicket& Ticket : Tickets)
875       Объявляет — FRequest Request = Loop.Get(StressUrl, ReqParams);
876       Вызывает Request.Header("Accept", "*/*")
877       Записывает в Ticket значение Loop.Send(MoveTemp(Request), Sink)
880     Записывает в LoopTickDelay значение AddDelay
882     Вызывает WaitForLoopIdle()
885   Записывает в LoopTickDelay значение false
891 Объявляет — const uint32 StressLoad = 3;
892 Объявляет — const uint32 StressTaskCount = 7;
893 Операция — static_assert(StressLoad * StressTaskCount <= 32);
895 Объявляет — FAnsiStringView Url = BuildUrl("/data");
897 Объявляет — auto StressTaskEntry = [&] { for (uint32 i = 0; i < StressLoad; ++i) { FTicket Ticket = Loop.Send(Loop.Get(Url, ReqParams), HashSink); if (!Ticket) { FPlatformProcess::SleepNoStats(0.01f); --i; } } };
909 Объявляет — UE::Tasks::FTask StressTasks[StressTaskCount];
910 Перебор — for (auto& StressTask : StressTasks)
912   Записывает в StressTask значение UE::Tasks::Launch(TEXT("StressTask"), [&] { StressTaskEntry(); })
914 Перебор — for (auto& StressTask : StressTasks)
916   Вызывает StressTask.Wait()
919 Вызывает WaitForLoopIdle()
923 Цикл — for (int32 i = 1; i <= 100; ++i)
925   Объявляет — TAnsiStringBuilder<32> TamperUrl;
926   Операция — TamperUrl << "/data?tamper=" << i
927   Объявляет — FAnsiStringView Url = BuildUrl(TamperUrl.ToString());
929   Цикл — for (int j = 0; j < 13; ++j)
931     Объявляет — FRequest Request = Loop.Request("GET", Url, ReqParams);
932     Вызывает Loop.Send(MoveTemp(Request), NullSink)
935   Вызывает WaitForLoopIdle()
938 Записывает в LoopStop значение true
939 Вызывает LoopTask.Wait()
941 Вызывает check(Loop.IsIdle())
943 Ветка препроцессора — #if IS_PROGRAM
944   Если (VerifyCert == 0)
946     Вызывает ThrottleTest(BuildUrl("/data/"))
```

<a id="sym-1423810"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921102

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 557 · function

```
const auto & UE::IoStore::HTTP::HttpTest::__anoncc13a2921102(const ANSICHAR* Suffix=nullptr, uint32 Port=0)
```

Лямбда AST · строки 557–564

```
556 Захват лямбды — [&]
558 Записывает в Port значение Port ? Port : DefaultPort
559 Вызывает Ret.Reset()
560 Операция — Ret << ((Port == 4939) ? "https://" : "http://")
561 Операция — Ret << TestHost
562 Операция — Ret << ":" << Port
563 Возвращает (Suffix != nullptr) ? (Ret << Suffix) : Ret
```

<a id="sym-1423811"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921302

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 573 · function

```
FIoBuffer * UE::IoStore::HTTP::HttpTest::__anoncc13a2921302(const FTicketStatus& Status)
```

Лямбда AST · строки 573–611

```
572 Захват лямбды — [&]
574 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
576 Объявляет — uint32 Index = Status.GetIndex();
578 Если (Status.GetId() == FTicketStatus::EId::Response)
580   Вызывает check(Status.IsComplete() == false)
582   Объявляет — FResponse& Response = Status.GetResponse();
583   Вызывает check(Response.GetStatus() == EStatusCodeClass::Successful)
584   Вызывает check(Response.GetStatusCode() == 200)
585   Вызывает check(Response.GetContentLength() == Status.GetContentLength())
586   Вызывает check(Response.GetContentStatus() == EContentStatus::KnownSize)
588   Объявляет — FAnsiStringView HashView = Response.GetHeader("X-TestServer-Hash");
589   Записывает в Content[Index].Hash значение CrudeToInt(HashView)
590   Вызывает check(int64(Content[Index].Hash) > 0)
592   Записывает в Content[Index].Dest значение FIoBuffer()
593   Вызывает Response.SetDestination(&(Content[Index].Dest))
594   Возвращает nullptr
597 Вызывает check(Status.IsComplete())
599 Объявляет — uint32 ReceivedHash = 0x493;
600 Объявляет — FMemoryView ContentView = Content[Index].Dest.GetView();
601 Вызывает check(ContentView.GetSize() == Status.GetContentLength())
602 Цикл — for (uint32 i = 0; i < Status.GetContentLength(); ++i)
604   Объявляет — uint8 c = ((const uint8*)(ContentView.GetData()))[i];
605   Записывает в ReceivedHash значение (ReceivedHash + c) * 0x493
607 Вызывает check(Content[Index].Hash == ReceivedHash)
608 Записывает в Content[Index].Hash значение 0
610 Возвращает nullptr
```

<a id="sym-1423812"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921402

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 613 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921402(const FTicketStatus&)
```

Лямбда AST · строки 613–613

```
613 Захват лямбды — []
613 Пустое тело функции.
```

<a id="sym-1423813"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921502

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 616 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921502(const FTicketStatus& Status)
```

Лямбда AST · строки 616–628

```
615 Захват лямбды — [&]
617 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
618 Если (Status.GetId() != FTicketStatus::EId::Response)
620   Завершает вызов без значения
623 Объявляет — uint32 Index = Status.GetIndex();
625 Объявляет — FResponse& Response = Status.GetResponse();
626 Записывает в Content[Index].Dest значение FIoBuffer()
627 Вызывает Response.SetDestination(&(Content[Index].Dest))
```

<a id="sym-1423814"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921602

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 633 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921602()
```

Лямбда AST · строки 633–651

```
633 Захват лямбды — [&]
634 Объявляет — uint32 DelaySeed = 493;
635 Цикл с условием — while (!LoopStop)
637   Цикл с условием — while (Loop.Tick())
639     Если (!LoopTickDelay)
641       Переходит к следующей итерации — continue;
644     Объявляет — float DelayFloat = float(DelaySeed % 75) / 1000.0f;
645     Вызывает FPlatformProcess::SleepNoStats(DelayFloat)
646     Обновляет DelaySeed операцией *= с 0xa93
649   Вызывает FPlatformProcess::SleepNoStats(0.005f)
```

<a id="sym-1423815"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921702

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 654 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921702()
```

Лямбда AST · строки 654–660

```
653 Захват лямбды — [&Loop]
655 Вызывает FPlatformProcess::SleepNoStats(0.25f)
656 Цикл с условием — while (!Loop.IsIdle())
658   Вызывает FPlatformProcess::SleepNoStats(0.03f)
```

<a id="sym-1423816"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921802

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 703 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921802(const FTicketStatus& Status)
```

Лямбда AST · строки 703–711

```
702 Захват лямбды — []
704 Если (Status.GetId() != FTicketStatus::EId::Response)
706   Завершает вызов без значения
709 Вызывает check(Status.GetResponse().GetContentStatus() == EContentStatus::NoContent)
710 Вызывает check(Status.IsComplete())
```

<a id="sym-1423817"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921902

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 733 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921902(const FTicketStatus& Status)
```

Лямбда AST · строки 733–746

```
732 Захват лямбды — [bExpectFailTimeout, Dest=FIoBuffer()]
734 Если (Status.GetId() == FTicketStatus::EId::Response)
736   Объявляет — FResponse& Response = Status.GetResponse();
737   Вызывает Response.SetDestination(&Dest)
738   Завершает вызов без значения
741 Вызывает check(Status.GetId() == FTicketStatus::EId::Error)
743 Объявляет — const char* Reason = Status.GetError().Reason;
744 Объявляет — bool IsFailTimeout = (FCStringAnsi::Strstr(Reason, "FailTimeout") != nullptr);
745 Вызывает check(IsFailTimeout == bExpectFailTimeout)
```

<a id="sym-1423818"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921a02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 749 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921a02(const FTicketStatus& Status)
```

Лямбда AST · строки 749–751

```
748 Захват лямбды — []
750 Вызывает check(Status.GetId() == FTicketStatus::EId::Error)
```

<a id="sym-1423819"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921b02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 797 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921b02()
```

Лямбда AST · строки 797–797

```
797 Захват лямбды — [Th=uint32(0)]
797 Возвращает (Th = (Th * 75) + 74) & 255
```

<a id="sym-1423820"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921c02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 818 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921c02(const FTicketStatus& Status)
```

Лямбда AST · строки 818–824

```
818 Захват лямбды — []
819 Если (Status.GetId() == FTicketStatus::EId::Response)
821   Объявляет — FResponse& Response = Status.GetResponse();
822   Вызывает check(Response.GetStatusCode() == 431)
```

<a id="sym-1423821"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921e02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 844 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921e02(const FTicketStatus& Status)
```

Лямбда AST · строки 844–863

```
843 Захват лямбды — [&]
845 Объявляет — FTicket Ticket = Status.GetTicket();
846 Объявляет — uint32 Index = uint32(63 - FMath::CountLeadingZeros64(uint64(Ticket)));
848 Если (Status.GetId() == FTicketStatus::EId::Error)
850   Обновляет Errors операцией |= с 1ull << Index
851   Завершает вызов без значения
854 Иначе
854   Если (Status.GetId() == FTicketStatus::EId::Response)
856     Объявляет — FResponse& Response = Status.GetResponse();
857     Записывает в Content[Index].Dest значение FIoBuffer()
858     Вызывает Response.SetDestination(&(Content[Index].Dest))
859     Завершает вызов без значения
862 Вызывает check(false)
```

<a id="sym-1423822"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2921f02

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 897 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2921f02
```

Лямбда AST · строки 897–907

```
897 Захват лямбды — [&]
898 Цикл — for (uint32 i = 0; i < StressLoad; ++i)
900   Объявляет — FTicket Ticket = Loop.Send(Loop.Get(Url, ReqParams), HashSink);
901   Если (!Ticket)
903     Вызывает FPlatformProcess::SleepNoStats(0.01f)
904     Операция — --i
```

<a id="sym-1423823"></a>

## UE::IoStore::HTTP::HttpTest::__anoncc13a2922002

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 912 · function

```
UE::IoStore::HTTP::HttpTest::__anoncc13a2922002
```

Лямбда AST · строки 912–912

```
912 Захват лямбды — [&]
912 Вызывает StressTaskEntry()
```

<a id="sym-1423824"></a>

## UE::IoStore::HTTP::IasHttpTest

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 967 · function

```
void UE::IoStore::HTTP::IasHttpTest(const ANSICHAR * TestHost="localhost",uint32 Seed=493)
```

AST с фрагментами · строки 967–1018

```
969 Ветка препроцессора — #if PLATFORM_WINDOWS
970   Объявляет — WSADATA WsaData;
971   Если (WSAStartup(MAKEWORD(2, 2), &WsaData) == 0x0a9e0493)
972     Завершает вызов без значения
973   Операция — ON_SCOPE_EXIT { WSACleanup(); }
976 Вызывает MiscTest()
978 Ветка препроцессора — #if IAS_HTTP_HAS_OPENSSL
979   Объявляет — FCertRoots TestServerCaChain;
981   Объявляет — TAnsiStringBuilder<64> CaUrl;
982   Операция — CaUrl << "http://" << TestHost << ":9493/ca"
984   Объявляет — FIoBuffer CertBuffer;
986   Объявляет — FEventLoop Loop;
987   Объявляет — FRequest Request = Loop.Get(CaUrl);
988   Вызывает Request.Header("X-TestServer-M", "Girders")
989   Вызывает Request.Header("X-TestServer-R", "RedRigs")
990   Вызывает Loop.Send(MoveTemp(Request), [&] (const FTicketStatus& Status) { check(Status.GetId() != FTicketStatus::EId::Error); if (Status.GetId() == FTicketStatus::EId::Response) { FResponse& Response = Status.GetResponse(); Response.SetDestination(&CertBuffer); } })
999   Цикл — for (; Loop.Tick(-1); FPlatformProcess::SleepNoStats(0.02f))
999     Операция — ;
1001   Записывает в TestServerCaChain значение FCertRoots(CertBuffer.GetView())
1003   Объявляет — FCertRootsRef TestServerCertRef = FCertRoots::Explicit(TestServerCaChain);
1004   Ветка препроцессора — #else
1005     Объявляет — FCertRootsRef TestServerCertRef = FCertRoots::NoTls();
1008 Вызывает SeedHttp(TestHost, Seed)
1009 Вызывает HttpTest(TestHost, FCertRoots::NoTls())
1010 Вызывает ChunkedTest(TestHost)
1011 Вызывает RedirectTest(TestHost, TestServerCertRef)
1013 Ветка препроцессора — #if IAS_HTTP_HAS_OPENSSL
1014   Вызывает HttpTest(TestHost, TestServerCertRef)
1015   Вызывает TlsLoadRootCerts()
1016   Вызывает TlsTest()
```

<a id="sym-1423825"></a>

## UE::IoStore::HTTP::IasHttpTest::__anoncc13a2922102

Source/Runtime/Experimental/IoStore/HttpClient/Private/Test.inl, строка 990 · function

```
UE::IoStore::HTTP::IasHttpTest::__anoncc13a2922102(const FTicketStatus& Status)
```

Лямбда AST · строки 990–998

```
990 Захват лямбды — [&]
991 Вызывает check(Status.GetId() != FTicketStatus::EId::Error)
993 Если (Status.GetId() == FTicketStatus::EId::Response)
995   Объявляет — FResponse& Response = Status.GetResponse();
996   Вызывает Response.SetDestination(&CertBuffer)
```

<a id="sym-1423826"></a>

## UE::IoStore::HTTP::ParseMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 16 · function

```
int32 UE::IoStore::HTTP::ParseMessage(FAnsiStringView Message,FMessageOffsets & Out)
```

AST · строки 16–71

```
18 Объявляет — const FAnsiStringView Protocol("HTTP/1.1 ");
21 Если (Message.Len() < Protocol.Len() + 1)
23   Возвращает -1
26 Объявляет — const char* Cursor = Message.GetData();
29 Если (FAnsiStringView(Cursor, 9) != Protocol)
31   Возвращает -1
33 Объявляет — int32 i = Protocol.Len();
36 Цикл — for (int n = 32; i < n && Cursor[i] == ' '; ++i)
36   Операция — ;
37 Записывает в Out.StatusCode значение uint8(i)
40 Цикл — for (int n = 32; i < n && uint32(Cursor[i] - 0x30) <= 9; ++i)
40   Операция — ;
41 Если (uint32(i - Out.StatusCode - 1) > 32)
43   Возвращает -1
47 Цикл — for (int n = 32; i < n && Cursor[i] == ' '; ++i)
47   Операция — ;
48 Записывает в Out.Message значение uint8(i)
51 Если (i > 32)
53   Возвращает -1
57 Цикл — for (; Cursor[i] != '\r'; ++i)
59   Если (i >= 2048)
61     Возвращает -1
64 Если (Cursor[i + 1] != '\n')
66   Возвращает -1
68 Записывает в Out.Headers значение uint16(i + 2)
70 Возвращает 1
```

<a id="sym-1423827"></a>

## UE::IoStore::HTTP::EnumerateHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 77 · function

```
void UE::IoStore::HTTP::EnumerateHeaders(FAnsiStringView Headers,LambdaType && Lambda)
```

AST · строки 77–128

```
82 Объявляет — auto IsOws = [] (int32 c) { return (c == ' ') | (c == '\t'); };
84 Объявляет — const char* Cursor = Headers.GetData();
85 Объявляет — const char* End = Cursor + Headers.Len();
86 Тело цикла — do
88   Объявляет — int32 ColonIndex = 0;
89   Цикл — for (; Cursor + ColonIndex < End; ++ColonIndex)
91     Если (Cursor[ColonIndex] == ':')
93       Выходит из ближайшего цикла или switch — break;
97   Обновляет Cursor операцией += с ColonIndex
99   Объявляет — const char* Right = Cursor + 1;
100   Цикл с условием — while (Right + 1 < End)
102     Если (Right[0] != '\r' || Right[1] != '\n')
104       Обновляет Right операцией += с 1 + (Right[1] != '\r')
105       Переходит к следующей итерации — continue;
108     Объявляет — FAnsiStringView Name(Cursor - ColonIndex, ColonIndex);
110     Объявляет — const char* Left = Cursor + 1;
111     Цикл — for (; IsOws(Left[0]); ++Left)
111       Операция — ;
113     Записывает в Cursor значение Right
114     Цикл — for (; Cursor > Left + 1 && IsOws(Cursor[-1]); --Cursor)
114       Операция — ;
116     Объявляет — FAnsiStringView Value (Left, int32(ptrdiff_t(Cursor - Left)));
118     Если (!Lambda(Name, Value))
120       Записывает в Right значение End
123     Выходит из ближайшего цикла или switch — break;
126   Записывает в Cursor значение Right + 2
86 Условие продолжения — (Cursor < End)
```

<a id="sym-1423828"></a>

## UE::IoStore::HTTP::EnumerateHeaders::__anonc47786fa0102

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 82 · function

```
UE::IoStore::HTTP::EnumerateHeaders::__anonc47786fa0102(int32 c)
```

Лямбда AST · строки 82–82

```
82 Захват лямбды — []
82 Возвращает (c == ' ') | (c == '\t')
```

<a id="sym-1423829"></a>

## UE::IoStore::HTTP::DetailOne::FBase::FBase

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 139 · prototype

```
UE::IoStore::HTTP::DetailOne::FBase::FBase()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423834)

<a id="sym-1423830"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetData

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 144 · prototype

```
const char * UE::IoStore::HTTP::DetailOne::FBase::GetData() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423835)

<a id="sym-1423831"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 145 · prototype

```
uint32 UE::IoStore::HTTP::DetailOne::FBase::GetSize() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423836)

<a id="sym-1423832"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetMutableFree

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 146 · prototype

```
FMutableSection UE::IoStore::HTTP::DetailOne::FBase::GetMutableFree(uint32 MinSize,uint32 PageSize=256)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423837)

<a id="sym-1423833"></a>

## UE::IoStore::HTTP::DetailOne::FBase::AdvanceUsed

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 147 · prototype

```
void UE::IoStore::HTTP::DetailOne::FBase::AdvanceUsed(uint32 Delta)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423838)

<a id="sym-1423834"></a>

## UE::IoStore::HTTP::DetailOne::FBase::FBase

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 155 · function

```
UE::IoStore::HTTP::DetailOne::FBase::FBase()
```

AST · строки 155–158

```
156 Инициализирует — : Buffer(Data, sizeof(Data))
157 Пустое тело функции.
```

<a id="sym-1423835"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetData

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 161 · function

```
const char * UE::IoStore::HTTP::DetailOne::FBase::GetData() const
```

Возвращает результат Buffer.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает Buffer.GetData()
```

<a id="sym-1423836"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 167 · function

```
uint32 UE::IoStore::HTTP::DetailOne::FBase::GetSize() const
```

Возвращает результат Buffer.GetSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–170

```
169 Возвращает Buffer.GetSize()
```

<a id="sym-1423837"></a>

## UE::IoStore::HTTP::DetailOne::FBase::GetMutableFree

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 173 · function

```
FBase::FMutableSection UE::IoStore::HTTP::DetailOne::FBase::GetMutableFree(uint32 MinSize,uint32 PageSize)
```

Возвращает результат Buffer.GetMutableFree с аргументами MinSize, PageSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 173–176

```
175 Возвращает Buffer.GetMutableFree(MinSize, PageSize)
```

<a id="sym-1423838"></a>

## UE::IoStore::HTTP::DetailOne::FBase::AdvanceUsed

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 179 · function

```
void UE::IoStore::HTTP::DetailOne::FBase::AdvanceUsed(uint32 Delta)
```

Возвращает результат Buffer.AdvanceUsed с аргументами Delta. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–182

```
181 Возвращает Buffer.AdvanceUsed(Delta)
```

<a id="sym-1423839"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::Begin

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 193 · prototype

```
void UE::IoStore::HTTP::DetailOne::FRequest::Begin(FAnsiStringView Host,FAnsiStringView Method,FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423844)

<a id="sym-1423840"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 194 · prototype

```
void UE::IoStore::HTTP::DetailOne::FRequest::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423845)

<a id="sym-1423841"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::End

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 195 · prototype

```
FTransactId UE::IoStore::HTTP::DetailOne::FRequest::End(bool bKeepAlive)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423846)

<a id="sym-1423842"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::TrySendRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 196 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FRequest::TrySendRequest(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423848)

<a id="sym-1423843"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::operator <<

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 199 · prototype

```
FRequest & UE::IoStore::HTTP::DetailOne::FRequest::operator <<(FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423847)

<a id="sym-1423844"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::Begin

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 208 · function

```
void UE::IoStore::HTTP::DetailOne::FRequest::Begin(FAnsiStringView Host,FAnsiStringView Method,FAnsiStringView Path)
```

AST · строки 208–217

```
210 Вызывает check(MethodLength < 0)
211 Записывает в AlreadySent значение uint16(GetSize())
212 Операция — *this << Method << " " << Path << " HTTP/1.1" "\r\n"
213 Записывает в MethodLength значение int8(Method.Len())
214 Записывает в HeaderLeft значение uint16(GetSize())
216 Вызывает AddHeader("Host", Host)
```

<a id="sym-1423845"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 220 · function

```
void UE::IoStore::HTTP::DetailOne::FRequest::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

AST · строки 220–224

```
222 Вызывает check(HeaderRight < 0)
223 Операция — *this << Key << ":" << Value << "\r\n"
```

<a id="sym-1423846"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::End

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 227 · function

```
FTransactId UE::IoStore::HTTP::DetailOne::FRequest::End(bool bKeepAlive)
```

AST · строки 227–239

```
231 Если (!bKeepAlive)
233   Вызывает AddHeader("Connection", "close")
236 Операция — *this << "\r\n"
237 Записывает в HeaderRight значение int16(GetSize())
238 Возвращает 1
```

<a id="sym-1423847"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::operator <<

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 242 · function

```
FRequest & UE::IoStore::HTTP::DetailOne::FRequest::operator <<(FAnsiStringView Value)
```

Границы Ctags · строки 242–249

```
244 Объявляет — uint32 Length = uint32(Value.Len());
245 Объявляет — FBuffer::FMutableSection Section = GetMutableFree(Length);
246 Вызывает ::memcpy(Section.Data, Value.GetData(), Length)
247 Вызывает AdvanceUsed(Length)
248 Возвращает *this
```

<a id="sym-1423848"></a>

## UE::IoStore::HTTP::DetailOne::FRequest::TrySendRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 252 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FRequest::TrySendRequest(FTlsPeer & Peer)
```

AST · строки 252–276

```
254 Объявляет — const char* SendData = GetData();
255 Объявляет — int32 SendSize = GetSize();
257 Обновляет SendData операцией += с AlreadySent
258 Обновляет SendSize операцией -= с AlreadySent
259 Вызывает check(SendSize > 0)
261 Объявляет — FOutcome Outcome = Peer.Send(SendData, SendSize);
262 Если (!Outcome.IsOk())
264   Возвращает Outcome
267 Объявляет — int32 Result = Outcome.GetResult();
268 Обновляет AlreadySent операцией += с uint16(Result)
269 Если (AlreadySent == GetSize())
271   Возвращает FOutcome::Ok()
274 Вызывает check(AlreadySent < GetSize())
275 Возвращает FOutcome::Waiting()
```

<a id="sym-1423849"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 287 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423865)

<a id="sym-1423850"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsKeepAlive

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 288 · prototype

```
bool UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsKeepAlive() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423858)

<a id="sym-1423851"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 289 · prototype

```
uint32 UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusCode() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423859)

<a id="sym-1423852"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 290 · prototype

```
FAnsiStringView UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusMessage() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423860)

<a id="sym-1423853"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 291 · prototype

```
int64 UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetContentLength() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423861)

<a id="sym-1423854"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsChunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 292 · prototype

```
bool UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsChunked() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423862)

<a id="sym-1423855"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 293 · prototype

```
void UE::IoStore::HTTP::DetailOne::FStatusHeaders::ReadHeaders(FResponse::FHeaderSink Sink) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423863)

<a id="sym-1423856"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetMessageRight

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 296 · prototype

```
const char * UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetMessageRight() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423864)

<a id="sym-1423857"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 299 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423867)

<a id="sym-1423858"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsKeepAlive

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 311 · function

```
bool UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsKeepAlive() const
```

AST · строки 311–314

```
313 Возвращает (MessageRight > 0) ? bKeepAlive : true
```

<a id="sym-1423859"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 317 · function

```
uint32 UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusCode() const
```

AST · строки 317–321

```
319 Вызывает check(StatusCode >= 100)
320 Возвращает StatusCode
```

<a id="sym-1423860"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 324 · function

```
FAnsiStringView UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetStatusMessage() const
```

AST · строки 324–329

```
326 Вызывает check(Offsets.Message > 0)
327 Объявляет — const char* Cursor = GetData() + MessageLeft;
328 Возвращает FAnsiStringView(Cursor + Offsets.Message, Offsets.Headers - Offsets.Message)
```

<a id="sym-1423861"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 332 · function

```
int64 UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetContentLength() const
```

AST · строки 332–336

```
334 Вызывает check(Offsets.Headers > 0)
335 Возвращает ContentLength
```

<a id="sym-1423862"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsChunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 339 · function

```
bool UE::IoStore::HTTP::DetailOne::FStatusHeaders::IsChunked() const
```

AST · строки 339–343

```
341 Вызывает check(MessageRight > 0)
342 Возвращает bChunked
```

<a id="sym-1423863"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 346 · function

```
void UE::IoStore::HTTP::DetailOne::FStatusHeaders::ReadHeaders(FResponse::FHeaderSink Sink) const
```

AST · строки 346–353

```
348 Объявляет — uint32 Offset = MessageLeft + Offsets.Headers;
349 Объявляет — uint32 Length = MessageRight - Offset - 2;
350 Объявляет — const char* Cursor = GetData() + Offset;
351 Объявляет — FAnsiStringView Headers(Cursor, Length);
352 Вызывает UE::IoStore::HTTP::EnumerateHeaders(Headers, Sink)
```

<a id="sym-1423864"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetMessageRight

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 356 · function

```
const char * UE::IoStore::HTTP::DetailOne::FStatusHeaders::GetMessageRight() const
```

AST · строки 356–359

```
358 Возвращает GetData() + MessageRight
```

<a id="sym-1423865"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 362 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse(FTlsPeer & Peer)
```

AST · строки 362–425

```
364 Объявляет — auto FindMessageTerminal = [] (const char* Cursor, int32 Length) { for (int32 i = 4; i <= Length; ++i) { uint32 Candidate; ::memcpy(&Candidate, Cursor + i - 4, sizeof(Candidate)); if (Candidate == 0x0a0d0a0d) { return i; } i += (Cursor[i - 1] > 0x0d) ? 3 : 0; } return -1; };
381 Если (MessageLeft < 0)
383   Записывает в MessageLeft значение int16(GetSize())
384   Записывает в bKeepAlive значение true
385   Записывает в bChunked значение false
388 Цикл с условием — while (true)
390   Объявляет — static const uint32 PageSize = 256;
391   Объявляет — static const uint32 MaxHeaderSize = 8 << 10;
393   Объявляет — auto [Dest, DestSize] = GetMutableFree(0, PageSize);
394   Объявляет — FOutcome Outcome = Peer.Recv(Dest, DestSize);
395   Если (!Outcome.IsOk())
397     Возвращает Outcome
400   Объявляет — int32 Result = Outcome.GetResult();
401   Вызывает AdvanceUsed(Result)
405   Объявляет — uint32 DestBias = 0;
406   Если (Dest - 3 >= GetData() + MessageLeft)
408     Обновляет Dest операцией -= с (DestBias = 3)
411   Объявляет — int32 MessageEnd = FindMessageTerminal(Dest, Result + DestBias);
412   Если (MessageEnd < 0)
414     Если (GetSize() - MessageLeft > MaxHeaderSize)
416       Возвращает FOutcome::Error("Headers have grown larger than expected")
419     Переходит к следующей итерации — continue;
422   Записывает в MessageRight значение int16(ptrdiff_t(Dest + MessageEnd - GetData()))
423   Возвращает Parse()
```

<a id="sym-1423866"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse::__anonc47786fa0202

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 365 · function

```
UE::IoStore::HTTP::DetailOne::FStatusHeaders::TryRecvResponse::__anonc47786fa0202(const char* Cursor, int32 Length)
```

Лямбда AST · строки 365–379

```
364 Захват лямбды — []
366 Цикл — for (int32 i = 4; i <= Length; ++i)
368   Объявляет — uint32 Candidate;
369   Вызывает ::memcpy(&Candidate, Cursor + i - 4, sizeof(Candidate))
370   Если (Candidate == 0x0a0d0a0d)
372     Возвращает i
375   Обновляет i операцией += с (Cursor[i - 1] > 0x0d) ? 3 : 0
378 Возвращает -1
```

<a id="sym-1423867"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 428 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse()
```

AST · строки 428–508

```
430 Объявляет — const char* Cursor = GetData() + MessageLeft;
431 Объявляет — FAnsiStringView MessageView(Cursor, MessageRight - MessageLeft);
433 Если (ParseMessage(MessageView, Offsets) < 0)
435   Возвращает FOutcome::Error("Failed to parse message status")
438 Объявляет — FAnsiStringView StatusCodeView( Cursor + Offsets.StatusCode, Offsets.Message - Offsets.StatusCode );
442 Записывает в StatusCode значение uint16(CrudeToInt(StatusCodeView))
443 Если (!IsStatusCodeOk(StatusCode))
445   Возвращает FOutcome::Error("Invalid status code", StatusCode)
448 Объявляет — static const uint32 Flag_Length = 1 << 0;
449 Объявляет — static const uint32 Flag_XferEnc = 1 << 1;
450 Объявляет — static const uint32 Flag_Connection = 1 << 2;
451 Объявляет — static const uint32 Flag_All = 0x07;
452 Объявляет — uint32 Flags = 0;
454 Вызывает ReadHeaders( [this, &Flags] (FAnsiStringView Name, FAnsiStringView Value) mutable { // todo; may need smarter value handling; ;/, separated options & key-value pairs (ex. in rfc2068) if (Name.Equals("Content-Length", ESearchCase::IgnoreCase)) { ContentLength = int32(CrudeToInt(Value)); Flags |= Flag_Length; } else if (Name.Equals("Transfer-Encoding", ESearchCase::IgnoreCase)) { bChunked = Value.Equals("chunked", ESearchCase::IgnoreCase); Flags |= Flag_XferEnc; } else if (Name.Equals("Connection", ESearchCase::IgnoreCase)) { bKeepAlive = !Value.Equals("close", ESearchCase::IgnoreCase); Flags |= Flag_Connection; } return Flags != Flag_All; } )
481 Если (Flags & Flag_XferEnc)
483   Если (!bChunked)
483     Возвращает FOutcome::Error("Unsupported Transfer-Encoding")
484   Если (Flags & Flag_Length)
484     Возвращает FOutcome::Error("Chunked yet with length")
485   Записывает в ContentLength значение -1
487 Иначе
487   Если (uint32 Overshoot = GetSize() - MessageRight; Flags & Flag_Length)
489     Если (ContentLength < 0)
489       Возвращает FOutcome::Error("Invalid Content-Length field", uint32(ContentLength))
490     Если (Overshoot > ContentLength)
490       Возвращает FOutcome::Error("More data received that expected")
492   Иначе
492     Если (Overshoot)
494       Возвращает FOutcome::Error("Received content when none was expected")
496     Иначе
498       Записывает в ContentLength значение 0
501 Если (IsContentless(StatusCode))
503   Записывает в ContentLength значение 0
504   Записывает в bChunked значение false
507 Возвращает FOutcome::Ok()
```

<a id="sym-1423868"></a>

## UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse::__anonc47786fa0302

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 456 · function

```
UE::IoStore::HTTP::DetailOne::FStatusHeaders::Parse::__anonc47786fa0302(FAnsiStringView Name, FAnsiStringView Value)
```

Лямбда AST · строки 456–478

```
455 Захват лямбды — [this, &Flags]
459 Если (Name.Equals("Content-Length", ESearchCase::IgnoreCase))
461   Записывает в ContentLength значение int32(CrudeToInt(Value))
462   Обновляет Flags операцией |= с Flag_Length
465 Иначе
465   Если (Name.Equals("Transfer-Encoding", ESearchCase::IgnoreCase))
467     Записывает в bChunked значение Value.Equals("chunked", ESearchCase::IgnoreCase)
468     Обновляет Flags операцией |= с Flag_XferEnc
471   Иначе
471     Если (Name.Equals("Connection", ESearchCase::IgnoreCase))
473       Записывает в bKeepAlive значение !Value.Equals("close", ESearchCase::IgnoreCase)
474       Обновляет Flags операцией |= с Flag_Connection
477 Возвращает Flags != Flag_All
```

<a id="sym-1423869"></a>

## UE::IoStore::HTTP::DetailOne::FBody::GetRemaining

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 519 · prototype

```
int64 UE::IoStore::HTTP::DetailOne::FBody::GetRemaining() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423877)

<a id="sym-1423870"></a>

## UE::IoStore::HTTP::DetailOne::FBody::TryRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 520 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::TryRecv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423878)

<a id="sym-1423871"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Gather

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 525 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Gather(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423879)

<a id="sym-1423872"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Init

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 526 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Init(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423880)

<a id="sym-1423873"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 527 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Recv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423881)

<a id="sym-1423874"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Prologue

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 528 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Prologue(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423882)

<a id="sym-1423875"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Chunk

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 529 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Chunk(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423884)

<a id="sym-1423876"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Epilogue

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 530 · prototype

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Epilogue(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423885)

<a id="sym-1423877"></a>

## UE::IoStore::HTTP::DetailOne::FBody::GetRemaining

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 545 · function

```
int64 UE::IoStore::HTTP::DetailOne::FBody::GetRemaining() const
```

AST · строки 545–548

```
547 Возвращает (State == EState::Recv) ? Remaining : -1
```

<a id="sym-1423878"></a>

## UE::IoStore::HTTP::DetailOne::FBody::TryRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 551 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::TryRecv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 551–574

```
553 Если (Dest.GetSize() == 0)
555   Возвращает FOutcome::Error("Empty destination")
558 Объявляет — FOutcome Outcome = FOutcome::None();
560 Выбор ветви — switch (State)
562   Ветка EState::Init
562     Записывает в Outcome значение Init(Dest, Peer)
562     Выходит из ближайшего цикла или switch — break;
563   Ветка EState::Recv
563     Записывает в Outcome значение Recv(Dest, Peer)
563     Выходит из ближайшего цикла или switch — break;
564   Ветка default
564     Записывает в Outcome значение Gather(Dest, Peer)
564     Выходит из ближайшего цикла или switch — break;
565   Ветка EState::Done
565     Записывает в Outcome значение FOutcome::Error("Transaction is complete")
565     Выходит из ближайшего цикла или switch — break;
568 Если (Outcome.IsOk())
570   Записывает в State значение EState::Done
573 Возвращает Outcome
```

<a id="sym-1423879"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Gather

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 577 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Gather(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 577–611

```
579 Объявляет — FOutcome Outcome = FOutcome::None();
581 Объявляет — bool bDone = false;
582 Объявляет — int32 Size = 0;
583 Тело цикла — do
585   Выбор ветви — switch (State)
587     Ветка EState::Prologue
587       Записывает в Outcome значение Prologue(Dest, Peer)
587       Выходит из ближайшего цикла или switch — break;
588     Ветка EState::Chunk
588       Записывает в Outcome значение Chunk(Dest, Peer)
588       Выходит из ближайшего цикла или switch — break;
589     Ветка EState::Epilogue
589       Записывает в Outcome значение Epilogue(Dest, Peer)
589       Выходит из ближайшего цикла или switch — break;
590     Ветка default
590       Записывает в Outcome значение FOutcome::Error("Unexpected try-chunked state")
590       Выходит из ближайшего цикла или switch — break;
593   Если (Outcome.IsError())
595     Возвращает Outcome
598   Записывает в bDone значение Outcome.IsOk()
599   Объявляет — int32 Result = Outcome.GetResult();
600   Если (Result == 0)
602     Выходит из ближайшего цикла или switch — break;
605   Обновляет Size операцией += с Result
606   Записывает в Dest значение Dest.Mid(Result)
583 Условие продолжения — (!Dest.IsEmpty())
610 Возвращает bDone ? FOutcome::Ok(Size) : FOutcome::Waiting(Size)
```

<a id="sym-1423880"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Init

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 614 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Init(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 614–645

```
616 Объявляет — const char* DataEnd = GetData() + GetSize();
617 Объявляет — const char* MessageEnd = GetMessageRight();
618 Объявляет — uint32 AlreadyReceived = uint32(ptrdiff_t(DataEnd - MessageEnd));
619 Если (AlreadyReceived < HeaderBufSize)
621   Вызывает GetMutableFree(HeaderBufSize, HeaderBufSize)
622   Записывает в MessageEnd значение GetMessageRight()
625 Если (AlreadyReceived)
627   Записывает в Overspill значение { (const uint8*)MessageEnd, AlreadyReceived }
630 Записывает в Scratch значение { (uint8*)MessageEnd, HeaderBufSize }
632 Если (IsChunked())
634   Вызывает check(Remaining == 0)
635   Записывает в State значение EState::Prologue
637 Иначе
639   Записывает в Remaining значение GetContentLength()
640   Вызывает check(Remaining > 0)
641   Записывает в State значение EState::Recv
644 Возвращает TryRecv(Dest, Peer)
```

<a id="sym-1423881"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Recv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 648 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Recv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 648–699

```
650 Объявляет — int64 OverspillSize = Overspill.GetSize();
651 Если (OverspillSize != 0)
653   Объявляет — int64 Size = FMath::Min<int64>(Dest.GetSize(), OverspillSize);
654   Вызывает ::memcpy(Dest.GetData(), Overspill.GetData(), Size)
655   Записывает в Dest значение Dest.Mid(Size)
656   Записывает в Overspill значение Overspill.Mid(Size)
657   Обновляет Remaining операцией -= с Size
658   Если (Remaining == 0 || Dest.IsEmpty())
660     Объявляет — int32 Result = int32(Size);
661     Возвращает Remaining ? FOutcome::WaitBuffer(Result) : FOutcome::Ok(Result)
665 Объявляет — auto* Cursor = (char*)(Dest.GetData());
666 Объявляет — uint32 Size = uint32(FMath::Min<int64>(Dest.GetSize(), Remaining));
667 Объявляет — FOutcome Outcome = Peer.Recv(Cursor, Size);
668 Если (Outcome.IsError())
670   Возвращает Outcome
673 Если (Outcome.IsWaiting())
675   Вызывает check(Outcome.GetResult() == 0)
676   Возвращает FOutcome::Waiting(int32(OverspillSize))
679 Объявляет — int32 Result = Outcome.GetResult();
680 Обновляет Remaining операцией -= с Result
681 Если (Remaining < 0)
683   Возвращает FOutcome::Error("Unexpectedly received too much", int32(Remaining))
686 Обновляет Result операцией += с int32(OverspillSize)
688 Если (Remaining == 0)
690   Возвращает FOutcome::Ok(Result)
693 Если (Result == int32(Dest.GetSize()))
695   Возвращает FOutcome::WaitBuffer(Result)
698 Возвращает FOutcome::Waiting(Result)
```

<a id="sym-1423882"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Prologue

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 702 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Prologue(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 702–807

```
704 Объявляет — auto FindHeader = [] (const char* Cursor, int32 Size) { // Base-16 size int32 HexDigLen = 0; for (; HexDigLen < Size; ++HexDigLen) { uint32 c = Cursor[HexDigLen]; if ((c - '0' >= 10) & (c - 'a' >= 6) & (c - 'A' >= 6)) { break; } continue; } int32 Delta = Size - HexDigLen; if (HexDigLen >= HeaderBufSize - 2) return FOutcome::Error("Chunk size too large"); if (HexDigLen == 0) return FOutcome::Error("Invalid chunk header"); if (Delta < 1) return FOutcome::Waiting(); if (Cursor[HexDigLen] != '\r') return FOutcome::Error("Chunk extensions are not supported (ERREXT)"); if (Delta < 2) return FOutcome::Waiting(); if (Cursor[HexDigLen + 1] != '\n') return FOutcome::Error("Invalid chunk CRLF"); return FOutcome::Ok(HexDigLen + 2); };
730 Объявляет — const char* Header = nullptr;
731 Объявляет — FOutcome Outcome = FOutcome::None();
732 Объявляет — int32 HeaderLength = 0;
734 Объявляет — uint32 OverspillSize = uint32(Overspill.GetSize());
735 Если (OverspillSize != 0)
740   Записывает в Header значение (char*)Overspill.GetData()
742   Записывает в Outcome значение FindHeader(Header, OverspillSize)
743   Если (Outcome.IsError())
745     Возвращает Outcome
748   Записывает в HeaderLength значение Outcome.GetResult()
749   Записывает в Overspill значение Overspill.Mid(HeaderLength)
752 Если (HeaderLength == 0)
754   Объявляет — FMutableMemoryView View = Scratch;
756   Если (OverspillSize != 0)
758     Если (OverspillSize > uint32(View.GetSize()))
760       Возвращает FOutcome::Error("Unexpectedly large overspill")
762     Вызывает std::memmove(View.GetData(), Overspill.GetData(), OverspillSize)
763     Записывает в View значение View.Mid(OverspillSize)
766   Если (!View.IsEmpty())
768     Объявляет — char* Cursor = (char*)View.GetData();
769     Записывает в Outcome значение Peer.Recv(Cursor, uint32(View.GetSize()))
770     Если (!Outcome.IsOk())
772       Возвращает Outcome
774     Записывает в View значение Scratch.Left(OverspillSize + Outcome.GetResult())
777   Объявляет — char* Cursor = (char*)View.GetData();
778   Записывает в Outcome значение FindHeader(Cursor, uint32(View.GetSize()))
779   Если (!Outcome.IsOk())
781     Возвращает Outcome
784   Вызывает check(View.GetData() == Scratch.GetData())
785   Записывает в Header значение (char*)Scratch.GetData()
786   Записывает в HeaderLength значение Outcome.GetResult()
787   Записывает в Overspill значение View.Mid(HeaderLength)
791 Обновляет Header операцией += с Remaining
792 Объявляет — int64 ChunkSize = CrudeToInt<16>(FAnsiStringView(Header, HeaderLength));
793 Если (ChunkSize < 0)
793   Возвращает FOutcome::Error("Unparsable chunk size")
794 Если (ChunkSize > 16 << 20)
794   Возвращает FOutcome::Error("Unacceptable chunk size")
796 Если (ChunkSize == 0)
798   Записывает в Remaining значение EndOfXfer
799   Вызывает ::memset(Scratch.GetData(), 0, CrLfLength)
800   Записывает в State значение EState::Epilogue
801   Возвращает Epilogue(Dest, Peer)
804 Записывает в Remaining значение ChunkSize
805 Записывает в State значение EState::Chunk
806 Возвращает Chunk(Dest, Peer)
```

<a id="sym-1423883"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Prologue::__anonc47786fa0502

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 705 · function

```
UE::IoStore::HTTP::DetailOne::FBody::Prologue::__anonc47786fa0502(const char* Cursor, int32 Size)
```

Лямбда AST · строки 705–728

```
704 Захват лямбды — []
707 Объявляет — int32 HexDigLen = 0;
708 Цикл — for (; HexDigLen < Size; ++HexDigLen)
710   Объявляет — uint32 c = Cursor[HexDigLen];
711   Если ((c - '0' >= 10) & (c - 'a' >= 6) & (c - 'A' >= 6))
713     Выходит из ближайшего цикла или switch — break;
715   Переходит к следующей итерации — continue;
718 Объявляет — int32 Delta = Size - HexDigLen;
720 Если (HexDigLen >= HeaderBufSize - 2)
720   Возвращает FOutcome::Error("Chunk size too large")
721 Если (HexDigLen == 0)
721   Возвращает FOutcome::Error("Invalid chunk header")
722 Если (Delta < 1)
722   Возвращает FOutcome::Waiting()
723 Если (Cursor[HexDigLen] != '\r')
723   Возвращает FOutcome::Error("Chunk extensions are not supported (ERREXT)")
724 Если (Delta < 2)
724   Возвращает FOutcome::Waiting()
725 Если (Cursor[HexDigLen + 1] != '\n')
725   Возвращает FOutcome::Error("Invalid chunk CRLF")
727 Возвращает FOutcome::Ok(HexDigLen + 2)
```

<a id="sym-1423884"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Chunk

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 810 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Chunk(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 810–827

```
812 Вызывает check(Remaining != 0)
814 Записывает в Dest значение Dest.Left(Remaining)
815 Объявляет — FOutcome Outcome = Recv(Dest, Peer);
816 Если (!Outcome.IsOk())
818   Возвращает Outcome
821 Вызывает check(Remaining == 0)
822 Вызывает ::memset(Scratch.GetData(), 0, CrLfLength)
823 Записывает в State значение EState::Epilogue
825 Объявляет — int32 Result = Outcome.GetResult();
826 Возвращает FOutcome::WaitBuffer(Result)
```

<a id="sym-1423885"></a>

## UE::IoStore::HTTP::DetailOne::FBody::Epilogue

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 830 · function

```
FOutcome UE::IoStore::HTTP::DetailOne::FBody::Epilogue(FMutableMemoryView Dest,FTlsPeer & Peer)
```

AST · строки 830–863

```
832 Объявляет — auto* Cursor = (uint8*)(Scratch.GetData());
834 Объявляет — FMutableMemoryView CrLfBuffer(Cursor, CrLfLength);
835 Если (Cursor[0] != 0)
837   Записывает в CrLfBuffer значение { Cursor + 1, 1 }
840 Вызывает check(Remaining <= 0)
842 Объявляет — int64 RemainingCache = Remaining;
843 Записывает в Remaining значение CrLfBuffer.GetSize()
844 Объявляет — FOutcome Outcome = Recv(CrLfBuffer, Peer);
845 Если (!Outcome.IsOk())
847   Записывает в Remaining значение RemainingCache
848   Возвращает Outcome
851 Если (Cursor[0] != '\r' || Cursor[1] != '\n')
853   Возвращает FOutcome::Error("Trailing headers are not supported (ERRTRAIL)")
856 Если (RemainingCache > EndOfXfer)
858   Записывает в State значение EState::Prologue
859   Возвращает Prologue(Dest, Peer)
862 Возвращает FOutcome::Ok()
```

<a id="sym-1423886"></a>

## UE::IoStore::HTTP::HandshakeOne

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 880 · function

```
FOutcome UE::IoStore::HTTP::HandshakeOne(FTlsPeer &,void *)
```

Возвращает результат FOutcome::Ok без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает FOutcome::Ok()
```

<a id="sym-1423887"></a>

## UE::IoStore::HTTP::TickOne

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 886 · function

```
FOutcome UE::IoStore::HTTP::TickOne(FTlsPeer &,void *)
```

Возвращает результат FOutcome::Ok с аргументами 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 886–889

```
888 Возвращает FOutcome::Ok(1)
```

<a id="sym-1423888"></a>

## UE::IoStore::HTTP::GoAwayOne

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 892 · function

```
void UE::IoStore::HTTP::GoAwayOne(FTlsPeer &,void *)
```

AST · строки 892–894

```
893 Пустое тело функции.
```

<a id="sym-1423889"></a>

## UE::IoStore::HTTP::FTransaction::Destruct

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 926 · function

```
void UE::IoStore::HTTP::FTransaction::Destruct()
```

AST · строки 926–938

```
928 Если (auto Self = UPTRINT(this); Self & 1)
930   Объявляет — void* Addr = (void*)(Self ^ 1);
931   Вызывает ((FTransactionTwo*)Addr)->~FTransactionTwo()
932   Вызывает FMemory::Free(Addr)
933   Завершает вызов без значения
936 Вызывает ((FTransactionOne*)this)->~FTransactionOne()
937 Вызывает FMemory::Free(this)
```

<a id="sym-1423890"></a>

## UE::IoStore::HTTP::FTransactRef::FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 947 · prototype

```
UE::IoStore::HTTP::FTransactRef::FTransactRef()
```

Явное объявление · строки 947–947

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423891"></a>

## UE::IoStore::HTTP::FTransactRef::~FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 948 · prototype

```
UE::IoStore::HTTP::FTransactRef::~FTransactRef()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423909)

<a id="sym-1423892"></a>

## UE::IoStore::HTTP::FTransactRef::FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 949 · prototype

```
UE::IoStore::HTTP::FTransactRef::FTransactRef(UPTRINT Ptr,int32 Ver)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423902)

<a id="sym-1423893"></a>

## UE::IoStore::HTTP::FTransactRef::FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 950 · prototype

```
UE::IoStore::HTTP::FTransactRef::FTransactRef(FTransactRef &&)
```

Явное объявление · строки 950–950

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423894"></a>

## UE::IoStore::HTTP::FTransactRef::FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 951 · prototype

```
UE::IoStore::HTTP::FTransactRef::FTransactRef(const FTransactRef &)
```

Явное объявление · строки 951–951

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423895"></a>

## UE::IoStore::HTTP::FTransactRef::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 952 · prototype

```
void UE::IoStore::HTTP::FTransactRef::operator =(const FTransactRef & Rhs)
```

Явное объявление · строки 952–952

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423896"></a>

## UE::IoStore::HTTP::FTransactRef::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 953 · prototype

```
void UE::IoStore::HTTP::FTransactRef::operator =(FTransactRef && Rhs)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423903)

<a id="sym-1423897"></a>

## UE::IoStore::HTTP::FTransactRef::operator ->

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 954 · prototype

```
const FTransaction * UE::IoStore::HTTP::FTransactRef::operator ->() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423904)

<a id="sym-1423898"></a>

## UE::IoStore::HTTP::FTransactRef::operator ->

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 955 · prototype

```
FTransaction * UE::IoStore::HTTP::FTransactRef::operator ->()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423905)

<a id="sym-1423899"></a>

## UE::IoStore::HTTP::FTransactRef::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 956 · prototype

```
bool UE::IoStore::HTTP::FTransactRef::IsValid() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423906)

<a id="sym-1423900"></a>

## UE::IoStore::HTTP::FTransactRef::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 959 · prototype

```
const FTransaction * UE::IoStore::HTTP::FTransactRef::Get() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423907)

<a id="sym-1423901"></a>

## UE::IoStore::HTTP::FTransactRef::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 960 · prototype

```
FTransaction * UE::IoStore::HTTP::FTransactRef::Get()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423908)

<a id="sym-1423902"></a>

## UE::IoStore::HTTP::FTransactRef::FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 965 · function

```
UE::IoStore::HTTP::FTransactRef::FTransactRef(UPTRINT Ptr,int32 Ver)
```

AST · строки 965–969

```
966 Инициализирует — : Self(Ptr | (Ver == 2))
968 Вызывает check((Ptr & 1) == 0)
```

<a id="sym-1423903"></a>

## UE::IoStore::HTTP::FTransactRef::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 972 · function

```
void UE::IoStore::HTTP::FTransactRef::operator =(FTransactRef && Rhs)
```

Передаёт управление Swap с аргументами Self, Rhs.Self. Сам вызов записан как отдельная инструкция.

AST · строки 972–975

```
974 Вызывает Swap(Self, Rhs.Self)
```

<a id="sym-1423904"></a>

## UE::IoStore::HTTP::FTransactRef::operator ->

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 978 · function

```
const FTransaction * UE::IoStore::HTTP::FTransactRef::operator ->() const
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 978–981

```
980 Возвращает Get()
```

<a id="sym-1423905"></a>

## UE::IoStore::HTTP::FTransactRef::operator ->

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 984 · function

```
FTransaction * UE::IoStore::HTTP::FTransactRef::operator ->()
```

Возвращает результат Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 984–987

```
986 Возвращает Get()
```

<a id="sym-1423906"></a>

## UE::IoStore::HTTP::FTransactRef::IsValid

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 990 · function

```
bool UE::IoStore::HTTP::FTransactRef::IsValid() const
```

AST · строки 990–993

```
992 Возвращает Get() != nullptr
```

<a id="sym-1423907"></a>

## UE::IoStore::HTTP::FTransactRef::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 996 · function

```
const FTransaction * UE::IoStore::HTTP::FTransactRef::Get() const
```

AST · строки 996–999

```
998 Возвращает (FTransaction*)Self
```

<a id="sym-1423908"></a>

## UE::IoStore::HTTP::FTransactRef::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 1002 · function

```
FTransaction * UE::IoStore::HTTP::FTransactRef::Get()
```

AST · строки 1002–1005

```
1004 Возвращает (FTransaction*)Self
```

<a id="sym-1423909"></a>

## UE::IoStore::HTTP::FTransactRef::~FTransactRef

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 1008 · function

```
UE::IoStore::HTTP::FTransactRef::~FTransactRef()
```

AST · строки 1008–1016

```
1010 Если (Self == 0)
1012   Завершает вызов без значения
1015 Вызывает Get()->Destruct()
```

<a id="sym-1423910"></a>

## UE::IoStore::HTTP::CreateTransactOne

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 1021 · function

```
FTransactRef UE::IoStore::HTTP::CreateTransactOne(void * &)
```

AST · строки 1021–1026

```
1023 Объявляет — void* Ptr = FMemory::Malloc(sizeof(FTransactionOne), alignof(FTransactionOne));
1024 Операция — new (Ptr) FTransactionOne()
1025 Возвращает FTransactRef(UPTRINT(Ptr), 1)
```

<a id="sym-1423911"></a>

## UE::IoStore::HTTP::CreateTransactTwo

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionOne.inl, строка 1029 · function

```
FTransactRef UE::IoStore::HTTP::CreateTransactTwo(void * PeerData)
```

AST · строки 1029–1043

```
1031 Ветка препроцессора — #if IAS_HTTP_WITH_TWO
1032   Объявляет — using namespace DetailTwo;
1034   Объявляет — auto* Driver = (FDriverNg*)PeerData;
1036   Объявляет — void* Ptr = FMemory::Malloc(sizeof(FTransactionTwo), alignof(FTransactionTwo));
1037   Операция — new (Ptr) FTransactionTwo(*Driver)
1039   Возвращает FTransactRef(UPTRINT(Ptr), 2)
1040   Ветка препроцессора — #else
1041     Возвращает FTransactRef()
```

<a id="sym-1423912"></a>

## UE::IoStore::HTTP::IsContentless

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 12 · function

```
bool UE::IoStore::HTTP::IsContentless(uint32 StatusCode)
```

AST · строки 12–15

```
14 Возвращает (StatusCode < 200) | (StatusCode == 204) | (StatusCode == 304)
```

<a id="sym-1423913"></a>

## UE::IoStore::HTTP::IsStatusCodeOk

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 18 · function

```
bool UE::IoStore::HTTP::IsStatusCodeOk(uint32 StatusCode)
```

AST · строки 18–22

```
20 Операция — enum { MinCode = 100, MaxCode = 999 }
21 Возвращает uint32(StatusCode - MinCode) <= uint32(MaxCode - MinCode)
```

<a id="sym-1423914"></a>

## UE::IoStore::HTTP::DetailTwo::FFrame::IsPertinent

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 101 · function

```
int32 UE::IoStore::HTTP::DetailTwo::FFrame::IsPertinent() const
```

AST · строки 101–101

```
101 Возвращает (Id[3] & 1) != 0
```

<a id="sym-1423915"></a>

## UE::IoStore::HTTP::DetailTwo::FFrame::GetSize

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 102 · function

```
uint32 UE::IoStore::HTTP::DetailTwo::FFrame::GetSize() const
```

AST · строки 102–102

```
102 Возвращает (Size[0] << 16u) | (Size[1] << 8u) | Size[2]
```

<a id="sym-1423916"></a>

## UE::IoStore::HTTP::DetailTwo::FFrame::GetId

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 103 · function

```
uint32 UE::IoStore::HTTP::DetailTwo::FFrame::GetId() const
```

AST · строки 103–103

```
103 Возвращает (Id[0] << 24u) | (Id[1] << 16u) | (Id[2] << 8u) | Id[3]
```

<a id="sym-1423917"></a>

## UE::IoStore::HTTP::DetailTwo::FFrame::GetIdFast

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 104 · function

```
uint32 UE::IoStore::HTTP::DetailTwo::FFrame::GetIdFast() const
```

Возвращает результат индексирования Id значением 3. Проверка допустимости индекса внутри оператора [] зависит от типа Id.

AST · строки 104–104

```
104 Возвращает Id[3]
```

<a id="sym-1423918"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 114 · prototype

```
UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423919"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::~FBufferNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 115 · function

```
UE::IoStore::HTTP::DetailTwo::FBufferNg::~FBufferNg()
```

AST · строки 115–115

```
115 Если (Inner != nullptr)
115   Вызывает nghttp2_rcbuf_decref(Inner)
```

<a id="sym-1423920"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 116 · function

```
UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg(nghttp2_rcbuf * InRcBuf)
```

Передаёт управление nghttp2_rcbuf_incref с аргументами Inner = InRcBuf. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает nghttp2_rcbuf_incref(Inner = InRcBuf)
```

<a id="sym-1423921"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 117 · function

```
UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg(FBufferNg && Rhs)
```

Передаёт управление Swap с аргументами Inner, Rhs.Inner. Сам вызов записан как отдельная инструкция.

AST · строки 117–117

```
117 Вызывает Swap(Inner, Rhs.Inner)
```

<a id="sym-1423922"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 118 · prototype

```
UE::IoStore::HTTP::DetailTwo::FBufferNg::FBufferNg(const FBufferNg &)
```

Явное объявление · строки 118–118

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423923"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 119 · function

```
FBufferNg & UE::IoStore::HTTP::DetailTwo::FBufferNg::operator =(FBufferNg && Rhs)
```

Границы Ctags · строки 119–119

```
119 Вызывает Swap(Inner, Rhs.Inner)
119 Возвращает *this
```

<a id="sym-1423924"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::operator =

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 120 · prototype

```
FBufferNg & UE::IoStore::HTTP::DetailTwo::FBufferNg::operator =(const FBufferNg &)
```

Явное объявление · строки 120–120

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1423925"></a>

## UE::IoStore::HTTP::DetailTwo::FBufferNg::Get

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 122 · function

```
FAnsiStringView UE::IoStore::HTTP::DetailTwo::FBufferNg::Get() const
```

AST · строки 122–127

```
124 Вызывает check(Inner != nullptr)
125 Объявляет — nghttp2_vec Ret = nghttp2_rcbuf_get_buf(Inner);
126 Возвращает { (char*)(Ret.base), int32(Ret.len) }
```

<a id="sym-1423926"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::FDriverHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 146 · prototype

```
UE::IoStore::HTTP::DetailTwo::FDriverHeaders::FDriverHeaders()
```

Явное объявление · строки 146–146

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1423927"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Add

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 147 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Add(FAnsiStringView Key,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423931)

<a id="sym-1423928"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::GetData

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 152 · function

```
const nghttp2_nv * UE::IoStore::HTTP::DetailTwo::FDriverHeaders::GetData() const
```

Возвращает результат Headers.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает Headers.GetData()
```

<a id="sym-1423929"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Num

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 153 · function

```
int32 UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Num() const
```

Возвращает результат Headers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает Headers.Num()
```

<a id="sym-1423930"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 156 · prototype

```
UE::IoStore::HTTP::DetailTwo::FDriverHeaders::UE_NONCOPYABLE(FDriverHeaders)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423931"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Add

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 160 · function

```
void UE::IoStore::HTTP::DetailTwo::FDriverHeaders::Add(FAnsiStringView Key,FAnsiStringView Value)
```

AST · строки 160–170

```
162 Объявляет — nghttp2_nv Header{ (uint8*)Key.GetData(), (uint8*)Value.GetData(), size_t(Key.Len()), size_t(Value.Len()), NGHTTP2_NV_FLAG_NO_COPY_NAME | NGHTTP2_NV_FLAG_NO_COPY_VALUE, };
169 Вызывает Headers.Add(MoveTemp(Header))
```

<a id="sym-1423932"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 178 · prototype

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423949)

<a id="sym-1423933"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::IsUsingTls

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 179 · prototype

```
bool UE::IoStore::HTTP::DetailTwo::FDriverNg::IsUsingTls() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423957)

<a id="sym-1423934"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::GoAway

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 180 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FDriverNg::GoAway(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423956)

<a id="sym-1423935"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 181 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Handshake(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423960)

<a id="sym-1423936"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 182 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::GetTransactId(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423961)

<a id="sym-1423937"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Submit

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 183 · prototype

```
FTransactId UE::IoStore::HTTP::DetailTwo::FDriverNg::Submit(const FDriverHeaders & Headers)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423964)

<a id="sym-1423938"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 184 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Send(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423965)

<a id="sym-1423939"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 185 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvResponse(FTlsPeer & Peer,TArray<FHeaderNg> * Sink)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423966)

<a id="sym-1423940"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvBody

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 186 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvBody(FTlsPeer & Peer,FMutableMemoryView Dest)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423967)

<a id="sym-1423941"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::CancelTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 187 · prototype

```
bool UE::IoStore::HTTP::DetailTwo::FDriverNg::CancelTransaction(FTlsPeer & Peer,FTransactId Id)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423968)

<a id="sym-1423942"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::SkipTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 188 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FDriverNg::SkipTransaction()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423969)

<a id="sym-1423943"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 191 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Tick(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423962)

<a id="sym-1423944"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::TickInner

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 192 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::TickInner(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423963)

<a id="sym-1423945"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpSend

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 193 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpSend(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423958)

<a id="sym-1423946"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 194 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpRecv(FTlsPeer & Peer,FMemoryView Data)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423959)

<a id="sym-1423947"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::OnHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 195 · prototype

```
int32 UE::IoStore::HTTP::DetailTwo::FDriverNg::OnHeader(nghttp2_rcbuf * Name,nghttp2_rcbuf * Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423970)

<a id="sym-1423948"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::UE_NONCOPYABLE

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 208 · prototype

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::UE_NONCOPYABLE(FDriverNg)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-1423949"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 212 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg(FTlsPeer & Peer)
```

AST · строки 212–254

```
213 Инициализирует — : bWithTls(Peer.IsUsingTls())
215 Операция — struct FStaticsNg { ~FStaticsNg() { nghttp2_session_callbacks_del(Instance); } nghttp2_session_callbacks* Instance = nullptr; }
224 Объявляет — static FStaticsNg Statics;
225 Если (Statics.Instance == nullptr)
227   Объявляет — nghttp2_session_callbacks* Callbacks;
228   Вызывает nghttp2_session_callbacks_new(&Callbacks)
230   Вызывает nghttp2_session_callbacks_set_on_header_callback2( Callbacks, [] (nghttp2_session*, const nghttp2_frame*, nghttp2_rcbuf* Name, nghttp2_rcbuf* Value, uint8_t, void* UserData) -> int32 { auto* This = (FDriverNg*)UserData; return This->OnHeader(Name, Value); } )
239   Записывает в Statics.Instance значение Callbacks
242 Объявляет — static nghttp2_mem Mem = { .mem_user_data = nullptr, .malloc = [] (size_t Size, void*) { return FMemory::Malloc(Size); }, .free = [] (void* Ptr, void*) { return FMemory::Free(Ptr); }, .calloc = [] (size_t Count, size_t Size, void*) { return FMemory::MallocZeroed(Count * Size); }, .realloc = [] (void* Ptr, size_t Size, void*) { return FMemory::Realloc(Ptr, Size); }, };
250 Записывает в RecvRemaining значение 0 - int32(sizeof(RecvFrame))
252 Вызывает nghttp2_session_client_new3(&Session, Statics.Instance, this, nullptr, &Mem)
253 Вызывает nghttp2_session_set_local_window_size(Session, 0, 0, RECV_WINDOW_SIZE)
```

<a id="sym-1423950"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::FStaticsNg::~FStaticsNg

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 217 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::FStaticsNg::~FStaticsNg()
```

Передаёт управление nghttp2_session_callbacks_del с аргументами Instance. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает nghttp2_session_callbacks_del(Instance)
```

<a id="sym-1423951"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720502

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 233 · function

```
int32 UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720502(nghttp2_session*, const nghttp2_frame*, nghttp2_rcbuf* Name, nghttp2_rcbuf* Value, uint8_t, void* UserData)
```

Лямбда AST · строки 233–236

```
232 Захват лямбды — []
234 Объявляет — auto* This = (FDriverNg*)UserData;
235 Возвращает This->OnHeader(Name, Value)
```

<a id="sym-1423952"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720602

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 244 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720602()
```

Лямбда AST · строки 244–244

```
244 Захват лямбды — []
244 Возвращает FMemory::Malloc(Size)
```

<a id="sym-1423953"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720702

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 245 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720702()
```

Лямбда AST · строки 245–245

```
245 Захват лямбды — []
245 Возвращает FMemory::Free(Ptr)
```

<a id="sym-1423954"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720802

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 246 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720802()
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — []
246 Возвращает FMemory::MallocZeroed(Count * Size)
```

<a id="sym-1423955"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720902

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 247 · function

```
UE::IoStore::HTTP::DetailTwo::FDriverNg::FDriverNg::__anon5b0e19720902()
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает FMemory::Realloc(Ptr, Size)
```

<a id="sym-1423956"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::GoAway

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 257 · function

```
void UE::IoStore::HTTP::DetailTwo::FDriverNg::GoAway(FTlsPeer & Peer)
```

AST · строки 257–268

```
259 Если (Session == nullptr)
261   Завершает вызов без значения
264 Вызывает nghttp2_session_terminate_session(Session, NGHTTP2_NO_ERROR)
265 Вызывает PumpSend(Peer)
266 Вызывает nghttp2_session_del(Session)
267 Записывает в Session значение nullptr
```

<a id="sym-1423957"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::IsUsingTls

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 271 · function

```
bool UE::IoStore::HTTP::DetailTwo::FDriverNg::IsUsingTls() const
```

AST · строки 271–274

```
273 Возвращает bWithTls
```

<a id="sym-1423958"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpSend

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 277 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpSend(FTlsPeer & Peer)
```

AST · строки 277–322

```
279 Цикл — for (uint32 Sent = 0;;)
281   Если (SendPending.IsEmpty())
283     Объявляет — const uint8* Data = nullptr;
284     Объявляет — int32 Result = int32(nghttp2_session_mem_send2(Session, &Data));
285     Если (Result < 0)
287       Объявляет — const char* Message = nghttp2_strerror(Result);
288       Возвращает FOutcome::Error(Message)
291     Если (Result == 0)
293       Возвращает FOutcome::Ok(Sent)
296     Записывает в SendPending значение { Data, uint32(Result) }
299   Объявляет — const char* Data = (char*)(SendPending.GetData());
300   Объявляет — uint32 Size = uint32(SendPending.GetSize());
301   Объявляет — FOutcome Outcome = Peer.Send((char*)Data, Size);
302   Если (Outcome.IsError())
304     Возвращает Outcome
307   Если (Outcome.IsOk())
309     Объявляет — int32 Result = Outcome.GetResult();
310     Обновляет Sent операцией += с Result
312     Записывает в SendPending значение SendPending.Mid(Result)
313     Если (SendPending.IsEmpty())
315       Переходит к следующей итерации — continue;
319   Вызывает check(!SendPending.IsEmpty())
320   Возвращает FOutcome::Waiting()
```

<a id="sym-1423959"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 325 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::PumpRecv(FTlsPeer & Peer,FMemoryView Data)
```

AST · строки 325–348

```
327 Объявляет — int32 Result = int32(nghttp2_session_mem_recv2(Session, (uint8*)Data.GetData(), Data.GetSize()));
329 Если (Result < 0)
331   Объявляет — const char* Message = nghttp2_strerror(Result);
332   Возвращает FOutcome::Error(Message)
335 Если (Result != int32(Data.GetSize()))
337   Возвращает FOutcome::Error("Not enough data consumed")
340 Если (nghttp2_session_want_write(Session))
344   Вызывает PumpSend(Peer)
347 Возвращает FOutcome::Ok()
```

<a id="sym-1423960"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Handshake

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 351 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Handshake(FTlsPeer & Peer)
```

AST · строки 351–362

```
353 Объявляет — nghttp2_settings_entry Settings[] = { { NGHTTP2_SETTINGS_INITIAL_WINDOW_SIZE, RECV_WINDOW_SIZE }, { NGHTTP2_SETTINGS_MAX_FRAME_SIZE, RECV_WINDOW_SIZE >> 2 }, { NGHTTP2_SETTINGS_ENABLE_PUSH, 0 }, };
358 Вызывает nghttp2_submit_settings(Session, NGHTTP2_FLAG_NONE, Settings, UE_ARRAY_COUNT(Settings))
360 Объявляет — FOutcome Outcome = PumpSend(Peer);
361 Возвращает Outcome.IsError() ? Outcome : FOutcome::Ok()
```

<a id="sym-1423961"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 365 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::GetTransactId(FTlsPeer & Peer)
```

AST · строки 365–374

```
367 Если (RecvRemaining >= 0 && RecvFrame.IsPertinent())
369   Объявляет — uint32 Id = RecvFrame.GetId();
370   Возвращает FOutcome::Ok(Id)
373 Возвращает Tick(Peer)
```

<a id="sym-1423962"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Tick

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 377 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Tick(FTlsPeer & Peer)
```

AST · строки 377–387

```
379 Цикл с условием — while (true)
381   Объявляет — FOutcome Outcome = TickInner(Peer);
382   Если (!Outcome.IsWaiting() || (Outcome.GetResult() == 0))
384     Возвращает Outcome
```

<a id="sym-1423963"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::TickInner

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 390 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::TickInner(FTlsPeer & Peer)
```

AST · строки 390–465

```
392 Объявляет — FMutableMemoryView Dest(RecvBuffer, sizeof(RecvBuffer) + sizeof(RecvFrame));
393 Если (RecvRemaining < 0)
395   Записывает в Dest значение Dest.Right(0 - RecvRemaining)
397 Иначе
397   Если (RecvRemaining <= int32(sizeof(RecvBuffer)))
399     Записывает в Dest значение Dest.Right(RecvRemaining + sizeof(RecvFrame))
401   Иначе
403     Записывает в Dest значение Dest.Left(sizeof(RecvBuffer))
406 Объявляет — FOutcome Outcome = Peer.Recv((char*)(Dest.GetData()), int32(Dest.GetSize()));
407 Если (!Outcome.IsOk())
409   Возвращает Outcome
412 Объявляет — int32 Result = Outcome.GetResult();
413 Записывает в Dest значение Dest.Left(Result)
415 Объявляет — FMutableMemoryView FrameView;
416 Если (const uint8* End = (uint8*)(Dest.GetDataEnd()); End > RecvFrameData)
418   Записывает в FrameView значение FMutableMemoryView(RecvFrameData, End - RecvFrameData)
419   Записывает в Dest значение Dest.LeftChop(FrameView.GetSize())
422 Если (!Dest.IsEmpty() && (Outcome = PumpRecv(Peer, Dest)).IsError())
424   Возвращает Outcome
427 Если (FrameView.IsEmpty())
429   Если (RecvRemaining < int32(Dest.GetSize()))
431     Возвращает FOutcome::Error("RecvRemaining value too small")
434   Если ((RecvRemaining -= int32(Dest.GetSize())) == 0)
436     Записывает в RecvRemaining значение 0 - int32(sizeof(RecvFrame))
438   Возвращает FOutcome::Waiting(Dest.GetDataEnd() == RecvFrameData)
441 Если (Result = int32(FrameView.GetSize() - sizeof(RecvFrame)); Result < 0)
443   Записывает в RecvRemaining значение Result
444   Возвращает FOutcome::Waiting()
447 Если ((Outcome = PumpRecv(Peer, FrameView)).IsError())
449   Возвращает Outcome
452 Записывает в RecvRemaining значение RecvFrame.GetSize()
453 Если (RecvFrame.IsPertinent())
455   Объявляет — uint32 Id = RecvFrame.GetId();
456   Возвращает FOutcome::Ok(Id)
459 Если (RecvRemaining == 0)
461   Записывает в RecvRemaining значение 0 - int32(sizeof(RecvFrame))
464 Возвращает FOutcome::Waiting(1)
```

<a id="sym-1423964"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Submit

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 468 · function

```
FTransactId UE::IoStore::HTTP::DetailTwo::FDriverNg::Submit(const FDriverHeaders & Headers)
```

AST · строки 468–472

```
470 Возвращает nghttp2_submit_request2(Session, nullptr, Headers.GetData(), Headers.Num(), nullptr, this)
```

<a id="sym-1423965"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::Send

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 475 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::Send(FTlsPeer & Peer)
```

Возвращает результат PumpSend с аргументами Peer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 475–478

```
477 Возвращает PumpSend(Peer)
```

<a id="sym-1423966"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 481 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvResponse(FTlsPeer & Peer,TArray<FHeaderNg> * Sink)
```

AST с фрагментами · строки 481–563

```
483 Если (RecvFrame.Type == FFrame::EType::Data)
488   Если ((RecvFrame.Flags & FFrame::Flag_EndStream) && RecvFrame.GetSize() == 0)
490     Записывает в RecvFrame значение {}
492   Возвращает FOutcome::Ok()
495 Записывает в ResponseHeaders значение Sink
496 Операция — ON_SCOPE_EXIT { ResponseHeaders = nullptr; }
498 Цикл с условием — while (true)
500   Если (RecvFrame.Type == FFrame::EType::RstStream)
502     Возвращает FOutcome::Error("Received stream reset")
506   Вызывает check(RecvRemaining > 0)
507   Если (RecvFrame.Type != FFrame::EType::Headers)
509     Возвращает FOutcome::Error("Not a headers frame", int32(RecvFrame.Type))
512   Объявляет — int32 RecvSize = FMath::Min<int32>(sizeof(RecvBuffer), RecvRemaining);
514   Объявляет — FMutableMemoryView Dest(RecvBuffer, RecvSize);
515   Объявляет — FOutcome Outcome = Peer.Recv((char*)(Dest.GetData()), RecvSize);
516   Если (!Outcome.IsOk())
518     Возвращает Outcome
520   Объявляет — int32 Result = Outcome.GetResult();
522   Записывает в Dest значение Dest.Left(Outcome.GetResult())
523   Если (!Dest.IsEmpty() && (Outcome = PumpRecv(Peer, Dest)).IsError())
525     Возвращает Outcome
528   Обновляет RecvRemaining операцией -= с Result
529   Если (RecvRemaining > 0)
531     Переходит к следующей итерации — continue;
534   Вызывает check(RecvRemaining == 0)
535   Обновляет RecvRemaining операцией -= с sizeof(RecvFrame)
537   Объявляет — int32 EndOfHeaders = (RecvFrame.Flags & FFrame::Flag_EndHeaders);
539   Если (RecvFrame.Flags & FFrame::Flag_EndStream)
541     Вызывает check(EndOfHeaders)
542     Возвращает FOutcome::Ok()
545   Объявляет — uint32 ThisId = RecvFrame.GetId();
546   Если (Outcome = Tick(Peer); Outcome.IsError())
548     Возвращает Outcome
551   Если (Outcome.GetResult() != ThisId)
553     Возвращает FOutcome::WaitStream()
556   Если (EndOfHeaders)
560     Возвращает RecvResponse(Peer, ResponseHeaders)
```

<a id="sym-1423967"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvBody

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 566 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FDriverNg::RecvBody(FTlsPeer & Peer,FMutableMemoryView Dest)
```

AST · строки 566–635

```
568 Цикл — for (uint32 RecvSize = 0;;)
570   Если (RecvFrame.Type == FFrame::EType::RstStream)
572     Возвращает FOutcome::Error("Received stream reset")
575   Вызывает check(RecvRemaining >= 0)
576   Если (RecvFrame.Type != FFrame::EType::Data)
578     Возвращает FOutcome::Error("Not a data frame", int32(RecvFrame.Type))
581   Объявляет — int32 EndOfStream = (RecvFrame.Flags & FFrame::Flag_EndStream);
583   Объявляет — FMutableMemoryView View = Dest.Left(RecvRemaining);
584   Если (View.IsEmpty())
586     Если (RecvRemaining <= 0 && EndOfStream)
588       Записывает в RecvFrame значение {}
589       Возвращает FOutcome::Ok(RecvSize)
592     Возвращает FOutcome::WaitBuffer(RecvSize)
595   Объявляет — FOutcome Outcome = Peer.Recv((char*)View.GetData(), int32(View.GetSize()));
596   Если (!Outcome.IsOk())
598     Если (Outcome.IsError())
600       Возвращает Outcome
602     Возвращает FOutcome::Waiting(RecvSize)
605   Объявляет — int32 Result = Outcome.GetResult();
606   Обновляет RecvRemaining операцией -= с Result
607   Обновляет RecvSize операцией += с Result
608   Записывает в Dest значение Dest.Mid(Result)
610   Если ((Outcome = PumpRecv(Peer, View.Left(Result))).IsError())
612     Возвращает Outcome
616   Если (RecvRemaining > 0)
618     Переходит к следующей итерации — continue;
621   Записывает в RecvRemaining значение 0 - int32(sizeof(RecvFrame)) - RecvRemaining
624   Если (EndOfStream)
626     Записывает в RecvFrame значение {}
627     Возвращает FOutcome::Ok(RecvSize)
630   Объявляет — uint32 ThisId = RecvFrame.GetId();
631   Записывает в Outcome значение Tick(Peer)
632   Если (Outcome.IsError())
632     Возвращает Outcome
633   Если (ThisId != Outcome.GetResult())
633     Возвращает FOutcome::WaitBuffer(RecvSize)
```

<a id="sym-1423968"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::CancelTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 638 · function

```
bool UE::IoStore::HTTP::DetailTwo::FDriverNg::CancelTransaction(FTlsPeer & Peer,FTransactId Id)
```

AST · строки 638–648

```
640 Объявляет — int32 Result = nghttp2_submit_rst_stream(Session, NGHTTP2_FLAG_NONE, Id, NGHTTP2_CANCEL);
641 Если (Result)
643   Возвращает false
646 Вызывает PumpSend(Peer)
647 Возвращает true
```

<a id="sym-1423969"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::SkipTransaction

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 651 · function

```
void UE::IoStore::HTTP::DetailTwo::FDriverNg::SkipTransaction()
```

AST · строки 651–659

```
653 Если (!RecvFrame.IsPertinent())
655   Завершает вызов без значения
658 Записывает в RecvFrame значение {}
```

<a id="sym-1423970"></a>

## UE::IoStore::HTTP::DetailTwo::FDriverNg::OnHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 662 · function

```
int32 UE::IoStore::HTTP::DetailTwo::FDriverNg::OnHeader(nghttp2_rcbuf * Name,nghttp2_rcbuf * Value)
```

AST · строки 662–672

```
664 Если (ResponseHeaders == nullptr)
666   Возвращает NGHTTP2_ERR_CALLBACK_FAILURE
669 Объявляет — FHeaderNg Header = { Name, Value };
670 Вызывает ResponseHeaders->Add(MoveTemp(Header))
671 Возвращает 0
```

<a id="sym-1423971"></a>

## UE::IoStore::HTTP::DetailTwo::FBase::FBase

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 680 · prototype

```
UE::IoStore::HTTP::DetailTwo::FBase::FBase(FDriverNg & InDriver)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423973)

<a id="sym-1423972"></a>

## UE::IoStore::HTTP::DetailTwo::FBase::GetDriver

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 683 · prototype

```
FDriverNg & UE::IoStore::HTTP::DetailTwo::FBase::GetDriver()
```

[Разбор связанной реализации](symbols-1424.md#sym-1423974)

<a id="sym-1423973"></a>

## UE::IoStore::HTTP::DetailTwo::FBase::FBase

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 690 · function

```
UE::IoStore::HTTP::DetailTwo::FBase::FBase(FDriverNg & InDriver)
```

AST · строки 690–693

```
691 Инициализирует — : Driver(InDriver)
692 Пустое тело функции.
```

<a id="sym-1423974"></a>

## UE::IoStore::HTTP::DetailTwo::FBase::GetDriver

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 696 · function

```
FDriverNg & UE::IoStore::HTTP::DetailTwo::FBase::GetDriver()
```

Границы Ctags · строки 696–699

```
698 Возвращает Driver
```

<a id="sym-1423975"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::Begin

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 710 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FRequest::Begin(FAnsiStringView Host,FAnsiStringView Method,FAnsiStringView Path)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423980)

<a id="sym-1423976"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 711 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FRequest::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423981)

<a id="sym-1423977"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::End

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 712 · prototype

```
FTransactId UE::IoStore::HTTP::DetailTwo::FRequest::End(bool bKeepAlive)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423983)

<a id="sym-1423978"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::TrySendRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 713 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FRequest::TrySendRequest(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423984)

<a id="sym-1423979"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 716 · prototype

```
FTransactId UE::IoStore::HTTP::DetailTwo::FRequest::GetTransactId() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423982)

<a id="sym-1423980"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::Begin

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 724 · function

```
void UE::IoStore::HTTP::DetailTwo::FRequest::Begin(FAnsiStringView Host,FAnsiStringView Method,FAnsiStringView Path)
```

AST · строки 724–731

```
726 Объявляет — FAnsiStringView Scheme = GetDriver().IsUsingTls() ? "https" : "http";
727 Вызывает RequestHeaders.Add(":method", Method)
728 Вызывает RequestHeaders.Add(":path", Path)
729 Вызывает RequestHeaders.Add(":authority", Host)
730 Вызывает RequestHeaders.Add(":scheme", Scheme)
```

<a id="sym-1423981"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::AddHeader

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 734 · function

```
void UE::IoStore::HTTP::DetailTwo::FRequest::AddHeader(FAnsiStringView Key,FAnsiStringView Value)
```

AST · строки 734–748

```
736 Вызывает check(!Key.Equals("connection", ESearchCase::IgnoreCase))
738 Ветка препроцессора — #if UE_BUILD_DEVELOPMENT
739   Перебор — for (uint32 Char : Key)
741     Если (uint32(Char - 'A') > uint32('Z' - 'A'))
743       Вызывает check("header keys must be lowercase")
747 Вызывает RequestHeaders.Add(Key, Value)
```

<a id="sym-1423982"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::GetTransactId

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 751 · function

```
FTransactId UE::IoStore::HTTP::DetailTwo::FRequest::GetTransactId() const
```

AST · строки 751–754

```
753 Возвращает Id
```

<a id="sym-1423983"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::End

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 757 · function

```
FTransactId UE::IoStore::HTTP::DetailTwo::FRequest::End(bool)
```

AST · строки 757–761

```
759 Записывает в Id значение GetDriver().Submit(RequestHeaders)
760 Возвращает Id
```

<a id="sym-1423984"></a>

## UE::IoStore::HTTP::DetailTwo::FRequest::TrySendRequest

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 764 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FRequest::TrySendRequest(FTlsPeer & Peer)
```

AST · строки 764–767

```
766 Возвращает GetDriver().Send(Peer)
```

<a id="sym-1423985"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::TryRecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 778 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FStatusHeaders::TryRecvResponse(FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1424.md#sym-1423998)

<a id="sym-1423986"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsKeepAlive

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 779 · prototype

```
bool UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsKeepAlive() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423992)

<a id="sym-1423987"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 780 · prototype

```
uint32 UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusCode() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423993)

<a id="sym-1423988"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 781 · prototype

```
FAnsiStringView UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusMessage() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423994)

<a id="sym-1423989"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 782 · prototype

```
int64 UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetContentLength() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423995)

<a id="sym-1423990"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsChunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 783 · prototype

```
bool UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsChunked() const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423996)

<a id="sym-1423991"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 784 · prototype

```
void UE::IoStore::HTTP::DetailTwo::FStatusHeaders::ReadHeaders(FResponse::FHeaderSink Sink) const
```

[Разбор связанной реализации](symbols-1424.md#sym-1423997)

<a id="sym-1423992"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsKeepAlive

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 793 · function

```
bool UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsKeepAlive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 793–796

```
795 Возвращает true
```

<a id="sym-1423993"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusCode

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 799 · function

```
uint32 UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusCode() const
```

AST · строки 799–802

```
801 Возвращает StatusCode
```

<a id="sym-1423994"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusMessage

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 805 · function

```
FAnsiStringView UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetStatusMessage() const
```

AST · строки 805–808

```
807 Возвращает ""
```

<a id="sym-1423995"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetContentLength

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 811 · function

```
int64 UE::IoStore::HTTP::DetailTwo::FStatusHeaders::GetContentLength() const
```

AST · строки 811–814

```
813 Возвращает ContentLength
```

<a id="sym-1423996"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsChunked

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 817 · function

```
bool UE::IoStore::HTTP::DetailTwo::FStatusHeaders::IsChunked() const
```

Результат определяет оператор < для левого операнда ContentLength и правого операнда 0.

AST · строки 817–820

```
819 Возвращает ContentLength < 0
```

<a id="sym-1423997"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::ReadHeaders

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 823 · function

```
void UE::IoStore::HTTP::DetailTwo::FStatusHeaders::ReadHeaders(FResponse::FHeaderSink Sink) const
```

AST · строки 823–834

```
825 Перебор — for (const FHeaderNg& Header : ResponseHeaders)
827   Объявляет — FAnsiStringView Key = Header.Key.Get();
828   Объявляет — FAnsiStringView Value = Header.Value.Get();
829   Если (!Sink(Key, Value))
831     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1423998"></a>

## UE::IoStore::HTTP::DetailTwo::FStatusHeaders::TryRecvResponse

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 837 · function

```
FOutcome UE::IoStore::HTTP::DetailTwo::FStatusHeaders::TryRecvResponse(FTlsPeer & Peer)
```

AST с фрагментами · строки 837–884

```
839 Объявляет — FOutcome Outcome = GetDriver().RecvResponse(Peer, &ResponseHeaders);
840 Если (!Outcome.IsOk())
842   Возвращает Outcome
845 Операция — enum : uint32 { Flag_Code = 1 << 0, Flag_Length = 1 << 1, Flag_All = Flag_Code | Flag_Length, }
850 Объявляет — uint32 Flags = 0;
851 Перебор — for (const FHeaderNg& Header : ResponseHeaders)
853   Если (Flags == Flag_All)
855     Выходит из ближайшего цикла или switch — break;
858   Объявляет — FAnsiStringView Key = Header.Key.Get();
859   Объявляет — FAnsiStringView Value = Header.Value.Get();
861   Если (!(Flags & Flag_Code) && (Key == ":status"))
863     Записывает в StatusCode значение uint32(CrudeToInt(Value))
864     Обновляет Flags операцией |= с Flag_Code
866   Иначе
866     Если (!(Flags & Flag_Length) && (Key == "content-length"))
868       Записывает в ContentLength значение CrudeToInt(Value)
869       Обновляет Flags операцией |= с Flag_Length
873 Если ((Flags & Flag_Code) == 0 || !IsStatusCodeOk(StatusCode))
875   Возвращает FOutcome::Error("Invalid status code", StatusCode)
878 Если (IsContentless(StatusCode))
880   Записывает в ContentLength значение 0
883 Возвращает FOutcome::Ok()
```

<a id="sym-1423999"></a>

## UE::IoStore::HTTP::DetailTwo::FBody::GetRemaining

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 895 · prototype

```
int64 UE::IoStore::HTTP::DetailTwo::FBody::GetRemaining() const
```

[Разбор связанной реализации](symbols-1425.md#sym-1424001)

<a id="sym-1424000"></a>

## UE::IoStore::HTTP::DetailTwo::FBody::TryRecv

Source/Runtime/Experimental/IoStore/HttpClient/Private/TransactionTwo.inl, строка 896 · prototype

```
FOutcome UE::IoStore::HTTP::DetailTwo::FBody::TryRecv(FMutableMemoryView Dest,FTlsPeer & Peer)
```

[Разбор связанной реализации](symbols-1425.md#sym-1424002)

